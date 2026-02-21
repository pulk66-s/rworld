use common::SQLConnector;
use inventory::{InventoryId, InventoryItemId, InventoryStorage};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CardInventoryRow {
    pub inventory_id: i64,
    pub item_id: i64,
    pub quantity: i32,
}

#[derive(Clone)]
pub struct CardInventoryStorage {
    db: SQLConnector,
}

impl CardInventoryStorage {
    pub fn new(db: SQLConnector) -> Self {
        Self { db }
    }

}

impl InventoryStorage for CardInventoryStorage {
    async fn add_item_quantity(
        &self,
        inventory_id: InventoryId,
        item_id: InventoryItemId,
        quantity: u32,
    ) -> Result<u32, String> {
        let inventory_id = i64::from(inventory_id);
        let item_id = i64::from(item_id);
        let quantity = i32::try_from(quantity).map_err(|_| "Quantity is too large".to_string())?;

        let row = sqlx::query_as::<_, CardInventoryRow>(
            "INSERT INTO card_inventories (inventory_id, item_id, quantity)\
             VALUES ($1, $2, $3)\
             ON CONFLICT (inventory_id, item_id)\
             DO UPDATE SET quantity = card_inventories.quantity + EXCLUDED.quantity\
             RETURNING inventory_id, item_id, quantity",
        )
        .bind(inventory_id)
        .bind(item_id)
        .bind(quantity)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        u32::try_from(row.quantity).map_err(|_| "Stored quantity is invalid".to_string())
    }

    async fn remove_item_quantity(
        &self,
        inventory_id: InventoryId,
        item_id: InventoryItemId,
        quantity: u32,
    ) -> Result<u32, String> {
        let inventory_id = i64::from(inventory_id);
        let item_id = i64::from(item_id);
        let quantity = i32::try_from(quantity).map_err(|_| "Quantity is too large".to_string())?;

        let existing = sqlx::query_as::<_, CardInventoryRow>(
            "SELECT inventory_id, item_id, quantity\
             FROM card_inventories\
             WHERE inventory_id = $1 AND item_id = $2",
        )
        .bind(inventory_id)
        .bind(item_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Item not found in inventory".to_string())?;

        if existing.quantity < quantity {
            return Err("Not enough quantity in inventory".to_string());
        }

        let new_quantity = existing.quantity - quantity;

        if new_quantity == 0 {
            sqlx::query("DELETE FROM card_inventories WHERE inventory_id = $1 AND item_id = $2")
                .bind(inventory_id)
                .bind(item_id)
                .execute(self.db.pool())
                .await
                .map_err(|e| e.to_string())?;

            return Ok(0);
        }

        let row = sqlx::query_as::<_, CardInventoryRow>(
            "UPDATE card_inventories\
             SET quantity = $3\
             WHERE inventory_id = $1 AND item_id = $2\
             RETURNING inventory_id, item_id, quantity",
        )
        .bind(inventory_id)
        .bind(item_id)
        .bind(new_quantity)
        .fetch_one(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        u32::try_from(row.quantity).map_err(|_| "Stored quantity is invalid".to_string())
    }

    async fn get_item_quantity(
        &self,
        inventory_id: InventoryId,
        item_id: InventoryItemId,
    ) -> Result<u32, String> {
        let inventory_id = i64::from(inventory_id);
        let item_id = i64::from(item_id);

        let row = sqlx::query_as::<_, CardInventoryRow>(
            "SELECT inventory_id, item_id, quantity\
             FROM card_inventories\
             WHERE inventory_id = $1 AND item_id = $2",
        )
        .bind(inventory_id)
        .bind(item_id)
        .fetch_optional(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        match row {
            Some(record) => {
                u32::try_from(record.quantity).map_err(|_| "Stored quantity is invalid".to_string())
            }
            None => Ok(0),
        }
    }

    async fn list_items(
        &self,
        inventory_id: InventoryId,
    ) -> Result<Vec<(InventoryItemId, u32)>, String> {
        let inventory_id = i64::from(inventory_id);

        let rows = sqlx::query_as::<_, CardInventoryRow>(
            "SELECT inventory_id, item_id, quantity\
             FROM card_inventories\
             WHERE inventory_id = $1",
        )
        .bind(inventory_id)
        .fetch_all(self.db.pool())
        .await
        .map_err(|e| e.to_string())?;

        rows.into_iter()
            .map(|row| {
                let item_id = u32::try_from(row.item_id)
                    .map_err(|_| "Stored item id is invalid".to_string())?;
                let quantity = u32::try_from(row.quantity)
                    .map_err(|_| "Stored quantity is invalid".to_string())?;

                Ok((item_id, quantity))
            })
            .collect()
    }
}
