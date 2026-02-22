use common::{Entity, EntityId, EntityName, NamedEntity};
use serde::{Deserialize, Serialize};

pub trait Currency: NamedEntity {
    fn code(&self) -> &str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericCurrency {
    id: EntityId,
    name: EntityName,
    code: String,
}

impl GenericCurrency {
    pub fn new(id: EntityId, name: String, code: String) -> Self {
        Self { id, name, code }
    }

    pub fn create(name: String, code: String) -> Self {
        Self { id: 0, name, code }
    }

    pub fn with_id(id: EntityId, name: String, code: String) -> Self {
        Self { id, name, code }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Entity for GenericCurrency {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for GenericCurrency {
    fn name(&self) -> &EntityName {
        &self.name
    }
}

impl Currency for GenericCurrency {
    fn code(&self) -> &str {
        &self.code
    }
}
