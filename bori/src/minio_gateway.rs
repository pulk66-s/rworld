use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Json, Response},
    routing::{delete, get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::minio_service::MinioService;

#[derive(Debug, Serialize)]
struct UploadResponse {
    url: String,
    file_name: String,
    message: String,
}

#[derive(Debug, Serialize)]
struct ListResponse {
    files: Vec<String>,
    count: usize,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    prefix: Option<String>,
}

pub struct MinioGateway {
    service: MinioService,
}

impl MinioGateway {
    pub fn new(service: MinioService) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/images/upload", post(upload_image))
            .route("/images/list", get(list_images))
            .route("/images/{file_name}", get(get_image))
            .route("/images/{file_name}", delete(delete_image))
            .with_state(self.service)
    }
}

async fn upload_image(
    State(service): State<MinioService>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_data: Option<Vec<u8>> = None;
    let mut original_filename: Option<String> = None;
    let mut content_type = "application/octet-stream".to_string();

    // Process multipart form data
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        
        if name == "file" || name == "image" {
            original_filename = field.file_name().map(|s: &str| s.to_string());
            if let Some(ct) = field.content_type() {
                content_type = ct.to_string();
            }
            
            match field.bytes().await {
                Ok(bytes) => {
                    file_data = Some(bytes.to_vec());
                }
                Err(e) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({ "error": format!("Failed to read file: {}", e) })),
                    );
                }
            }
        }
    }

    let data = match file_data {
        Some(d) => d,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "No file provided" })),
            );
        }
    };

    // Generate unique filename
    let extension = original_filename
        .as_ref()
        .and_then(|name| name.split('.').last())
        .unwrap_or("bin");
    
    let file_name = format!("{}.{}", Uuid::new_v4(), extension);

    match service.upload_image(&file_name, data, &content_type).await {
        Ok(url) => {
            let response = UploadResponse {
                url: url.clone(),
                file_name: file_name.clone(),
                message: "Image uploaded successfully".to_string(),
            };
            (StatusCode::CREATED, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn get_image(
    State(service): State<MinioService>,
    Path(file_name): Path<String>,
) -> Response {
    match service.get_image(&file_name).await {
        Ok(data) => {
            // Determine content type based on extension
            let content_type = match file_name.split('.').last() {
                Some("jpg") | Some("jpeg") => "image/jpeg",
                Some("png") => "image/png",
                Some("gif") => "image/gif",
                Some("webp") => "image/webp",
                Some("svg") => "image/svg+xml",
                _ => "application/octet-stream",
            };

            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, content_type)
                .body(data.into())
                .unwrap()
        }
        Err(e) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "application/json")
            .body(format!("{{\"error\": \"{}\"}}", e).into())
            .unwrap(),
    }
}

async fn delete_image(
    State(service): State<MinioService>,
    Path(file_name): Path<String>,
) -> impl IntoResponse {
    match service.delete_image(&file_name).await {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({ "message": "Image deleted successfully" })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}

async fn list_images(
    State(service): State<MinioService>,
    Query(params): Query<ListQuery>,
) -> impl IntoResponse {
    match service.list_images(params.prefix.as_deref()).await {
        Ok(files) => {
            let count = files.len();
            let response = ListResponse { files, count };
            (StatusCode::OK, Json(serde_json::json!(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        ),
    }
}
