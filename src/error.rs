use thiserror::Error;

/// Errors produced while validating data or calling a RustChain node.
#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid wallet id: {0}")]
    InvalidWalletId(String),

    #[error("invalid pagination: {0}")]
    InvalidPagination(String),

    #[error("invalid base URL: {0}")]
    InvalidBaseUrl(String),

    #[error("invalid amount: {0}")]
    InvalidAmount(String),

    #[error("failed to decode {endpoint} response: {source}")]
    Decode {
        endpoint: &'static str,
        #[source]
        source: serde_json::Error,
    },

    #[cfg(feature = "client")]
    #[error("HTTP transport error: {0}")]
    Http(#[from] reqwest::Error),

    #[cfg(feature = "client")]
    #[error("node URL error: {0}")]
    Url(#[from] url::ParseError),

    #[error("node returned HTTP {status}: {message}")]
    Api { status: u16, message: String },
}

/// Convenient result type used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;
