use common::{Entity, EntityId, EntityName, NamedEntity};
use serde::{Deserialize, Serialize};

/// Base stats for a pet template.
/// These define the RANGE of possible stats for this pet species.
/// Each instance will roll random values within these ranges when hatched.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PetStats {
    pub hp_min: i32,
    pub hp_max: i32,
    pub attack_min: i32,
    pub attack_max: i32,
    pub defense_min: i32,
    pub defense_max: i32,
    pub speed_min: i32,
    pub speed_max: i32,
}

impl PetStats {
    pub fn new(
        hp_min: i32, hp_max: i32,
        attack_min: i32, attack_max: i32,
        defense_min: i32, defense_max: i32,
        speed_min: i32, speed_max: i32,
    ) -> Self {
        Self {
            hp_min, hp_max,
            attack_min, attack_max,
            defense_min, defense_max,
            speed_min, speed_max,
        }
    }

    /// Create a PetStats with a single value (min = max) for backwards compatibility
    pub fn fixed(hp: i32, attack: i32, defense: i32, speed: i32) -> Self {
        Self {
            hp_min: hp, hp_max: hp,
            attack_min: attack, attack_max: attack,
            defense_min: defense, defense_max: defense,
            speed_min: speed, speed_max: speed,
        }
    }

    /// Roll a random value for HP within the range
    pub fn roll_hp(&self) -> i32 {
        use std::time::{SystemTime, UNIX_EPOCH};
        if self.hp_min == self.hp_max {
            return self.hp_min;
        }
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        self.hp_min + ((seed % (self.hp_max - self.hp_min + 1) as u64) as i32)
    }

    /// Roll a random value for Attack within the range
    pub fn roll_attack(&self) -> i32 {
        use std::time::{SystemTime, UNIX_EPOCH};
        if self.attack_min == self.attack_max {
            return self.attack_min;
        }
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        self.attack_min + ((seed % (self.attack_max - self.attack_min + 1) as u64) as i32)
    }

    /// Roll a random value for Defense within the range
    pub fn roll_defense(&self) -> i32 {
        use std::time::{SystemTime, UNIX_EPOCH};
        if self.defense_min == self.defense_max {
            return self.defense_min;
        }
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        self.defense_min + ((seed % (self.defense_max - self.defense_min + 1) as u64) as i32)
    }

    /// Roll a random value for Speed within the range
    pub fn roll_speed(&self) -> i32 {
        use std::time::{SystemTime, UNIX_EPOCH};
        if self.speed_min == self.speed_max {
            return self.speed_min;
        }
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        self.speed_min + ((seed % (self.speed_max - self.speed_min + 1) as u64) as i32)
    }

    /// Roll all stats at once with proper randomization
    pub fn roll_all(&self) -> (i32, i32, i32, i32) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let base_seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        
        let hp = if self.hp_min == self.hp_max {
            self.hp_min
        } else {
            self.hp_min + ((base_seed % (self.hp_max - self.hp_min + 1) as u64) as i32)
        };
        
        let attack = if self.attack_min == self.attack_max {
            self.attack_min
        } else {
            self.attack_min + (((base_seed ^ 0xABCD) % (self.attack_max - self.attack_min + 1) as u64) as i32)
        };
        
        let defense = if self.defense_min == self.defense_max {
            self.defense_min
        } else {
            self.defense_min + (((base_seed ^ 0x1234) % (self.defense_max - self.defense_min + 1) as u64) as i32)
        };
        
        let speed = if self.speed_min == self.speed_max {
            self.speed_min
        } else {
            self.speed_min + (((base_seed ^ 0x5678) % (self.speed_max - self.speed_min + 1) as u64) as i32)
        };
        
        (hp, attack, defense, speed)
    }
}

/// Pet is the BASE TEMPLATE/DEFINITION of a pet species.
/// It contains global information that applies to all instances of this pet type.
/// Think of this as the "blueprint" or "species definition".
/// 
/// Examples: "Fire Dragon", "Ancient Turtle", "Shadow Wolf"
/// 
/// This is NOT an owned pet - use PetInstance for actual pets owned by users.
pub struct Pet {
    id: EntityId,
    name: String,
    description: String,
    base_stats: PetStats,  // Template stats, not the actual stats of any specific instance
}

impl Pet {
    pub fn new(name: String, description: String, base_stats: PetStats) -> Self {
        Self {
            id: 0,
            name,
            description,
            base_stats,
        }
    }

    pub fn with_id(
        id: EntityId,
        name: String,
        description: String,
        base_stats: PetStats,
    ) -> Self {
        Self {
            id,
            name,
            description,
            base_stats,
        }
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn base_stats(&self) -> &PetStats {
        &self.base_stats
    }
}

impl Entity for Pet {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl NamedEntity for Pet {
    fn name(&self) -> &EntityName {
        &self.name
    }
}
