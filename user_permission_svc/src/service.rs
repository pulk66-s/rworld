use common::Storage;

use crate::{Permission, PermissionAction, PermissionTarget};

pub trait PermissionRepository<T: PermissionTarget, A: PermissionAction>: Storage<Permission<T, A>> {}

impl<R, T, A> PermissionRepository<T, A> for R 
where 
    R: Storage<Permission<T, A>>,
    T: PermissionTarget,
    A: PermissionAction,
{}

pub trait PermissionServiceTrait<T: PermissionTarget, A: PermissionAction>: Send + Sync {
    fn get_by_user_id(
        &self,
        user_id: u32,
    ) -> impl std::future::Future<Output = Result<Option<Permission<T, A>>, String>> + Send;
    fn get_many_by_user_ids(
        &self,
        user_ids: Vec<u32>,
    ) -> impl std::future::Future<Output = Result<Vec<Permission<T, A>>, String>> + Send;
    fn create_permission(
        &self,
        permission: Permission<T, A>,
    ) -> impl std::future::Future<Output = Result<Permission<T, A>, String>> + Send;
    fn create_many_permissions(
        &self,
        permissions: Vec<Permission<T, A>>,
    ) -> impl std::future::Future<Output = Result<Vec<Permission<T, A>>, String>> + Send;
    fn delete_by_user_id(
        &self,
        user_id: u32,
    ) -> impl std::future::Future<Output = Result<Permission<T, A>, String>> + Send;
    fn delete_many_by_user_ids(
        &self,
        user_ids: Vec<u32>,
    ) -> impl std::future::Future<Output = Result<Vec<Permission<T, A>>, String>> + Send;
}

pub struct UserPermissionService<R, T, A> 
where
    R: PermissionRepository<T, A>,
    T: PermissionTarget,
    A: PermissionAction,
{
    handler: R,
    _phantom_target: std::marker::PhantomData<T>,
    _phantom_action: std::marker::PhantomData<A>,
}

impl<R, T, A> Clone for UserPermissionService<R, T, A>
where
    R: PermissionRepository<T, A> + Send + Sync + Clone,
    T: PermissionTarget,
    A: PermissionAction,
{
    fn clone(&self) -> Self {
        Self {
            handler: self.handler.clone(),
            _phantom_target: std::marker::PhantomData,
            _phantom_action: std::marker::PhantomData,
        }
    }
}

impl<R, T, A> UserPermissionService<R, T, A>
where
    R: PermissionRepository<T, A> + Send + Sync + Clone,
    T: PermissionTarget,
    A: PermissionAction,
{
    pub fn new(handler: R) -> Self {
        Self { 
            handler,
            _phantom_target: std::marker::PhantomData,
            _phantom_action: std::marker::PhantomData,
        }
    }
}

impl<R, T, A> PermissionServiceTrait<T, A> for UserPermissionService<R, T, A>
where
    R: PermissionRepository<T, A> + Send + Sync + Clone,
    T: PermissionTarget,
    A: PermissionAction,
{
    async fn get_by_user_id(&self, user_id: u32) -> Result<Option<Permission<T, A>>, String> {
        self.handler.find_one(user_id).await
    }

    async fn get_many_by_user_ids(&self, user_ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String> {
        self.handler.find_many(user_ids).await
    }

    async fn create_permission(&self, permission: Permission<T, A>) -> Result<Permission<T, A>, String> {
        self.handler.save_one(permission).await
    }

    async fn create_many_permissions(
        &self,
        permissions: Vec<Permission<T, A>>,
    ) -> Result<Vec<Permission<T, A>>, String> {
        self.handler.save_many(permissions).await
    }

    async fn delete_by_user_id(&self, user_id: u32) -> Result<Permission<T, A>, String> {
        self.handler.delete(user_id).await
    }

    async fn delete_many_by_user_ids(&self, user_ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String> {
        self.handler.delete_many(user_ids).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DefaultActionPermission, DefaultPermission, DefaultServiceList};
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    // Mock storage for testing
    #[derive(Clone)]
    struct MockStorage<T: PermissionTarget, A: PermissionAction> {
        data: Arc<Mutex<HashMap<u32, Permission<T, A>>>>,
    }

    impl<T: PermissionTarget, A: PermissionAction> MockStorage<T, A> {
        fn new() -> Self {
            Self {
                data: Arc::new(Mutex::new(HashMap::new())),
            }
        }

        fn len(&self) -> usize {
            self.data.lock().unwrap().len()
        }
    }

    impl<T: PermissionTarget + 'static, A: PermissionAction + 'static> common::Storage<Permission<T, A>>
        for MockStorage<T, A>
    {
        async fn delete(&self, id: u32) -> Result<Permission<T, A>, String> {
            self.data
                .lock()
                .unwrap()
                .remove(&id)
                .ok_or_else(|| format!("Permission not found for user_id: {}", id))
        }

        async fn delete_many(&self, ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String> {
            let mut deleted = Vec::new();
            let mut data = self.data.lock().unwrap();
            for id in ids {
                if let Some(perm) = data.remove(&id) {
                    deleted.push(perm);
                }
            }
            Ok(deleted)
        }

        async fn find_many(&self, ids: Vec<u32>) -> Result<Vec<Permission<T, A>>, String> {
            let data = self.data.lock().unwrap();
            Ok(ids
                .iter()
                .filter_map(|id| data.get(id).cloned())
                .collect())
        }

        async fn find_one(&self, id: u32) -> Result<Option<Permission<T, A>>, String> {
            Ok(self.data.lock().unwrap().get(&id).cloned())
        }

        async fn save_many(&self, data: Vec<Permission<T, A>>) -> Result<Vec<Permission<T, A>>, String> {
            let mut storage = self.data.lock().unwrap();
            let mut saved = Vec::new();
            for perm in data {
                let user_id = perm.user().id as u32;
                storage.insert(user_id, perm.clone());
                saved.push(perm);
            }
            Ok(saved)
        }

        async fn save_one(&self, data: Permission<T, A>) -> Result<Permission<T, A>, String> {
            let user_id = data.user().id as u32;
            self.data.lock().unwrap().insert(user_id, data.clone());
            Ok(data)
        }
    }

    fn create_test_user(id: i64) -> user::User {
        user::User {
            id,
            name: format!("User{}", id),
            email: format!("user{}@example.com", id),
            hashed_password: "hashed_password".to_string(),
        }
    }

    #[tokio::test]
    async fn test_service_create_permission() {
        let storage = MockStorage::new();
        let service = UserPermissionService::new(storage.clone());

        let user = create_test_user(1);
        let permission = DefaultPermission::new(
            user,
            DefaultServiceList::Item,
            DefaultActionPermission::Create,
        );

        let result = service.create_permission(permission).await;
        assert!(result.is_ok());
        assert_eq!(storage.len(), 1);
    }

    #[tokio::test]
    async fn test_service_get_by_user_id() {
        let storage = MockStorage::new();
        let service = UserPermissionService::new(storage.clone());

        let user = create_test_user(42);
        let permission = DefaultPermission::new(
            user.clone(),
            DefaultServiceList::Card,
            DefaultActionPermission::Read,
        );

        service.create_permission(permission).await.unwrap();

        let result = service.get_by_user_id(42).await;
        assert!(result.is_ok());
        
        let found = result.unwrap();
        assert!(found.is_some());
        
        let perm = found.unwrap();
        assert_eq!(perm.user().id, 42);
        assert_eq!(perm.target().as_str(), "card");
        assert_eq!(perm.action().as_str(), "read");
    }

    #[tokio::test]
    async fn test_service_get_by_user_id_not_found() {
        let storage = MockStorage::<DefaultServiceList, DefaultActionPermission>::new();
        let service = UserPermissionService::new(storage);

        let result = service.get_by_user_id(999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[tokio::test]
    async fn test_service_create_many_permissions() {
        let storage = MockStorage::new();
        let service = UserPermissionService::new(storage.clone());

        let permissions = vec![
            DefaultPermission::new(
                create_test_user(1),
                DefaultServiceList::Item,
                DefaultActionPermission::Create,
            ),
            DefaultPermission::new(
                create_test_user(2),
                DefaultServiceList::Card,
                DefaultActionPermission::Read,
            ),
            DefaultPermission::new(
                create_test_user(3),
                DefaultServiceList::User,
                DefaultActionPermission::Update,
            ),
        ];

        let result = service.create_many_permissions(permissions).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 3);
        assert_eq!(storage.len(), 3);
    }

    #[tokio::test]
    async fn test_service_get_many_by_user_ids() {
        let storage = MockStorage::new();
        let service = UserPermissionService::new(storage.clone());

        let permissions = vec![
            DefaultPermission::new(
                create_test_user(10),
                DefaultServiceList::Item,
                DefaultActionPermission::Create,
            ),
            DefaultPermission::new(
                create_test_user(20),
                DefaultServiceList::Card,
                DefaultActionPermission::Read,
            ),
            DefaultPermission::new(
                create_test_user(30),
                DefaultServiceList::User,
                DefaultActionPermission::Delete,
            ),
        ];

        service.create_many_permissions(permissions).await.unwrap();

        let result = service.get_many_by_user_ids(vec![10, 20, 30]).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 3);

        // Test partial match
        let result = service.get_many_by_user_ids(vec![10, 999]).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn test_service_delete_by_user_id() {
        let storage = MockStorage::new();
        let service = UserPermissionService::new(storage.clone());

        let user = create_test_user(5);
        let permission = DefaultPermission::new(
            user,
            DefaultServiceList::Item,
            DefaultActionPermission::Delete,
        );

        service.create_permission(permission).await.unwrap();
        assert_eq!(storage.len(), 1);

        let result = service.delete_by_user_id(5).await;
        assert!(result.is_ok());
        assert_eq!(storage.len(), 0);

        let deleted = result.unwrap();
        assert_eq!(deleted.user().id, 5);
    }

    #[tokio::test]
    async fn test_service_delete_by_user_id_not_found() {
        let storage = MockStorage::<DefaultServiceList, DefaultActionPermission>::new();
        let service = UserPermissionService::new(storage);

        let result = service.delete_by_user_id(999).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not found"));
    }

    #[tokio::test]
    async fn test_service_delete_many_by_user_ids() {
        let storage = MockStorage::new();
        let service = UserPermissionService::new(storage.clone());

        let permissions = vec![
            DefaultPermission::new(
                create_test_user(1),
                DefaultServiceList::Item,
                DefaultActionPermission::Create,
            ),
            DefaultPermission::new(
                create_test_user(2),
                DefaultServiceList::Card,
                DefaultActionPermission::Read,
            ),
            DefaultPermission::new(
                create_test_user(3),
                DefaultServiceList::User,
                DefaultActionPermission::Update,
            ),
        ];

        service.create_many_permissions(permissions).await.unwrap();
        assert_eq!(storage.len(), 3);

        let result = service.delete_many_by_user_ids(vec![1, 2]).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
        assert_eq!(storage.len(), 1);
    }

    // Test with custom types
    #[derive(Debug, Clone)]
    enum FileAction {
        Upload,
        Download,
    }

    impl PermissionAction for FileAction {
        fn as_str(&self) -> &str {
            match self {
                FileAction::Upload => "upload",
                FileAction::Download => "download",
            }
        }

        fn from_str(value: &str) -> Result<Self, String> {
            match value {
                "upload" => Ok(FileAction::Upload),
                "download" => Ok(FileAction::Download),
                other => Err(format!("Invalid file action: {}", other)),
            }
        }
    }

    #[derive(Debug, Clone)]
    enum FileType {
        Document,
        Image,
    }

    impl PermissionTarget for FileType {
        fn as_str(&self) -> &str {
            match self {
                FileType::Document => "document",
                FileType::Image => "image",
            }
        }

        fn from_str(value: &str) -> Result<Self, String> {
            match value {
                "document" => Ok(FileType::Document),
                "image" => Ok(FileType::Image),
                other => Err(format!("Invalid file type: {}", other)),
            }
        }
    }

    #[tokio::test]
    async fn test_service_with_custom_types() {
        let storage = MockStorage::<FileType, FileAction>::new();
        let service = UserPermissionService::new(storage.clone());

        let user = create_test_user(100);
        let permission = Permission::new(
            user,
            FileType::Document,
            FileAction::Upload,
        );

        let result = service.create_permission(permission).await;
        assert!(result.is_ok());

        let found = service.get_by_user_id(100).await.unwrap().unwrap();
        assert_eq!(found.target().as_str(), "document");
        assert_eq!(found.action().as_str(), "upload");
    }

    #[test]
    fn test_service_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<UserPermissionService<
            MockStorage<DefaultServiceList, DefaultActionPermission>,
            DefaultServiceList,
            DefaultActionPermission,
        >>();
    }
}
