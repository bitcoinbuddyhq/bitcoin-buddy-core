use crate::domain::MainnetAddress;
use crate::domain::lot::{PayoutOutput, PayoutTransaction};
use crate::ports::ElectrumRpc;

/// No daemon. It gives no answer to anything.
#[derive(Clone, Copy, Debug)]
pub struct NoDaemon;

impl ElectrumRpc for NoDaemon {
    fn answers(&self) -> bool {
        false
    }

    fn deposit_address(&self) -> Option<MainnetAddress> {
        None
    }

    fn sign(&self, _: &[PayoutOutput<'_>]) -> Option<PayoutTransaction> {
        None
    }

    fn add_transaction(&self, _: &PayoutTransaction) -> Option<()> {
        None
    }

    fn broadcast(&self, _: &PayoutTransaction) {}

    fn confirmations(&self, _: &str) -> Option<u32> {
        None
    }
}
