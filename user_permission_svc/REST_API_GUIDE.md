# REST API Test Files Guide

This directory contains comprehensive REST API test files for the User Permission Service. These files demonstrate all permission management features and integration scenarios.

## Files Overview

### 1. `test.rest` - Core Permission Operations
**Purpose:** Basic CRUD operations for permission management

**Features:**
- Create single and multiple permissions
- Get permissions by user ID
- Check if user has specific permission
- Delete permissions
- Support for all default service targets and actions
- Error handling examples
- Permission scenarios (admin, read-only, content manager roles)

**Use Cases:**
- Daily permission management
- Testing basic permission workflows
- Verifying permission grants and revocations

### 2. `test_admin.rest` - Administrative Operations
**Purpose:** Advanced administrative permission management

**Features:**
- Role-based permission assignment
- Bulk operations (grant/revoke to multiple users)
- Permission templates
- Permission copying between users
- Auditing and statistics
- Permission groups
- Emergency operations (suspend/restore)
- Import/export permissions

**Use Cases:**
- Administrative panel operations
- Bulk user management
- Permission template management
- Compliance and auditing

### 3. `test_custom.rest` - Custom Permission Types
**Purpose:** Examples of implementing custom permissions for specific services

**Features:**
- File management permissions (upload, download, share)
- Album management permissions (view, edit, publish, feature)
- Marketplace permissions (list, buy, sell, trade)
- Card crafting permissions (craft, upgrade, dismantle)
- Social features permissions (message, friend, moderate)
- Daily rewards permissions (claim, reroll)

**Use Cases:**
- Implementing service-specific permissions
- Extending the permission system
- Reference for custom permission implementation

**Implementation Notes:**
```rust
// Define custom actions
#[derive(Debug, Clone)]
pub enum FileAction {
    Upload, Download, Share
}

impl PermissionAction for FileAction {
    fn as_str(&self) -> &str { /* ... */ }
    fn from_str(value: &str) -> Result<Self, String> { /* ... */ }
}

// Define custom targets
#[derive(Debug, Clone)]
pub enum FileType {
    Document, Image, Video
}

impl PermissionTarget for FileType {
    fn as_str(&self) -> &str { /* ... */ }
    fn from_str(value: &str) -> Result<Self, String> { /* ... */ }
}

// Use them
type FilePermission = Permission<FileType, FileAction>;
let storage = PermissionStorage::<FileType, FileAction>::new(db);
let service = UserPermissionService::new(storage);
```

### 4. `test_integration.rest` - Integration Scenarios
**Purpose:** Real-world permission workflows across multiple services

**Scenarios:**
1. **New User Onboarding** - Grant basic permissions to new users
2. **Premium Upgrade** - Add premium permissions
3. **Promotion to Moderator** - Grant moderation permissions
4. **Demotion** - Remove elevated permissions
5. **Admin Full Access** - Grant all permissions
6. **Account Suspension** - Remove all permissions temporarily
7. **Restore Suspended User** - Restore permissions after suspension
8. **Temporary Permission Grant** - Special event permissions
9. **Permission Migration** - Bulk updates for service changes
10. **Permission Inheritance** - Parent-child permission relationships
11. **Cross-Service Permission Check** - Permission validation before actions
12. **Permission Audit Log** - Compliance tracking
13. **Bulk User Setup** - Initialize multiple users with roles
14. **Conflict Resolution** - Handle permission conflicts

**Use Cases:**
- Testing complex permission workflows
- Integration testing with other services
- Production scenario validation
- Understanding permission lifecycle

## Default Permission Targets (Services)

- `item` - Item management service
- `item_instance` - Item instance service
- `item_instance_inventory` - Item inventory service
- `card` - Card management service
- `card_instance` - Card instance service
- `card_instance_inventory` - Card inventory service
- `user` - User management service
- `user_permission` - Permission management service

## Default Permission Actions

- `create` - Create new resources
- `read` - Read/view resources
- `update` - Modify existing resources
- `delete` - Remove resources

## Getting Started

### Prerequisites

1. Start the permission service (default port: 3040)
2. Ensure database is running and initialized
3. Install REST Client extension in VS Code (recommended: REST Client by Huachao Mao)

### Running Tests

1. Open any `.rest` file in VS Code
2. Click "Send Request" above any HTTP request
3. View response in the side panel
4. Update `@baseUrl` if service runs on different port

### Variables

Each file defines variables at the top:
```http
@baseUrl = http://localhost:3040
@userId = 1
@adminId = 5000
```

Modify these to test with different users and endpoints.

## Best Practices

### 1. Testing Order
- Start with `test.rest` to understand basic operations
- Move to `test_admin.rest` for advanced features
- Use `test_custom.rest` as reference for custom implementations
- Run `test_integration.rest` for end-to-end scenarios

### 2. Permission Management
- Always grant least privilege (minimum needed permissions)
- Use role-based templates for consistency
- Audit permission changes regularly
- Backup permissions before bulk operations

### 3. Custom Permissions
- Keep action and target names clear and descriptive
- Document custom permission types
- Implement proper serialization (as_str/from_str)
- Test round-trip conversion

### 4. Integration
- Check permissions before performing actions
- Cache permission checks when appropriate
- Handle permission denied gracefully
- Log permission check failures for auditing

## HTTP Status Codes

- `200 OK` - Successful operation
- `201 Created` - Permission created successfully
- `204 No Content` - Successful deletion
- `400 Bad Request` - Invalid permission data
- `403 Forbidden` - Permission check failed
- `404 Not Found` - User or permission not found
- `500 Internal Server Error` - Server error

## Examples

### Check if user can perform action
```http
GET {{baseUrl}}/permissions/user/1/check?target=item&action=create
```

### Grant multiple permissions
```http
POST {{baseUrl}}/permissions/batch
Content-Type: application/json

{
  "permissions": [
    {"user_id": 1, "target": "item", "action": "read"},
    {"user_id": 1, "target": "card", "action": "read"}
  ]
}
```

### Assign role template
```http
POST {{baseUrl}}/permissions/templates/admin/apply
Content-Type: application/json

{
  "user_id": 5
}
```

## Troubleshooting

### Common Issues

**Issue:** 404 Not Found when checking permissions
- **Solution:** Create the permission first using POST endpoint

**Issue:** 400 Bad Request with invalid target/action
- **Solution:** Check spelling, use valid targets/actions from defaults

**Issue:** Service not responding
- **Solution:** Verify service is running on correct port, check logs

**Issue:** Permission check returns false unexpectedly
- **Solution:** Verify exact target and action strings match database

## Next Steps

1. Implement HTTP endpoints in the service (currently library-only)
2. Add authentication/authorization middleware
3. Implement permission caching
4. Add rate limiting
5. Create permission UI dashboard

## Support

For questions or issues:
- Check the main README.md
- Review the example in `examples/custom_permissions.rs`
- Run unit tests: `cargo test -p user_permission_svc`
