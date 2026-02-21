use common::Storage;

use crate::Permission;

pub trait PermissionRepository: Storage<Permission> {}

impl<T> PermissionRepository for T where T: Storage<Permission> {}

pub trait PermissionServiceTrait: Send + Sync {
    fn get_by_user_id(
        &self,
        user_id: u32,
    ) -> impl std::future::Future<Output = Result<Option<Permission>, String>> + Send;
    fn get_many_by_user_ids(
        &self,
        user_ids: Vec<u32>,
    ) -> impl std::future::Future<Output = Result<Vec<Permission>, String>> + Send;
    fn create_permission(
        &self,
        permission: Permission,
    ) -> impl std::future::Future<Output = Result<Permission, String>> + Send;
    fn create_many_permissions(
        &self,
        permissions: Vec<Permission>,
    ) -> impl std::future::Future<Output = Result<Vec<Permission>, String>> + Send;
    fn delete_by_user_id(
        &self,
        user_id: u32,
    ) -> impl std::future::Future<Output = Result<Permission, String>> + Send;
    fn delete_many_by_user_ids(
        &self,
        user_ids: Vec<u32>,
    ) -> impl std::future::Future<Output = Result<Vec<Permission>, String>> + Send;
}

pub struct UserPermissionService<T: PermissionRepository> {
    handler: T,
}

impl<T> UserPermissionService<T>
where
    T: PermissionRepository + Send + Sync + Clone,
{
    pub fn new(handler: T) -> Self {
        Self { handler }
    }
}

impl<T> PermissionServiceTrait for UserPermissionService<T>
where
    T: PermissionRepository + Send + Sync + Clone,
{
    async fn get_by_user_id(&self, user_id: u32) -> Result<Option<Permission>, String> {
        self.handler.find_one(user_id).await
    }

    async fn get_many_by_user_ids(&self, user_ids: Vec<u32>) -> Result<Vec<Permission>, String> {
        self.handler.find_many(user_ids).await
    }

    async fn create_permission(&self, permission: Permission) -> Result<Permission, String> {
        self.handler.save_one(permission).await
    }

    async fn create_many_permissions(
        &self,
        permissions: Vec<Permission>,
    ) -> Result<Vec<Permission>, String> {
        self.handler.save_many(permissions).await
    }

    async fn delete_by_user_id(&self, user_id: u32) -> Result<Permission, String> {
        self.handler.delete(user_id).await
    }

    async fn delete_many_by_user_ids(&self, user_ids: Vec<u32>) -> Result<Vec<Permission>, String> {
        self.handler.delete_many(user_ids).await
    }
}
