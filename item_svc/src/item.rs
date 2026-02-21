use common::{Entity, EntityId, EntityName, NamedEntity};

pub struct Item {
    name: String,
    id: EntityId
}

impl Item {
    pub fn new(name: String) -> Self {
        Self { name, id: 0 }
    }

    pub fn with_id(id: EntityId, name: String) -> Self {
        Self { id, name }
    }

    pub fn item_id(&self) -> EntityId {
        self.id
    }
}

impl Entity for Item {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for Item {
    fn name(&self) -> &EntityName {
        &self.name
    }
}
