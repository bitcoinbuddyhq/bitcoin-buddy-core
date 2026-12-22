use bitcoin_buddy::domain::NewP1;
use bitcoin_buddy::domain::lot::CustodyMode;

pub const WREN: &str = "+910000000005";

/// The worked self-custody P1.
pub fn wren() -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}
