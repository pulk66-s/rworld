use chrono::{DateTime, Utc};
use common::Entity;

pub trait Document: Entity {
    fn created_at(&self) -> DateTime<Utc>;
}

pub trait History<Doc>: Entity
where 
    Doc: Document
{
    fn add(&mut self, doc: Doc) -> Result<(), String>;
}
