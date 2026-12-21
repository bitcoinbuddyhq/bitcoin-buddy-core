//! Pay now, the payout batch that falls due, the reserve address, the custody-reserve payout, and
//! the payout acknowledgement.
//!
//! With the Electrum plugin on, BB sends a payout in three steps (ADR-0066): the daemon signs it,
//! BB appends the sent lot event in that write, and once the write commits, the daemon adds it to
//! the inventory wallet's history and broadcasts it. BB returns a restored lot's payouts
//! (ADR-0067).

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{
    CustodyReservePayout, Lot, LotEvent, LotEventId, LotId, LotState, PayoutOutput,
    PayoutTransaction, Time,
};
use crate::domain::money::{Percent, Sats};
use crate::domain::{MainnetAddress, P1Id};
use crate::ports::ElectrumRpc;

/// What Pay now did.
pub(super) enum PayNow {
    NothingUnpaid,
    /// The daemon signed nothing, so the sale allocations stay unpaid.
    NotSigned,
    Returned(LotEventId, Sats),
    Sent(LotEventId, Sats),
}

impl PayNow {
    pub(super) const fn batch(&self) -> Option<LotEventId> {
        match self {
            Self::Returned(batch, _) | Self::Sent(batch, _) => Some(*batch),
            Self::NothingUnpaid | Self::NotSigned => None,
        }
    }
}

/// The Electrum daemon in one write. It keeps each payout transaction the daemon signs there, for
/// [`InWrite::committed`] to add and broadcast.
pub(super) struct InWrite<'e, E> {
    daemon: &'e E,
    signed: Mutex<Vec<PayoutTransaction>>,
}

impl<'e, E: ElectrumRpc> InWrite<'e, E> {
    pub(super) const fn new(daemon: &'e E) -> Self {
        Self {
            daemon,
            signed: Mutex::new(vec![]),
        }
    }

    /// Step 3, once the write has committed.
    pub(super) fn committed(self) {
        let signed = self.signed.into_inner();
        for transaction in signed.expect("nothing panics while holding the signed transactions") {
            add_and_broadcast(self.daemon, &transaction);
        }
    }
}

impl<E: ElectrumRpc> ElectrumRpc for InWrite<'_, E> {
    fn deposit_address(&self) -> Option<MainnetAddress> {
        self.daemon.deposit_address()
    }

    fn sign(&self, outputs: &[PayoutOutput<'_>]) -> Option<PayoutTransaction> {
        let transaction = self.daemon.sign(outputs)?;
        self.signed
            .lock()
            .expect("nothing panics while holding the signed transactions")
            .push(transaction.clone());
        Some(transaction)
    }

    fn add_transaction(&self, transaction: &PayoutTransaction) {
        self.daemon.add_transaction(transaction);
    }

    fn broadcast(&self, transaction: &PayoutTransaction) {
        self.daemon.broadcast(transaction);
    }

    fn confirmations(&self, txid: &str) -> Option<u32> {
        self.daemon.confirmations(txid)
    }
}

/// The daemon that sends `lot`'s payouts. None while the Electrum plugin is off, and for a
/// restored lot, whose payouts BB returns.
fn daemon_for<'e, E>(electrum: Option<&'e E>, lot: &Lot) -> Option<&'e E> {
    electrum.filter(|_| !lot.is_restored())
}

pub(super) fn pay_now(
    write: &mut Write<'_>,
    lot: LotId,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<PayNow, Error> {
    let Some(held) = write.lot(lot)? else {
        return Ok(PayNow::NothingUnpaid);
    };
    let unpaid = held.unpaid_allocations();
    if unpaid.is_empty() {
        return Ok(PayNow::NothingUnpaid);
    }
    let sats = unpaid.values().map(|output| output.sats).sum();
    let sends = daemon_for(electrum, &held).is_some();
    Ok(
        match make_batch(write, lot, &held, unpaid, electrum, now)? {
            None => PayNow::NotSigned,
            Some(batch) if sends => PayNow::Sent(batch, sats),
            Some(batch) => PayNow::Returned(batch, sats),
        },
    )
}

/// Returns one payout batch of `allocations`, or has the daemon send it. None, and nothing
/// appended, when the daemon signs nothing.
pub(super) fn make_batch(
    write: &mut Write<'_>,
    lot: LotId,
    held: &Lot,
    allocations: BTreeMap<LotEventId, PayoutOutput<'_>>,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<LotEventId>, Error> {
    let sent = match daemon_for(electrum, held) {
        None => None,
        Some(daemon) => {
            let outputs: Vec<_> = allocations.values().copied().collect();
            let Some(signed) = sign(write, daemon, &outputs)? else {
                return Ok(None);
            };
            Some(signed)
        }
    };
    let allocations = allocations.into_keys().collect();
    let batch = LotEvent::PayoutBatch { allocations, sent };
    write.append(lot, now, batch).map(Some)
}

/// Returns `lot`'s custody-reserve payout when it is due, or has the daemon send it. Its sats, or
/// none when it is not due or the daemon signs nothing.
pub(super) fn make_custody_reserve_payout_if_due(
    write: &mut Write<'_>,
    lot: LotId,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<Sats>, Error> {
    let held = write.lot(lot)?;
    let Some(held) = held.filter(Lot::is_custody_reserve_payout_due) else {
        return Ok(None);
    };
    let sats = held.custody_reserve_payout_sats();
    let sent = match daemon_for(electrum, &held) {
        None => None,
        Some(daemon) => {
            let Some(CustodyReservePayout::NotMade { address }) = held.custody_reserve_payout()
            else {
                unreachable!("a custody-reserve payout that is due has its reserve address");
            };
            let Some(signed) = sign(write, daemon, &[PayoutOutput { address, sats }])? else {
                return Ok(None);
            };
            Some(signed)
        }
    };
    write.append(lot, now, LotEvent::CustodyReservePayout { sent })?;
    Ok(Some(sats))
}

/// Step 1. Before the daemon signs, it adds every recorded payout transaction it does not report
/// as confirmed, so two payouts never spend the same coins.
fn sign(
    write: &Write<'_>,
    daemon: &impl ElectrumRpc,
    outputs: &[PayoutOutput<'_>],
) -> Result<Option<PayoutTransaction>, Error> {
    for transaction in unconfirmed(&write.lots()?, daemon) {
        daemon.add_transaction(transaction);
    }
    Ok(daemon.sign(outputs))
}

/// The broadcast-again command: step 3 again for each recorded payout transaction the daemon does
/// not report as confirmed.
pub(super) fn broadcast_again(lots: &[(LotId, Lot)], daemon: &impl ElectrumRpc) {
    for transaction in unconfirmed(lots, daemon) {
        add_and_broadcast(daemon, transaction);
    }
}

fn unconfirmed<'l>(
    lots: &'l [(LotId, Lot)],
    daemon: &impl ElectrumRpc,
) -> Vec<&'l PayoutTransaction> {
    let transactions = lots.iter().flat_map(|(_, lot)| lot.payout_transactions());
    let unconfirmed = transactions.filter(|transaction| {
        let confirmations = daemon.confirmations(&transaction.txid);
        confirmations.is_none_or(|confirmations| confirmations == 0)
    });
    unconfirmed.collect()
}

fn add_and_broadcast(daemon: &impl ElectrumRpc, transaction: &PayoutTransaction) {
    daemon.add_transaction(transaction);
    daemon.broadcast(transaction);
}

pub(super) struct Recorded {
    pub id: LotEventId,
    pub returned_custody_reserve_sats: Option<Sats>,
}

pub(super) fn give_reserve_address(
    write: &mut Write<'_>,
    lot: LotId,
    address: MainnetAddress,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<Recorded>, Error> {
    let held = write.lot(lot)?;
    if !held.is_some_and(|lot| lot.takes_reserve_address()) {
        return Ok(None);
    }
    let id = write.append(lot, now, LotEvent::ReserveAddress { address })?;
    let returned_custody_reserve_sats =
        return_custody_reserve_payout_if_due(write, lot, electrum, now)?;
    Ok(Some(Recorded {
        id,
        returned_custody_reserve_sats,
    }))
}

/// The custody-reserve payout that the acknowledgement or the reserve address in this write makes
/// due, when BB returns it. One the daemon sends goes in a write of its own once this one commits
/// (ADR-0066).
fn return_custody_reserve_payout_if_due(
    write: &mut Write<'_>,
    lot: LotId,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<Sats>, Error> {
    let held = write.lot(lot)?;
    if held.is_some_and(|held| daemon_for(electrum, &held).is_some()) {
        return Ok(None);
    }
    make_custody_reserve_payout_if_due(write, lot, electrum, now)
}

pub(super) fn acknowledge(
    write: &mut Write<'_>,
    lot: LotId,
    payout: LotEventId,
    onchain_fee: Option<Sats>,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<Recorded>, Error> {
    let held = write.lot(lot)?;
    let held = held.as_ref().and_then(|lot| lot.payout(payout));
    if !held.is_some_and(|payout| payout.takes_acknowledgement(onchain_fee)) {
        return Ok(None);
    }
    let acknowledgement = LotEvent::PayoutAcknowledgement {
        payout,
        onchain_fee,
    };
    let id = write.append(lot, now, acknowledgement)?;
    let returned_custody_reserve_sats =
        return_custody_reserve_payout_if_due(write, lot, electrum, now)?;
    allocate_referral_commission_sats_if_locked(write, lot)?;
    Ok(Some(Recorded {
        id,
        returned_custody_reserve_sats,
    }))
}

/// A locked lot owes no payout, so the acknowledgement that leaves a lot locked is the one that
/// locks it. A referring P1 deactivated by then gets 0%.
fn allocate_referral_commission_sats_if_locked(
    write: &mut Write<'_>,
    lot: LotId,
) -> Result<(), Error> {
    let held = write.lot(lot)?;
    let Some(held) = held.filter(|held| held.state() == LotState::Locked) else {
        return Ok(());
    };
    let p1s = write.p1s()?;
    let share = |sale_p1: P1Id| {
        let (_, p1c) = p1s.iter().find(|(id, _)| *id == sale_p1)?;
        let introduction = p1c.introduction.as_ref()?;
        let number = &introduction.referring_p1;
        let referring = p1s.iter().find(|(_, p1)| p1.signal_number == *number);
        let active = referring.is_some_and(|(_, p1)| !p1.deactivated);
        Some(if active {
            introduction.referral_share.get()
        } else {
            Percent::hundredths(0)
        })
    };
    write.allocate_referral_commission_sats(&held.referral_commission_sats(share))
}
