use common::{Entity, NamedEntity};
use serde::{Deserialize, Serialize};

pub type TagId = i32;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TagType {
    Series,
    Character,
    Place,
}

impl TagType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TagType::Series => "series",
            TagType::Character => "character",
            TagType::Place => "place",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "series" => Ok(TagType::Series),
            "character" => Ok(TagType::Character),
            "place" => Ok(TagType::Place),
            _ => Err(format!("Invalid tag type: {}", s)),
        }
    }

    pub fn all() -> [TagType; 3] {
        [TagType::Series, TagType::Character, TagType::Place]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    id: i32,
    name: String,
    tag_type: String,
    description: Option<String>,
}

impl Tag {
    pub fn new(name: String, tag_type: TagType, description: Option<String>) -> Self {
        Self {
            id: 0,
            name,
            tag_type: tag_type.as_str().to_string(),
            description,
        }
    }

    pub fn with_id(
        id: i32,
        name: String,
        tag_type: String,
        description: Option<String>,
    ) -> Self {
        Self {
            id,
            name,
            tag_type,
            description,
        }
    }

    pub fn tag_id(&self) -> i32 {
        self.id
    }

    pub fn tag_type(&self) -> Result<TagType, String> {
        TagType::from_str(&self.tag_type)
    }

    pub fn tag_type_str(&self) -> &str {
        &self.tag_type
    }

    pub fn description(&self) -> Option<&String> {
        self.description.as_ref()
    }

    pub fn set_description(&mut self, description: Option<String>) {
        self.description = description;
    }

    pub fn set_tag_type(&mut self, tag_type: TagType) {
        self.tag_type = tag_type.as_str().to_string();
    }
}

impl Entity for Tag {
    fn id(&self) -> common::EntityId {
        self.id as u32
    }
}

impl NamedEntity for Tag {
    fn name(&self) -> &String {
        &self.name
    }
}

/// Represents the association between a card and its tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardTag {
    pub card_id: i32,
    pub tag_id: i32,
}

impl CardTag {
    pub fn new(card_id: i32, tag_id: i32) -> Self {
        Self { card_id, tag_id }
    }
}

/// Extended card information including associated tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardWithTags {
    pub card_id: i32,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub image_url: Option<String>,
    pub tags: Vec<Tag>,
}

/// Tag usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagStatistics {
    pub tag: Tag,
    pub usage_count: i64,
}

/// Filter options for finding cards by tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TagFilterMode {
    /// Cards must have ALL specified tags (AND logic)
    All,
    /// Cards must have ANY of the specified tags (OR logic)
    Any,
}

/// Request structure for filtering cards by tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardTagFilter {
    pub tag_ids: Vec<i32>,
    pub mode: TagFilterMode,
}
