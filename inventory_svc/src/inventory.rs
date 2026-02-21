use common::Entity;
use std::future::Future;

pub type InventoryItemId = u32;
pub type InventoryId = u32;

pub trait Inventory<Item>: Entity
where
    Item: Entity
{
    fn add_item(&mut self, item: Item, quantity: u32) -> Result<(), String>;
    fn remove_item(&mut self, item: Item, quantity: u32) -> Result<(), String>;
    fn get_item_quantity(&mut self, item: Item) -> u32;
}

pub trait InventoryStorage: Send + Sync {
    fn add_item_quantity(
        &self,
        inventory_id: InventoryId,
        item_id: InventoryItemId,
        quantity: u32,
    ) -> impl Future<Output = Result<u32, String>> + Send;

    fn remove_item_quantity(
        &self,
        inventory_id: InventoryId,
        item_id: InventoryItemId,
        quantity: u32,
    ) -> impl Future<Output = Result<u32, String>> + Send;

    fn get_item_quantity(
        &self,
        inventory_id: InventoryId,
        item_id: InventoryItemId,
    ) -> impl Future<Output = Result<u32, String>> + Send;

    fn list_items(
        &self,
        inventory_id: InventoryId,
    ) -> impl Future<Output = Result<Vec<(InventoryItemId, u32)>, String>> + Send;
}

