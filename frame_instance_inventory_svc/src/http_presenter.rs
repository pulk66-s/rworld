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
pub enum InventoryFramesResponse {
    Success { frames: Vec<InventoryFrameQuantity> },
    Error { message: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryFrameQuantity {
    pub frame_id: u32,
    pub quantity: u32,
}

#[derive(Clone)]
pub struct FrameInventoryHttpPresenter<S: InventoryStorage> {
    service: Arc<S>,
}

impl<S> FrameInventoryHttpPresenter<S>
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
                "/inventories/{inventory_id}/frames/{frame_id}/add",
                post(Self::add_frame),
            )
            .route(
                "/inventories/{inventory_id}/frames/{frame_id}/remove",
                post(Self::remove_frame),
            )
            .route(
                "/inventories/{inventory_id}/frames/{frame_id}",
                get(Self::get_frame_quantity),
            )
            .route("/inventories/{inventory_id}/frames", get(Self::list_frames))
            .with_state(self)
    }

    async fn add_frame(
        State(gateway): State<Self>,
        Path((inventory_id, frame_id)): Path<(u32, u32)>,
        Json(payload): Json<QuantityPayload>,
    ) -> Json<InventoryResponse> {
        let result = gateway
            .service
            .add_item_quantity(inventory_id, frame_id, payload.quantity)
            .await;

        Json(match result {
            Ok(quantity) => InventoryResponse::Success { quantity },
            Err(message) => InventoryResponse::Error { message },
        })
    }

    async fn remove_frame(
        State(gateway): State<Self>,
        Path((inventory_id, frame_id)): Path<(u32, u32)>,
        Json(payload): Json<QuantityPayload>,
    ) -> Json<InventoryResponse> {
        let result = gateway
            .service
            .remove_item_quantity(inventory_id, frame_id, payload.quantity)
            .await;

        Json(match result {
            Ok(quantity) => InventoryResponse::Success { quantity },
            Err(message) => InventoryResponse::Error { message },
        })
    }

    async fn get_frame_quantity(
        State(gateway): State<Self>,
        Path((inventory_id, frame_id)): Path<(u32, u32)>,
    ) -> Json<InventoryResponse> {
        let result = gateway
            .service
            .get_item_quantity(inventory_id, frame_id)
            .await;

        Json(match result {
            Ok(quantity) => InventoryResponse::Success { quantity },
            Err(message) => InventoryResponse::Error { message },
        })
    }

    async fn list_frames(
        State(gateway): State<Self>,
        Path(inventory_id): Path<u32>,
    ) -> Json<InventoryFramesResponse> {
        let result = gateway.service.list_items(inventory_id).await;

        Json(match result {
            Ok(frames) => InventoryFramesResponse::Success {
                frames: frames
                    .into_iter()
                    .map(|(frame_id, quantity)| InventoryFrameQuantity { frame_id, quantity })
                    .collect(),
            },
            Err(message) => InventoryFramesResponse::Error { message },
        })
    }
}
