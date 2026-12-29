use rtc_types::{PageRequest, RtcClient, WalletId};

#[tokio::main]
async fn main() -> Result<(), rtc_types::Error> {
    let base = std::env::var("RUSTCHAIN_NODE").unwrap_or_else(|_| "https://rustchain.org".into());
    let client = RtcClient::new(&base)?;

    let health = client.health().await?;
    println!(
        "node: {} {}",
        health.status,
        health.version.unwrap_or_default()
    );

    for miner in client.miners(Some(PageRequest::new(10, 0)?)).await? {
        println!(
            "{} {} x{:.2}",
            miner.wallet,
            miner.architecture.as_deref().unwrap_or("unknown"),
            miner.multiplier.unwrap_or(1.0)
        );
    }

    if let Ok(wallet) = std::env::var("RUSTCHAIN_WALLET") {
        let wallet = WalletId::parse(wallet)?;
        println!(
            "balance: {} RTC",
            client.wallet_balance(&wallet).await?.balance
        );
    }
    Ok(())
}
