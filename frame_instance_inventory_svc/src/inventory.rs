use common::{Entity, EntityId};
use inventory::Inventory;
use frame_instance_svc::FrameInstance;
use std::collections::HashMap;

pub struct FrameInstanceInventory {
    id: EntityId,
    frames: HashMap<EntityId, u32>,
}

impl FrameInstanceInventory {
    pub fn new(id: EntityId) -> Self {
        Self {
            id,
            frames: HashMap::new(),
        }
    }
}

impl Entity for FrameInstanceInventory {
    fn id(&self) -> EntityId {
        self.id
    }
}

impl Inventory<FrameInstance> for FrameInstanceInventory {
    fn add_item(&mut self, item: FrameInstance, quantity: u32) -> Result<(), String> {
        if quantity == 0 {
            return Err("Quantity must be greater than 0".to_string());
        }

        let frame_id = item.id();
        let current = self.frames.get(&frame_id).copied().unwrap_or(0);
        let new_quantity = current
            .checked_add(quantity)
            .ok_or_else(|| "Quantity overflow".to_string())?;

        self.frames.insert(frame_id, new_quantity);

        Ok(())
    }

    fn get_item_quantity(&mut self, item: FrameInstance) -> u32 {
        self.frames.get(&item.id()).copied().unwrap_or(0)
    }

    fn remove_item(&mut self, item: FrameInstance, quantity: u32) -> Result<(), String> {
        if quantity == 0 {
            return Err("Quantity must be greater than 0".to_string());
        }

        let frame_id = item.id();
        let current = self.frames.get(&frame_id).copied().unwrap_or(0);

        if current < quantity {
            return Err("Not enough quantity in inventory".to_string());
        }

        let new_quantity = current - quantity;
        if new_quantity == 0 {
            self.frames.remove(&frame_id);
        } else {
            self.frames.insert(frame_id, new_quantity);
        }

        Ok(())
    }
}
