use std::collections::HashMap;
use std::time::Duration;

use jiff::Timestamp;
use serde_json::Value;
use serde_json::value::RawValue;
use ureq::Agent;

use crate::domain::currency::Currency;
use crate::domain::lot::Time;
use crate::domain::money::{Fiat, FiatPerBitcoin};
use crate::ports::PriceOracle;

const TIMEOUT: Duration = Duration::from_secs(5);
const LONGEST_ANSWER: u64 = 64 * 1024;
const OLD_TRADE_MILLIS: i64 = 5 * 60 * 1000;

/// Spot in the desk currency, from the first of that currency's two exchanges that gives one.
#[derive(Clone, Debug)]
pub struct HttpPriceOracle {
    agent: Agent,
    coindcx: String,
    zebpay: String,
    coinbase: String,
    kraken: String,
}

impl HttpPriceOracle {
    /// Asks each exchange at its origin, such as `http://127.0.0.1:1234`.
    #[must_use]
    pub fn new(coindcx: &str, zebpay: &str, coinbase: &str, kraken: &str) -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .max_redirects(0)
            .proxy(None)
            .build();
        Self {
            agent: config.new_agent(),
            coindcx: coindcx.to_owned(),
            zebpay: zebpay.to_owned(),
            coinbase: coinbase.to_owned(),
            kraken: kraken.to_owned(),
        }
    }

    fn coindcx(&self, now: Time) -> Option<FiatPerBitcoin> {
        let origin = &self.coindcx;
        let answer = self.answer(&format!(
            "{origin}/market_data/trade_history?pair=I-BTC_INR&limit=1"
        ))?;
        // The price is a JSON number. Its raw text keeps every digit, where a `Value` is a float.
        let trades: Vec<HashMap<String, Box<RawValue>>> = serde_json::from_slice(&answer).ok()?;
        let latest = trades.first()?;
        if latest.get("s")?.get() != r#""BTCINR""# {
            return None;
        }
        let made = latest.get("T")?.get().parse::<i64>().ok()?;
        if now.0.saturating_sub(made) >= OLD_TRADE_MILLIS {
            return None;
        }
        spot(latest.get("p")?.get(), Currency::Rupees)
    }

    fn zebpay(&self) -> Option<FiatPerBitcoin> {
        let origin = &self.zebpay;
        let answer = self.answer(&format!("{origin}/pro/v1/market/BTC-INR/ticker"))?;
        let ticker: Value = serde_json::from_slice(&answer).ok()?;
        if ticker.get("pair")? != "BTC-INR" {
            return None;
        }
        spot(ticker.get("market")?.as_str()?, Currency::Rupees)
    }

    /// Its BTC-USD ticker names no market, so BB trusts the market the request names.
    fn coinbase(&self, now: Time) -> Option<FiatPerBitcoin> {
        let origin = &self.coinbase;
        let answer = self.answer(&format!("{origin}/products/BTC-USD/ticker"))?;
        let ticker: Value = serde_json::from_slice(&answer).ok()?;
        let made: Timestamp = ticker.get("time")?.as_str()?.parse().ok()?;
        if now.0.saturating_sub(made.as_millisecond()) >= OLD_TRADE_MILLIS {
            return None;
        }
        spot(ticker.get("price")?.as_str()?, Currency::Dollars)
    }

    /// Its ticker has no time.
    fn kraken(&self) -> Option<FiatPerBitcoin> {
        let origin = &self.kraken;
        let answer = self.answer(&format!("{origin}/0/public/Ticker?pair=XBTUSD"))?;
        let ticker: Value = serde_json::from_slice(&answer).ok()?;
        let latest_trade = ticker.get("result")?.get("XXBTZUSD")?.get("c")?.get(0)?;
        spot(latest_trade.as_str()?, Currency::Dollars)
    }

    fn answer(&self, url: &str) -> Option<Vec<u8>> {
        let mut answer = self.agent.get(url).call().ok()?;
        // The agent gives an error for a 4xx or a 5xx, but not for a redirect.
        if answer.status() != 200 {
            return None;
        }
        let body = answer.body_mut().with_config().limit(LONGEST_ANSWER);
        body.read_to_vec().ok()
    }
}

impl Default for HttpPriceOracle {
    fn default() -> Self {
        Self::new(
            "https://public.coindcx.com",
            "https://www.zebapi.com",
            "https://api.exchange.coinbase.com",
            "https://api.kraken.com",
        )
    }
}

impl PriceOracle for HttpPriceOracle {
    fn spot(&self, now: Time, currency: Currency) -> Option<FiatPerBitcoin> {
        match currency {
            Currency::Rupees => self.coindcx(now).or_else(|| self.zebpay()),
            Currency::Dollars => self.coinbase(now).or_else(|| self.kraken()),
        }
    }
}

fn spot(price: &str, currency: Currency) -> Option<FiatPerBitcoin> {
    let spot = FiatPerBitcoin::per_bitcoin(Fiat::nearest_to(price)?).ok()?;
    currency.takes_price(spot).then_some(spot)
}

#[derive(Clone, Copy, Debug)]
pub struct NoSpot;

impl PriceOracle for NoSpot {
    fn spot(&self, _: Time, _: Currency) -> Option<FiatPerBitcoin> {
        None
    }
}
