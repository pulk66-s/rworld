use common::{Entity, SQLConnector};
use crate::{PetInstance, PetState, CurrentStats, BaseRolledStats};
use pet::{Pet, PetStats};
use user::User;

#[derive(Debug, Clone, sqlx::FromRow)]
struct PetInstanceRow {
    id: i64,
    pet_id: i64,
    owner_id: i64,
    is_hatched: bool,
    level: Option<i32>,
    // Base rolled stats (rolled once when hatched)
    rolled_hp: Option<i32>,
    rolled_attack: Option<i32>,
    rolled_defense: Option<i32>,
    rolled_speed: Option<i32>,
    // Pet data (ranges)
    pet_name: String,
    pet_description: String,
    hp_min: i32,
    hp_max: i32,
    attack_min: i32,
    attack_max: i32,
    defense_min: i32,
    defense_max: i32,
    speed_min: i32,
    speed_max: i32,
    // Owner data
    owner_name: String,
    owner_email: String,
    owner_hashed_password: String,
}

#[derive(Clone)]
pub struct PetInstanceStorage {
    db: SQLConnector,
}

impl PetInstanceStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    fn from_row(row: PetInstanceRow) -> Result<PetInstance, String> {
        let id = u32::try_from(row.id)
            .map_err(|_| "Stored pet instance id is invalid".to_string())?;
        let pet_id = u32::try_from(row.pet_id)
            .map_err(|_| "Stored pet id is invalid".to_string())?;

        let stats = PetStats::new(
            row.hp_min, row.hp_max,
            row.attack_min, row.attack_max,
            row.defense_min, row.defense_max,
            row.speed_min, row.speed_max
        );
        let pet = Pet::with_id(pet_id, row.pet_name, row.pet_description, stats);

        let owner = User {
            id: row.owner_id,
            name: row.owner_name,
            email: row.owner_email,
            hashed_password: row.owner_hashed_password,
        };

        let (state, base_rolled_stats, current_stats) = if row.is_hatched {
            let level = row.level.ok_or("Hatched pet must have a level")? as u32;
            
            let base_rolled = if let (Some(hp), Some(atk), Some(def), Some(spd)) = 
                (row.rolled_hp, row.rolled_attack, row.rolled_defense, row.rolled_speed) {
                Some(BaseRolledStats::new(hp, atk, def, spd))
            } else {
                return Err("Hatched pet must have rolled stats".to_string());
            };
            
            let current = base_rolled.as_ref()
                .map(|br| CurrentStats::from_base_rolled_stats(br, level));
            
            (PetState::Hatched { level }, base_rolled, current)
        } else {
            (PetState::Egg, None, None)
        };

        Ok(PetInstance::with_id(id, pet, owner, state, base_rolled_stats, current_stats))
    }

    pub async fn save_one(&self, data: PetInstance) -> Result<PetInstance, String> {
        let pet_id = i64::from(data.pet_id());
        let owner_id = data.owner_id();
        let is_hatched = data.state().is_hatched();
        let level = data.state().level().map(|l| l as i32);
        
        let (rolled_hp, rolled_attack, rolled_defense, rolled_speed) = if let Some(rolled) = data.base_rolled_stats() {
            (Some(rolled.hp), Some(rolled.attack), Some(rolled.defense), Some(rolled.speed))
        } else {
            (None, None, None, None)
        };

        let row = sqlx::query_as::<_, PetInstanceRow>(
            "INSERT INTO pet_instances (pet_id, owner_id, is_hatched, level, rolled_hp, rolled_attack, rolled_defense, rolled_speed) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) 
             RETURNING 
                pet_instances.id, 
                pet_instances.pet_id, 
                pet_instances.owner_id, 
                pet_instances.is_hatched, 
                pet_instances.level,
                pet_instances.rolled_hp,
                pet_instances.rolled_attack,
                pet_instances.rolled_defense,
                pet_instances.rolled_speed,
                pets.name as pet_name,
                pets.description as pet_description,
                pets.hp_min,
                pets.hp_max,
                pets.attack_min,
                pets.attack_max,
                pets.defense_min,
                pets.defense_max,
                pets.speed_min,
                pets.speed_max,
                users.name as owner_name,
                users.email as owner_email,
                users.hashed_password as owner_hashed_password
             FROM pet_instances
             INNER JOIN pets ON pet_instances.pet_id = pets.id
             INNER JOIN users ON pet_instances.owner_id = users.id
             WHERE pet_instances.id = (SELECT currval('pet_instances_id_seq'))",
        )
        .bind(pet_id)
        .bind(owner_id)
        .bind(is_hatched)
        .bind(level)
        .bind(rolled_hp)
        .bind(rolled_attack)
        .bind(rolled_defense)
        .bind(rolled_speed)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    pub async fn find_one(&self, id: u32) -> Result<Option<PetInstance>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, PetInstanceRow>(
            "SELECT 
                pet_instances.id, 
                pet_instances.pet_id, 
                pet_instances.owner_id, 
                pet_instances.is_hatched, 
                pet_instances.level,
                pet_instances.rolled_hp,
                pet_instances.rolled_attack,
                pet_instances.rolled_defense,
                pet_instances.rolled_speed,
                pets.name as pet_name,
                pets.description as pet_description,
                pets.hp_min,
                pets.hp_max,
                pets.attack_min,
                pets.attack_max,
                pets.defense_min,
                pets.defense_max,
                pets.speed_min,
                pets.speed_max,
                users.name as owner_name,
                users.email as owner_email,
                users.hashed_password as owner_hashed_password
             FROM pet_instances
             INNER JOIN pets ON pet_instances.pet_id = pets.id
             INNER JOIN users ON pet_instances.owner_id = users.id
             WHERE pet_instances.id = $1"
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    pub async fn find_by_owner(&self, owner_id: i64) -> Result<Vec<PetInstance>, String> {
        let rows = sqlx::query_as::<_, PetInstanceRow>(
            "SELECT 
                pet_instances.id, 
                pet_instances.pet_id, 
                pet_instances.owner_id, 
                pet_instances.is_hatched, 
                pet_instances.level,
                pet_instances.rolled_hp,
                pet_instances.rolled_attack,
                pet_instances.rolled_defense,
                pet_instances.rolled_speed,
                pets.name as pet_name,
                pets.description as pet_description,
                pets.hp_min,
                pets.hp_max,
                pets.attack_min,
                pets.attack_max,
                pets.defense_min,
                pets.defense_max,
                pets.speed_min,
                pets.speed_max,
                users.name as owner_name,
                users.email as owner_email,
                users.hashed_password as owner_hashed_password
             FROM pet_instances
             INNER JOIN pets ON pet_instances.pet_id = pets.id
             INNER JOIN users ON pet_instances.owner_id = users.id
             WHERE pet_instances.owner_id = $1
             ORDER BY pet_instances.id"
        )
        .bind(owner_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    pub async fn update(&self, data: PetInstance) -> Result<PetInstance, String> {
        let id = i64::from(data.id());
        let is_hatched = data.state().is_hatched();
        let level = data.state().level().map(|l| l as i32);
        
        let (rolled_hp, rolled_attack, rolled_defense, rolled_speed) = if let Some(rolled) = data.base_rolled_stats() {
            (Some(rolled.hp), Some(rolled.attack), Some(rolled.defense), Some(rolled.speed))
        } else {
            (None, None, None, None)
        };

        let row = sqlx::query_as::<_, PetInstanceRow>(
            "UPDATE pet_instances 
             SET is_hatched = $2, level = $3, rolled_hp = $4, rolled_attack = $5, rolled_defense = $6, rolled_speed = $7
             WHERE id = $1
             RETURNING 
                pet_instances.id, 
                pet_instances.pet_id, 
                pet_instances.owner_id, 
                pet_instances.is_hatched, 
                pet_instances.level,
                pet_instances.rolled_hp,
                pet_instances.rolled_attack,
                pet_instances.rolled_defense,
                pet_instances.rolled_speed,
                (SELECT name FROM pets WHERE id = pet_instances.pet_id) as pet_name,
                (SELECT description FROM pets WHERE id = pet_instances.pet_id) as pet_description,
                (SELECT hp_min FROM pets WHERE id = pet_instances.pet_id) as hp_min,
                (SELECT hp_max FROM pets WHERE id = pet_instances.pet_id) as hp_max,
                (SELECT attack_min FROM pets WHERE id = pet_instances.pet_id) as attack_min,
                (SELECT attack_max FROM pets WHERE id = pet_instances.pet_id) as attack_max,
                (SELECT defense_min FROM pets WHERE id = pet_instances.pet_id) as defense_min,
                (SELECT defense_max FROM pets WHERE id = pet_instances.pet_id) as defense_max,
                (SELECT speed_min FROM pets WHERE id = pet_instances.pet_id) as speed_min,
                (SELECT speed_max FROM pets WHERE id = pet_instances.pet_id) as speed_max,
                (SELECT name FROM users WHERE id = pet_instances.owner_id) as owner_name,
                (SELECT email FROM users WHERE id = pet_instances.owner_id) as owner_email,
                (SELECT hashed_password FROM users WHERE id = pet_instances.owner_id) as owner_hashed_password"
        )
        .bind(id)
        .bind(is_hatched)
        .bind(level)
        .bind(rolled_hp)
        .bind(rolled_attack)
        .bind(rolled_defense)
        .bind(rolled_speed)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    pub async fn delete(&self, id: u32) -> Result<PetInstance, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, PetInstanceRow>(
            "DELETE FROM pet_instances WHERE id = $1
             RETURNING 
                pet_instances.id, 
                pet_instances.pet_id, 
                pet_instances.owner_id, 
                pet_instances.is_hatched, 
                pet_instances.level,
                pet_instances.rolled_hp,
                pet_instances.rolled_attack,
                pet_instances.rolled_defense,
                pet_instances.rolled_speed,
                (SELECT name FROM pets WHERE id = pet_instances.pet_id) as pet_name,
                (SELECT description FROM pets WHERE id = pet_instances.pet_id) as pet_description,
                (SELECT hp_min FROM pets WHERE id = pet_instances.pet_id) as hp_min,
                (SELECT hp_max FROM pets WHERE id = pet_instances.pet_id) as hp_max,
                (SELECT attack_min FROM pets WHERE id = pet_instances.pet_id) as attack_min,
                (SELECT attack_max FROM pets WHERE id = pet_instances.pet_id) as attack_max,
                (SELECT defense_min FROM pets WHERE id = pet_instances.pet_id) as defense_min,
                (SELECT defense_max FROM pets WHERE id = pet_instances.pet_id) as defense_max,
                (SELECT speed_min FROM pets WHERE id = pet_instances.pet_id) as speed_min,
                (SELECT speed_max FROM pets WHERE id = pet_instances.pet_id) as speed_max,
                (SELECT name FROM users WHERE id = pet_instances.owner_id) as owner_name,
                (SELECT email FROM users WHERE id = pet_instances.owner_id) as owner_email,
                (SELECT hashed_password FROM users WHERE id = pet_instances.owner_id) as owner_hashed_password"
        )
        .bind(id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}
