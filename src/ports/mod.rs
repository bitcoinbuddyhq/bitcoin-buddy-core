//! Boundaries: Signal transport, price oracle, clock, persistence, Electrum RPC.

use crate::domain::MainnetAddress;
use crate::domain::lot::{PayoutOutput, PayoutTransaction, Time};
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
    /// Spot at `now`, or none when the oracle has no spot.
    fn spot(&self, now: Time) -> Option<FiatPerBitcoin>;
}

/// The Electrum RPC port. BB asks the local Electrum daemon through it inside the write of the
/// message or command that needs the answer (ADR-0080).
pub trait ElectrumRpc: Send + Sync {
    /// A deposit address, or none when the daemon gives no answer or an error.
    fn deposit_address(&self) -> Option<MainnetAddress>;

    /// A signed transaction that pays `outputs` from the inventory wallet, with its txid and
    /// on-chain fee. The daemon neither broadcasts it nor adds it to the wallet's history (ADR-0066).
    /// None when the daemon gives no answer or an error, or signs nothing.
    fn sign(&self, outputs: &[PayoutOutput<'_>]) -> Option<PayoutTransaction>;

    /// Adds a recorded transaction to the inventory wallet's history.
    fn add_transaction(&self, transaction: &PayoutTransaction);

    /// Broadcasts a recorded transaction. BB keeps nothing of the answer, because it broadcasts
    /// again until the daemon reports a confirmation.
    fn broadcast(&self, transaction: &PayoutTransaction);

    /// The confirmations of a transaction, or none when the daemon gives no answer.
    fn confirmations(&self, txid: &str) -> Option<u32>;
}
