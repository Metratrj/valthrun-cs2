//! # CS2 Interface Library
//!
//! This crate provides a comprehensive interface for interacting with Counter-Strike 2 (CS2)
//! game process memory and data structures. It enables external tools to read game state,
//! analyze entities, and access internal CS2 data structures safely and efficiently.
//!
//! ## Core Architecture
//!
//! The library is organized into several key modules:
//!
//! - **[`handle`]**: Core memory access and process management
//! - **[`entity`]**: Game entity management and iteration
//! - **[`state`]**: High-level game state representation
//! - **[`schema`]**: CS2 internal data structure definitions
//! - **[`offsets`]**: Memory offset management and signature resolution
//!
//! ## Key Features
//!
//! - **Read-only memory access**: Safe external memory reading without process injection
//! - **Entity system**: Complete CS2 entity iteration and analysis
//! - **Schema-based parsing**: Automatic handling of CS2 internal structures
//! - **Offset management**: Dynamic resolution of memory offsets and signatures
//! - **Performance optimized**: Minimal overhead memory access patterns
//!
//! ## Safety and Stealth
//!
//! This library operates in read-only mode to minimize detection risks:
//! - No memory writes to the CS2 process
//! - No DLL injection or process modification
//! - Kernel-level access for enhanced stealth
//! - String obfuscation for anti-detection
//!
//! ## Basic Usage
//!
//! ```rust
//! use cs2::{CS2Handle, StateCS2Memory, StateEntityList};
//! use anyhow::Result;
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     // Create CS2 process handle
//!     let handle = CS2Handle::create(false)?;
//!     
//!     // Initialize memory view
//!     let memory = handle.create_memory_view();
//!     
//!     // Access entity list
//!     let entity_list = StateEntityList::create(&states, ())?;
//!     
//!     // Iterate through entities
//!     for entity in entity_list.all_entities()? {
//!         if let Some(player) = entity.try_player_pawn()? {
//!             println!("Player found at {:?}", player.origin()?);
//!         }
//!     }
//!     
//!     Ok(())
//! }
//! ```
//!
//! ## Memory Layout Considerations
//!
//! CS2 uses a complex entity system with the following hierarchy:
//!
//! ```text
//! EntityList
//! ├── EntityIdentity[]
//! │   ├── Entity pointer
//! │   ├── Class info
//! │   └── Handle
//! └── Entity implementations
//!     ├── PlayerPawn
//!     ├── WeaponEntity
//!     ├── PlantedC4
//!     └── Other entities
//! ```
//!
//! ## Performance Characteristics
//!
//! - Entity list access: **O(1)** for direct lookups
//! - Entity iteration: **O(n)** where n = active entities (typically 64-512)
//! - Memory reads: **~100ns** per read (kernel driver overhead)
//! - Pattern matching: **O(m*n)** where m = pattern length, n = search space
//!
//! ## Update Compatibility
//!
//! This library uses signature-based offset resolution to handle CS2 updates:
//! - Offsets are automatically resolved at runtime
//! - Schema definitions are generated from CS2 binaries
//! - Signature patterns are designed for update resilience
//!
//! ⚠️ **Important**: Game updates may break compatibility until offsets are regenerated.
//!
//! ## Error Handling
//!
//! The library uses [`anyhow`] for error handling with context-rich error messages:
//! - Memory access errors include addresses and operation details
//! - Entity parsing errors include entity types and field information
//! - Signature resolution errors include pattern names and search ranges

mod handle;
pub use handle::*;

mod signature;
pub use signature::*;

pub mod schema;

mod offsets;
pub use offsets::*;

pub mod state;
pub use state::*;

mod entity;
pub use entity::*;

mod schema_gen;
pub use schema_gen::*;

mod model;
pub use model::*;

mod convar;
pub use convar::*;

mod weapon;
pub use weapon::*;

mod class_name_cache;
pub use class_name_cache::*;

mod pattern;
pub use pattern::*;

// Re-export key types from vtd_libum for convenience
pub use vtd_libum::{
    protocol::command::{
        KeyboardState,
        MouseState,
    },
    InterfaceError,
};
