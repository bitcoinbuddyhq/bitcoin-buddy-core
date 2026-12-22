use crate::domain::currency::Currency;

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
    pub(super) signal_number: &'static str,
}

const RUPEE_EXAMPLES: Examples = Examples {
    default_minimum_buy: "2,500",
    fiat_amount: "10,000",
    account_cap: "40,000",
    payment_slot: "5,000",
    acquisition_price: "92,00,000",
    base_price: "95,00,000",
    fiat_account: "a UPI ID or NEFT bank details",
    signal_number: "+91 00000 00000",
};

const DOLLAR_EXAMPLES: Examples = Examples {
    default_minimum_buy: "50",
    fiat_amount: "200",
    account_cap: "800",
    payment_slot: "100",
    acquisition_price: "92,000",
    base_price: "95,000",
    fiat_account: "a Zelle email or ACH bank details",
    // Reserved for fiction.
    signal_number: "+1 202 555 0123",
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
    /// P2 picked the desk currency.
    Set,
    /// P2 had picked the desk currency, so it stays as it was.
    AlreadyPicked,
}
