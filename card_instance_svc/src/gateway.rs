use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{delete, get, post, put},
    Router,
};
use serde::{Deserialize, Serialize};

use crate::{CardInstance, CardInstanceService};
use card::CardCondition;
use common::{Entity, NamedEntity};

#[derive(Debug, Deserialize)]
struct CreateInstanceRequest {
    card_id: i64,
    owner_id: i64,
    condition: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateConditionRequest {
    condition: String,
}

#[derive(Debug, Serialize)]
struct CardInstanceResponse {
    id: i64,
    card_id: i64,
    card_name: String,
    owner_id: i64,
    owner_name: String,
    condition: String,
}

impl From<&CardInstance> for CardInstanceResponse {
    fn from(instance: &CardInstance) -> Self {
        Self {
            id: instance.id() as i64,
            card_id: instance.card_id() as i64,
            card_name: instance.card().name().to_string(),
            owner_id: instance.owner().id,
            owner_name: instance.owner().name.clone(),
            condition: instance.condition_str().to_string(),
        }
    }
}

pub struct CardInstanceGateway {
    service: CardInstanceService,
}

impl CardInstanceGateway {
    pub fn new(service: CardInstanceService) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/card-instances", post(create_instance))
            .route("/card-instances/{id}", get(get_instance))
            .route("/card-instances/{id}", delete(delete_instance))
            .route("/card-instances/{id}/condition", put(update_condition))
            .route("/users/{user_id}/card-instances", get(get_user_instances))
            .route("/cards/{card_id}/instances", get(get_card_instances))
            .with_state(self.service)
    }
}

async fn create_instance(
    State(service): State<CardInstanceService>,
    Json(req): Json<CreateInstanceRequest>,
) -> impl IntoResponse {
    // Get card and user from database first in real implementation
    // For now, create stub objects
    let condition = if let Some(cond_str) = req.condition {
        match CardCondition::from_str(&cond_str) {
            Ok(c) => c,
            Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
        }
    } else {
        CardCondition::NearMint
    };

    // This is a simplified version - in real implementation, fetch card and user from DB
    let card = card::Card::with_id(
        req.card_id as i32,
        "Placeholder".to_string(),
        String::new(),
        "common".to_string(),
        None,
    );
    let owner = user::User {
        id: req.owner_id,
        name: String::new(),
        email: String::new(),
        hashed_password: String::new(),
    };

    let mut instance = CardInstance::new(card, owner);
    instance.set_condition(condition);

    match service.create_instance(instance).await {
        Ok(created) => {
            let response = CardInstanceResponse::from(&created);
            (StatusCode::CREATED, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn get_instance(
    State(service): State<CardInstanceService>,
    Path(id): Path<u32>,
) -> impl IntoResponse {
    match service.get_instance(id).await {
        Ok(Some(instance)) => {
            let response = CardInstanceResponse::from(&instance);
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Card instance not found" })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn delete_instance(
    State(service): State<CardInstanceService>,
    Path(id): Path<u32>,
) -> impl IntoResponse {
    match service.delete_instance(id).await {
        Ok(instance) => {
            let response = CardInstanceResponse::from(&instance);
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn update_condition(
    State(service): State<CardInstanceService>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateConditionRequest>,
) -> impl IntoResponse {
    let condition = match CardCondition::from_str(&req.condition) {
        Ok(c) => c,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))),
    };

    match service.update_condition(id, condition).await {
        Ok(instance) => {
            let response = CardInstanceResponse::from(&instance);
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn get_user_instances(
    State(service): State<CardInstanceService>,
    Path(user_id): Path<i64>,
) -> impl IntoResponse {
    match service.get_instances_by_owner(user_id).await {
        Ok(instances) => {
            let responses: Vec<CardInstanceResponse> = instances.iter().map(CardInstanceResponse::from).collect();
            (StatusCode::OK, Json(serde_json::json!(responses)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn get_card_instances(
    State(service): State<CardInstanceService>,
    Path(card_id): Path<i64>,
) -> impl IntoResponse {
    match service.get_instances_by_card(card_id).await {
        Ok(instances) => {
            let responses: Vec<CardInstanceResponse> = instances.iter().map(CardInstanceResponse::from).collect();
            (StatusCode::OK, Json(serde_json::json!(responses)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}
