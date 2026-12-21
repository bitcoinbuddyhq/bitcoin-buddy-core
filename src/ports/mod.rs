//! Boundaries: Signal transport, price oracle, clock, persistence, Electrum RPC.

use crate::domain::MainnetAddress;
use crate::domain::currency::Currency;
use crate::domain::lot::Time;
use crate::domain::money::FiatPerBitcoin;

/// The clock port. The clock driver reads time through it, so a test moves time without waiting
/// for it.
pub trait Clock: Send + Sync {
    /// Now, in milliseconds since the Unix epoch.
    fn now(&self) -> Time;

    /// Resolves once [`Clock::now`] is `time` or later. It may resolve early, so a caller reads
    /// [`Clock::now`] again.
    fn at(&self, time: Time) -> impl Future<Output = ()> + Send;
}

/// The price oracle port. BB fetches spot through it inside the write of the message whose screen
/// needs spot (ADR-0080).
pub trait PriceOracle: Send + Sync {
    /// Spot in `currency` at `now`, or none when the oracle has no spot.
    fn spot(&self, now: Time, currency: Currency) -> Option<FiatPerBitcoin>;
}

/// The Electrum RPC port. BB asks the local Electrum daemon through it inside the write of the
/// message or command that needs the answer (ADR-0080).
pub trait ElectrumRpc: Send + Sync {
    /// A deposit address, or none when the daemon gives no answer or an error.
    fn deposit_address(&self) -> Option<MainnetAddress>;
}
