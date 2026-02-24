use anyhow::{Context, Result};
use axum::{
    Router,
};
use common::SQLConnector;
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
mod config;

use config::Config;

/// Application state shared across all routes
#[derive(Clone)]
pub struct AppState {
    pub auth_service: auth::AuthService<user::UserService<user::UserStorage>>,
    pub user_service: user::UserService<user::UserStorage>,
    pub minio_service: minio::MinioService,
}

impl AppState {
    pub async fn new(config: &Config) -> Result<Self> {
        let db_connector = SQLConnector::connect(&config.database_url)
            .await
            .context("Failed to connect to database")?;
        let user_storage = user::UserStorage::new(db_connector.clone());
        let user_service = user::UserService::new(user_storage);
        let auth_service = auth::AuthService::new(user_service.clone());
        
        let minio_config = minio::MinioConfig {
            endpoint: config.minio_endpoint.clone(),
            access_key: config.minio_access_key.clone(),
            secret_key: config.minio_secret_key.clone(),
            region: "us-east-1".to_string(),
        };
        let minio_client = minio::MinioClient::new(minio_config)?;
        let minio_service = minio::MinioService::new(minio_client);

        Ok(Self {
            auth_service,
            user_service,
            minio_service,
        })
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;
    let state = AppState::new(&config).await?;
    let app = create_router(state);
    let addr = format!("{}:{}", config.host, config.port);
    let listener = TcpListener::bind(&addr).await?;

    println!("Server running at http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

fn create_router(state: AppState) -> Router {
    let auth_presenter = auth::AuthHttpPresenter::new(state.auth_service.clone());
    let user_presenter = user::UserHttpPresenter::new(state.user_service.clone());

    Router::new()
        .merge(auth_presenter.routes())
        .merge(user_presenter.routes())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http())
}
