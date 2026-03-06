use common::{Entity, EntityId};
use pet::{Pet, PetStats};
use user::User;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PetState {
    Egg,
    Hatched { level: u32 },
}

impl PetState {
    pub fn is_egg(&self) -> bool {
        matches!(self, PetState::Egg)
    }

    pub fn is_hatched(&self) -> bool {
        matches!(self, PetState::Hatched { .. })
    }

    pub fn level(&self) -> Option<u32> {
        match self {
            PetState::Egg => None,
            PetState::Hatched { level } => Some(*level),
        }
    }
}

/// Base rolled stats for a pet instance.
/// These are rolled ONCE when the pet is hatched from the species' stat ranges.
/// They remain constant and scale with level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseRolledStats {
    pub hp: i32,
    pub attack: i32,
    pub defense: i32,
    pub speed: i32,
}

impl BaseRolledStats {
    pub fn new(hp: i32, attack: i32, defense: i32, speed: i32) -> Self {
        Self { hp, attack, defense, speed }
    }

    /// Roll stats from the pet's stat ranges
    pub fn roll_from_ranges(stats: &PetStats) -> Self {
        let (hp, attack, defense, speed) = stats.roll_all();
        Self { hp, attack, defense, speed }
    }
}

/// Current/Real stats of an actual pet instance.
/// These are calculated from the base rolled stats plus the instance's level.
/// These are the ACTUAL stats that matter for gameplay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentStats {
    pub hp: i32,
    pub attack: i32,
    pub defense: i32,
    pub speed: i32,
}

impl CurrentStats {
    /// Calculate current stats from base rolled stats and level
    pub fn from_base_rolled_stats(base: &BaseRolledStats, level: u32) -> Self {
        // Stats scale with level: base_stat + (level - 1) * growth_factor
        // Using a growth factor of 5% per level
        let level_multiplier = 1.0 + (level - 1) as f32 * 0.05;
        
        Self {
            hp: (base.hp as f32 * level_multiplier) as i32,
            attack: (base.attack as f32 * level_multiplier) as i32,
            defense: (base.defense as f32 * level_multiplier) as i32,
            speed: (base.speed as f32 * level_multiplier) as i32,
        }
    }
}

/// PetInstance is an ACTUAL PET owned by a user.
/// It has the REAL STATS that scale with level, unlike the base Pet which only has template stats.
/// 
/// Flow: User gets egg → Egg hatches (stats rolled) → Pet gains levels → Stats increase
/// 
/// - pet: Reference to the base Pet template (the "species")
/// - base_rolled_stats: The stats rolled when hatched (None for eggs, set once when hatched)
/// - current_stats: The REAL stats used in gameplay (None for eggs, calculated for hatched pets)
pub struct PetInstance {
    id: EntityId,
    pet: Pet,                                 // The base template (species/type)
    owner: User,                              // Who owns this instance
    state: PetState,                          // Egg or Hatched with level
    base_rolled_stats: Option<BaseRolledStats>,  // Rolled once when hatched, permanent
    current_stats: Option<CurrentStats>,      // REAL stats - calculated from base_rolled_stats + level
}

impl PetInstance {
    pub fn new_egg(pet: Pet, owner: User) -> Self {
        Self {
            id: 0,
            pet,
            owner,
            state: PetState::Egg,
            base_rolled_stats: None,
            current_stats: None,
        }
    }

    pub fn new_hatched(pet: Pet, owner: User, level: u32) -> Self {
        let base_rolled = BaseRolledStats::roll_from_ranges(pet.base_stats());
        let current_stats = CurrentStats::from_base_rolled_stats(&base_rolled, level);
        Self {
            id: 0,
            pet,
            owner,
            state: PetState::Hatched { level },
            base_rolled_stats: Some(base_rolled),
            current_stats: Some(current_stats),
        }
    }

    pub fn with_id(
        id: EntityId,
        pet: Pet,
        owner: User,
        state: PetState,
        base_rolled_stats: Option<BaseRolledStats>,
        current_stats: Option<CurrentStats>,
    ) -> Self {
        Self {
            id,
            pet,
            owner,
            state,
            base_rolled_stats,
            current_stats,
        }
    }

    pub fn pet(&self) -> &Pet {
        &self.pet
    }

    pub fn owner(&self) -> &User {
        &self.owner
    }

    pub fn state(&self) -> &PetState {
        &self.state
    }

    pub fn base_rolled_stats(&self) -> Option<&BaseRolledStats> {
        self.base_rolled_stats.as_ref()
    }

    pub fn current_stats(&self) -> Option<&CurrentStats> {
        self.current_stats.as_ref()
    }

    pub fn pet_id(&self) -> EntityId {
        self.pet.id()
    }

    pub fn owner_id(&self) -> i64 {
        self.owner.id
    }

    /// Hatch the egg into a pet at level 1
    pub fn hatch(&mut self) -> Result<(), String> {
        if !self.state.is_egg() {
            return Err("Pet is already hatched".to_string());
        }

        let level = 1;
        // Roll the base stats from the pet's ranges - this happens ONCE and is permanent
        let base_rolled = BaseRolledStats::roll_from_ranges(self.pet.base_stats());
        self.base_rolled_stats = Some(base_rolled.clone());
        self.current_stats = Some(CurrentStats::from_base_rolled_stats(&base_rolled, level));
        self.state = PetState::Hatched { level };
        Ok(())
    }

    /// Level up the pet (only if hatched)
    pub fn level_up(&mut self) -> Result<u32, String> {
        match &mut self.state {
            PetState::Egg => Err("Cannot level up an egg".to_string()),
            PetState::Hatched { level } => {
                *level += 1;
                // Use the permanent base rolled stats, not the ranges
                if let Some(base_rolled) = &self.base_rolled_stats {
                    self.current_stats = Some(CurrentStats::from_base_rolled_stats(base_rolled, *level));
                }
                Ok(*level)
            }
        }
    }
}

impl Entity for PetInstance {
    fn id(&self) -> EntityId {
        self.id
    }
}
