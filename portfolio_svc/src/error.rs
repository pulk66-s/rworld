use thiserror::Error;

/// Error types for the portfolio service
#[derive(Error, Debug)]
pub enum PortfolioError {
    #[error("Failed to fetch price data: {0}")]
    FetchError(String),

    #[error("Invalid response from API: {0}")]
    InvalidResponse(String),

    #[error("Failed to parse price data: {0}")]
    ParseError(String),

    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("Symbol not found or market closed")]
    SymbolNotFound,

    #[error("Missing required data: {0}")]
    MissingData(String),
}
