use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use common::{HttpResult, map_service_error};
use serde::{Deserialize, Serialize};

use crate::{
    Auction, AuctionId, AuctionService, AuctionServiceTrait, AuctionSummary, AuctionWithBids,
    Bid, CardInstanceId, PostgresAuctionStorage, Price, UserId,
};

type ServiceType = AuctionService<PostgresAuctionStorage>;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAuctionRequest {
    pub seller_id: UserId,
    pub card_instance_id: CardInstanceId,
    pub starting_price: Price,
    pub buyout_price: Option<Price>,
    pub duration_hours: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlaceBidRequest {
    pub bidder_id: UserId,
    pub amount: Price,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CancelAuctionRequest {
    pub user_id: UserId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    20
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

    pub fn from_result(result: Result<T, String>) -> Result<Self, String> {
        Ok(match result {
            Ok(data) => Self::success(data),
            Err(message) => Self::error(message),
        })
    }
}

#[derive(Clone)]
pub struct AuctionGateway {
    service: ServiceType,
}

impl AuctionGateway {
    pub fn new(service: ServiceType) -> Self {
        Self { service }
    }

    pub fn routes(self) -> Router {
        Router::new()
            .route("/auctions", post(Self::create_auction))
            .route("/auctions", get(Self::get_active_auctions))
            .route("/auctions/{auction_id}", get(Self::get_auction))
            .route("/auctions/{auction_id}/bids", post(Self::place_bid))
            .route("/auctions/{auction_id}/cancel", post(Self::cancel_auction))
            .route("/auctions/seller/{seller_id}", get(Self::get_seller_auctions))
            .route("/auctions/bidder/{bidder_id}", get(Self::get_bidder_auctions))
            .route("/auctions/process-expired", post(Self::process_expired))
            .with_state(self)
    }

    async fn create_auction(
        State(gateway): State<Self>,
        Json(payload): Json<CreateAuctionRequest>,
    ) -> HttpResult<ApiResponse<Auction>> {
        let result = gateway
            .service
            .create_auction(
                payload.seller_id,
                payload.card_instance_id,
                payload.starting_price,
                payload.buyout_price,
                payload.duration_hours,
            )
            .await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_auction(
        State(gateway): State<Self>,
        Path(auction_id): Path<AuctionId>,
    ) -> HttpResult<ApiResponse<AuctionWithBids>> {
        let result = gateway.service.get_auction_with_bids(auction_id).await;
        let result = result.and_then(|opt| opt.ok_or_else(|| "Auction not found".to_string()));
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn place_bid(
        State(gateway): State<Self>,
        Path(auction_id): Path<AuctionId>,
        Json(payload): Json<PlaceBidRequest>,
    ) -> HttpResult<ApiResponse<Bid>> {
        let result = gateway
            .service
            .place_bid(auction_id, payload.bidder_id, payload.amount)
            .await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn cancel_auction(
        State(gateway): State<Self>,
        Path(auction_id): Path<AuctionId>,
        Json(payload): Json<CancelAuctionRequest>,
    ) -> HttpResult<ApiResponse<()>> {
        let result = gateway
            .service
            .cancel_auction(auction_id, payload.user_id)
            .await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_active_auctions(
        State(gateway): State<Self>,
        Query(params): Query<PaginationQuery>,
    ) -> HttpResult<ApiResponse<Vec<AuctionSummary>>> {
        let result = gateway
            .service
            .get_active_auctions(params.limit, params.offset)
            .await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_seller_auctions(
        State(gateway): State<Self>,
        Path(seller_id): Path<UserId>,
    ) -> HttpResult<ApiResponse<Vec<Auction>>> {
        let result = gateway.service.get_seller_auctions(seller_id).await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn get_bidder_auctions(
        State(gateway): State<Self>,
        Path(bidder_id): Path<UserId>,
    ) -> HttpResult<ApiResponse<Vec<AuctionWithBids>>> {
        let result = gateway.service.get_bidder_auctions(bidder_id).await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }

    async fn process_expired(
        State(gateway): State<Self>,
    ) -> HttpResult<ApiResponse<Vec<Auction>>> {
        let result = gateway.service.process_expired_auctions().await;
        let response = ApiResponse::from_result(result).map_err(map_service_error)?;
        Ok(Json(response))
    }
}
