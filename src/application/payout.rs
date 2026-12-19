//! Pay now, the payout batch that falls due, and the payout acknowledgement.

use std::collections::BTreeMap;

use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{Lot, LotEvent, LotEventId, LotId, PayoutOutput, Time};
use crate::domain::money::Sats;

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

pub(super) fn acknowledge(
    write: &mut Write<'_>,
    lot: LotId,
    payout: LotEventId,
    onchain_fee: Option<Sats>,
    now: Time,
) -> Result<Option<LotEventId>, Error> {
    let held = write.lot(lot)?;
    let held = held.as_ref().and_then(|lot| lot.payout(payout));
    if !held.is_some_and(|payout| payout.takes_acknowledgement(onchain_fee)) {
        return Ok(None);
    }
    let acknowledgement = LotEvent::PayoutAcknowledgement {
        payout,
        onchain_fee,
    };
    Ok(Some(write.append(lot, now, acknowledgement)?))
}
