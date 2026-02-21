pub type EntityId = u32;
pub type EntityName = String;

pub trait Entity {
    fn id(&self) -> EntityId;
}

pub trait NamedEntity: Entity {
    fn name(&self) -> &EntityName;
}
