use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{delete, get, post, put},
};
use common::{HttpPresenter, HttpResult};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{CurrencyServiceTrait, GenericCurrency};

#[derive(Debug, Serialize, Deserialize)]
pub struct CurrencyUpsertRequest {
    pub name: String,
    pub code: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum CurrencyResponse {
    Success { currency: Option<GenericCurrency> },
    Error { message: String },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum CurrenciesResponse {
    Success { currencies: Vec<GenericCurrency> },
    Error { message: String },
}

#[derive(Clone)]
pub struct CurrencyHttpPresenter<S: CurrencyServiceTrait> {
    service: Arc<S>,
}

impl<S> CurrencyHttpPresenter<S>
where
    S: CurrencyServiceTrait + Send + Sync + Clone + 'static,
{
    pub fn new(service: S) -> Self {
        Self {
            service: Arc::new(service),
        }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/currencies", post(Self::create_currency))
            .route("/currencies", get(Self::list_currencies))
            .route("/currencies/id/{id}", get(Self::get_currency_by_id))
            .route("/currencies/code/{code}", get(Self::get_currency_by_code))
            .route("/currencies/{id}", put(Self::update_currency))
            .route("/currencies/{id}", delete(Self::delete_currency))
            .with_state(self)
    }

    async fn create_currency(
        State(gateway): State<Self>,
        Json(payload): Json<CurrencyUpsertRequest>,
    ) -> HttpResult<CurrencyResponse> {
        let currency = GenericCurrency::create(payload.name, payload.code);
        let result = gateway.service.create_currency(currency).await.map(Some);
        let response = match result {
            Ok(currency) => CurrencyResponse::Success { currency },
            Err(message) => CurrencyResponse::Error { message },
        };
        Ok(Json(response))
    }

    async fn get_currency_by_id(
        State(gateway): State<Self>,
        Path(id): Path<u32>,
    ) -> HttpResult<CurrencyResponse> {
        let result = gateway.service.get_currency_by_id(id).await;
        let response = match result {
            Ok(currency) => CurrencyResponse::Success { currency },
            Err(message) => CurrencyResponse::Error { message },
        };
        Ok(Json(response))
    }

    async fn get_currency_by_code(
        State(gateway): State<Self>,
        Path(code): Path<String>,
    ) -> HttpResult<CurrencyResponse> {
        let result = gateway.service.get_currency_by_code(&code).await;
        let response = match result {
            Ok(currency) => CurrencyResponse::Success { currency },
            Err(message) => CurrencyResponse::Error { message },
        };
        Ok(Json(response))
    }

    async fn list_currencies(State(gateway): State<Self>) -> HttpResult<CurrenciesResponse> {
        let result = gateway.service.list_currencies().await;
        let response = match result {
            Ok(currencies) => CurrenciesResponse::Success { currencies },
            Err(message) => CurrenciesResponse::Error { message },
        };
        Ok(Json(response))
    }

    async fn update_currency(
        State(gateway): State<Self>,
        Path(id): Path<u32>,
        Json(payload): Json<CurrencyUpsertRequest>,
    ) -> HttpResult<CurrencyResponse> {
        let result = gateway
            .service
            .update_currency(id, payload.name, payload.code)
            .await
            .map(Some);

        let response = match result {
            Ok(currency) => CurrencyResponse::Success { currency },
            Err(message) => CurrencyResponse::Error { message },
        };
        Ok(Json(response))
    }

    async fn delete_currency(
        State(gateway): State<Self>,
        Path(id): Path<u32>,
    ) -> HttpResult<CurrencyResponse> {
        let result = gateway.service.delete_currency(id).await.map(Some);
        let response = match result {
            Ok(currency) => CurrencyResponse::Success { currency },
            Err(message) => CurrencyResponse::Error { message },
        };
        Ok(Json(response))
    }
}

impl<S> HttpPresenter for CurrencyHttpPresenter<S>
where
    S: CurrencyServiceTrait + Send + Sync + Clone + 'static,
{
    fn router(self: Arc<Self>) -> Router {
        self.as_ref().clone().routes()
    }
}
