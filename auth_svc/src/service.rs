use bcrypt::{DEFAULT_COST, hash, verify};
use user::{User, UserServiceTrait};

use std::future::Future;

pub trait AuthServiceTrait: Send + Sync {
    fn login(
        &self,
        email: &str,
        password: &str,
    ) -> impl Future<Output = Result<User, String>> + Send;
    fn register(
        &self,
        name: &str,
        email: &str,
        password: &str,
    ) -> impl Future<Output = Result<User, String>> + Send;
}

#[derive(Clone)]
pub struct AuthService<T: UserServiceTrait> {
    user_service: T,
}

impl<UserService> AuthService<UserService>
where
    UserService: UserServiceTrait + Send + Sync + Clone,
{
    pub fn new(user_service: UserService) -> Self {
        Self { user_service }
    }
}

impl<UserService> AuthServiceTrait for AuthService<UserService>
where
    UserService: UserServiceTrait + Send + Sync + Clone,
{
    async fn login(&self, email: &str, password: &str) -> Result<User, String> {
        let user = self
            .user_service
            .get_user_by_email(email)
            .await?
            .ok_or_else(|| "Invalid credentials".to_string())?;

        match verify(password, &user.hashed_password).map_err(|e| e.to_string()) {
            Ok(true) => Ok(user),
            Ok(false) => Err("Invalid credentials".to_string()),
            Err(e) => Err(e.to_string()),
        }
    }

    async fn register(&self, name: &str, email: &str, password: &str) -> Result<User, String> {
        // Check if user already exists
        if self.user_service.get_user_by_email(email).await?.is_some() {
            return Err("User with this email already exists".to_string());
        }
        
        let hashed_password = hash(password, DEFAULT_COST).map_err(|e| e.to_string())?;
        let new_user = User::new(name.to_string(), email.to_string(), hashed_password);

        self.user_service.create_user(new_user).await
    }
}
