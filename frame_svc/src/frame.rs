use common::{Entity, EntityId, EntityName, NamedEntity};

pub struct Frame {
    name: String,
    id: EntityId,
    media_url: String,
}

impl Frame {
    pub fn new(name: String, media_url: String) -> Self {
        Self { name, id: 0, media_url }
    }

    pub fn with_id(id: EntityId, name: String, media_url: String) -> Self {
        Self { id, name, media_url }
    }

    pub fn frame_id(&self) -> EntityId {
        self.id
    }

    pub fn media_url(&self) -> &str {
        &self.media_url
    }
}

impl Entity for Frame {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for Frame {
    fn name(&self) -> &EntityName {
        &self.name
    }
}
