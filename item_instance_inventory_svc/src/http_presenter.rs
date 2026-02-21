use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use inventory::InventoryStorage;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Serialize, Deserialize)]
pub struct QuantityPayload {
    pub quantity: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum InventoryResponse {
    Success { quantity: u32 },
    Error { message: String },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum InventoryItemsResponse {
    Success { items: Vec<InventoryItemQuantity> },
    Error { message: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryItemQuantity {
    pub item_id: u32,
    pub quantity: u32,
}

#[derive(Clone)]
pub struct ItemInventoryHttpPresenter<S: InventoryStorage> {
    service: Arc<S>,
}

impl<S> ItemInventoryHttpPresenter<S>
where
    S: InventoryStorage + Send + Sync + Clone + 'static,
{
    pub fn new(service: S) -> Self {
        Self {
            service: Arc::new(service),
        }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route(
                "/inventories/{inventory_id}/items/{item_id}/add",
                post(Self::add_item),
            )
            .route(
                "/inventories/{inventory_id}/items/{item_id}/remove",
                post(Self::remove_item),
            )
            .route(
                "/inventories/{inventory_id}/items/{item_id}",
                get(Self::get_item_quantity),
            )
            .route("/inventories/{inventory_id}/items", get(Self::list_items))
            .with_state(self)
    }

    async fn add_item(
        State(gateway): State<Self>,
        Path((inventory_id, item_id)): Path<(u32, u32)>,
        Json(payload): Json<QuantityPayload>,
    ) -> Json<InventoryResponse> {
        let result = gateway
            .service
            .add_item_quantity(inventory_id, item_id, payload.quantity)
            .await;

        Json(match result {
            Ok(quantity) => InventoryResponse::Success { quantity },
            Err(message) => InventoryResponse::Error { message },
        })
    }

    async fn remove_item(
        State(gateway): State<Self>,
        Path((inventory_id, item_id)): Path<(u32, u32)>,
        Json(payload): Json<QuantityPayload>,
    ) -> Json<InventoryResponse> {
        let result = gateway
            .service
            .remove_item_quantity(inventory_id, item_id, payload.quantity)
            .await;

        Json(match result {
            Ok(quantity) => InventoryResponse::Success { quantity },
            Err(message) => InventoryResponse::Error { message },
        })
    }

    async fn get_item_quantity(
        State(gateway): State<Self>,
        Path((inventory_id, item_id)): Path<(u32, u32)>,
    ) -> Json<InventoryResponse> {
        let result = gateway
            .service
            .get_item_quantity(inventory_id, item_id)
            .await;

        Json(match result {
            Ok(quantity) => InventoryResponse::Success { quantity },
            Err(message) => InventoryResponse::Error { message },
        })
    }

    async fn list_items(
        State(gateway): State<Self>,
        Path(inventory_id): Path<u32>,
    ) -> Json<InventoryItemsResponse> {
        let result = gateway.service.list_items(inventory_id).await;

        Json(match result {
            Ok(items) => InventoryItemsResponse::Success {
                items: items
                    .into_iter()
                    .map(|(item_id, quantity)| InventoryItemQuantity { item_id, quantity })
                    .collect(),
            },
            Err(message) => InventoryItemsResponse::Error { message },
        })
    }
}
