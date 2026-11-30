mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::CustodyMode;
use bitcoin_buddy::domain::{NewP1, P1, P1Id};
use support::Folder;

const ADA: &str = "1 +910000000001 Ada North 3% 10000 custody";

fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    (folder, bb)
}

/// Adds `p1` to a new database, and returns what the command added and each P1 read back.
fn add_alone(p1: NewP1) -> (Option<P1Id>, Vec<String>) {
    let (_folder, mut bb) = fresh();
    let added = bb.add_p1(p1).unwrap();
    (added, p1s(&bb))
}

fn ada() -> NewP1 {
    NewP1 {
        signal_number: "+910000000001".parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

/// Each P1 as its id, Signal number, display name, nickname, base premium, default trade amount,
/// and custody mode.
fn p1s(bb: &Bb) -> Vec<String> {
    let row = |(id, p1): &(P1Id, P1)| {
        let amount = p1.default_trade_amount.get().get();
        let (number, premium) = (&p1.signal_number, p1.base_premium.get());
        let (name, nickname, mode) = (&p1.display_name, &p1.nickname, p1.custody_mode);
        format!(
            "{} {number} {name} {nickname} {premium} {amount} {mode}",
            id.0
        )
    };
    bb.p1s().unwrap().iter().map(row).collect()
}

#[test]
fn ada_with_no_introduction_is_a_p1_with_those_values() {
    assert_eq!(add_alone(ada()), (Some(P1Id(1)), vec![ADA.to_owned()]));
}

#[test]
fn bea_in_self_custody_with_no_introduction_is_a_p1_with_those_values() {
    let (_folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    let bea = NewP1 {
        signal_number: "+910000000002".parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    };
    bb.add_p1(bea).unwrap().unwrap();
    let bea = "2 +910000000002 Bea East 5% 5000 self-custody";
    assert_eq!(p1s(&bb), [ADA, bea]);
}

#[test]
fn base_premium_2_5_percent_records_a_p1() {
    let dee = NewP1 {
        signal_number: "+910000000004".parse().unwrap(),
        display_name: "Dee".to_owned(),
        nickname: "South".to_owned(),
        base_premium: "2.5%".parse().unwrap(),
        ..ada()
    };
    let dee_added = "1 +910000000004 Dee South 2.5% 10000 custody".to_owned();
    assert_eq!(add_alone(dee), (Some(P1Id(1)), vec![dee_added]));
}

#[test]
fn a_second_add_of_910000000001_does_not_create_another_p1() {
    let (_folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    let second = bb.add_p1(ada()).unwrap();
    assert_eq!((second, p1s(&bb)), (None, vec![ADA.to_owned()]));
}

#[test]
fn base_premium_0_5_percent_does_not_add_a_p1() {
    let p1 = NewP1 {
        base_premium: "0.5%".parse().unwrap(),
        ..ada()
    };
    assert_eq!(add_alone(p1), (None, vec![]));
}

#[test]
fn base_premium_6_percent_does_not_add_a_p1() {
    let p1 = NewP1 {
        base_premium: "6%".parse().unwrap(),
        ..ada()
    };
    assert_eq!(add_alone(p1), (None, vec![]));
}

#[test]
fn default_trade_amount_999_does_not_add_a_p1() {
    let p1 = NewP1 {
        default_trade_amount: 999.into(),
        ..ada()
    };
    assert_eq!(add_alone(p1), (None, vec![]));
}

#[test]
fn default_trade_amount_1000_adds_a_p1() {
    let p1 = NewP1 {
        default_trade_amount: 1_000.into(),
        ..ada()
    };
    let added = "1 +910000000001 Ada North 3% 1000 custody".to_owned();
    assert_eq!(add_alone(p1), (Some(P1Id(1)), vec![added]));
}

#[test]
fn default_trade_amount_2499_adds_a_p1() {
    let p1 = NewP1 {
        default_trade_amount: 2_499.into(),
        ..ada()
    };
    let added = "1 +910000000001 Ada North 3% 2499 custody".to_owned();
    assert_eq!(add_alone(p1), (Some(P1Id(1)), vec![added]));
}

#[test]
fn default_trade_amount_50000_adds_a_p1() {
    let p1 = NewP1 {
        default_trade_amount: 50_000.into(),
        ..ada()
    };
    let added = "1 +910000000001 Ada North 3% 50000 custody".to_owned();
    assert_eq!(add_alone(p1), (Some(P1Id(1)), vec![added]));
}

#[test]
fn default_trade_amount_50001_does_not_add_a_p1() {
    let p1 = NewP1 {
        default_trade_amount: 50_001.into(),
        ..ada()
    };
    assert_eq!(add_alone(p1), (None, vec![]));
}
