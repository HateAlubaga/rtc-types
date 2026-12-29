use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Deserialize a JSON payload and attach the endpoint name to errors.
pub fn from_json<T: DeserializeOwned>(endpoint: &'static str, bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|source| Error::Decode { endpoint, source })
}

/// Validation for values returned by or sent to a node.
pub trait Validate {
    fn validate(&self) -> Result<()>;
}

/// A RustChain wallet address or miner identifier.
///
/// RustChain accepts both `RTC...` addresses and human-readable miner IDs.
/// Identifiers are restricted to ASCII letters, digits, `.`, `_`, and `-` so
/// they are safe to place in URLs and logs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct WalletId(String);

impl WalletId {
    pub fn parse(value: impl Into<String>) -> Result<Self> {
        let value = value.into();
        if value.is_empty() || value.len() > 128 {
            return Err(Error::InvalidWalletId(
                "expected 1 to 128 characters".to_owned(),
            ));
        }
        if !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err(Error::InvalidWalletId(value));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for WalletId {
    type Error = Error;

    fn try_from(value: String) -> Result<Self> {
        Self::parse(value)
    }
}

impl std::str::FromStr for WalletId {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        Self::parse(value)
    }
}

impl From<WalletId> for String {
    fn from(value: WalletId) -> Self {
        value.0
    }
}

impl AsRef<str> for WalletId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for WalletId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Bounded pagination for list endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    pub limit: u32,
    pub offset: u32,
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            limit: 50,
            offset: 0,
        }
    }
}

impl PageRequest {
    pub fn new(limit: u32, offset: u32) -> Result<Self> {
        let page = Self { limit, offset };
        page.validate()?;
        Ok(page)
    }
}

impl Validate for PageRequest {
    fn validate(&self) -> Result<()> {
        if !(1..=250).contains(&self.limit) {
            return Err(Error::InvalidPagination(
                "limit must be between 1 and 250".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    #[serde(default, alias = "uptime")]
    pub uptime_seconds: Option<f64>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default, alias = "peer_count")]
    pub peers: Option<u32>,
    #[serde(default, alias = "height")]
    pub block_height: Option<u64>,
}

impl Validate for HealthResponse {
    fn validate(&self) -> Result<()> {
        if self.status.trim().is_empty() {
            return Err(Error::InvalidAmount("health status is empty".to_owned()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EpochResponse {
    pub epoch: u64,
    #[serde(default)]
    pub duration_seconds: Option<u64>,
    #[serde(default)]
    pub time_remaining: Option<f64>,
    #[serde(default)]
    pub reward_pool: Option<f64>,
    #[serde(default)]
    pub attestations: Option<u64>,
    #[serde(default)]
    pub started_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Miner {
    #[serde(alias = "miner_id", alias = "address")]
    pub wallet: String,
    #[serde(default)]
    pub architecture: Option<String>,
    #[serde(default)]
    pub multiplier: Option<f64>,
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub last_seen: Option<String>,
    #[serde(default)]
    pub total_earned: Option<f64>,
    #[serde(default)]
    pub platform: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MinersResponse {
    List(Vec<Miner>),
    Wrapped {
        miners: Vec<Miner>,
        #[serde(default)]
        count: Option<u64>,
    },
}

impl MinersResponse {
    pub fn into_miners(self) -> Vec<Miner> {
        match self {
            Self::List(miners) | Self::Wrapped { miners, .. } => miners,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WalletBalance {
    #[serde(alias = "miner_id", alias = "address")]
    pub wallet: String,
    pub balance: f64,
    #[serde(default)]
    pub total_earned: Option<f64>,
    #[serde(default)]
    pub attestation_count: Option<u64>,
}

impl Validate for WalletBalance {
    fn validate(&self) -> Result<()> {
        WalletId::parse(self.wallet.clone())?;
        if !self.balance.is_finite() || self.balance < 0.0 {
            return Err(Error::InvalidAmount(
                "balance must be finite and non-negative".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(alias = "from")]
    pub sender: String,
    #[serde(alias = "to")]
    pub recipient: String,
    pub amount: f64,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    #[serde(alias = "height", alias = "index")]
    pub height: u64,
    pub hash: String,
    #[serde(default, alias = "previous_hash")]
    pub parent_hash: Option<String>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub miner: Option<String>,
    #[serde(default)]
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub proposer: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub yes_weight: Option<f64>,
    #[serde(default)]
    pub no_weight: Option<f64>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ProposalsResponse {
    List(Vec<Proposal>),
    Wrapped { proposals: Vec<Proposal> },
}

impl ProposalsResponse {
    pub fn into_proposals(self) -> Vec<Proposal> {
        match self {
            Self::List(proposals) | Self::Wrapped { proposals } => proposals,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttestationSubmission {
    pub miner: WalletId,
    pub fingerprint: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttestationResponse {
    #[serde(default)]
    pub accepted: Option<bool>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub epoch: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentJob {
    pub job_id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub reward_rtc: Option<f64>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub posted_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentJobsResponse {
    List(Vec<AgentJob>),
    Wrapped {
        #[serde(default)]
        ok: Option<bool>,
        #[serde(default)]
        jobs: Vec<AgentJob>,
        #[serde(default)]
        total: Option<u64>,
        #[serde(default)]
        categories: Option<Vec<String>>,
    },
}

impl AgentJobsResponse {
    pub fn into_jobs(self) -> Vec<AgentJob> {
        match self {
            Self::List(jobs) | Self::Wrapped { jobs, .. } => jobs,
        }
    }
}
