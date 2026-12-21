use crate::adapters::sqlite::{Error, Write};
use crate::domain::currency::Currency;
use crate::domain::lot::Time;

/// The examples the prompts give, which differ with the desk currency.
pub(super) struct Examples {
    pub(super) default_minimum_buy: &'static str,
    /// Other amount, the default trade amount, and the fiat received.
    pub(super) fiat_amount: &'static str,
    pub(super) account_cap: &'static str,
    pub(super) payment_slot: &'static str,
    pub(super) acquisition_price: &'static str,
    pub(super) base_price: &'static str,
    pub(super) fiat_account: &'static str,
}

const RUPEE_EXAMPLES: Examples = Examples {
    default_minimum_buy: "2,500",
    fiat_amount: "10,000",
    account_cap: "40,000",
    payment_slot: "5,000",
    acquisition_price: "92,00,000",
    base_price: "95,00,000",
    fiat_account: "a UPI ID or NEFT bank details",
};

const DOLLAR_EXAMPLES: Examples = Examples {
    default_minimum_buy: "50",
    fiat_amount: "200",
    account_cap: "800",
    payment_slot: "100",
    acquisition_price: "92,000",
    base_price: "95,000",
    fiat_account: "a Zelle email or ACH bank details",
};

pub(super) const fn examples(currency: Currency) -> &'static Examples {
    match currency {
        Currency::Rupees => &RUPEE_EXAMPLES,
        Currency::Dollars => &DOLLAR_EXAMPLES,
    }
}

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
    write.forget_default_minimum_buy()?;
    write.forget_kept_spot()?;
    Ok(DeskCurrencyOutcome::Set)
}
