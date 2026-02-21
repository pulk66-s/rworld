use serde::{Deserialize, Serialize};

pub type HashedPassword = String;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub hashed_password: HashedPassword,
}

impl User {
    pub fn new(name: String, email: String, hashed_password: HashedPassword) -> Self {
        User {
            id: 0,
            name,
            email,
            hashed_password,
        }
    }
}
