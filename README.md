# rtc-types

Validated serde models and a small async client for the
[RustChain](https://rustchain.org) Proof-of-Antiquity API. The client uses
`reqwest` with `rustls`; it does not link OpenSSL or another native TLS stack.

## Publication status

**This crate has not been published to crates.io.** Publication requires a
crates.io API token and is a human-only step. The source, tests, and CI in this
repository are the deliverable; no crates.io release is claimed.

## What it provides

- Serde models for health, epochs, miners, balances, blocks, governance,
  attestations, and Agent Economy jobs.
- `WalletId`, which validates addresses/miner IDs during deserialization.
- Bounded pagination through `PageRequest`.
- Compatibility with array and wrapped list responses.
- An optional `RtcClient` with typed methods and HTTP error reporting.
- No `unsafe` code and no native TLS dependency.

## Use from source

```toml
[dependencies]
rtc-types = { git = "https://github.com/HateAlubaga/rtc-types" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

After a human publishes the crate, the dependency can be:

```toml
rtc-types = "0.1"
```

### Query a node

```rust,no_run
use rtc_types::RtcClient;

#[tokio::main]
async fn main() -> Result<(), rtc_types::Error> {
    let client = RtcClient::new("https://rustchain.org")?;
    let health = client.health().await?;
    println!("{} {:?}", health.status, health.version);

    for miner in client.miners(None).await? {
        println!("{} {:?}", miner.wallet, miner.architecture);
    }
    Ok(())
}
```

### Serialization-only use

```toml
rtc-types = { git = "https://github.com/HateAlubaga/rtc-types", default-features = false }
```

```rust
use rtc_types::{WalletId, MinersResponse};

let wallet: WalletId = serde_json::from_str("\"power8-s824\"")?;
assert_eq!(wallet.as_str(), "power8-s824");

let response: MinersResponse = serde_json::from_str(
    r#"{"miners":[{"miner_id":"g4","architecture":"PowerPC G4"}]}"#,
)?;
assert_eq!(response.into_miners().len(), 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

For a trusted local node with a self-signed certificate:

```rust,no_run
use rtc_types::RtcClient;

let client = RtcClient::builder("https://localhost:8443")
    .allow_self_signed(true)
    .build()?;
# Ok::<(), rtc_types::Error>(())
```

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test --no-default-features
cargo doc --all-features --no-deps
```

The HTTP tests use a local `wiremock` server and do not contact RustChain
infrastructure.

## License

MIT. See [LICENSE](LICENSE).
