use common::{Entity, NamedEntity};

pub struct Card {
    id: u32,
    name: String,
}

impl Card {
    pub fn new(name: String) -> Self {
        Self { name, id: 0 }
    }

    pub fn with_id(id: u32, name: String) -> Self {
        Self { id, name }
    }

    pub fn card_id(&self) -> u32 {
        self.id
    }
}

impl Entity for Card {
    fn id(&self) -> common::EntityId {
        self.id
    }
}

impl NamedEntity for Card {
    fn name(&self) -> &String {
        &self.name
    }
}
