use common::Storage;
use std::future::Future;

use crate::User;

pub trait UserLookupStorage: Send + Sync {
    fn find_by_name(&self, user_name: &str) -> impl Future<Output = Result<Option<User>, String>> + Send;
    fn find_by_email(&self, user_email: &str) -> impl Future<Output = Result<Option<User>, String>> + Send;
}

pub trait UserRepository: Storage<User> + UserLookupStorage {}

impl<T> UserRepository for T where T: Storage<User> + UserLookupStorage {}

pub trait UserServiceTrait: Send + Sync {
    fn get_user_by_id(&self, user_id: u32) -> impl Future<Output = Result<Option<User>, String>> + Send;
    fn get_user_by_name(&self, user_name: &str) -> impl Future<Output = Result<Option<User>, String>> + Send;
    fn get_user_by_email(&self, user_email: &str) -> impl Future<Output = Result<Option<User>, String>> + Send;
    fn create_user(&self, user: User) -> impl Future<Output = Result<User, String>> + Send;
}

#[derive(Clone)]
pub struct UserService<T: UserRepository> {
    handler: T,
}

impl<UserStorage> UserService<UserStorage>
where
    UserStorage: UserRepository + Send + Sync + Clone,
{
    pub fn new(handler: UserStorage) -> Self {
        Self { handler }
    }
}

impl<UserStorage> UserServiceTrait for UserService<UserStorage>
where
    UserStorage: UserRepository + Send + Sync + Clone,
{
    async fn get_user_by_id(&self, user_id: u32) -> Result<Option<User>, String> {
        self.handler.find_one(user_id).await
    }

    async fn get_user_by_name(&self, user_name: &str) -> Result<Option<User>, String> {
        self.handler.find_by_name(user_name).await
    }

    async fn get_user_by_email(&self, user_email: &str) -> Result<Option<User>, String> {
        self.handler.find_by_email(user_email).await
    }

    async fn create_user(&self, user: User) -> Result<User, String> {
        self.handler.save_one(user).await
    }
}
