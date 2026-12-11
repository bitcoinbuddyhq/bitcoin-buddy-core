use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use serde_json::value::RawValue;
use ureq::Agent;
use ureq::tls::TlsConfig;

use crate::domain::money::FiatPerBitcoin;
use crate::ports::PriceOracle;

/// The price oracle with no spot, which `bitcoin-buddy dev` runs without `--spot`.
#[derive(Clone, Copy, Debug)]
pub struct NoSpot;

impl PriceOracle for NoSpot {
    fn spot(&self) -> Option<FiatPerBitcoin> {
        None
    }
}

/// The HTTP price oracle (ADR-0003). It asks CoinDCX for spot, then Zebpay, and waits at most 5
/// seconds for each.
#[derive(Debug)]
pub struct HttpPriceOracle {
    agent: Agent,
    coindcx: String,
    zebpay: String,
}

impl HttpPriceOracle {
    /// The oracle on CoinDCX at `coindcx` and Zebpay at `zebpay`, each an origin.
    #[must_use]
    pub fn new(coindcx: &str, zebpay: &str) -> Self {
        #[expect(
            deprecated,
            reason = "ring has no post-quantum key exchange, and aws-lc-rs, which has it, needs \
                      cmake to cross-build for Termux"
        )]
        let ring = Arc::new(rustls::crypto::ring::default_provider());
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(ring)
            .build();
        let agent = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(5)))
            .tls_config(tls)
            .build()
            .new_agent();
        Self {
            agent,
            coindcx: coindcx.to_owned(),
            zebpay: zebpay.to_owned(),
        }
    }

    /// The price of CoinDCX's latest BTCINR trade.
    fn coindcx_spot(&self) -> Option<FiatPerBitcoin> {
        let url = format!(
            "{}/market_data/trade_history?pair=I-BTC_INR&limit=1",
            self.coindcx
        );
        let trades: Vec<BTreeMap<String, Box<RawValue>>> =
            serde_json::from_str(&self.body(&url)?).ok()?;
        trades.first()?.get("p")?.get().parse().ok()
    }

    /// The market price on Zebpay's BTC-INR ticker.
    fn zebpay_spot(&self) -> Option<FiatPerBitcoin> {
        let url = format!("{}/pro/v1/market/BTC-INR/ticker", self.zebpay);
        let ticker: BTreeMap<String, Box<RawValue>> =
            serde_json::from_str(&self.body(&url)?).ok()?;
        let market: &str = serde_json::from_str(ticker.get("market")?.get()).ok()?;
        market.parse().ok()
    }

    /// The body of a 2xx answer to a GET of `url`.
    fn body(&self, url: &str) -> Option<String> {
        let response = self.agent.get(url).call().ok()?;
        response.into_body().read_to_string().ok()
    }
}

/// The oracle on CoinDCX and Zebpay.
impl Default for HttpPriceOracle {
    fn default() -> Self {
        Self::new("https://public.coindcx.com", "https://www.zebapi.com")
    }
}

impl PriceOracle for HttpPriceOracle {
    fn spot(&self) -> Option<FiatPerBitcoin> {
        self.coindcx_spot().or_else(|| self.zebpay_spot())
    }
}
