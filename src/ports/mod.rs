//! Boundaries: Signal transport, price oracle, clock, persistence, Electrum RPC.

use crate::domain::lot::Time;

/// The clock port. The clock driver reads time through it, so a test moves time without waiting
/// for it.
pub trait Clock: Send + Sync {
    /// Now, in milliseconds since the Unix epoch.
    fn now(&self) -> Time;

    /// Resolves once [`Clock::now`] is `time` or later. It may resolve early, so a caller reads
    /// [`Clock::now`] again.
    fn at(&self, time: Time) -> impl Future<Output = ()> + Send;
}
