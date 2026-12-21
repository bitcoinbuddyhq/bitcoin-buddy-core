use crate::adapters::sqlite::{Error, Write};
use crate::domain::currency::Currency;
use crate::domain::lot::Time;

/// What P2's set-the-desk-currency command did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeskCurrencyOutcome {
    /// The desk currency is the one asked for.
    Set,
    /// An inventory lot or a P1 is recorded, so the desk currency stays as it was.
    Fixed,
}

pub(super) fn set_desk(
    write: &mut Write<'_>,
    currency: Currency,
    now: Time,
) -> Result<DeskCurrencyOutcome, Error> {
    if write.desk_currency()? == currency {
        return Ok(DeskCurrencyOutcome::Set);
    }
    if !write.lots()?.is_empty() || !write.p1s()?.is_empty() {
        return Ok(DeskCurrencyOutcome::Fixed);
    }
    write.replace_desk_currency(currency, now)?;
    Ok(DeskCurrencyOutcome::Set)
}
