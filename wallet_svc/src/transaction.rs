use chrono::{DateTime, Utc};
use common::Entity;
use history::Document;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Transaction {
    pub id: i64,
    pub wallet_id: i64,
    pub transaction_type: String,
    pub amount: i64,
    pub currency: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl Entity for Transaction {
    fn id(&self) -> u32 {
        self.id as u32
    }
}

impl Document for Transaction {
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}
