mod asset;
mod config;
mod crypto_provider;
mod dto;
mod error;
mod handlers;
mod price_service;
mod router;
mod stock_provider;

pub use asset::{AssetType, PriceInfo};
pub use dto::{ErrorResponse, PriceResponse};
pub use error::PortfolioError;
pub use handlers::AppState;
pub use price_service::PriceService;
pub use router::create_router;

pub type Result<T> = std::result::Result<T, PortfolioError>;
