//! Validated data types and an optional async client for RustChain.
//!
//! The crate works as a serialization-only library with
//! `default-features = false`. The default `client` feature adds
//! [`RtcClient`], which uses rustls and does not require OpenSSL.
//!
//! ```no_run
//! # #[cfg(feature = "client")]
//! # async fn example() -> Result<(), rtc_types::Error> {
//! use rtc_types::{HealthResponse, RtcClient};
//!
//! let client = RtcClient::new("https://rustchain.org")?;
//! let health: HealthResponse = client.health().await?;
//! println!("{} ({})", health.status, health.version.as_deref().unwrap_or("unknown"));
//! # Ok(())
//! # }
//! ```

mod error;
mod models;

#[cfg(feature = "client")]
mod client;

pub use error::{Error, Result};
pub use models::{
    from_json, AgentJob, AgentJobsResponse, AttestationResponse, AttestationSubmission, Block,
    EpochResponse, HealthResponse, Miner, MinersResponse, PageRequest, Proposal, ProposalsResponse,
    Transaction, Validate, WalletBalance, WalletId,
};

#[cfg(feature = "client")]
pub use client::{ClientBuilder, RtcClient};

/// Crate version, useful for diagnostics.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
