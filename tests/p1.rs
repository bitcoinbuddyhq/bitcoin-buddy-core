mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::CustodyMode;
use bitcoin_buddy::domain::{NewIntroduction, NewP1, P1, P1Id};
use rusqlite::Connection;
use support::Folder;

const ADA: &str = "1 +910000000001 Ada North 3% 10000 custody";
const BEA: &str = "2 +910000000002 Bea East 5% 5000 self-custody";
const CID_INTRODUCED_BY_ADA: &str =
    "2 +910000000003 Cid West 3% 10000 custody introduced by +910000000001";
const CID_AFTER_ADA_AND_BEA: &str =
    "3 +910000000003 Cid West 3% 10000 custody introduced by +910000000001, referral share 50%";
const BEA_DEACTIVATED: &str = "2 +910000000002 Bea East 5% 5000 self-custody deactivated";
const CID_DEACTIVATED: &str = "3 +910000000003 Cid West 3% 10000 custody \
    introduced by +910000000001, referral share 50% deactivated";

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
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn bea() -> NewP1 {
    NewP1 {
        signal_number: "+910000000002".parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn cid(referral_share: Option<&str>) -> NewP1 {
    NewP1 {
        signal_number: "+910000000003".parse().unwrap(),
        display_name: "Cid".to_owned(),
        nickname: "West".to_owned(),
        introduction: Some(NewIntroduction {
            referring_p1: "+910000000001".parse().unwrap(),
            referral_share: referral_share.map(|share| share.parse().unwrap()),
        }),
        ..ada()
    }
}

fn add_after_ada(p1: NewP1) -> (Option<P1Id>, Vec<String>) {
    let (_folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    let added = bb.add_p1(p1).unwrap();
    (added, p1s(&bb))
}

fn after_ada_bea_and_cid() -> (Folder, Bb) {
    let (folder, mut bb) = fresh();
    for p1 in [ada(), bea(), cid(None)] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    (folder, bb)
}

fn p1s(bb: &Bb) -> Vec<String> {
    let row = |(id, p1): &(P1Id, P1)| {
        let amount = p1.default_trade_amount.get().get();
        let (number, premium) = (&p1.signal_number, p1.base_premium.get());
        let (name, nickname, mode) = (&p1.display_name, &p1.nickname, p1.custody_mode);
        let introduction = match &p1.introduction {
            Some(introduction) => format!(
                " introduced by {}, referral share {}",
                introduction.referring_p1,
                introduction.referral_share.get()
            ),
            None => String::new(),
        };
        let deactivated = if p1.deactivated { " deactivated" } else { "" };
        format!(
            "{} {number} {name} {nickname} {premium} {amount} {mode}{introduction}{deactivated}",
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
    bb.add_p1(bea()).unwrap().unwrap();
    assert_eq!(p1s(&bb), [ADA, BEA]);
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
fn after_ada_nickname_north_for_910000000002_does_not_add_a_p1() {
    let p1 = NewP1 {
        nickname: "north".to_owned(),
        ..bea()
    };
    assert_eq!(add_after_ada(p1), (None, vec![ADA.to_owned()]));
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

#[test]
fn cid_introduced_by_ada_with_the_referral_share_omitted_is_a_p1c_with_referral_share_50_percent() {
    let cid_added = format!("{CID_INTRODUCED_BY_ADA}, referral share 50%");
    assert_eq!(
        add_after_ada(cid(None)),
        (Some(P1Id(2)), vec![ADA.to_owned(), cid_added])
    );
}

#[test]
fn a_referral_share_of_0_percent_records_0_percent() {
    let cid_added = format!("{CID_INTRODUCED_BY_ADA}, referral share 0%");
    assert_eq!(
        add_after_ada(cid(Some("0%"))),
        (Some(P1Id(2)), vec![ADA.to_owned(), cid_added])
    );
}

#[test]
fn a_referral_share_of_100_percent_records_100_percent() {
    let cid_added = format!("{CID_INTRODUCED_BY_ADA}, referral share 100%");
    assert_eq!(
        add_after_ada(cid(Some("100%"))),
        (Some(P1Id(2)), vec![ADA.to_owned(), cid_added])
    );
}

#[test]
fn a_referral_share_of_2_5_percent_records_2_5_percent() {
    let cid_added = format!("{CID_INTRODUCED_BY_ADA}, referral share 2.5%");
    assert_eq!(
        add_after_ada(cid(Some("2.5%"))),
        (Some(P1Id(2)), vec![ADA.to_owned(), cid_added])
    );
}

#[test]
fn an_introduction_of_910000000009_adds_no_p1c_and_no_p1() {
    let p1 = NewP1 {
        introduction: Some(NewIntroduction {
            referring_p1: "+910000000009".parse().unwrap(),
            referral_share: None,
        }),
        ..cid(None)
    };
    assert_eq!(add_after_ada(p1), (None, vec![ADA.to_owned()]));
}

#[test]
fn referral_share_101_percent_does_not_add_a_p1c() {
    assert_eq!(
        add_after_ada(cid(Some("101%"))),
        (None, vec![ADA.to_owned()])
    );
}

#[test]
fn after_ada_the_database_file_refuses_another_p1_row_with_nickname_north() {
    let (folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    drop(bb);
    let bea_as_north = "INSERT INTO p1
        (signal_number, display_name, nickname, base_premium, default_trade_amount, custody_mode)
        VALUES ('+910000000002', 'Bea', 'north', '5%', 5000, 'self-custody')";
    let connection = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let refused = connection
        .execute(bea_as_north, ())
        .map_err(|err| err.to_string());
    assert_eq!(
        refused,
        Err("UNIQUE constraint failed: p1.nickname".to_owned())
    );
}

#[test]
fn deactivating_910000000002_keeps_that_p1_recorded_and_deactivated() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let deactivated = bb.deactivate_p1(&"+910000000002".parse().unwrap());
    assert_eq!(
        (deactivated.unwrap(), p1s(&bb)),
        (
            Some(P1Id(2)),
            vec![
                ADA.to_owned(),
                BEA_DEACTIVATED.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ]
        )
    );
}

#[test]
fn deactivating_910000000003_keeps_that_p1c_recorded_introduced_by_910000000001_and_deactivated() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let deactivated = bb.deactivate_p1(&"+910000000003".parse().unwrap());
    assert_eq!(
        (deactivated.unwrap(), p1s(&bb)),
        (
            Some(P1Id(3)),
            vec![ADA.to_owned(), BEA.to_owned(), CID_DEACTIVATED.to_owned()]
        )
    );
}

#[test]
fn deactivating_910000000009_creates_no_p1() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let deactivated = bb.deactivate_p1(&"+910000000009".parse().unwrap());
    assert_eq!(
        (deactivated.unwrap(), p1s(&bb)),
        (
            None,
            vec![
                ADA.to_owned(),
                BEA.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ]
        )
    );
}
