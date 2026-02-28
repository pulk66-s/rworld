use common::{Entity, NamedEntity};
use serde::{Deserialize, Serialize};

pub type CardId = i32;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum CardCondition {
    Damaged,
    Played,
    LightlyPlayed,
    Excellent,
    NearMint,
    Mint,
}

impl CardCondition {
    pub fn as_str(&self) -> &'static str {
        match self {
            CardCondition::Damaged => "damaged",
            CardCondition::Played => "played",
            CardCondition::LightlyPlayed => "lightly_played",
            CardCondition::Excellent => "excellent",
            CardCondition::NearMint => "near_mint",
            CardCondition::Mint => "mint",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "damaged" => Ok(CardCondition::Damaged),
            "played" => Ok(CardCondition::Played),
            "lightly_played" => Ok(CardCondition::LightlyPlayed),
            "excellent" => Ok(CardCondition::Excellent),
            "near_mint" => Ok(CardCondition::NearMint),
            "mint" => Ok(CardCondition::Mint),
            _ => Err(format!("Invalid card condition: {}", s)),
        }
    }

    /// Get the dust value when burning a card with this condition
    pub fn dust_value(&self) -> u32 {
        match self {
            CardCondition::Damaged => 1,
            CardCondition::Played => 3,
            CardCondition::LightlyPlayed => 5,
            CardCondition::Excellent => 8,
            CardCondition::NearMint => 12,
            CardCondition::Mint => 20,
        }
    }

    /// Get the cost to upgrade to the next condition level
    pub fn upgrade_cost(&self) -> Option<u32> {
        match self {
            CardCondition::Damaged => Some(10),
            CardCondition::Played => Some(15),
            CardCondition::LightlyPlayed => Some(25),
            CardCondition::Excellent => Some(40),
            CardCondition::NearMint => Some(60),
            CardCondition::Mint => None, // Already at max condition
        }
    }

    /// Get the next condition level
    pub fn next_condition(&self) -> Option<Self> {
        match self {
            CardCondition::Damaged => Some(CardCondition::Played),
            CardCondition::Played => Some(CardCondition::LightlyPlayed),
            CardCondition::LightlyPlayed => Some(CardCondition::Excellent),
            CardCondition::Excellent => Some(CardCondition::NearMint),
            CardCondition::NearMint => Some(CardCondition::Mint),
            CardCondition::Mint => None,
        }
    }

    /// Get all conditions ordered by quality (worst to best)
    pub fn all() -> [CardCondition; 6] {
        [
            CardCondition::Damaged,
            CardCondition::Played,
            CardCondition::LightlyPlayed,
            CardCondition::Excellent,
            CardCondition::NearMint,
            CardCondition::Mint,
        ]
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CardRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl CardRarity {
    pub fn as_str(&self) -> &'static str {
        match self {
            CardRarity::Common => "common",
            CardRarity::Uncommon => "uncommon",
            CardRarity::Rare => "rare",
            CardRarity::Epic => "epic",
            CardRarity::Legendary => "legendary",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "common" => Ok(CardRarity::Common),
            "uncommon" => Ok(CardRarity::Uncommon),
            "rare" => Ok(CardRarity::Rare),
            "epic" => Ok(CardRarity::Epic),
            "legendary" => Ok(CardRarity::Legendary),
            _ => Err(format!("Invalid card rarity: {}", s)),
        }
    }

    /// Get the drop weight for this rarity (higher = more common)
    pub fn drop_weight(&self) -> u32 {
        match self {
            CardRarity::Common => 50,
            CardRarity::Uncommon => 30,
            CardRarity::Rare => 15,
            CardRarity::Epic => 4,
            CardRarity::Legendary => 1,
        }
    }

    /// Get all rarities ordered by drop rate (most common first)
    pub fn all() -> [CardRarity; 5] {
        [
            CardRarity::Common,
            CardRarity::Uncommon,
            CardRarity::Rare,
            CardRarity::Epic,
            CardRarity::Legendary,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Card {
    id: i32,
    name: String,
    description: String,
    rarity: String,
    condition: String,
    image_url: Option<String>,
}

impl Card {
    pub fn new(name: String, description: String, rarity: CardRarity, image_url: Option<String>) -> Self {
        Self {
            id: 0,
            name,
            description,
            rarity: rarity.as_str().to_string(),
            condition: CardCondition::NearMint.as_str().to_string(),
            image_url,
        }
    }

    pub fn with_id(
        id: i32,
        name: String,
        description: String,
        rarity: String,
        condition: String,
        image_url: Option<String>,
    ) -> Self {
        Self {
            id,
            name,
            description,
            rarity,
            condition,
            image_url,
        }
    }

    pub fn card_id(&self) -> i32 {
        self.id
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn rarity(&self) -> Result<CardRarity, String> {
        CardRarity::from_str(&self.rarity)
    }

    pub fn rarity_str(&self) -> &str {
        &self.rarity
    }

    pub fn condition(&self) -> Result<CardCondition, String> {
        CardCondition::from_str(&self.condition)
    }

    pub fn condition_str(&self) -> &str {
        &self.condition
    }

    pub fn image_url(&self) -> Option<&String> {
        self.image_url.as_ref()
    }

    pub fn set_description(&mut self, description: String) {
        self.description = description;
    }

    pub fn set_rarity(&mut self, rarity: CardRarity) {
        self.rarity = rarity.as_str().to_string();
    }

    pub fn set_condition(&mut self, condition: CardCondition) {
        self.condition = condition.as_str().to_string();
    }

    pub fn set_image_url(&mut self, image_url: Option<String>) {
        self.image_url = image_url;
    }
}

impl Entity for Card {
    fn id(&self) -> common::EntityId {
        self.id as u32
    }
}

impl NamedEntity for Card {
    fn name(&self) -> &String {
        &self.name
    }
}
