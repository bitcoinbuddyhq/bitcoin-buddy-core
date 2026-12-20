//! Pay now, the payout batch that falls due, the reserve address, the custody-reserve payout, and
//! the payout acknowledgement.

use std::collections::BTreeMap;

use crate::adapters::sqlite::{Error, Write};
use crate::domain::MainnetAddress;
use crate::domain::lot::{Lot, LotEvent, LotEventId, LotId, PayoutOutput, Time};
use crate::domain::money::Sats;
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

/// The reserve address, and the sats of the custody-reserve payout when this returned it.
pub(super) fn give_reserve_address(
    write: &mut Write<'_>,
    lot: LotId,
    address: MainnetAddress,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<(LotEventId, Option<Sats>)>, Error> {
    let held = write.lot(lot)?;
    if !held.is_some_and(|lot| lot.takes_reserve_address()) {
        return Ok(None);
    }
    let given = write.append(lot, now, LotEvent::ReserveAddress { address })?;
    let returned = return_custody_reserve_payout_if_due(write, lot, electrum, now)?;
    Ok(Some((given, returned)))
}

/// The sats of the custody-reserve payout, or none when it is not due, or while the Electrum
/// plugin is on.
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

/// The payout acknowledgement, and the sats of the custody-reserve payout when this returned it.
pub(super) fn acknowledge(
    write: &mut Write<'_>,
    lot: LotId,
    payout: LotEventId,
    onchain_fee: Option<Sats>,
    electrum: Option<&impl ElectrumRpc>,
    now: Time,
) -> Result<Option<(LotEventId, Option<Sats>)>, Error> {
    let held = write.lot(lot)?;
    let held = held.as_ref().and_then(|lot| lot.payout(payout));
    if !held.is_some_and(|payout| payout.takes_acknowledgement(onchain_fee)) {
        return Ok(None);
    }
    let acknowledgement = LotEvent::PayoutAcknowledgement {
        payout,
        onchain_fee,
    };
    let acknowledged = write.append(lot, now, acknowledgement)?;
    let returned = return_custody_reserve_payout_if_due(write, lot, electrum, now)?;
    Ok(Some((acknowledged, returned)))
}
