use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use common::{NamedEntity, Storage};
use serde::{Deserialize, Serialize};

use crate::{Card, CardRarity, CardStorage};

#[derive(Clone)]
pub struct CardGateway {
    storage: CardStorage,
}

impl CardGateway {
    pub fn new(storage: CardStorage) -> Self {
        Self { storage }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/cards", post(create_card))
            .route("/cards", get(list_cards))
            .route("/cards/{id}", get(get_card))
            .route("/cards/name/{name}", get(get_card_by_name))
            .route("/cards/{id}", put(update_card))
            .route("/cards/{id}", delete(delete_card))
            .with_state(self)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateCardRequest {
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub image_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateCardRequest {
    pub description: Option<String>,
    pub rarity: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CardResponse {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub rarity: String,
    pub image_url: Option<String>,
}

impl From<Card> for CardResponse {
    fn from(card: Card) -> Self {
        Self {
            id: card.card_id(),
            name: card.name().clone(),
            description: card.description().to_string(),
            rarity: card.rarity_str().to_string(),
            image_url: card.image_url().cloned(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, Json(self)).into_response()
    }
}

async fn create_card(
    State(gateway): State<CardGateway>,
    Json(req): Json<CreateCardRequest>,
) -> Result<Json<CardResponse>, ErrorResponse> {
    let rarity = CardRarity::from_str(&req.rarity)
        .map_err(|e| ErrorResponse { error: e })?;

    let card = Card::new(req.name, req.description, rarity, req.image_url);

    let saved = gateway
        .storage
        .save_one(card)
        .await
        .map_err(|e| ErrorResponse { error: e })?;

    Ok(Json(saved.into()))
}

async fn list_cards(
    State(gateway): State<CardGateway>,
) -> Result<Json<Vec<CardResponse>>, ErrorResponse> {
    let cards = gateway
        .storage
        .find_all()
        .await
        .map_err(|e| ErrorResponse { error: e })?;

    let responses: Vec<CardResponse> = cards.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

async fn get_card(
    State(gateway): State<CardGateway>,
    Path(id): Path<u32>,
) -> Result<Json<CardResponse>, ErrorResponse> {
    let card = gateway
        .storage
        .find_one(id)
        .await
        .map_err(|e| ErrorResponse { error: e })?
        .ok_or_else(|| ErrorResponse {
            error: format!("Card with id {} not found", id),
        })?;

    Ok(Json(card.into()))
}

async fn get_card_by_name(
    State(gateway): State<CardGateway>,
    Path(name): Path<String>,
) -> Result<Json<CardResponse>, ErrorResponse> {
    let card = gateway
        .storage
        .find_one_by_name(&name)
        .await
        .map_err(|e| ErrorResponse { error: e })?
        .ok_or_else(|| ErrorResponse {
            error: format!("Card with name '{}' not found", name),
        })?;

    Ok(Json(card.into()))
}

async fn update_card(
    State(gateway): State<CardGateway>,
    Path(id): Path<u32>,
    Json(req): Json<UpdateCardRequest>,
) -> Result<Json<CardResponse>, ErrorResponse> {
    let mut card = gateway
        .storage
        .find_one(id)
        .await
        .map_err(|e| ErrorResponse { error: e })?
        .ok_or_else(|| ErrorResponse {
            error: format!("Card with id {} not found", id),
        })?;

    // Update fields if provided
    if let Some(description) = req.description {
        card.set_description(description);
    }

    if let Some(rarity_str) = req.rarity {
        let rarity = CardRarity::from_str(&rarity_str)
            .map_err(|e| ErrorResponse { error: e })?;
        card.set_rarity(rarity);
    }

    if req.image_url.is_some() {
        card.set_image_url(req.image_url);
    }

    // Save updated card
    let updated = gateway
        .storage
        .update_one(card)
        .await
        .map_err(|e| ErrorResponse { error: e })?;

    Ok(Json(updated.into()))
}

async fn delete_card(
    State(gateway): State<CardGateway>,
    Path(id): Path<u32>,
) -> Result<StatusCode, ErrorResponse> {
    let _deleted = gateway
        .storage
        .delete(id)
        .await
        .map_err(|e| ErrorResponse { error: e })?;

    Ok(StatusCode::NO_CONTENT)
}
