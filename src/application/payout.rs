//! Pay now, the payout batch that falls due, the reserve address, the custody-reserve payout, and
//! the payout acknowledgement.

use std::collections::BTreeMap;

use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{Lot, LotEvent, LotEventId, LotId, LotState, PayoutOutput, Time};
use crate::domain::money::{Percent, Sats};
use crate::domain::{MainnetAddress, P1Id};
use crate::ports::ElectrumRpc;

/// The payout batch and its sats, or none when that lot has no unpaid sale allocation.
pub(super) fn pay_now(
    write: &mut Write<'_>,
    lot: LotId,
    now: Time,
) -> Result<Option<(LotEventId, Sats)>, Error> {
    let held = write.lot(lot)?;
    let unpaid = held.as_ref().map(Lot::unpaid_allocations);
    let Some(unpaid) = unpaid.filter(|unpaid| !unpaid.is_empty()) else {
        return Ok(None);
    };
    let sats = unpaid.values().map(|output| output.sats).sum();
    Ok(Some((return_batch(write, lot, unpaid, now)?, sats)))
}

pub(super) fn return_batch(
    write: &mut Write<'_>,
    lot: LotId,
    allocations: BTreeMap<LotEventId, PayoutOutput<'_>>,
    now: Time,
) -> Result<LotEventId, Error> {
    let batch = LotEvent::PayoutBatch {
        allocations: allocations.into_keys().collect(),
        sent: None,
    };
    write.append(lot, now, batch)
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

pub(super) fn return_custody_reserve_payout_if_due(
    write: &mut Write<'_>,
    lot: LotId,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<Sats>, Error> {
    let held = write.lot(lot)?;
    let Some(held) = held.filter(|held| electrum.is_none() && held.is_custody_reserve_payout_due())
    else {
        return Ok(None);
    };
    write.append(lot, now, LotEvent::CustodyReservePayout { sent: None })?;
    Ok(Some(held.custody_reserve_payout_sats()))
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
