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
