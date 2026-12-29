use std::time::Duration;

use reqwest::Client as HttpClient;
use url::Url;

use crate::models::{
    AgentJobsResponse, AttestationResponse, AttestationSubmission, EpochResponse, HealthResponse,
    MinersResponse, PageRequest, Proposal, ProposalsResponse, WalletBalance, WalletId,
};
use crate::{from_json, Error, Result, Validate};

/// Async RustChain API client backed by reqwest and rustls.
#[derive(Debug, Clone)]
pub struct RtcClient {
    base_url: Url,
    http: HttpClient,
}

/// Builder for [`RtcClient`].
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    base_url: String,
    timeout: Duration,
    allow_self_signed: bool,
}

impl ClientBuilder {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            timeout: Duration::from_secs(30),
            allow_self_signed: false,
        }
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Allow invalid TLS certificates. Use only for trusted local test nodes.
    pub fn allow_self_signed(mut self, allow: bool) -> Self {
        self.allow_self_signed = allow;
        self
    }

    pub fn build(self) -> Result<RtcClient> {
        let base_url = parse_base_url(&self.base_url)?;
        let http = HttpClient::builder()
            .timeout(self.timeout)
            .danger_accept_invalid_certs(self.allow_self_signed)
            .build()?;
        Ok(RtcClient { base_url, http })
    }
}

impl RtcClient {
    pub fn new(base_url: &str) -> Result<Self> {
        ClientBuilder::new(base_url).build()
    }

    pub fn builder(base_url: impl Into<String>) -> ClientBuilder {
        ClientBuilder::new(base_url)
    }

    /// Build a client around a caller-provided reqwest client.
    pub fn with_http_client(base_url: &str, http: HttpClient) -> Result<Self> {
        Ok(Self {
            base_url: parse_base_url(base_url)?,
            http,
        })
    }

    pub fn base_url(&self) -> &Url {
        &self.base_url
    }

    pub async fn health(&self) -> Result<HealthResponse> {
        let health: HealthResponse = self.get_json("health", "/health").await?;
        health.validate()?;
        Ok(health)
    }

    pub async fn epoch(&self) -> Result<EpochResponse> {
        self.get_json("epoch", "/epoch").await
    }

    pub async fn miners(&self, page: Option<PageRequest>) -> Result<Vec<crate::Miner>> {
        let mut url = self.endpoint("/api/miners")?;
        add_page_query(&mut url, page)?;
        let response: MinersResponse = self.get_url("miners", url).await?;
        Ok(response.into_miners())
    }

    pub async fn wallet_balance(&self, wallet: &WalletId) -> Result<WalletBalance> {
        let mut url = self.endpoint("/wallet/balance")?;
        url.query_pairs_mut()
            .append_pair("miner_id", wallet.as_str());
        let balance: WalletBalance = self.get_url("wallet_balance", url).await?;
        balance.validate()?;
        Ok(balance)
    }

    pub async fn proposals(&self) -> Result<Vec<Proposal>> {
        let response: ProposalsResponse =
            self.get_json("proposals", "/governance/proposals").await?;
        Ok(response.into_proposals())
    }

    pub async fn proposal(&self, id: u64) -> Result<Proposal> {
        let path = format!("/governance/proposal/{id}");
        self.get_json("proposal", &path).await
    }

    pub async fn agent_jobs(&self, page: Option<PageRequest>) -> Result<Vec<crate::AgentJob>> {
        let mut url = self.endpoint("/agent/jobs")?;
        add_page_query(&mut url, page)?;
        let response: AgentJobsResponse = self.get_url("agent_jobs", url).await?;
        Ok(response.into_jobs())
    }

    pub async fn submit_attestation(
        &self,
        submission: &AttestationSubmission,
    ) -> Result<AttestationResponse> {
        let url = self.endpoint("/attest/submit")?;
        let response = self.http.post(url).json(submission).send().await?;
        let response = ensure_success(response).await?;
        let bytes = response.bytes().await?;
        from_json("attestation", &bytes)
    }

    async fn get_json<T: serde::de::DeserializeOwned>(
        &self,
        endpoint_name: &'static str,
        path: &str,
    ) -> Result<T> {
        self.get_url(endpoint_name, self.endpoint(path)?).await
    }

    async fn get_url<T: serde::de::DeserializeOwned>(
        &self,
        endpoint_name: &'static str,
        url: Url,
    ) -> Result<T> {
        let response = self.http.get(url).send().await?;
        let response = ensure_success(response).await?;
        let bytes = response.bytes().await?;
        from_json(endpoint_name, &bytes)
    }

    fn endpoint(&self, path: &str) -> Result<Url> {
        Ok(self.base_url.join(path)?)
    }
}

fn parse_base_url(value: &str) -> Result<Url> {
    let url = Url::parse(value)?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(Error::InvalidBaseUrl(value.to_owned()));
    }
    Ok(url)
}

fn add_page_query(url: &mut Url, page: Option<PageRequest>) -> Result<()> {
    if let Some(page) = page {
        page.validate()?;
        url.query_pairs_mut()
            .append_pair("limit", &page.limit.to_string())
            .append_pair("offset", &page.offset.to_string());
    }
    Ok(())
}

async fn ensure_success(response: reqwest::Response) -> Result<reqwest::Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let message = response.text().await.unwrap_or_default();
    Err(Error::Api {
        status: status.as_u16(),
        message,
    })
}
