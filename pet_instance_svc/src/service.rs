use crate::{PetInstance, PetInstanceStorage};

pub trait PetInstanceServiceTrait: Send + Sync {
    fn get_pet_instance_by_id(
        &self,
        instance_id: u32,
    ) -> impl std::future::Future<Output = Result<Option<PetInstance>, String>> + Send;
    
    fn get_pet_instances_by_owner(
        &self,
        owner_id: i64,
    ) -> impl std::future::Future<Output = Result<Vec<PetInstance>, String>> + Send;
    
    fn create_pet_instance(
        &self,
        instance: PetInstance,
    ) -> impl std::future::Future<Output = Result<PetInstance, String>> + Send;
    
    fn hatch_pet(
        &self,
        instance_id: u32,
    ) -> impl std::future::Future<Output = Result<PetInstance, String>> + Send;
    
    fn level_up_pet(
        &self,
        instance_id: u32,
    ) -> impl std::future::Future<Output = Result<PetInstance, String>> + Send;
    
    fn delete_pet_instance(
        &self,
        instance_id: u32,
    ) -> impl std::future::Future<Output = Result<PetInstance, String>> + Send;
}

#[derive(Clone)]
pub struct PetInstanceService {
    storage: PetInstanceStorage,
}

impl PetInstanceService {
    pub fn new(storage: PetInstanceStorage) -> Self {
        Self { storage }
    }
}

impl PetInstanceServiceTrait for PetInstanceService {
    async fn get_pet_instance_by_id(&self, instance_id: u32) -> Result<Option<PetInstance>, String> {
        self.storage.find_one(instance_id).await
    }

    async fn get_pet_instances_by_owner(&self, owner_id: i64) -> Result<Vec<PetInstance>, String> {
        self.storage.find_by_owner(owner_id).await
    }

    async fn create_pet_instance(&self, instance: PetInstance) -> Result<PetInstance, String> {
        self.storage.save_one(instance).await
    }

    async fn hatch_pet(&self, instance_id: u32) -> Result<PetInstance, String> {
        let mut instance = self.storage.find_one(instance_id).await?
            .ok_or_else(|| "Pet instance not found".to_string())?;
        
        instance.hatch()?;
        self.storage.update(instance).await
    }

    async fn level_up_pet(&self, instance_id: u32) -> Result<PetInstance, String> {
        let mut instance = self.storage.find_one(instance_id).await?
            .ok_or_else(|| "Pet instance not found".to_string())?;
        
        instance.level_up()?;
        self.storage.update(instance).await
    }

    async fn delete_pet_instance(&self, instance_id: u32) -> Result<PetInstance, String> {
        self.storage.delete(instance_id).await
    }
}
