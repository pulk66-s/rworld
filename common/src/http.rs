use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use std::{fmt::Display, sync::Arc};
use tokio::net::TcpListener;

pub trait HttpPresenter: Send + Sync + 'static {
    fn router(self: Arc<Self>) -> Router;
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub message: String,
}

#[derive(Debug)]
pub struct HttpError {
    status: StatusCode,
    message: String,
}

impl HttpError {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        (self.status, Json(ErrorBody { message: self.message })).into_response()
    }
}

pub type HttpResult<T> = Result<Json<T>, HttpError>;

pub fn map_service_error<E: Display>(error: E) -> HttpError {
    HttpError::internal(error.to_string())
}

pub async fn start_http_server(router: Router, address: String) -> Result<(), String> {
    let listener = TcpListener::bind(&address)
        .await
        .map_err(|e| format!("Failed to bind HTTP server to {}: {}", address, e))?;

    println!("HTTP Gateway listening on: {}", address);

    axum::serve(listener, router)
        .await
        .map_err(|e| format!("HTTP server error: {}", e))
}
