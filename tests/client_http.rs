#![cfg(feature = "client")]

use rtc_types::{PageRequest, RtcClient, WalletId};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn reads_health_and_miners_from_mocked_http() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/health"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "healthy",
            "version": "2.2.1",
            "uptime_seconds": 3600,
            "peers": 4
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/miners"))
        .and(query_param("limit", "2"))
        .and(query_param("offset", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "miners": [
                {"miner_id": "g4", "architecture": "PowerPC G4", "multiplier": 2.5},
                {"miner_id": "power8", "architecture": "ppc64", "multiplier": 1.8}
            ],
            "count": 2
        })))
        .mount(&server)
        .await;

    let client = RtcClient::new(&server.uri()).unwrap();
    let health = client.health().await.unwrap();
    assert_eq!(health.status, "healthy");
    assert_eq!(health.block_height, None);

    let miners = client
        .miners(Some(PageRequest::new(2, 0).unwrap()))
        .await
        .unwrap();
    assert_eq!(miners.len(), 2);
    assert_eq!(miners[0].wallet, "g4");
}

#[tokio::test]
async fn encodes_wallet_query_and_surfaces_api_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/wallet/balance"))
        .and(query_param("miner_id", "miner-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "miner_id": "miner-1",
            "balance": 42.25,
            "attestation_count": 9
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/governance/proposals"))
        .respond_with(ResponseTemplate::new(503).set_body_string("node unavailable"))
        .mount(&server)
        .await;

    let client = RtcClient::new(&server.uri()).unwrap();
    let wallet = WalletId::parse("miner-1").unwrap();
    let balance = client.wallet_balance(&wallet).await.unwrap();
    assert_eq!(balance.balance, 42.25);

    let error = client.proposals().await.unwrap_err();
    assert!(error.to_string().contains("503"));
    assert!(error.to_string().contains("node unavailable"));
}

#[test]
fn rejects_non_http_base_urls() {
    assert!(RtcClient::new("file:///tmp/node").is_err());
    assert!(RtcClient::new("not a url").is_err());
}
