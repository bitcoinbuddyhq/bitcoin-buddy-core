use bitcoin_buddy::domain::money::FiatPerBitcoin;

pub fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}
