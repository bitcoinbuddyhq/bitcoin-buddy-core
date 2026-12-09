use std::sync::{Arc, Mutex, MutexGuard};

use crate::domain::MainnetAddress;
use crate::ports::ElectrumRpc;

/// An Electrum daemon whose clones share one answer and one ask count, so a BB that stops and
/// starts again sees them.
#[derive(Clone, Debug)]
pub struct FixtureDaemon(Arc<Mutex<Fixture>>);

#[derive(Debug)]
struct Fixture {
    deposit_address: Option<MainnetAddress>,
    asks: u32,
}

impl FixtureDaemon {
    #[must_use]
    pub fn new(deposit_address: Option<MainnetAddress>) -> Self {
        Self(Arc::new(Mutex::new(Fixture {
            deposit_address,
            asks: 0,
        })))
    }

    /// What each ask from now on gives. None is no answer.
    pub fn set(&self, deposit_address: Option<MainnetAddress>) {
        self.fixture().deposit_address = deposit_address;
    }

    /// How many times BB has asked for a deposit address.
    #[must_use]
    pub fn asks(&self) -> u32 {
        self.fixture().asks
    }

    fn fixture(&self) -> MutexGuard<'_, Fixture> {
        self.0
            .lock()
            .expect("nothing panics while holding the fixture daemon")
    }
}

impl ElectrumRpc for FixtureDaemon {
    fn deposit_address(&self) -> Option<MainnetAddress> {
        let mut fixture = self.fixture();
        fixture.asks += 1;
        fixture.deposit_address.clone()
    }
}
