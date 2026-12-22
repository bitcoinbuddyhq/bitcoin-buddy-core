use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{Offering, Recorded};
use bitcoin_buddy::domain::money::FiatPerBitcoin;

pub fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: FiatPerBitcoin::per_bitcoin(7_500_000.into()).unwrap(),
        purchase_cost: 80_000.into(),
        base_price: FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap(),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}
