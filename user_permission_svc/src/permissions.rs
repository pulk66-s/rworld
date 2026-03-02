use user::User;

/// Trait for permission actions that can be performed
pub trait PermissionAction: Clone + Send + Sync + std::fmt::Debug {
    /// Convert the action to a string representation for storage
    fn as_str(&self) -> &str;
    
    /// Parse an action from a string representation
    fn from_str(value: &str) -> Result<Self, String>
    where
        Self: Sized;
}

/// Trait for permission targets/resources
pub trait PermissionTarget: Clone + Send + Sync + std::fmt::Debug {
    /// Convert the target to a string representation for storage
    fn as_str(&self) -> &str;
    
    /// Parse a target from a string representation
    fn from_str(value: &str) -> Result<Self, String>
    where
        Self: Sized;
}

/// Default action permission implementation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultActionPermission {
    Create,
    Read,
    Update,
    Delete,
}

impl PermissionAction for DefaultActionPermission {
    fn as_str(&self) -> &str {
        match self {
            DefaultActionPermission::Create => "create",
            DefaultActionPermission::Read => "read",
            DefaultActionPermission::Update => "update",
            DefaultActionPermission::Delete => "delete",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "create" => Ok(DefaultActionPermission::Create),
            "read" => Ok(DefaultActionPermission::Read),
            "update" => Ok(DefaultActionPermission::Update),
            "delete" => Ok(DefaultActionPermission::Delete),
            other => Err(format!("Invalid action permission: {other}")),
        }
    }
}

/// Default service/resource list implementation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultServiceList {
    Item,
    ItemInstance,
    ItemInstanceInventory,
    UserPermission,
    User,
    Card,
    CardInstance,
    CardInstanceInventory,
}

impl PermissionTarget for DefaultServiceList {
    fn as_str(&self) -> &str {
        match self {
            DefaultServiceList::Item => "item",
            DefaultServiceList::ItemInstance => "item_instance",
            DefaultServiceList::ItemInstanceInventory => "item_instance_inventory",
            DefaultServiceList::UserPermission => "user_permission",
            DefaultServiceList::User => "user",
            DefaultServiceList::Card => "card",
            DefaultServiceList::CardInstance => "card_instance",
            DefaultServiceList::CardInstanceInventory => "card_instance_inventory",
        }
    }

    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "item" => Ok(DefaultServiceList::Item),
            "item_instance" => Ok(DefaultServiceList::ItemInstance),
            "item_instance_inventory" => Ok(DefaultServiceList::ItemInstanceInventory),
            "user_permission" => Ok(DefaultServiceList::UserPermission),
            "user" => Ok(DefaultServiceList::User),
            "card" => Ok(DefaultServiceList::Card),
            "card_instance" => Ok(DefaultServiceList::CardInstance),
            "card_instance_inventory" => Ok(DefaultServiceList::CardInstanceInventory),
            other => Err(format!("Invalid service list value: {other}")),
        }
    }
}

/// Generic permission structure
#[derive(Debug, Clone)]
pub struct Permission<T: PermissionTarget, A: PermissionAction> {
    target: T,
    action: A,
    user: User,
}

impl<T: PermissionTarget, A: PermissionAction> Permission<T, A> {
    pub fn new(user: User, target: T, action: A) -> Self {
        Self { target, user, action }
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn target(&self) -> &T {
        &self.target
    }

    pub fn action(&self) -> &A {
        &self.action
    }
}

// Type alias for default permission type
pub type DefaultPermission = Permission<DefaultServiceList, DefaultActionPermission>;

// Legacy type aliases for backward compatibility
pub type ActionPermission = DefaultActionPermission;
pub type ServiceList = DefaultServiceList;

#[cfg(test)]
mod tests {
    use super::*;

    // Mock user for testing
    fn create_test_user(id: i64) -> user::User {
        user::User {
            id,
            name: format!("User{}", id),
            email: format!("user{}@example.com", id),
            hashed_password: "hashed_password".to_string(),
        }
    }

    #[test]
    fn test_default_action_permission_as_str() {
        assert_eq!(DefaultActionPermission::Create.as_str(), "create");
        assert_eq!(DefaultActionPermission::Read.as_str(), "read");
        assert_eq!(DefaultActionPermission::Update.as_str(), "update");
        assert_eq!(DefaultActionPermission::Delete.as_str(), "delete");
    }

    #[test]
    fn test_default_action_permission_from_str() {
        assert!(matches!(
            DefaultActionPermission::from_str("create"),
            Ok(DefaultActionPermission::Create)
        ));
        assert!(matches!(
            DefaultActionPermission::from_str("read"),
            Ok(DefaultActionPermission::Read)
        ));
        assert!(matches!(
            DefaultActionPermission::from_str("update"),
            Ok(DefaultActionPermission::Update)
        ));
        assert!(matches!(
            DefaultActionPermission::from_str("delete"),
            Ok(DefaultActionPermission::Delete)
        ));
        assert!(DefaultActionPermission::from_str("invalid").is_err());
    }

    #[test]
    fn test_default_service_list_as_str() {
        assert_eq!(DefaultServiceList::Item.as_str(), "item");
        assert_eq!(DefaultServiceList::ItemInstance.as_str(), "item_instance");
        assert_eq!(DefaultServiceList::ItemInstanceInventory.as_str(), "item_instance_inventory");
        assert_eq!(DefaultServiceList::UserPermission.as_str(), "user_permission");
        assert_eq!(DefaultServiceList::User.as_str(), "user");
        assert_eq!(DefaultServiceList::Card.as_str(), "card");
        assert_eq!(DefaultServiceList::CardInstance.as_str(), "card_instance");
        assert_eq!(DefaultServiceList::CardInstanceInventory.as_str(), "card_instance_inventory");
    }

    #[test]
    fn test_default_service_list_from_str() {
        assert!(matches!(
            DefaultServiceList::from_str("item"),
            Ok(DefaultServiceList::Item)
        ));
        assert!(matches!(
            DefaultServiceList::from_str("card"),
            Ok(DefaultServiceList::Card)
        ));
        assert!(DefaultServiceList::from_str("invalid_service").is_err());
    }

    #[test]
    fn test_permission_creation() {
        let user = create_test_user(1);
        let permission = Permission::new(
            user.clone(),
            DefaultServiceList::Item,
            DefaultActionPermission::Create,
        );

        assert_eq!(permission.user().id, user.id);
        assert_eq!(permission.target().as_str(), "item");
        assert_eq!(permission.action().as_str(), "create");
    }

    #[test]
    fn test_permission_accessors() {
        let user = create_test_user(42);
        let permission = DefaultPermission::new(
            user.clone(),
            DefaultServiceList::Card,
            DefaultActionPermission::Read,
        );

        assert_eq!(permission.user().name, "User42");
        assert_eq!(permission.user().email, "user42@example.com");
        assert!(matches!(permission.target(), DefaultServiceList::Card));
        assert!(matches!(permission.action(), DefaultActionPermission::Read));
    }

    // Test custom permission types
    #[derive(Debug, Clone, PartialEq)]
    enum TestAction {
        Execute,
        Validate,
    }

    impl PermissionAction for TestAction {
        fn as_str(&self) -> &str {
            match self {
                TestAction::Execute => "execute",
                TestAction::Validate => "validate",
            }
        }

        fn from_str(value: &str) -> Result<Self, String> {
            match value {
                "execute" => Ok(TestAction::Execute),
                "validate" => Ok(TestAction::Validate),
                other => Err(format!("Invalid test action: {}", other)),
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    enum TestResource {
        FileA,
        FileB,
    }

    impl PermissionTarget for TestResource {
        fn as_str(&self) -> &str {
            match self {
                TestResource::FileA => "file_a",
                TestResource::FileB => "file_b",
            }
        }

        fn from_str(value: &str) -> Result<Self, String> {
            match value {
                "file_a" => Ok(TestResource::FileA),
                "file_b" => Ok(TestResource::FileB),
                other => Err(format!("Invalid test resource: {}", other)),
            }
        }
    }

    #[test]
    fn test_custom_permission_types() {
        let user = create_test_user(100);
        let permission = Permission::new(
            user.clone(),
            TestResource::FileA,
            TestAction::Execute,
        );

        assert_eq!(permission.user().id, 100);
        assert_eq!(permission.target().as_str(), "file_a");
        assert_eq!(permission.action().as_str(), "execute");
    }

    #[test]
    fn test_custom_action_round_trip() {
        let action = TestAction::Execute;
        let serialized = action.as_str();
        let deserialized = TestAction::from_str(serialized).unwrap();
        assert_eq!(action, deserialized);
    }

    #[test]
    fn test_custom_target_round_trip() {
        let resource = TestResource::FileB;
        let serialized = resource.as_str();
        let deserialized = TestResource::from_str(serialized).unwrap();
        assert_eq!(resource, deserialized);
    }

    #[test]
    fn test_custom_types_error_handling() {
        assert!(TestAction::from_str("invalid").is_err());
        assert!(TestResource::from_str("invalid").is_err());
        
        let err = TestAction::from_str("bad_action").unwrap_err();
        assert!(err.contains("Invalid test action"));
        
        let err = TestResource::from_str("bad_resource").unwrap_err();
        assert!(err.contains("Invalid test resource"));
    }
}
