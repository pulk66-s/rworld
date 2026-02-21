use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RegisterPayload {
	pub name: String,
	pub email: String,
	pub password: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoginPayload {
	pub email: String,
	pub password: String,
}
