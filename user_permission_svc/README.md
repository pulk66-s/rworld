# User Permission Service

A generic permission management system that allows any crate to define and manage their own permissions.

## Overview

The permission service provides a flexible trait-based system for managing permissions. It supports:
- Generic permission actions (Create, Read, Update, Delete, or custom actions)
- Generic permission targets/resources (Services, features, or custom resources)
- Type-safe permission management
- Database-backed storage

## Architecture

The system is built around two main traits:

### `PermissionAction`
Defines what action can be performed. Implement this trait to create custom actions.

### `PermissionTarget`
Defines what resource/service the permission applies to. Implement this trait to create custom targets.

## Using the Default Implementation

The crate provides default implementations for common use cases:

```rust
use user_permission_svc::{
    DefaultActionPermission, DefaultServiceList, DefaultPermission,
    PermissionStorage, UserPermissionService, PermissionServiceTrait,
};
use user::User;

// Using default permission types
let user = User { /* ... */ };
let permission = DefaultPermission::new(
    user,
    DefaultServiceList::Item,
    DefaultActionPermission::Create,
);

// Create storage and service with default types
let storage = PermissionStorage::new(db_connector);
let service = UserPermissionService::new(storage);

// Use the service
service.create_permission(permission).await?;
```

## Creating Custom Permissions

Other crates can define their own permission types by implementing the traits:

### Example: Custom Actions

```rust
use user_permission_svc::{PermissionAction, PermissionTarget};

#[derive(Debug, Clone)]
pub enum FileAction {
    Upload,
    Download,
    Share,
    Delete,
}

impl PermissionAction for FileAction {
    fn as_str(&self) -> &str {
        match self {
            FileAction::Upload => "upload",
            FileAction::Download => "download",
            FileAction::Share => "share",
            FileAction::Delete => "delete",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "upload" => Ok(FileAction::Upload),
            "download" => Ok(FileAction::Download),
            "share" => Ok(FileAction::Share),
            "delete" => Ok(FileAction::Delete),
            _ => Err(format!("Invalid file action: {}", value)),
        }
    }
}
```

### Example: Custom Targets

```rust
#[derive(Debug, Clone)]
pub enum DocumentType {
    Invoice,
    Report,
    Contract,
}

impl PermissionTarget for DocumentType {
    fn as_str(&self) -> &str {
        match self {
            DocumentType::Invoice => "invoice",
            DocumentType::Report => "report",
            DocumentType::Contract => "contract",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "invoice" => Ok(DocumentType::Invoice),
            "report" => Ok(DocumentType::Report),
            "contract" => Ok(DocumentType::Contract),
            _ => Err(format!("Invalid document type: {}", value)),
        }
    }
}
```

### Using Custom Permissions

```rust
use user_permission_svc::{Permission, PermissionStorage, UserPermissionService};

// Define your custom permission type
type DocumentPermission = Permission<DocumentType, FileAction>;

// Create storage and service with your custom types
let storage = PermissionStorage::<DocumentType, FileAction>::new(db_connector);
let service = UserPermissionService::new(storage);

// Create and manage custom permissions
let doc_permission = DocumentPermission::new(
    user,
    DocumentType::Invoice,
    FileAction::Upload,
);

service.create_permission(doc_permission).await?;
```

## Backward Compatibility

For backward compatibility, type aliases are provided:

```rust
// These are equivalent:
type OldPermission = Permission<ServiceList, ActionPermission>;
type NewPermission = Permission<DefaultServiceList, DefaultActionPermission>;
type AliasPermission = DefaultPermission;
```

## API

### `Permission<T, A>`
- `new(user: User, target: T, action: A) -> Self`
- `user() -> &User`
- `target() -> &T`
- `action() -> &A`

### `PermissionServiceTrait<T, A>`
- `get_by_user_id(user_id: u32) -> Result<Option<Permission<T, A>>, String>`
- `get_many_by_user_ids(user_ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String>`
- `create_permission(permission: Permission<T, A>) -> Result<Permission<T, A>, String>`
- `create_many_permissions(permissions: Vec<Permission<T, A>>) -> Result<Vec<Permission<T, A>>, String>`
- `delete_by_user_id(user_id: u32) -> Result<Permission<T, A>, String>`
- `delete_many_by_user_ids(user_ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String>`

## Database Schema

The service uses a `permissions` table with the following structure:

```sql
CREATE TABLE permissions (
    user_id BIGINT REFERENCES users(id),
    service VARCHAR NOT NULL,  -- Stores target.as_str()
    action VARCHAR NOT NULL,   -- Stores action.as_str()
    PRIMARY KEY (user_id, service, action)
);
```

The generic system works by serializing the target and action to strings for storage, then deserializing them when reading from the database.
