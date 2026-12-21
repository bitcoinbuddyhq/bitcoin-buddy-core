use std::sync::{Arc, Mutex, MutexGuard};

use crate::domain::currency::Currency;
use crate::domain::lot::Time;
use crate::domain::money::FiatPerBitcoin;
use crate::ports::PriceOracle;

/// A price oracle whose clones share one spot and one fetch count, so a BB that stops and starts
/// again sees them. Its spot is in whichever currency BB asks for.
#[derive(Clone, Debug)]
pub struct FixedSpot(Arc<Mutex<Fixed>>);

#[derive(Debug)]
struct Fixed {
    spot: Option<FiatPerBitcoin>,
    fetches: u32,
}

impl FixedSpot {
    #[must_use]
    pub fn new(spot: Option<FiatPerBitcoin>) -> Self {
        Self(Arc::new(Mutex::new(Fixed { spot, fetches: 0 })))
    }

    /// What each fetch from now on gives.
    pub fn set(&self, spot: Option<FiatPerBitcoin>) {
        self.fixed().spot = spot;
    }

    /// How many times BB has fetched.
    #[must_use]
    pub fn fetches(&self) -> u32 {
        self.fixed().fetches
    }

    fn fixed(&self) -> MutexGuard<'_, Fixed> {
        self.0
            .lock()
            .expect("nothing panics while holding the fixed spot")
    }
}

impl PriceOracle for FixedSpot {
    fn spot(&self, _: Time, _: Currency) -> Option<FiatPerBitcoin> {
        let mut fixed = self.fixed();
        fixed.fetches += 1;
        fixed.spot
    }
}
