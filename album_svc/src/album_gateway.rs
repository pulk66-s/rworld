use axum::{
    Json, Router,
    extract::{Path, State, Query},
    routing::{get, post, put, delete},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use common::{HttpResult, map_service_error};
use serde::{Deserialize, Serialize};

use crate::{
    Album, AlbumCard, AlbumRenderer, AlbumRenderOptions, AlbumService, AlbumServiceTrait,
    AlbumWithCards, CreateAlbumRequest, AddCardToAlbumRequest, PostgresAlbumStorage,
};

type ServiceType = AlbumService<PostgresAlbumStorage>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum AlbumApiResponse<T> {
    Success { data: T },
    Error { message: String },
}

impl<T> AlbumApiResponse<T> {
    pub fn from_result(result: Result<T, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(data) => Self::Success { data },
            Err(message) => Self::Error { message },
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateAlbumRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub max_slots: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct RenderQuery {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub cards_per_row: Option<u32>,
    pub show_empty_slots: Option<bool>,
    pub background_color: Option<String>,
}

#[derive(Clone)]
pub struct AlbumGateway {
    service: ServiceType,
}

impl AlbumGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/albums/{user_id}", get(Self::get_user_albums))
            .route("/albums/{user_id}", post(Self::create_album))
            .route("/albums/{user_id}/{album_id}", get(Self::get_album))
            .route("/albums/{user_id}/{album_id}", put(Self::update_album))
            .route("/albums/{user_id}/{album_id}", delete(Self::delete_album))
            .route("/albums/{user_id}/{album_id}/cards", post(Self::add_card))
            .route("/albums/{user_id}/{album_id}/cards/{slot_position}", delete(Self::remove_card))
            .route("/albums/{user_id}/{album_id}/render", get(Self::render_album))
            .with_state(self)
    }

    async fn create_album(
        State(gateway): State<Self>,
        Path(user_id): Path<i64>,
        Json(payload): Json<CreateAlbumRequest>,
    ) -> HttpResult<AlbumApiResponse<Album>> {
        let result = gateway.service
            .create_album(user_id, payload.name, payload.description, payload.max_slots)
            .await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_album(
        State(gateway): State<Self>,
        Path((_user_id, album_id)): Path<(i64, i64)>,
    ) -> HttpResult<AlbumApiResponse<AlbumWithCards>> {
        let result = gateway.service.get_album(album_id).await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_user_albums(
        State(gateway): State<Self>,
        Path(user_id): Path<i64>,
    ) -> HttpResult<AlbumApiResponse<Vec<Album>>> {
        let result = gateway.service.get_user_albums(user_id).await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn update_album(
        State(gateway): State<Self>,
        Path((user_id, album_id)): Path<(i64, i64)>,
        Json(payload): Json<UpdateAlbumRequest>,
    ) -> HttpResult<AlbumApiResponse<Album>> {
        let result = gateway.service
            .update_album(user_id, album_id, payload.name, payload.description, payload.max_slots)
            .await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn delete_album(
        State(gateway): State<Self>,
        Path((user_id, album_id)): Path<(i64, i64)>,
    ) -> HttpResult<AlbumApiResponse<()>> {
        let result = gateway.service.delete_album(user_id, album_id).await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn add_card(
        State(gateway): State<Self>,
        Path((user_id, album_id)): Path<(i64, i64)>,
        Json(payload): Json<AddCardToAlbumRequest>,
    ) -> HttpResult<AlbumApiResponse<AlbumCard>> {
        let result = gateway.service
            .add_card_to_album(user_id, album_id, payload.card_id, payload.slot_position)
            .await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn remove_card(
        State(gateway): State<Self>,
        Path((user_id, album_id, slot_position)): Path<(i64, i64, i32)>,
    ) -> HttpResult<AlbumApiResponse<()>> {
        let result = gateway.service
            .remove_card_from_album(user_id, album_id, slot_position)
            .await;
        let response = AlbumApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn render_album(
        State(gateway): State<Self>,
        Path((_user_id, album_id)): Path<(i64, i64)>,
        Query(query): Query<RenderQuery>,
    ) -> Result<Response, common::HttpError> {
        // Get the album with cards
        let album = gateway.service.get_album(album_id).await
            .map_err(common::map_service_error)?;

        // Build render options
        let options = AlbumRenderOptions {
            width: query.width.unwrap_or(1200),
            height: query.height.unwrap_or(800),
            cards_per_row: query.cards_per_row.unwrap_or(4),
            show_empty_slots: query.show_empty_slots.unwrap_or(true),
            background_color: query.background_color.or_else(|| Some("#2c3e50".to_string())),
        };

        // Render the album
        let image_data = AlbumRenderer::render_album(&album, &options)
            .map_err(common::map_service_error)?;

        // Return as PNG image
        Ok((
            StatusCode::OK,
            [(header::CONTENT_TYPE, "image/png")],
            image_data,
        ).into_response())
    }
}
