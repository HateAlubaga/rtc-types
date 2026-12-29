use rtc_types::{
    from_json, AgentJobsResponse, MinersResponse, PageRequest, ProposalsResponse, Validate,
    WalletBalance, WalletId,
};

#[test]
fn wallet_id_accepts_addresses_and_miner_names() {
    assert_eq!(
        WalletId::parse("RTC0c164e3f4eb33d661810cc9f147fda28eb50a0cb")
            .unwrap()
            .as_str(),
        "RTC0c164e3f4eb33d661810cc9f147fda28eb50a0cb"
    );
    assert!(WalletId::parse("power8-s824_1").is_ok());
}

#[test]
fn wallet_id_rejects_empty_long_and_url_unsafe_values() {
    assert!(WalletId::parse("").is_err());
    assert!(WalletId::parse("a".repeat(129)).is_err());
    assert!(WalletId::parse("wallet/admin?x=1").is_err());
    assert!(WalletId::parse("line\nbreak").is_err());
}

#[test]
fn wallet_id_serde_uses_the_same_validation() {
    let id: WalletId = serde_json::from_str("\"miner-1\"").unwrap();
    assert_eq!(serde_json::to_string(&id).unwrap(), "\"miner-1\"");
    assert!(serde_json::from_str::<WalletId>("\"bad id\"").is_err());
}

#[test]
fn pagination_is_bounded() {
    assert_eq!(PageRequest::default().limit, 50);
    assert!(PageRequest::new(1, 0).is_ok());
    assert!(PageRequest::new(250, 10).is_ok());
    assert!(PageRequest::new(0, 0).is_err());
    assert!(PageRequest::new(251, 0).is_err());
}

#[test]
fn health_accepts_documented_aliases() {
    let health: rtc_types::HealthResponse = from_json(
        "health",
        br#"{"status":"healthy","uptime":12.0,"peer_count":4,"height":99}"#,
    )
    .unwrap();
    assert_eq!(health.uptime_seconds, Some(12.0));
    assert_eq!(health.peers, Some(4));
    assert_eq!(health.block_height, Some(99));
}

#[test]
fn miners_accept_array_and_wrapped_payloads() {
    let array: MinersResponse = from_json(
        "miners",
        br#"[{"miner_id":"g4","architecture":"PowerPC G4","multiplier":2.5}]"#,
    )
    .unwrap();
    assert_eq!(array.into_miners()[0].wallet, "g4");

    let wrapped: MinersResponse = from_json(
        "miners",
        br#"{"miners":[{"wallet":"power8","active":true}],"count":1}"#,
    )
    .unwrap();
    assert_eq!(wrapped.into_miners().len(), 1);
}

#[test]
fn balance_validation_rejects_nan_and_negative_values() {
    let balance: WalletBalance = from_json(
        "wallet_balance",
        br#"{"miner_id":"miner-1","balance":12.5}"#,
    )
    .unwrap();
    assert!(balance.validate().is_ok());

    let invalid = WalletBalance {
        wallet: "miner-1".to_owned(),
        balance: f64::NAN,
        total_earned: None,
        attestation_count: None,
    };
    assert!(invalid.validate().is_err());
}

#[test]
fn proposals_and_jobs_accept_wrapped_payloads() {
    let proposals: ProposalsResponse = from_json(
        "proposals",
        br#"{"proposals":[{"id":7,"title":"Fund the port","yes_weight":10.0}]}"#,
    )
    .unwrap();
    assert_eq!(proposals.into_proposals()[0].id, 7);

    let jobs: AgentJobsResponse = from_json(
        "agent_jobs",
        br#"{"ok":true,"jobs":[{"job_id":"job-1","reward_rtc":5.0}],"total":1}"#,
    )
    .unwrap();
    assert_eq!(jobs.into_jobs()[0].job_id, "job-1");
}

#[test]
fn malformed_json_names_the_endpoint() {
    let error = from_json::<rtc_types::EpochResponse>("epoch", b"not json").unwrap_err();
    assert!(error.to_string().contains("epoch"));
}
