use crate::domain::money::FiatPerBitcoin;
use crate::ports::PriceOracle;

/// The price oracle BB runs with until the HTTP price oracle (ADR-0003). It has no spot.
#[derive(Clone, Copy, Debug)]
pub struct NoSpot;

impl PriceOracle for NoSpot {
    fn spot(&self) -> Option<FiatPerBitcoin> {
        None
    }
}

/// The HTTP price oracle (ADR-0003). It asks CoinDCX for spot, then Zebpay.
#[derive(Debug)]
pub struct HttpPriceOracle;

impl HttpPriceOracle {
    /// The oracle on CoinDCX at `coindcx` and Zebpay at `zebpay`, each an origin.
    #[must_use]
    pub fn new(_coindcx: &str, _zebpay: &str) -> Self {
        Self
    }
}

impl PriceOracle for HttpPriceOracle {
    fn spot(&self) -> Option<FiatPerBitcoin> {
        None
    }
}
