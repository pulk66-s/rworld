use common::Storage;
use crate::Pet;

pub trait PetRepository: Storage<Pet> {}

impl<T> PetRepository for T where T: Storage<Pet> {}

pub trait PetServiceTrait: Send + Sync {
    fn get_pet_by_id(
        &self,
        pet_id: u32,
    ) -> impl std::future::Future<Output = Result<Option<Pet>, String>> + Send;
    fn get_pets_by_ids(
        &self,
        pet_ids: Vec<u32>,
    ) -> impl std::future::Future<Output = Result<Vec<Pet>, String>> + Send;
    fn create_pet(
        &self,
        pet: Pet,
    ) -> impl std::future::Future<Output = Result<Pet, String>> + Send;
    fn create_pets(
        &self,
        pets: Vec<Pet>,
    ) -> impl std::future::Future<Output = Result<Vec<Pet>, String>> + Send;
    fn delete_pet(
        &self,
        pet_id: u32,
    ) -> impl std::future::Future<Output = Result<Pet, String>> + Send;
    fn delete_pets(
        &self,
        pet_ids: Vec<u32>,
    ) -> impl std::future::Future<Output = Result<Vec<Pet>, String>> + Send;
}

#[derive(Clone)]
pub struct PetService<T: PetRepository> {
    handler: T,
}

impl<T> PetService<T>
where
    T: PetRepository + Send + Sync + Clone,
{
    pub fn new(handler: T) -> Self {
        Self { handler }
    }
}

impl<T> PetServiceTrait for PetService<T>
where
    T: PetRepository + Send + Sync + Clone,
{
    async fn get_pet_by_id(&self, pet_id: u32) -> Result<Option<Pet>, String> {
        self.handler.find_one(pet_id).await
    }

    async fn get_pets_by_ids(&self, pet_ids: Vec<u32>) -> Result<Vec<Pet>, String> {
        self.handler.find_many(pet_ids).await
    }

    async fn create_pet(&self, pet: Pet) -> Result<Pet, String> {
        self.handler.save_one(pet).await
    }

    async fn create_pets(&self, pets: Vec<Pet>) -> Result<Vec<Pet>, String> {
        self.handler.save_many(pets).await
    }

    async fn delete_pet(&self, pet_id: u32) -> Result<Pet, String> {
        self.handler.delete(pet_id).await
    }

    async fn delete_pets(&self, pet_ids: Vec<u32>) -> Result<Vec<Pet>, String> {
        self.handler.delete_many(pet_ids).await
    }
}
