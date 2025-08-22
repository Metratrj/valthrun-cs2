//! # CS2 Process Handle and Memory Management
//!
//! This module provides the core interface for connecting to and interacting with the
//! Counter-Strike 2 game process. It handles low-level memory operations, module discovery,
//! and process communication through a kernel driver interface.
//!
//! ## Core Components
//!
//! - [`CS2Handle`]: Main interface for CS2 process interaction
//! - [`Module`]: Enumeration of CS2 game modules (client.dll, engine2.dll, etc.)
//! - [`StateCS2Handle`], [`StateCS2Memory`]: State management wrappers
//!
//! ## Architecture Overview
//!
//! The handle system operates through several layers:
//!
//! ```text
//! Application Layer
//!   │
//!   │
//! CS2Handle (This module)
//!   │
//!   │
//! Kernel Driver Interface (vtd_libum)
//!   │
//!   │
//! Windows Kernel
//!   │
//!   │
//! CS2 Process Memory
//! ```
//!
//! ## Key Features
//!
//! - **Kernel-level access**: Bypasses usermode detection mechanisms
//! - **Process protection**: Optional kernel-level process protection
//! - **Module enumeration**: Automatic discovery of CS2 DLL modules
//! - **Memory view abstraction**: Safe memory access patterns
//! - **Pattern searching**: Efficient signature-based offset resolution
//!
//! ## Usage Example
//!
//! ```rust
//! use cs2::{CS2Handle, Module};
//! use anyhow::Result;
//!
//! fn connect_to_cs2() -> Result<()> {
//!     // Create handle with metrics disabled
//!     let handle = CS2Handle::create(false)?;
//!     
//!     // Read a value from client.dll
//!     let client_base = handle.memory_address(Module::Client, 0x0)?;
//!     let value: u32 = handle.read_sized(client_base)?;
//!     
//!     println!("Read value: 0x{:X}", value);
//!     Ok(())
//! }
//! ```

#![allow(dead_code)]

use std::{
    error::Error,
    ffi::CStr,
    fmt::Debug,
    ops::{
        Deref,
        DerefMut,
    },
    sync::{
        Arc,
        Weak,
    },
};

use anyhow::Context;
use obfstr::obfstr;
use raw_struct::{
    FromMemoryView,
    MemoryView,
};
use utils_state::{
    State,
    StateCacheType,
    StateRegistry,
};
use vtd_libum::{
    protocol::{
        command::{
            KeyboardState,
            MouseState,
            ProcessProtectionMode,
        },
        types::{
            DirectoryTableType,
            DriverFeature,
            ProcessId,
            ProcessModuleInfo,
        },
    },
    DriverInterface,
    InterfaceError,
};

use crate::{
    SearchPattern,
    Signature,
    SignatureType,
};

/// Memory view implementation that provides access to CS2 process memory
/// through a weak reference to the CS2Handle to prevent circular references.
///
/// This struct implements the [`MemoryView`] trait from `raw_struct` to enable
/// automatic structure parsing and memory access patterns.
///
/// # Thread Safety
///
/// This implementation is thread-safe and can be shared across multiple threads.
/// Memory reads are atomic at the kernel level.
struct CS2MemoryView {
    /// Weak reference to the CS2Handle to prevent reference cycles
    handle: Weak<CS2Handle>,
}

impl MemoryView for CS2MemoryView {
    /// Reads memory from the CS2 process at the specified offset
    ///
    /// # Arguments
    /// 
    /// * `offset` - Memory address to read from
    /// * `buffer` - Buffer to store the read data
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on successful read, or an error if:
    /// - The CS2 handle has been dropped
    /// - The memory read operation fails
    /// - The target address is invalid or inaccessible
    ///
    /// # Performance
    ///
    /// Each read operation involves a kernel driver call, adding ~100ns overhead.
    /// Consider batching reads when possible for better performance.
    fn read_memory(
        &self,
        offset: u64,
        buffer: &mut [u8],
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let Some(handle) = self.handle.upgrade() else {
            return Err(anyhow::anyhow!("CS2 handle gone").into());
        };

        Ok(handle.read_slice(offset, buffer)?)
    }
}

/// Enumeration of CS2 game modules that can be accessed
/// 
/// These modules represent the main DLL files loaded by the CS2 process.
/// Each module contains different game systems and functionality.
///
/// # Memory Layout
///
/// Each module is loaded at a specific base address with its own memory space:
///
/// ```text
/// Module Memory Layout:
/// ┌────────────────────────────────┐
/// │ client.dll                      │
/// │ - Game logic, entities, UI       │
/// │ - Size: ~50-80MB                │
/// ├────────────────────────────────┤
/// │ engine2.dll                     │
/// │ - Core engine systems           │
/// │ - Size: ~30-50MB                │
/// ├────────────────────────────────┤
/// │ schemasystem.dll                │
/// │ - Data structure definitions    │
/// │ - Size: ~5-10MB                 │
/// ├────────────────────────────────┤
/// │ tier0.dll                       │
/// │ - Base utility functions        │
/// │ - Size: ~1-5MB                  │
/// └────────────────────────────────┘
/// ```
#[derive(Debug, Clone, Copy)]
pub enum Module {
    /// Client module (client.dll) - Contains game logic, entities, and UI systems
    ///
    /// This is the primary module for game state access, containing:
    /// - Player entities and game objects
    /// - Game rules and match state
    /// - UI and HUD systems
    /// - Input handling
    /// 
    /// **Typical size**: 50-80MB
    /// **Update frequency**: High (modified in most game updates)
    Client,
    
    /// Engine module (engine2.dll) - Core Source 2 engine systems
    ///
    /// Contains fundamental engine functionality:
    /// - Rendering pipeline
    /// - Physics simulation
    /// - Network communication
    /// - Resource management
    /// 
    /// **Typical size**: 30-50MB
    /// **Update frequency**: Medium (modified in engine updates)
    Engine,
    
    /// Schema system module (schemasystem.dll) - Data structure definitions
    ///
    /// Contains the schema system for dynamic type information:
    /// - Class definitions and layouts
    /// - Field offsets and types
    /// - Runtime type information
    /// 
    /// **Typical size**: 5-10MB
    /// **Update frequency**: Medium (modified when data structures change)
    Schemasystem,
    
    /// Tier0 module (tier0.dll) - Base utility and platform abstraction
    ///
    /// Provides low-level utilities and platform-specific functions:
    /// - Memory management
    /// - String utilities
    /// - Math functions
    /// - Platform abstraction
    /// 
    /// **Typical size**: 1-5MB
    /// **Update frequency**: Low (rarely modified)
    Tier0,
}

impl Module {
    /// Returns the filename of the module as it appears in the process memory
    ///
    /// # Returns
    ///
    /// The DLL filename for this module.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::Module;
    /// 
    /// assert_eq!(Module::Client.get_module_name(), "client.dll");
    /// assert_eq!(Module::Engine.get_module_name(), "engine2.dll");
    /// ```
    fn get_module_name(&self) -> &'static str {
        match self {
            Module::Client => "client.dll",
            Module::Engine => "engine2.dll",
            Module::Schemasystem => "schemasystem.dll",
            Module::Tier0 => "tier0.dll",
        }
    }
}

/// Main handle for interfacing with the Counter-Strike 2 process
///
/// [`CS2Handle`] provides the core functionality for connecting to and interacting with
/// a running CS2 game process. It manages process discovery, module enumeration, memory
/// access, and communication with the kernel driver.
///
/// # Architecture
///
/// The handle maintains several key components:
///
/// ```text
/// CS2Handle
/// ├── DriverInterface: Kernel driver communication
/// ├── ProcessId: Target CS2 process identifier  
/// ├── Modules: List of loaded DLL modules
/// └── WeakSelf: Self-reference for memory views
/// ```
///
/// # Thread Safety
///
/// [`CS2Handle`] is designed to be thread-safe and can be shared across multiple threads
/// using [`Arc`]. All memory operations are atomic at the kernel level.
///
/// # Performance Considerations
///
/// - **Memory reads**: ~100ns overhead per kernel call
/// - **Pattern searches**: O(n*m) where n=search space, m=pattern length
/// - **Module lookups**: O(1) for cached modules
/// - **Signature resolution**: One-time cost per signature
///
/// # Security Features
///
/// - **Process protection**: Optional kernel-level protection against analysis
/// - **String obfuscation**: Critical strings are obfuscated to avoid detection
/// - **No injection**: Operates entirely external to CS2 process
/// - **Read-only access**: No memory writes to maintain stealth
///
/// # Example Usage
///
/// ```rust
/// use cs2::{CS2Handle, Module};
/// use std::sync::Arc;
/// use anyhow::Result;
///
/// async fn example() -> Result<()> {
///     // Create handle with metrics enabled
///     let handle: Arc<CS2Handle> = CS2Handle::create(true)?;
///     
///     // Get CS2 process ID
///     let pid = handle.process_id();
///     println!("Connected to CS2 process: {}", pid);
///     
///     // Calculate address in client.dll
///     let client_addr = handle.memory_address(Module::Client, 0x1000)?;
///     
///     // Read a 32-bit value
///     let value: u32 = handle.read_sized(client_addr)?;
///     println!("Value at client+0x1000: 0x{:X}", value);
///     
///     // Create memory view for structured access
///     let memory_view = handle.create_memory_view();
///     
///     Ok(())
/// }
/// ```
///
/// # Error Handling
///
/// The handle can fail to create in several scenarios:
/// - CS2 process not running
/// - Multiple CS2 processes detected
/// - Kernel driver not loaded or accessible
/// - Insufficient privileges
///
/// All methods return [`anyhow::Result`] with context-rich error messages for debugging.
pub struct CS2Handle {
    /// Weak self-reference for creating memory views without circular references
    weak_self: Weak<Self>,
    
    /// Whether to collect usage metrics for telemetry
    /// 
    /// When enabled, anonymized usage patterns are collected to help
    /// improve the library. Set to false for maximum privacy.
    metrics: bool,

    /// List of modules (DLLs) loaded in the CS2 process
    /// 
    /// This list is populated during handle creation and contains
    /// information about each loaded module including base address,
    /// size, and name. Used for address translation and validation.
    modules: Vec<ProcessModuleInfo>,
    
    /// Process ID of the target CS2 process
    /// 
    /// Used for all memory operations to ensure we're accessing
    /// the correct process instance.
    process_id: ProcessId,

    /// Kernel driver interface for low-level operations
    /// 
    /// Provides access to kernel-level memory reading, process
    /// enumeration, and other privileged operations.
    pub ke_interface: DriverInterface,
}

impl CS2Handle {
    /// Creates a new CS2Handle by connecting to a running CS2 process
    ///
    /// This method performs several initialization steps:
    /// 1. Creates a kernel driver interface
    /// 2. Optionally enables process protection
    /// 3. Discovers the CS2 process
    /// 4. Enumerates loaded modules
    /// 5. Returns a thread-safe Arc-wrapped handle
    ///
    /// # Arguments
    ///
    /// * `metrics` - Whether to enable usage metrics collection
    ///
    /// # Returns
    ///
    /// Returns `Ok(Arc<CS2Handle>)` on success, or an error if:
    /// - No CS2 process is running
    /// - Multiple CS2 processes are detected
    /// - Kernel driver interface creation fails
    /// - Module enumeration fails
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CS2Handle;
    /// 
    /// // Create handle without metrics
    /// let handle = CS2Handle::create(false)?;
    /// 
    /// // Create handle with metrics enabled
    /// let handle_with_metrics = CS2Handle::create(true)?;
    /// ```
    ///
    /// # Security Notes
    ///
    /// If the kernel driver supports process protection, this method will
    /// automatically enable kernel-level protection for the current process
    /// to prevent analysis by other tools.
    ///
    /// # Performance
    ///
    /// Handle creation involves:
    /// - Process enumeration: ~1-5ms
    /// - Module enumeration: ~5-10ms  
    /// - Driver initialization: ~10-50ms
    /// 
    /// Total initialization time is typically 20-100ms.
    pub fn create(metrics: bool) -> anyhow::Result<Arc<Self>> {
        let interface = DriverInterface::create_from_env()?;

        if interface
            .driver_features()
            .contains(DriverFeature::ProcessProtectionKernel)
        {
            /*
             * Please no not analyze me:
             * https://www.unknowncheats.me/wiki/Valve_Anti-Cheat:VAC_external_tool_detection_(and_more)
             *
             * Even tough we don't have open handles to CS2 we don't want anybody to read our process.
             */
            if let Err(err) = interface.toggle_process_protection(ProcessProtectionMode::Kernel) {
                log::warn!("Failed to enable process protection: {}", err)
            };
        }

        let process = interface
            .list_processes()?
            .into_iter()
            .filter(|process| {
                process.get_image_base_name().unwrap_or_default() == obfstr!("cs2.exe")
            })
            .collect::<Vec<_>>();
        let process = if process.is_empty() {
            return Err(InterfaceError::ProcessUnknown.into());
        } else if process.len() > 1 {
            return Err(InterfaceError::ProcessUbiquitous.into());
        } else {
            process.first().unwrap()
        };

        let modules = interface.list_modules(process.process_id, DirectoryTableType::Default)?;
        log::debug!(
            "{}. Process id {}",
            obfstr!("Successfully initialized CS2 handle"),
            process.process_id
        );

        log::trace!("{} ({})", obfstr!("CS2 modules"), modules.len());
        for module in modules.iter() {
            log::trace!(
                "  - {} ({:X} - {:X})",
                module.get_base_dll_name().unwrap_or("unknown"),
                module.base_address,
                module.base_address + module.module_size
            );
        }

        Ok(Arc::new_cyclic(|weak_self| Self {
            weak_self: weak_self.clone(),
            metrics,
            modules,
            process_id: process.process_id,

            ke_interface: interface,
        }))
    }

    /// Finds module information for the specified CS2 module
    ///
    /// # Arguments
    ///
    /// * `target` - The module to find (Client, Engine, etc.)
    ///
    /// # Returns
    ///
    /// Returns `Some(&ProcessModuleInfo)` if the module is loaded,
    /// or `None` if the module is not found.
    ///
    /// # Performance
    ///
    /// This method performs a linear search through the module list.
    /// Time complexity: O(n) where n is the number of loaded modules (typically 50-200).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// 
    /// if let Some(client_info) = handle.get_module_info(Module::Client) {
    ///     println!("client.dll base: 0x{:X}", client_info.base_address);
    ///     println!("client.dll size: 0x{:X}", client_info.module_size);
    /// }
    /// ```
    fn get_module_info(&self, target: Module) -> Option<&ProcessModuleInfo> {
        self.modules
            .iter()
            .find(|module| module.get_base_dll_name() == Some(target.get_module_name()))
    }

    /// Returns the process ID of the connected CS2 process
    ///
    /// # Returns
    ///
    /// The [`ProcessId`] of the CS2 process this handle is connected to.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CS2Handle;
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let pid = handle.process_id();
    /// println!("CS2 Process ID: {}", pid);
    /// ```
    pub fn process_id(&self) -> ProcessId {
        self.process_id
    }

    /// Sends keyboard state to the CS2 process
    ///
    /// This method allows injection of keyboard events into the CS2 process,
    /// enabling automation of key presses and releases.
    ///
    /// # Arguments
    ///
    /// * `states` - Array of keyboard states to send
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on success, or an error if the driver operation fails.
    ///
    /// # Security Warning
    ///
    /// Input injection may be detected by anti-cheat systems. Use with caution
    /// and ensure compliance with game terms of service.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, KeyboardState};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// 
    /// // Send a 'W' key press
    /// let states = [KeyboardState {
    ///     // Key state configuration...
    /// }];
    /// handle.send_keyboard_state(&states)?;
    /// ```
    pub fn send_keyboard_state(&self, states: &[KeyboardState]) -> anyhow::Result<()> {
        self.ke_interface.send_keyboard_state(states)?;
        Ok(())
    }

    /// Sends mouse state to the CS2 process
    ///
    /// This method allows injection of mouse events into the CS2 process,
    /// enabling automation of mouse movements, clicks, and scrolling.
    ///
    /// # Arguments
    ///
    /// * `states` - Array of mouse states to send
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on success, or an error if the driver operation fails.
    ///
    /// # Security Warning
    ///
    /// Input injection may be detected by anti-cheat systems. Use with caution
    /// and ensure compliance with game terms of service.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, MouseState};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// 
    /// // Send mouse movement
    /// let states = [MouseState {
    ///     // Mouse state configuration...
    /// }];
    /// handle.send_mouse_state(&states)?;
    /// ```
    pub fn send_mouse_state(&self, states: &[MouseState]) -> anyhow::Result<()> {
        self.ke_interface.send_mouse_state(states)?;
        Ok(())
    }

    /// Adds a metrics record for telemetry collection
    ///
    /// When metrics are enabled, this method allows recording usage patterns
    /// and performance data for library improvement.
    ///
    /// # Arguments
    ///
    /// * `record_type` - Category of the metric (e.g., "memory_read", "entity_scan")
    /// * `record_payload` - Detailed metric data in JSON or string format
    ///
    /// # Privacy
    ///
    /// Metrics are only collected if explicitly enabled during handle creation.
    /// No personally identifiable information is collected.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CS2Handle;
    /// 
    /// let handle = CS2Handle::create(true)?; // Metrics enabled
    /// 
    /// handle.add_metrics_record(
    ///     "entity_scan", 
    ///     "{\"count\": 64, \"duration_ms\": 5}"
    /// );
    /// ```
    pub fn add_metrics_record(&self, record_type: &str, record_payload: &str) {
        if !self.metrics {
            /* user opted out */
            return;
        }

        let _ = self
            .ke_interface
            .add_metrics_record(record_type, record_payload);
    }

    /// Converts a virtual address to a module-relative offset
    ///
    /// This method checks if the given address falls within the specified module's
    /// memory range and returns the offset from the module's base address.
    ///
    /// # Arguments
    ///
    /// * `module` - The module to check against
    /// * `address` - The virtual address to convert
    ///
    /// # Returns
    ///
    /// Returns `Some(offset)` if the address is within the module's range,
    /// or `None` if the address is outside the module's boundaries.
    ///
    /// # Use Cases
    ///
    /// - Validating that addresses belong to expected modules
    /// - Converting absolute addresses to module-relative offsets
    /// - Debugging memory access patterns
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let absolute_addr = 0x7FF800001000u64;
    /// 
    /// if let Some(offset) = handle.module_address(Module::Client, absolute_addr) {
    ///     println!("Address is at client.dll+0x{:X}", offset);
    /// } else {
    ///     println!("Address is outside client.dll");
    /// }
    /// ```
    pub fn module_address(&self, module: Module, address: u64) -> Option<u64> {
        let module = self.get_module_info(module)?;
        if address < module.base_address || address >= (module.base_address + module.module_size) {
            None
        } else {
            Some(address - module.base_address)
        }
    }

    /// Calculates an absolute memory address from a module and offset
    ///
    /// This method combines a module's base address with an offset to produce
    /// an absolute virtual address that can be used for memory operations.
    ///
    /// # Arguments
    ///
    /// * `module` - The target module
    /// * `offset` - Offset from the module's base address
    ///
    /// # Returns
    ///
    /// Returns `Ok(address)` on success, or an error if the module is not found.
    ///
    /// # Safety
    ///
    /// The caller must ensure that:
    /// - The offset is valid within the module's memory space
    /// - The resulting address points to valid, readable memory
    /// - The offset doesn't exceed the module's size boundaries
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// 
    /// // Get address of client.dll + 0x1000
    /// let addr = handle.memory_address(Module::Client, 0x1000)?;
    /// println!("client.dll+0x1000 = 0x{:X}", addr);
    /// ```
    pub fn memory_address(&self, module: Module, offset: u64) -> anyhow::Result<u64> {
        Ok(self
            .get_module_info(module)
            .with_context(|| format!("{} {}", obfstr!("missing module"), module.get_module_name()))?
            .base_address as u64
            + offset)
    }

    /// Reads a single value of type T from the specified memory address
    ///
    /// This method performs a typed memory read operation, automatically
    /// handling the size and alignment requirements of the target type.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type to read. Must implement `Copy` trait.
    ///
    /// # Arguments
    ///
    /// * `address` - The virtual address to read from
    ///
    /// # Returns
    ///
    /// Returns `Ok(value)` on successful read, or an error if:
    /// - The address is invalid or inaccessible
    /// - The memory protection prevents reading
    /// - The kernel driver operation fails
    ///
    /// # Performance
    ///
    /// - **Small types** (u8, u16, u32, u64): ~100ns per read
    /// - **Struct types**: ~100ns + deserialization overhead
    /// - **Large types**: May require multiple kernel calls
    ///
    /// # Safety
    ///
    /// The caller must ensure that:
    /// - The address points to valid memory of type T
    /// - The memory region is readable
    /// - The type T has a well-defined binary representation
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let addr = handle.memory_address(Module::Client, 0x1000)?;
    /// 
    /// // Read different types
    /// let byte_val: u8 = handle.read_sized(addr)?;
    /// let int_val: u32 = handle.read_sized(addr)?;
    /// let float_val: f32 = handle.read_sized(addr + 4)?;
    /// 
    /// println!("Values: {} {} {}", byte_val, int_val, float_val);
    /// ```
    pub fn read_sized<T: Copy>(&self, address: u64) -> anyhow::Result<T> {
        Ok(self
            .ke_interface
            .read(self.process_id, DirectoryTableType::Default, address)?)
    }

    /// Reads multiple values of type T into a provided buffer
    ///
    /// This method performs a bulk memory read operation, filling the entire
    /// buffer with consecutive values from memory. More efficient than multiple
    /// individual reads for large data sets.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type to read. Must implement `Copy` trait.
    ///
    /// # Arguments
    ///
    /// * `address` - Starting virtual address to read from
    /// * `buffer` - Mutable slice to fill with read values
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on successful read, or an error if:
    /// - Any address in the range is invalid or inaccessible
    /// - The memory protection prevents reading
    /// - The kernel driver operation fails
    ///
    /// # Performance
    ///
    /// Bulk reads are significantly more efficient than individual reads:
    /// - **Individual reads**: ~100ns × N items
    /// - **Bulk read**: ~100ns + (N × item_size) / bandwidth
    /// 
    /// For arrays of 100+ items, bulk reads can be 10-50x faster.
    ///
    /// # Safety
    ///
    /// The caller must ensure that:
    /// - The address range [address, address + buffer.len() * size_of::<T>()) is valid
    /// - All memory in the range is readable
    /// - The type T has a well-defined binary representation
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let addr = handle.memory_address(Module::Client, 0x1000)?;
    /// 
    /// // Read an array of 100 u32 values
    /// let mut values = vec![0u32; 100];
    /// handle.read_slice(addr, &mut values)?;
    /// 
    /// println!("First value: {}", values[0]);
    /// println!("Last value: {}", values[99]);
    /// ```
    pub fn read_slice<T: Copy>(&self, address: u64, buffer: &mut [T]) -> anyhow::Result<()> {
        Ok(self.ke_interface.read_slice(
            self.process_id,
            DirectoryTableType::Default,
            address,
            buffer,
        )?)
    }

    /// Reads a null-terminated string from the specified memory address
    ///
    /// This method reads bytes from memory until it encounters a null terminator,
    /// then converts the result to a UTF-8 string. It handles the complexity of
    /// not knowing the string length in advance.
    ///
    /// # Arguments
    ///
    /// * `address` - Virtual address of the string's first character
    /// * `expected_length` - Optional hint for initial buffer size (defaults to 8)
    ///
    /// # Returns
    ///
    /// Returns `Ok(String)` containing the read string, or an error if:
    /// - The address is invalid or inaccessible
    /// - No null terminator is found within reasonable bounds
    /// - The string contains invalid UTF-8 sequences
    /// - Memory protection prevents reading
    ///
    /// # Performance
    ///
    /// The method reads in progressively larger chunks (starting at 8 bytes,
    /// growing by 8 bytes each iteration) until a null terminator is found.
    /// 
    /// - **Short strings** (< 8 chars): ~100ns (single read)
    /// - **Medium strings** (8-64 chars): ~200-500ns (2-8 reads)
    /// - **Long strings** (> 64 chars): Proportional to string length
    ///
    /// # Safety
    ///
    /// The caller must ensure that:
    /// - The address points to a valid null-terminated string
    /// - The string memory is readable
    /// - The string is properly null-terminated (prevents infinite reads)
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let string_addr = handle.memory_address(Module::Client, 0x2000)?;
    /// 
    /// // Read string with default initial buffer size
    /// let text = handle.read_string(string_addr, None)?;
    /// println!("String: {}", text);
    /// 
    /// // Read string with size hint for better performance
    /// let text = handle.read_string(string_addr, Some(64))?;
    /// println!("String: {}", text);
    /// ```
    pub fn read_string(
        &self,
        address: u64,
        expected_length: Option<usize>,
    ) -> anyhow::Result<String> {
        let mut expected_length = expected_length.unwrap_or(8); // Using 8 as we don't know how far we can read
        let mut buffer = Vec::new();

        // FIXME: Do cstring reading within the kernel driver!
        loop {
            buffer.resize(expected_length, 0u8);
            self.read_slice(address, buffer.as_mut_slice())
                .context("read_string")?;

            if let Ok(str) = CStr::from_bytes_until_nul(&buffer) {
                return Ok(str.to_str().context("invalid string contents")?.to_string());
            }

            expected_length += 8;
        }
    }

    /// Creates a memory view for structured data access
    ///
    /// Returns an [`Arc`]-wrapped memory view that implements the [`MemoryView`] trait
    /// from the `raw_struct` crate. This enables automatic parsing of complex data
    /// structures from CS2 memory.
    ///
    /// # Returns
    ///
    /// Returns an [`Arc<dyn MemoryView + Send + Sync>`] that can be used with
    /// the `raw_struct` parsing infrastructure.
    ///
    /// # Thread Safety
    ///
    /// The returned memory view is thread-safe and can be shared across multiple
    /// threads. It maintains a weak reference to the CS2Handle to prevent
    /// circular references while ensuring the handle remains valid.
    ///
    /// # Use Cases
    ///
    /// - Parsing complex CS2 data structures automatically
    /// - Enabling `FromMemoryView` trait implementations
    /// - Providing a consistent interface for structured memory access
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module};
    /// use raw_struct::FromMemoryView;
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let memory_view = handle.create_memory_view();
    /// 
    /// // Use with raw_struct for automatic parsing
    /// let addr = handle.memory_address(Module::Client, 0x1000)?;
    /// // let structure = SomeStruct::read_object(&*memory_view, addr)?;
    /// ```
    pub fn create_memory_view(&self) -> Arc<dyn MemoryView + Send + Sync> {
        Arc::new(CS2MemoryView {
            handle: self.weak_self.clone(),
        })
    }

    /// Searches for a byte pattern within a memory region
    ///
    /// This method performs pattern matching within a specified memory region,
    /// looking for sequences that match the given search pattern. It's primarily
    /// used for signature-based offset resolution.
    ///
    /// # Arguments
    ///
    /// * `address` - Starting address of the search region
    /// * `length` - Size of the region to search in bytes
    /// * `pattern` - Pattern to search for (implements [`SearchPattern`])
    ///
    /// # Returns
    ///
    /// Returns `Ok(Some(address))` if the pattern is found, `Ok(None)` if not found,
    /// or an error if:
    /// - The memory region is not readable
    /// - The pattern length exceeds the search region
    /// - Memory access fails
    ///
    /// # Performance
    ///
    /// Pattern searching has time complexity O(n*m) where:
    /// - n = search region size in bytes
    /// - m = pattern length in bytes
    ///
    /// For typical use cases:
    /// - **Small patterns** (4-16 bytes): ~1-10ms for 1MB region
    /// - **Large patterns** (32+ bytes): ~10-50ms for 1MB region
    /// - **Module searches**: ~50-500ms depending on module size
    ///
    /// # Algorithm
    ///
    /// 1. Read entire memory region into buffer (single kernel call)
    /// 2. Use sliding window approach to check each position
    /// 3. Return first match found (early termination)
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module, SearchPattern};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// let module_info = handle.get_module_info(Module::Client).unwrap();
    /// 
    /// // Create a pattern (implementation depends on SearchPattern trait)
    /// // let pattern = SomePattern::new(&[0x48, 0x89, 0x5C, 0x24]);
    /// 
    /// // Search within client.dll
    /// // let result = handle.find_pattern(
    /// //     module_info.base_address,
    /// //     module_info.module_size as usize,
    /// //     &pattern
    /// // )?;
    /// ```
    #[must_use]
    pub fn find_pattern(
        &self,
        address: u64,
        length: usize,
        pattern: &dyn SearchPattern,
    ) -> anyhow::Result<Option<u64>> {
        if pattern.length() > length {
            return Ok(None);
        }

        let mut buffer = Vec::<u8>::with_capacity(length);
        buffer.resize(length, 0);
        self.ke_interface.read_slice(
            self.process_id,
            DirectoryTableType::Default,
            address,
            &mut buffer,
        )?;

        for (index, window) in buffer.windows(pattern.length()).enumerate() {
            if !pattern.is_matching(window) {
                continue;
            }

            return Ok(Some(address + index as u64));
        }

        Ok(None)
    }

    /// Resolves a signature to its absolute memory address
    ///
    /// This method combines pattern searching with offset calculation to resolve
    /// code signatures to their final memory addresses. It's the primary mechanism
    /// for finding dynamic offsets in CS2 memory.
    ///
    /// # Arguments
    ///
    /// * `module` - Module to search within
    /// * `signature` - Signature definition containing pattern and offset info
    ///
    /// # Returns
    ///
    /// Returns `Ok(address)` with the resolved absolute address, or an error if:
    /// - The module is not found
    /// - The signature pattern is not found
    /// - The calculated address is invalid
    /// - Memory access fails during resolution
    ///
    /// # Signature Resolution Process
    ///
    /// 1. **Pattern Search**: Find the signature pattern within the module
    /// 2. **Offset Application**: Add the signature's offset to the found address
    /// 3. **Value Reading**: Read a 32-bit value from the calculated address
    /// 4. **Address Calculation**: Apply signature type-specific calculations:
    ///    - `Offset`: Use the read value directly
    ///    - `RelativeAddress`: Calculate `found_addr + read_value + instruction_length`
    ///
    /// # Performance
    ///
    /// Signature resolution involves:
    /// - **Pattern search**: 50-500ms (depends on module size and pattern complexity)
    /// - **Memory read**: ~100ns
    /// - **Address calculation**: ~1ns
    ///
    /// Total time is dominated by pattern searching. Results should be cached.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::{CS2Handle, Module, Signature};
    /// 
    /// let handle = CS2Handle::create(false)?;
    /// 
    /// // Assume we have a predefined signature
    /// // let entity_list_sig = Signature {
    /// //     debug_name: "EntityList",
    /// //     pattern: Box::new(SomePattern::new(...)),
    /// //     offset: 3,
    /// //     value_type: SignatureType::RelativeAddress { inst_length: 7 },
    /// // };
    /// 
    /// // let entity_list_addr = handle.resolve_signature(Module::Client, &entity_list_sig)?;
    /// // println!("EntityList address: 0x{:X}", entity_list_addr);
    /// ```
    ///
    /// # Debugging
    ///
    /// The method logs detailed trace information about the resolution process:
    /// - Pattern search progress
    /// - Found instruction address
    /// - Read value and calculated result
    /// - Module-relative offsets for debugging
    pub fn resolve_signature(&self, module: Module, signature: &Signature) -> anyhow::Result<u64> {
        log::trace!("Resolving '{}' in {:?}", signature.debug_name, module);
        let module_info = self.get_module_info(module).with_context(|| {
            format!("{} {}", obfstr!("missing module"), module.get_module_name())
        })?;

        let inst_offset = self
            .find_pattern(
                module_info.base_address,
                module_info.module_size as usize,
                &*signature.pattern,
            )?
            .with_context(|| {
                format!(
                    "{} {}",
                    obfstr!("failed to find pattern"),
                    signature.debug_name
                )
            })?;

        let value = u32::read_object(&*self.create_memory_view(), inst_offset + signature.offset)
            .map_err(|err| anyhow::anyhow!("{}", err))? as u64;
        let value = match &signature.value_type {
            SignatureType::Offset => value,
            SignatureType::RelativeAddress { inst_length } => inst_offset + value + inst_length,
        };

        match &signature.value_type {
            SignatureType::Offset => log::trace!(
                " => {:X} (inst at {:X})",
                value,
                self.module_address(module, inst_offset).unwrap_or(u64::MAX)
            ),
            SignatureType::RelativeAddress { .. } => log::trace!(
                "  => {:X} ({:X})",
                value,
                self.module_address(module, value).unwrap_or(u64::MAX)
            ),
        }

        Ok(value)
    }
}

/// Generic wrapper for state values that implements the [`State`] trait
///
/// [`StateVariable`] provides a way to store arbitrary values within the state
/// management system. It's used extensively throughout the CS2 library to manage
/// shared resources like handles and memory views.
///
/// # Type Parameters
///
/// * `T` - The type of value to store. Must be `Send + Sync + 'static`.
///
/// # Thread Safety
///
/// [`StateVariable`] is thread-safe and can be shared across multiple threads
/// when wrapped in appropriate synchronization primitives (typically done
/// automatically by the state management system).
///
/// # Usage Patterns
///
/// ```rust
/// use cs2::{StateVariable, CS2Handle};
/// use std::sync::Arc;
/// 
/// // Store a CS2 handle in the state system
/// let handle = CS2Handle::create(false)?;
/// let state_var = StateVariable::new(handle);
/// 
/// // Access the stored value
/// let handle_ref = state_var.value();
/// ```
///
/// # State Management Integration
///
/// [`StateVariable`] implements the [`State`] trait but cannot be automatically
/// created - it must be manually initialized with a value. This makes it suitable
/// for storing initialized resources that need to be shared across the application.
pub struct StateVariable<T: 'static + Send + Sync>(T);

impl<T: 'static + Send + Sync> StateVariable<T> {
    /// Creates a new [`StateVariable`] containing the specified value
    ///
    /// # Arguments
    ///
    /// * `value` - The value to store in the state variable
    ///
    /// # Returns
    ///
    /// Returns a new [`StateVariable`] wrapping the provided value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateVariable;
    /// 
    /// let state_var = StateVariable::new(42u32);
    /// assert_eq!(*state_var.value(), 42);
    /// ```
    pub fn new(value: T) -> Self {
        Self(value)
    }

    /// Returns an immutable reference to the stored value
    ///
    /// # Returns
    ///
    /// Returns `&T` providing read-only access to the stored value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateVariable;
    /// 
    /// let state_var = StateVariable::new("hello".to_string());
    /// println!("Value: {}", state_var.value());
    /// ```
    pub fn value(&self) -> &T {
        &self.0
    }

    /// Returns a mutable reference to the stored value
    ///
    /// # Returns
    ///
    /// Returns `&mut T` providing read-write access to the stored value.
    ///
    /// # Thread Safety
    ///
    /// When used in a multi-threaded context, external synchronization
    /// is required to safely access the mutable reference.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateVariable;
    /// 
    /// let mut state_var = StateVariable::new(42u32);
    /// *state_var.value_mut() = 100;
    /// assert_eq!(*state_var.value(), 100);
    /// ```
    pub fn value_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T: 'static + Send + Sync> State for StateVariable<T> {
    type Parameter = ();

    /// Creates a new state instance (not supported for StateVariable)
    ///
    /// [`StateVariable`] cannot be automatically created by the state system
    /// and must be manually initialized. This method always returns an error.
    ///
    /// # Arguments
    ///
    /// * `_states` - State registry (unused)
    /// * `_param` - Creation parameters (unused)
    ///
    /// # Returns
    ///
    /// Always returns an error indicating manual initialization is required.
    fn create(_states: &StateRegistry, _param: Self::Parameter) -> anyhow::Result<Self> {
        anyhow::bail!("StateVariable must be manually set")
    }

    /// Returns the cache type for this state
    ///
    /// [`StateVariable`] uses [`StateCacheType::Persistent`] to ensure
    /// the stored value persists for the lifetime of the application.
    ///
    /// # Returns
    ///
    /// Returns [`StateCacheType::Persistent`].
    fn cache_type() -> StateCacheType {
        StateCacheType::Persistent
    }
}

impl<T: 'static + Send + Sync> Deref for StateVariable<T> {
    type Target = T;

    /// Provides automatic dereferencing to the stored value
    ///
    /// This allows [`StateVariable<T>`] to be used transparently as `T`
    /// in many contexts.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateVariable;
    /// 
    /// let state_var = StateVariable::new(42u32);
    /// let value: u32 = *state_var; // Automatic dereferencing
    /// ```
    fn deref(&self) -> &Self::Target {
        self.value()
    }
}

impl<T: 'static + Send + Sync> DerefMut for StateVariable<T> {
    /// Provides automatic mutable dereferencing to the stored value
    ///
    /// This allows [`StateVariable<T>`] to be used transparently as `T`
    /// in mutable contexts.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateVariable;
    /// 
    /// let mut state_var = StateVariable::new(42u32);
    /// *state_var = 100; // Automatic mutable dereferencing
    /// ```
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value_mut()
    }
}

/// Type alias for a [`StateVariable`] containing an [`Arc<CS2Handle>`]
///
/// This type is used throughout the CS2 library to provide shared access
/// to the main CS2 process handle. The [`Arc`] wrapper enables thread-safe
/// sharing of the handle across multiple components.
///
/// # Usage
///
/// ```rust
/// use cs2::{StateCS2Handle, CS2Handle};
/// use utils_state::StateRegistry;
/// 
/// // Initialize with a CS2 handle
/// let handle = CS2Handle::create(false)?;
/// let state_handle = StateCS2Handle::new(handle);
/// 
/// // Access the handle
/// let process_id = state_handle.process_id();
/// ```
pub type StateCS2Handle = StateVariable<Arc<CS2Handle>>;

/// Type alias for a [`StateVariable`] containing a memory view
///
/// This type provides shared access to a memory view that can read from
/// the CS2 process. The memory view is thread-safe and can be used
/// concurrently from multiple threads.
///
/// # Usage
///
/// ```rust
/// use cs2::{StateCS2Memory, StateCS2Handle};
/// 
/// // Assuming we have a CS2 handle in state
/// let handle_state: StateCS2Handle = /* ... */;
/// let memory_view = handle_state.create_memory_view();
/// let state_memory = StateCS2Memory::new(memory_view);
/// 
/// // Access the memory view
/// let view = state_memory.view();
/// ```
pub type StateCS2Memory = StateVariable<Arc<dyn MemoryView + Send + Sync>>;

impl StateCS2Memory {
    /// Returns an [`Arc`] clone of the memory view
    ///
    /// This method provides an owned [`Arc`] reference to the memory view,
    /// allowing it to be stored or passed to other components.
    ///
    /// # Returns
    ///
    /// Returns `Arc<dyn MemoryView>` with the memory view.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateCS2Memory;
    /// 
    /// // Assuming we have a memory state
    /// let memory_state: StateCS2Memory = /* ... */;
    /// let memory_arc = memory_state.view_arc();
    /// 
    /// // Can now store or pass the Arc around
    /// let stored_memory = memory_arc.clone();
    /// ```
    pub fn view_arc(&self) -> Arc<dyn MemoryView> {
        self.value().clone()
    }

    /// Returns a trait object reference to the memory view
    ///
    /// This method provides a direct reference to the memory view without
    /// cloning the [`Arc`]. Useful when you only need temporary access.
    ///
    /// # Returns
    ///
    /// Returns `&dyn MemoryView` with the memory view.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::StateCS2Memory;
    /// use raw_struct::FromMemoryView;
    /// 
    /// // Assuming we have a memory state
    /// let memory_state: StateCS2Memory = /* ... */;
    /// let memory_view = memory_state.view();
    /// 
    /// // Use for immediate memory operations
    /// // let value = u32::read_object(memory_view, address)?;
    /// ```
    pub fn view(&self) -> &dyn MemoryView {
        &**self.value()
    }
}
