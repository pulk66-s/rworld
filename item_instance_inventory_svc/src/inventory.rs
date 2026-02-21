use common::{Entity, EntityId};
use inventory::Inventory;
use item_instance_svc::ItemInstance;
use std::collections::HashMap;

pub struct ItemInstanceInventory {
    id: EntityId,
    items: HashMap<EntityId, u32>,
}

impl ItemInstanceInventory {
    pub fn new(id: EntityId) -> Self {
        Self {
            id,
            items: HashMap::new(),
        }
    }
}

impl Entity for ItemInstanceInventory {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl Inventory<ItemInstance> for ItemInstanceInventory {
    fn add_item(&mut self, item: ItemInstance, quantity: u32) -> Result<(), String> {
        if quantity == 0 {
            return Err("Quantity must be greater than 0".to_string());
        }

        let item_id = item.id();
        let current = self.items.get(&item_id).copied().unwrap_or(0);
        let new_quantity = current
            .checked_add(quantity)
            .ok_or_else(|| "Quantity overflow".to_string())?;

        self.items.insert(item_id, new_quantity);

        Ok(())
    }

    fn get_item_quantity(&mut self, item: ItemInstance) -> u32 {
        self.items.get(&item.id()).copied().unwrap_or(0)
    }

    fn remove_item(&mut self, item: ItemInstance, quantity: u32) -> Result<(), String> {
        if quantity == 0 {
            return Err("Quantity must be greater than 0".to_string());
        }

        let item_id = item.id();
        let current = self.items.get(&item_id).copied().unwrap_or(0);

        if current < quantity {
            return Err("Not enough quantity in inventory".to_string());
        }

        let new_quantity = current - quantity;
        if new_quantity == 0 {
            self.items.remove(&item_id);
        } else {
            self.items.insert(item_id, new_quantity);
        }

        Ok(())
    }
}
