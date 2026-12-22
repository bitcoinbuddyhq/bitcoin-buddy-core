//! Pay now, the payout batch that falls due, the reserve address, the custody-reserve payout, and
//! the payout acknowledgement.
//!
//! With the Electrum plugin on, BB sends a payout in three steps (ADR-0066): the daemon signs it,
//! BB appends the sent lot event in that write, and once the write commits, the daemon adds it to
//! the inventory wallet's history and broadcasts it. BB returns a restored lot's payouts
//! (ADR-0067).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use super::purchase;
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{
    CustodyReservePayout, Lot, LotEvent, LotEventId, LotId, LotState, PayoutOutput,
    PayoutTransaction, SentPayout, Time,
};
use crate::domain::money::{Percent, Sats};
use crate::domain::{MainnetAddress, P1Id, Transaction};
use crate::ports::{Confirmations, ElectrumRpc};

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
    /// Whether the Electrum plugin was on when the write started.
    is_on: bool,
    effects: Mutex<Effects>,
}

#[derive(Default)]
struct Effects {
    signed: Vec<PayoutTransaction>,
    send_custody_reserve: Option<LotId>,
}

impl<'e, E: ElectrumRpc> InWrite<'e, E> {
    pub(super) fn new(daemon: &'e E, is_on: bool) -> Self {
        Self {
            daemon,
            is_on,
            effects: Mutex::default(),
        }
    }

    /// The daemon, or none while the Electrum plugin is off. Only Turn on asks the daemon then.
    pub(super) fn while_on(&self) -> Option<&Self> {
        self.is_on.then_some(self)
    }

    /// Step 3, once the write has committed. Returns the lot whose custody-reserve payout is due.
    pub(super) fn committed(self) -> Option<LotId> {
        let effects = self
            .effects
            .into_inner()
            .expect("the write's Electrum effects");
        for transaction in effects.signed {
            add_and_broadcast(self.daemon, &transaction);
        }
        effects.send_custody_reserve
    }

    fn send_custody_reserve_after_commit(&self, lot: LotId) {
        self.effects
            .lock()
            .expect("the write's Electrum effects")
            .send_custody_reserve = Some(lot);
    }
}

impl<E: ElectrumRpc> ElectrumRpc for InWrite<'_, E> {
    fn answers(&self) -> bool {
        self.daemon.answers()
    }

    fn is_synchronized(&self) -> bool {
        self.daemon.is_synchronized()
    }

    fn deposit_address(&self) -> Option<MainnetAddress> {
        self.daemon.deposit_address()
    }

    fn sign(&self, outputs: &[PayoutOutput<'_>]) -> Option<PayoutTransaction> {
        let transaction = self.daemon.sign(outputs)?;
        self.effects
            .lock()
            .expect("the write's Electrum effects")
            .signed
            .push(transaction.clone());
        Some(transaction)
    }

    fn add_transaction(&self, transaction: &PayoutTransaction) -> Option<()> {
        self.daemon.add_transaction(transaction)
    }

    fn broadcast(&self, transaction: &PayoutTransaction) {
        self.daemon.broadcast(transaction);
    }

    fn confirmations(&self, txid: &str) -> Confirmations {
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
    electrum: Option<&InWrite<'_, impl ElectrumRpc>>,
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
    let daemon = daemon_for(electrum, &held);
    let made = make_batch(write, lot, &held, unpaid, electrum, now)?;
    Ok(match made {
        None => PayNow::NotSigned,
        Some(batch) if daemon.is_some() => PayNow::Sent(batch, sats),
        Some(batch) => PayNow::Returned(batch, sats),
    })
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
    let allocations: BTreeSet<_> = allocations.into_keys().collect();
    let is_sent = sent.is_some();
    let batch = LotEvent::PayoutBatch {
        allocations: allocations.clone(),
        sent,
    };
    let batch = write.append(lot, now, batch)?;
    if is_sent {
        purchase::tell_sent(write, &allocations, now)?;
    }
    Ok(Some(batch))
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
/// as confirmed, except the ones BB skips, so two payouts never spend the same coins.
fn sign(
    write: &Write<'_>,
    daemon: &impl ElectrumRpc,
    outputs: &[PayoutOutput<'_>],
) -> Result<Option<PayoutTransaction>, Error> {
    for (_, payout) in sent_payouts(&write.lots()?) {
        if let AddAgain::NoAnswer = add_again(daemon, payout.transaction) {
            return Ok(None);
        }
    }
    Ok(daemon.sign(outputs))
}

/// The broadcast-again command: step 3 again for each recorded payout transaction the daemon does
/// not report as confirmed, except the ones BB skips.
pub(super) fn broadcast_again(lots: &[(LotId, Lot)], daemon: &impl ElectrumRpc) {
    for (_, payout) in sent_payouts(lots) {
        match add_again(daemon, payout.transaction) {
            AddAgain::Added | AddAgain::NoAnswer => daemon.broadcast(payout.transaction),
            AddAgain::LeftOut => {}
        }
    }
}

/// Each sent payout of `lots`, in the order BB recorded them. A payout can spend the change of
/// another lot's, so only this order adds each transaction after the ones it spends from.
pub(super) fn sent_payouts(lots: &[(LotId, Lot)]) -> Vec<(LotId, SentPayout<'_>)> {
    let sent = lots.iter().flat_map(|(id, lot)| {
        let payouts = lot.sent_payouts();
        payouts.map(|payout| (*id, payout))
    });
    let mut sent: Vec<_> = sent.collect();
    sent.sort_by_key(|(_, payout)| payout.id);
    sent
}

/// What the daemon answers when BB tells it to add a recorded transaction again.
enum AddAgain {
    Added,
    /// Also an error, and no answer to what BB asks before the add.
    NoAnswer,
    /// BB did not tell it: the transaction is confirmed, or BB skips it.
    LeftOut,
}

/// BB skips a transaction that spends from one the wallet has dropped, as after P2 replaces that
/// one. Electrum would take it back, and a later payout could then spend its change, which does
/// not exist. A wallet that is not synchronized may still learn of that one.
fn add_again(daemon: &impl ElectrumRpc, sent: &PayoutTransaction) -> AddAgain {
    match daemon.confirmations(&sent.txid) {
        Confirmations::InWallet(1..) => return AddAgain::LeftOut,
        Confirmations::InWallet(0) | Confirmations::NotInWallet => {}
        Confirmations::NoAnswer => return AddAgain::NoAnswer,
    }
    let transaction = sent.signed.parse::<Transaction>();
    let transaction = transaction.expect("BB records only a whole transaction");
    for spent in transaction.spends() {
        match daemon.confirmations(spent) {
            Confirmations::InWallet(_) => {}
            Confirmations::NotInWallet if daemon.is_synchronized() => return AddAgain::LeftOut,
            Confirmations::NotInWallet | Confirmations::NoAnswer => return AddAgain::NoAnswer,
        }
    }
    let added = daemon.add_transaction(sent);
    added.map_or(AddAgain::NoAnswer, |()| AddAgain::Added)
}

fn add_and_broadcast(daemon: &impl ElectrumRpc, transaction: &PayoutTransaction) {
    let _ = daemon.add_transaction(transaction);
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
    electrum: Option<&InWrite<'_, impl ElectrumRpc>>,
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
    electrum: Option<&InWrite<'_, impl ElectrumRpc>>,
    now: Time,
) -> Result<Option<Sats>, Error> {
    let held = write.lot(lot)?;
    if let Some(held) = held
        && let Some(daemon) = daemon_for(electrum, &held)
    {
        if held.is_custody_reserve_payout_due() {
            daemon.send_custody_reserve_after_commit(lot);
        }
        return Ok(None);
    }
    make_custody_reserve_payout_if_due(write, lot, electrum, now)
}

pub(super) fn acknowledge(
    write: &mut Write<'_>,
    lot: LotId,
    payout: LotEventId,
    onchain_fee: Option<Sats>,
    electrum: Option<&InWrite<'_, impl ElectrumRpc>>,
    now: Time,
) -> Result<Option<Recorded>, Error> {
    let held = write.lot(lot)?;
    let acknowledged = held.as_ref().and_then(|lot| lot.payout(payout));
    let Some(acknowledged) =
        acknowledged.filter(|payout| payout.takes_acknowledgement(onchain_fee))
    else {
        return Ok(None);
    };
    let acknowledgement = LotEvent::PayoutAcknowledgement {
        payout,
        onchain_fee,
    };
    let id = write.append(lot, now, acknowledgement)?;
    if acknowledged.transaction().is_none()
        && let Some(allocations) = acknowledged.allocations()
    {
        purchase::tell_sent(write, allocations, now)?;
    }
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
