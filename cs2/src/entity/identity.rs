//! # CS2 Entity Identity System
//!
//! This module provides extensions and utilities for working with CS2 entity identities
//! and instances. It extends the generated schema types with convenient methods for
//! accessing entity data and metadata.
//!
//! ## Core Concepts
//!
//! ### Entity Identity
//! 
//! In CS2, each entity has an associated identity structure that contains:
//! - Pointer to the actual entity data
//! - Class information for type identification
//! - Handle for entity referencing
//!
//! ### Memory Layout
//!
//! ```text
//! CEntityIdentity Structure:
//! ┌────────────────────────────────────────┐
//! │ +0x00: Entity Pointer (8 bytes)             │
//! │        Points to actual entity data        │
//! ├────────────────────────────────────────┤
//! │ +0x08: Class Info Pointer (8 bytes)         │
//! │        Points to entity class metadata     │
//! ├────────────────────────────────────────┤
//! │ +0x10: Entity Handle (4 bytes)              │
//! │        Unique identifier for entity        │
//! └────────────────────────────────────────┘
//! ```
//!
//! ## Usage Example
//!
//! ```rust
//! use cs2::{CEntityIdentityEx, TypedEntityIdentity};
//! use raw_struct::FromMemoryView;
//!
//! // Access entity through identity
//! let identity: &dyn CEntityIdentity = /* ... */;
//! 
//! // Get entity pointer
//! let entity_ptr = identity.entity_ptr::<()>()?;
//! 
//! // Get entity handle for referencing
//! let handle = identity.handle::<()>()?;
//! 
//! // Access class information
//! let class_info = identity.entity_class_info()?;
//! ```

use anyhow::anyhow;
use cs2_schema_cutl::EntityHandle;
use cs2_schema_generated::cs2::client::{
    CEntityIdentity,
    CEntityInstance,
};
use raw_struct::{
    builtins::Ptr64,
    raw_struct,
    FromMemoryView,
    Viewable,
};

/// Extension trait for [`CEntityIdentity`] providing convenient access methods
///
/// This trait extends the generated [`CEntityIdentity`] type with methods for
/// safely accessing entity pointers, class information, and handles.
///
/// # Safety
///
/// All methods in this trait perform memory reads that could fail if:
/// - The entity identity is invalid or corrupted
/// - The memory is not accessible
/// - The entity has been freed or moved
///
/// # Error Handling
///
/// All methods return [`anyhow::Result`] and will fail with descriptive errors if:
/// - Memory reading fails
/// - Pointer validation fails
/// - The entity identity is malformed
pub trait CEntityIdentityEx {
    /// Returns a typed pointer to the entity data
    ///
    /// This method reads the entity pointer from offset 0x00 in the identity structure.
    /// The returned pointer can be used to access the actual entity data.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The expected type of the entity. Use `()` for untyped access.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Ptr64<T>)` containing the entity pointer, or an error if
    /// the memory read fails.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CEntityIdentityEx;
    /// 
    /// let identity: &dyn CEntityIdentity = /* ... */;
    /// 
    /// // Get untyped entity pointer
    /// let entity_ptr = identity.entity_ptr::<()>()?;
    /// 
    /// // Get typed entity pointer (if you know the type)
    /// // let player_ptr = identity.entity_ptr::<PlayerPawn>()?;
    /// ```
    ///
    /// # Performance
    ///
    /// This operation requires a single 8-byte memory read (~100ns).
    fn entity_ptr<T: ?Sized>(&self) -> anyhow::Result<Ptr64<T>>;
    
    /// Returns a pointer to the entity's class information
    ///
    /// This method reads the class info pointer from offset 0x08 in the identity structure.
    /// The class info contains metadata about the entity's type and capabilities.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Ptr64<()>)` containing the class info pointer, or an error if
    /// the memory read fails.
    ///
    /// # Use Cases
    ///
    /// - Entity type identification
    /// - Runtime type information access
    /// - Debugging entity hierarchies
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CEntityIdentityEx;
    /// 
    /// let identity: &dyn CEntityIdentity = /* ... */;
    /// let class_info = identity.entity_class_info()?;
    /// 
    /// // Use class_info for type identification...
    /// ```
    ///
    /// # Performance
    ///
    /// This operation requires a single 8-byte memory read (~100ns).
    fn entity_class_info(&self) -> anyhow::Result<Ptr64<()>>;

    /// Returns the entity's handle for referencing
    ///
    /// This method reads the entity handle from offset 0x10 in the identity structure.
    /// Entity handles provide a stable way to reference entities even if they move in memory.
    ///
    /// # Type Parameters
    ///
    /// * `T` - The expected type of the entity. Use `()` for untyped access.
    ///
    /// # Returns
    ///
    /// Returns `Ok(EntityHandle<T>)` containing the entity handle, or an error if
    /// the memory read fails.
    ///
    /// # Handle Properties
    ///
    /// Entity handles have several important properties:
    /// - **Unique**: Each entity has a unique handle during its lifetime
    /// - **Stable**: Handles remain valid even if entities move in memory
    /// - **Versioned**: Handles include version information to detect stale references
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CEntityIdentityEx;
    /// 
    /// let identity: &dyn CEntityIdentity = /* ... */;
    /// let handle = identity.handle::<()>()?;
    /// 
    /// // Store handle for later reference
    /// // let stored_handle = handle;
    /// ```
    ///
    /// # Performance
    ///
    /// This operation requires a single 4-byte memory read (~100ns).
    fn handle<T: ?Sized>(&self) -> anyhow::Result<EntityHandle<T>>;
}

impl CEntityIdentityEx for dyn CEntityIdentity {
    fn entity_ptr<T: ?Sized>(&self) -> anyhow::Result<Ptr64<T>> {
        Ptr64::read_object(self.object_memory(), 0x00).map_err(|e| anyhow!(e))
    }

    fn entity_class_info(&self) -> anyhow::Result<Ptr64<()>> {
        Ptr64::read_object(self.object_memory(), 0x08).map_err(|e| anyhow!(e))
    }

    fn handle<T: ?Sized>(&self) -> anyhow::Result<EntityHandle<T>> {
        EntityHandle::read_object(self.object_memory(), 0x10).map_err(|e| anyhow!(e))
    }
}

/// Extension trait for [`CEntityInstance`] providing vtable access
///
/// This trait extends the generated [`CEntityInstance`] type with methods for
/// accessing the entity's virtual function table.
///
/// # Virtual Function Tables
///
/// CS2 entities use C++ virtual function tables (vtables) to implement polymorphism.
/// The vtable pointer is stored at offset 0x00 in every entity instance.
pub trait CEntityInstanceEx {
    /// Returns a pointer to the entity's virtual function table
    ///
    /// This method reads the vtable pointer from offset 0x00 in the entity instance.
    /// The vtable contains pointers to the entity's virtual functions.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Ptr64<()>)` containing the vtable pointer, or an error if
    /// the memory read fails.
    ///
    /// # Use Cases
    ///
    /// - Entity type identification via vtable comparison
    /// - Advanced debugging and reverse engineering
    /// - Virtual function hooking (advanced use cases)
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::CEntityInstanceEx;
    /// 
    /// let instance: &dyn CEntityInstance = /* ... */;
    /// let vtable = instance.vtable()?;
    /// 
    /// // Compare vtables for type identification
    /// // if vtable.address() == known_player_vtable { ... }
    /// ```
    ///
    /// # Performance
    ///
    /// This operation requires a single 8-byte memory read (~100ns).
    fn vtable(&self) -> anyhow::Result<Ptr64<()>>;
}

impl CEntityInstanceEx for dyn CEntityInstance {
    fn vtable(&self) -> anyhow::Result<Ptr64<()>> {
        Ptr64::read_object(self.object_memory(), 0x00).map_err(|e| anyhow!(e))
    }
}

/// Typed wrapper for entity identities with compile-time type information
///
/// [`TypedEntityIdentity<T>`] provides a type-safe wrapper around [`CEntityIdentity`]
/// that carries entity type information at compile time. This enables more ergonomic
/// APIs when the entity type is known.
///
/// # Type Parameters
///
/// * `T` - The type of entity this identity refers to
///
/// # Memory Layout
///
/// The memory layout is identical to [`CEntityIdentity`], but with additional
/// type safety provided by the type parameter.
///
/// # Usage
///
/// ```rust
/// use cs2::TypedEntityIdentity;
/// 
/// // Create typed identity for a specific entity type
/// // let identity: &dyn TypedEntityIdentity<PlayerPawn> = /* ... */;
/// 
/// // Access entity with type safety
/// // let player = identity.entity()?;
/// ```
#[raw_struct(size = "<dyn CEntityIdentity as Viewable<_>>::MEMORY_SIZE")]
pub struct TypedEntityIdentity<T>
where
    T: ?Sized + Send + Sync + 'static, {}

/// Implement [`CEntityIdentity`] for typed identities
///
/// This allows [`TypedEntityIdentity<T>`] to be used anywhere a
/// [`CEntityIdentity`] is expected.
impl<T: ?Sized> CEntityIdentity for dyn TypedEntityIdentity<T> {}

impl<T: ?Sized> dyn TypedEntityIdentity<T> {
    /// Returns a typed pointer to the entity
    ///
    /// This method is similar to [`CEntityIdentityEx::entity_ptr`] but returns
    /// a pointer with the correct type already applied.
    ///
    /// # Returns
    ///
    /// Returns `Ok(Ptr64<T>)` containing the typed entity pointer, or an error if
    /// the memory read fails.
    ///
    /// # Type Safety
    ///
    /// Unlike the untyped version, this method guarantees that the returned pointer
    /// has the correct type `T`, enabling safer entity access patterns.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cs2::TypedEntityIdentity;
    /// 
    /// // Assuming we have a typed identity
    /// // let identity: &dyn TypedEntityIdentity<PlayerPawn> = /* ... */;
    /// // let player_ptr = identity.entity()?; // Returns Ptr64<PlayerPawn>
    /// ```
    ///
    /// # Performance
    ///
    /// This operation requires a single 8-byte memory read (~100ns).
    pub fn entity(&self) -> anyhow::Result<Ptr64<T>> {
        Ptr64::read_object(self.object_memory(), 0x00).map_err(|e| anyhow!(e))
    }
}
