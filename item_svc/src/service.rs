use common::Storage;

use crate::Item;

pub trait ItemRepository: Storage<Item> {}

impl<T> ItemRepository for T where T: Storage<Item> {}

pub trait ItemServiceTrait: Send + Sync {
	fn get_item_by_id(
		&self,
		item_id: u32,
	) -> impl std::future::Future<Output = Result<Option<Item>, String>> + Send;
	fn get_items_by_ids(
		&self,
		item_ids: Vec<u32>,
	) -> impl std::future::Future<Output = Result<Vec<Item>, String>> + Send;
	fn create_item(
		&self,
		item: Item,
	) -> impl std::future::Future<Output = Result<Item, String>> + Send;
	fn create_items(
		&self,
		items: Vec<Item>,
	) -> impl std::future::Future<Output = Result<Vec<Item>, String>> + Send;
	fn delete_item(
		&self,
		item_id: u32,
	) -> impl std::future::Future<Output = Result<Item, String>> + Send;
	fn delete_items(
		&self,
		item_ids: Vec<u32>,
	) -> impl std::future::Future<Output = Result<Vec<Item>, String>> + Send;
}

#[derive(Clone)]
pub struct ItemService<T: ItemRepository> {
	handler: T,
}

impl<T> ItemService<T>
where
	T: ItemRepository + Send + Sync + Clone,
{
	pub fn new(handler: T) -> Self {
		Self { handler }
	}
}

impl<T> ItemServiceTrait for ItemService<T>
where
	T: ItemRepository + Send + Sync + Clone,
{
	async fn get_item_by_id(&self, item_id: u32) -> Result<Option<Item>, String> {
		self.handler.find_one(item_id).await
	}

	async fn get_items_by_ids(&self, item_ids: Vec<u32>) -> Result<Vec<Item>, String> {
		self.handler.find_many(item_ids).await
	}

	async fn create_item(&self, item: Item) -> Result<Item, String> {
		self.handler.save_one(item).await
	}

	async fn create_items(&self, items: Vec<Item>) -> Result<Vec<Item>, String> {
		self.handler.save_many(items).await
	}

	async fn delete_item(&self, item_id: u32) -> Result<Item, String> {
		self.handler.delete(item_id).await
	}

	async fn delete_items(&self, item_ids: Vec<u32>) -> Result<Vec<Item>, String> {
		self.handler.delete_many(item_ids).await
	}
}
