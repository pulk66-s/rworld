use user::User;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionPermission {
    Create,
    Read,
    Update,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceList {
    Item,
    ItemInstance,
    ItemInstanceInventory,
    UserPermission,
    User,
    Card,
    CardInstance,
    CardInstanceInventory,
}

#[derive(Debug, Clone)]
pub struct Permission {
    svc: ServiceList,
    action: ActionPermission,
    user: User,
}

impl Permission {
    pub fn new(user: User, svc: ServiceList, action: ActionPermission) -> Self {
        Self { svc, user, action }
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn svc(&self) -> &ServiceList {
        &self.svc
    }

    pub fn action(&self) -> &ActionPermission {
        &self.action
    }
}

impl ActionPermission {
    pub fn as_str(&self) -> &'static str {
        match self {
            ActionPermission::Create => "create",
            ActionPermission::Read => "read",
            ActionPermission::Update => "update",
            ActionPermission::Delete => "delete",
        }
    }

    pub fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "create" => Ok(ActionPermission::Create),
            "read" => Ok(ActionPermission::Read),
            "update" => Ok(ActionPermission::Update),
            "delete" => Ok(ActionPermission::Delete),
            other => Err(format!("Invalid action permission: {other}")),
        }
    }
}

impl ServiceList {
    pub fn as_str(&self) -> &'static str {
        match self {
            ServiceList::Item => "item",
            ServiceList::ItemInstance => "item_instance",
            ServiceList::ItemInstanceInventory => "item_instance_inventory",
            ServiceList::UserPermission => "user_permission",
            ServiceList::User => "user",
            ServiceList::Card => "card",
            ServiceList::CardInstance => "card_instance",
            ServiceList::CardInstanceInventory => "card_instance_inventory",
        }
    }

    pub fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "item" => Ok(ServiceList::Item),
            "item_instance" => Ok(ServiceList::ItemInstance),
            "item_instance_inventory" => Ok(ServiceList::ItemInstanceInventory),
            "user_permission" => Ok(ServiceList::UserPermission),
            "user" => Ok(ServiceList::User),
            "card" => Ok(ServiceList::Card),
            "card_instance" => Ok(ServiceList::CardInstance),
            "card_instance_inventory" => Ok(ServiceList::CardInstanceInventory),
            other => Err(format!("Invalid service list value: {other}")),
        }
    }
}

pub fn all_actions() -> Vec<ActionPermission> {
    vec![
        ActionPermission::Create,
        ActionPermission::Read,
        ActionPermission::Update,
        ActionPermission::Delete,
    ]
}

pub fn all_services() -> Vec<ServiceList> {
    vec![
        ServiceList::Item,
        ServiceList::ItemInstance,
        ServiceList::ItemInstanceInventory,
        ServiceList::UserPermission,
        ServiceList::User,
        ServiceList::Card,
        ServiceList::CardInstance,
        ServiceList::CardInstanceInventory,
    ]
}
