use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{delete, get, post, put},
};
use common::HttpResult;
use serde::{Deserialize, Serialize};

use crate::{
    CardId, PostgresWishlistStorage, UserId, WishlistItem, WishlistItemId, 
    WishlistItemWithCard, WishlistPriority, WishlistService, WishlistServiceTrait, WishlistStats,
};

type ServiceType = WishlistService<PostgresWishlistStorage>;

#[derive(Debug, Serialize, Deserialize)]
pub struct AddToWishlistRequest {
    pub user_id: UserId,
    pub card_id: CardId,
    pub priority: Option<WishlistPriority>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateWishlistItemRequest {
    pub user_id: UserId,
    pub priority: Option<WishlistPriority>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoveFromWishlistRequest {
    pub user_id: UserId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ApiResponse<T> {
    Success { data: T },
    Error { message: String },
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self::Success { data }
    }

    pub fn error(message: String) -> Self {
        Self::Error { message }
    }
}

#[derive(Clone)]
pub struct WishlistGateway {
    service: ServiceType,
}

impl WishlistGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/wishlist", post(add_to_wishlist))
            .route("/users/{user_id}/wishlist", get(get_user_wishlist))
            .route("/users/{user_id}/wishlist/stats", get(get_wishlist_stats))
            .route("/users/{user_id}/wishlist/search", get(search_wishlist))
            .route("/users/{user_id}/wishlist/priority/{priority}", get(get_by_priority))
            .route("/wishlist/{item_id}", put(update_wishlist_item))
            .route("/wishlist/{item_id}", delete(remove_from_wishlist))
            .route("/users/{user_id}/wishlist/check/{card_id}", get(check_on_wishlist))
            .with_state(self.service)
    }
}

/// POST /wishlist - Add a card to wishlist
async fn add_to_wishlist(
    State(service): State<ServiceType>,
    Json(req): Json<AddToWishlistRequest>,
) -> HttpResult<ApiResponse<WishlistItem>> {
    let result = service
        .add_to_wishlist(req.user_id, req.card_id, req.priority, req.notes)
        .await;

    match result {
        Ok(item) => Ok(Json(ApiResponse::success(item))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/wishlist - Get user's wishlist
async fn get_user_wishlist(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
) -> HttpResult<ApiResponse<Vec<WishlistItemWithCard>>> {
    let result = service.get_wishlist(user_id).await;

    match result {
        Ok(items) => Ok(Json(ApiResponse::success(items))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/wishlist/priority/:priority - Get by priority
async fn get_by_priority(
    State(service): State<ServiceType>,
    Path((user_id, priority)): Path<(UserId, WishlistPriority)>,
) -> HttpResult<ApiResponse<Vec<WishlistItemWithCard>>> {
    let result = service.get_by_priority(user_id, priority).await;

    match result {
        Ok(items) => Ok(Json(ApiResponse::success(items))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// PUT /wishlist/:item_id - Update wishlist item
async fn update_wishlist_item(
    State(service): State<ServiceType>,
    Path(item_id): Path<WishlistItemId>,
    Json(req): Json<UpdateWishlistItemRequest>,
) -> HttpResult<ApiResponse<WishlistItem>> {
    let result = service
        .update_item(item_id, req.user_id, req.priority, req.notes)
        .await;

    match result {
        Ok(item) => Ok(Json(ApiResponse::success(item))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// DELETE /wishlist/:item_id - Remove from wishlist
async fn remove_from_wishlist(
    State(service): State<ServiceType>,
    Path(item_id): Path<WishlistItemId>,
    Json(req): Json<RemoveFromWishlistRequest>,
) -> HttpResult<ApiResponse<()>> {
    let result = service.remove_from_wishlist(item_id, req.user_id).await;

    match result {
        Ok(_) => Ok(Json(ApiResponse::success(()))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/wishlist/check/:card_id - Check if card is on wishlist
async fn check_on_wishlist(
    State(service): State<ServiceType>,
    Path((user_id, card_id)): Path<(UserId, CardId)>,
) -> HttpResult<ApiResponse<bool>> {
    let result = service.is_on_wishlist(user_id, card_id).await;

    match result {
        Ok(is_on) => Ok(Json(ApiResponse::success(is_on))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/wishlist/stats - Get wishlist statistics
async fn get_wishlist_stats(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
) -> HttpResult<ApiResponse<WishlistStats>> {
    let result = service.get_stats(user_id).await;

    match result {
        Ok(stats) => Ok(Json(ApiResponse::success(stats))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}

/// GET /users/:user_id/wishlist/search?q=query - Search wishlist
async fn search_wishlist(
    State(service): State<ServiceType>,
    Path(user_id): Path<UserId>,
    Query(params): Query<SearchQuery>,
) -> HttpResult<ApiResponse<Vec<WishlistItemWithCard>>> {
    let result = service.search_wishlist(user_id, &params.q).await;

    match result {
        Ok(items) => Ok(Json(ApiResponse::success(items))),
        Err(e) => Ok(Json(ApiResponse::error(e))),
    }
}
