use common::{NamedEntity, SQLConnector, Storage};
use crate::{Pet, PetStats};

#[derive(Debug, Clone, sqlx::FromRow)]
struct PetRow {
    id: i64,
    name: String,
    description: String,
    hp_min: i32,
    hp_max: i32,
    attack_min: i32,
    attack_max: i32,
    defense_min: i32,
    defense_max: i32,
    speed_min: i32,
    speed_max: i32,
}

pub struct PetStorage {
    db: SQLConnector,
}

impl PetStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

    fn from_row(row: PetRow) -> Result<Pet, String> {
        let id = u32::try_from(row.id).map_err(|_| "Stored pet id is invalid".to_string())?;
        let stats = PetStats::new(
            row.hp_min, row.hp_max,
            row.attack_min, row.attack_max,
            row.defense_min, row.defense_max,
            row.speed_min, row.speed_max
        );
        Ok(Pet::with_id(id, row.name, row.description, stats))
    }
}

impl Storage<Pet> for PetStorage {
    async fn delete(&self, id: u32) -> Result<Pet, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, PetRow>(
            "DELETE FROM pets WHERE id = $1 RETURNING id, name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max"
        )
        .bind(id)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }

    async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Pet>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, PetRow>(
            "DELETE FROM pets WHERE id = ANY($1) RETURNING id, name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max"
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Pet>, String> {
        let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
        let rows = sqlx::query_as::<_, PetRow>(
            "SELECT id, name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max FROM pets WHERE id = ANY($1)"
        )
        .bind(&ids)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter().map(Self::from_row).collect()
    }

    async fn find_one(&self, id: u32) -> Result<Option<Pet>, String> {
        let id = i64::from(id);
        let row = sqlx::query_as::<_, PetRow>(
            "SELECT id, name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max FROM pets WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        row.map(Self::from_row).transpose()
    }

    async fn save_many(&self, data: Vec<Pet>) -> Result<Vec<Pet>, String> {
        let mut results = Vec::with_capacity(data.len());
        for pet in data {
            let row = sqlx::query_as::<_, PetRow>(
                "INSERT INTO pets (name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max) 
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) 
                 RETURNING id, name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max",
            )
            .bind(pet.name())
            .bind(pet.description())
            .bind(pet.base_stats().hp_min)
            .bind(pet.base_stats().hp_max)
            .bind(pet.base_stats().attack_min)
            .bind(pet.base_stats().attack_max)
            .bind(pet.base_stats().defense_min)
            .bind(pet.base_stats().defense_max)
            .bind(pet.base_stats().speed_min)
            .bind(pet.base_stats().speed_max)
            .fetch_one(self.db.pool())
            .await
            .map_err(|e| e.to_string())?;

            results.push(Self::from_row(row)?);
        }

        Ok(results)
    }

    async fn save_one(&self, data: Pet) -> Result<Pet, String> {
        let row = sqlx::query_as::<_, PetRow>(
            "INSERT INTO pets (name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) 
             RETURNING id, name, description, hp_min, hp_max, attack_min, attack_max, defense_min, defense_max, speed_min, speed_max",
        )
        .bind(data.name())
        .bind(data.description())
        .bind(data.base_stats().hp_min)
        .bind(data.base_stats().hp_max)
        .bind(data.base_stats().attack_min)
        .bind(data.base_stats().attack_max)
        .bind(data.base_stats().defense_min)
        .bind(data.base_stats().defense_max)
        .bind(data.base_stats().speed_min)
        .bind(data.base_stats().speed_max)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        Self::from_row(row)
    }
}
