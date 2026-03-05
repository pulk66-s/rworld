use crate::{CardInstance, CardInstanceStorage};
use card::CardCondition;
use common::Storage;

#[derive(Clone)]
pub struct CardInstanceService {
    storage: CardInstanceStorage,
}

impl CardInstanceService {
    pub fn new(storage: CardInstanceStorage) -> Self {
        Self { storage }
    }

    pub async fn get_instance(&self, id: u32) -> Result<Option<CardInstance>, String> {
        self.storage.find_one(id).await
    }

    pub async fn get_instances_by_owner(&self, owner_id: i64) -> Result<Vec<CardInstance>, String> {
        self.storage.find_by_owner(owner_id).await
    }

    pub async fn get_instances_by_card(&self, card_id: i64) -> Result<Vec<CardInstance>, String> {
        self.storage.find_by_card(card_id).await
    }

    pub async fn create_instance(&self, instance: CardInstance) -> Result<CardInstance, String> {
        self.storage.save_one(instance).await
    }

    pub async fn update_condition(&self, instance_id: i64, condition: CardCondition) -> Result<CardInstance, String> {
        self.storage.update_condition(instance_id, condition).await
    }

    pub async fn delete_instance(&self, id: u32) -> Result<CardInstance, String> {
        self.storage.delete(id).await
    }
}
