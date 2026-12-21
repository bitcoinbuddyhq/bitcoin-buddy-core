mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{AcceptanceOutcome, Bb, Request};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{CustodyMode, Offering, Recorded, Screenshot, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{
    File, Message, NewIntroduction, NewP1, P1, P1Id, SendFile, Sender, SignalNumber,
};
use bitcoin_buddy::ports::PriceOracle;
use onboarded::add_onboarded;
use rusqlite::Connection;
use sends::{answer_sends, answer_sends_until};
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

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

/// A fresh desk where P2 picked rupees.
fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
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

fn after_910000000002_is_deactivated() -> (Folder, Bb) {
    let (folder, mut bb) = after_ada_bea_and_cid();
    let bea = "+910000000002".parse().unwrap();
    bb.deactivate_p1(&bea).unwrap().unwrap();
    answer_sends(&mut bb);
    (folder, bb)
}

fn other(number: &str) -> Sender {
    Sender::Other(number.parse().unwrap())
}

fn send(bb: &mut Bb, sender: Sender, text: &str) -> Option<String> {
    send_with(bb, &NoSpot, sender, text)
}

fn send_with(bb: &mut Bb, oracle: &impl PriceOracle, sender: Sender, text: &str) -> Option<String> {
    let message = Message {
        sender,
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), oracle)
        .unwrap();
    answer_sends(bb).pop()
}

fn at_8000000() -> FixedSpot {
    let spot = FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap();
    FixedSpot::new(Some(spot))
}

fn worked_lot() -> Recorded {
    let rate = |fiat: u64| FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap();
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: rate(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: rate(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn reservations(bb: &Bb) -> Vec<(u64, usize)> {
    let lots = bb.lots().unwrap();
    let lot = |(_, lot): &(_, bitcoin_buddy::domain::lot::Lot)| {
        (lot.reserved_fiat().get(), lot.open_sales().count())
    };
    lots.iter().map(lot).collect()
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
        VALUES ('+910000000002', 'Bea', 'north', 500, 5000, 'self-custody')";
    let connection = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let refused = connection
        .execute(bea_as_north, ())
        .map_err(|err| err.to_string());
    assert_eq!(
        refused,
        Err("UNIQUE constraint failed: p1.nickname".to_owned())
    );
}

fn stored_after_ada(p1: NewP1, column: &str) -> u32 {
    let (folder, mut bb) = fresh();
    for p1 in [ada(), p1] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    let file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let select = format!("SELECT {column} FROM p1 WHERE id = 2");
    file.query_row(&select, (), |row| row.get(0)).unwrap()
}

#[test]
fn the_p1_table_holds_a_base_premium_of_5_percent_as_500_and_referral_shares_of_50_and_2_5_percent_as_5000_and_250()
 {
    assert_eq!(
        (
            stored_after_ada(bea(), "base_premium"),
            stored_after_ada(cid(None), "referral_share"),
            stored_after_ada(cid(Some("2.5%")), "referral_share")
        ),
        (500, 5_000, 250)
    );
}

fn taken_after_ada(values: [&str; 5], insert: fn(&str) -> String) -> Vec<&str> {
    let (folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    drop(bb);
    let mut connection = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let mut takes = |value: &str| {
        let transaction = connection.transaction().unwrap();
        let taken = transaction.execute(&insert(value), ()).is_ok();
        transaction.rollback().unwrap();
        taken
    };
    values.into_iter().filter(|value| takes(value)).collect()
}

#[test]
fn after_ada_the_database_file_takes_base_premium_100_and_500_and_refuses_99_501_and_abc() {
    let taken = taken_after_ada(["99", "100", "500", "501", "'abc'"], |base_premium| {
        format!(
            "INSERT INTO p1
            (signal_number, display_name, nickname, base_premium, default_trade_amount,
                custody_mode)
            VALUES ('+910000000002', 'Bea', 'East', {base_premium}, 5000, 'self-custody')"
        )
    });
    assert_eq!(taken, ["100", "500"]);
}

#[test]
fn after_ada_the_database_file_takes_referral_share_0_and_10000_and_refuses_minus_1_10001_and_abc()
{
    let taken = taken_after_ada(["-1", "0", "10000", "10001", "'abc'"], |referral_share| {
        format!(
            "INSERT INTO p1
            (signal_number, display_name, nickname, base_premium, referring_p1, referral_share,
                default_trade_amount, custody_mode)
            VALUES ('+910000000002', 'Bea', 'East', 500, 1, {referral_share}, 5000, 'self-custody')"
        )
    });
    assert_eq!(taken, ["0", "10000"]);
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

#[test]
fn given_an_open_sale_of_46480_for_910000000001_deactivating_it_leaves_that_p1_active_and_the_sale_open()
 {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let ada = "+910000000001".parse().unwrap();
    let request = Request::Fiat(46_480.into());
    bb.open_sale(&ada, request, None, Time(0), &at_8000000())
        .unwrap();
    bb.deactivate_p1(&ada).unwrap();
    assert_eq!(
        (p1s(&bb), reservations(&bb)),
        (
            vec![
                ADA.to_owned(),
                BEA.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ],
            vec![(46_480, 1)]
        )
    );
}

#[test]
fn a_bitcoin_address_from_910000000002_deactivated_at_the_address_prompt_gets_no_reply_and_opens_no_sale()
 {
    let (_folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    add_onboarded(&mut bb, bea());
    bb.add_p1(cid(None)).unwrap().unwrap();
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let oracle = at_8000000();
    for text in ["trade", "1", "1"] {
        send_with(&mut bb, &oracle, other("+910000000002"), text);
    }
    let prompt = send_with(&mut bb, &oracle, other("+910000000002"), "1");
    bb.deactivate_p1(&"+910000000002".parse().unwrap())
        .unwrap()
        .unwrap();
    answer_sends(&mut bb);
    let address = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
    let reply = send_with(&mut bb, &oracle, other("+910000000002"), address);
    assert_eq!(
        (prompt.as_deref(), reply, reservations(&bb)),
        (Some(ADDRESS_PROMPT), None, vec![(0, 0)])
    );
}

fn record_the_offered_lot(bb: &mut Bb) {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    let offered = Recorded {
        offering: Offering::Offered(Screenshot::try_from(&file).unwrap()),
        ..worked_lot()
    };
    bb.record_lot(offered, Time(0)).unwrap();
}

fn with_an_offer_queued_to_910000000002() -> (Folder, Bb) {
    let (folder, mut bb) = fresh();
    bb.add_p1(ada()).unwrap().unwrap();
    add_onboarded(&mut bb, bea());
    bb.add_p1(cid(None)).unwrap().unwrap();
    answer_sends(&mut bb);
    record_the_offered_lot(&mut bb);
    (folder, bb)
}

fn accepts(bb: &mut Bb, number: &str) -> Option<AcceptanceOutcome> {
    let address = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"
        .parse()
        .unwrap();
    bb.accept_offer(&number.parse().unwrap(), None, Some(address), Time(0))
        .unwrap()
}

fn sends(bb: &mut Bb, until: Time) -> Vec<(Time, String, String)> {
    let sent = answer_sends_until(bb, None, until).into_iter();
    sent.map(|(at, to, body, _)| (at, to, body)).collect()
}

fn desk_note(at: i64, to: &str) -> (Time, String, String) {
    (Time(at), to.to_owned(), "Desk note".to_owned())
}

#[test]
fn after_910000000002_is_deactivated_an_acceptance_of_the_offer_already_sent_opens_no_sale() {
    let (_folder, mut bb) = with_an_offer_queued_to_910000000002();
    answer_sends(&mut bb);
    bb.deactivate_p1(&"+910000000002".parse().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        (accepts(&mut bb, "+910000000002"), reservations(&bb)),
        (None, vec![(0, 0)])
    );
}

#[test]
fn deactivating_910000000002_removes_the_offer_queued_to_that_p1_and_an_acceptance_opens_no_sale() {
    let (_folder, mut bb) = with_an_offer_queued_to_910000000002();
    bb.deactivate_p1(&"+910000000002".parse().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            sends(&mut bb, Time(0)),
            accepts(&mut bb, "+910000000002"),
            reservations(&bb)
        ),
        (vec![], None, vec![(0, 0)])
    );
}

#[test]
fn deactivating_910000000002_removes_desk_note_queued_to_that_p1_and_910000000001_and_910000000003_get_theirs()
 {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    answer_sends(&mut bb);
    bb.announce("Desk note", None, Time(0)).unwrap();
    let mut sent = sends(&mut bb, Time(0));
    bb.deactivate_p1(&"+910000000002".parse().unwrap())
        .unwrap()
        .unwrap();
    sent.extend(sends(&mut bb, Time(30_000)));
    assert_eq!(
        sent,
        [
            desk_note(0, "+910000000001"),
            desk_note(30_000, "+910000000003")
        ]
    );
}

#[test]
fn given_an_open_sale_for_910000000001_deactivating_it_leaves_desk_note_queued_to_that_p1() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    answer_sends(&mut bb);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let ada = "+910000000001".parse().unwrap();
    let request = Request::Fiat(46_480.into());
    bb.open_sale(&ada, request, None, Time(0), &at_8000000())
        .unwrap();
    bb.announce("Desk note", None, Time(0)).unwrap();
    let deactivated = bb.deactivate_p1(&ada).unwrap();
    assert_eq!(
        (deactivated, sends(&mut bb, Time(0))),
        (None, vec![desk_note(0, "+910000000001")])
    );
}

#[test]
fn deactivating_p2_s_own_number_910000000000_leaves_the_i_ve_paid_notice_queued_to_p2() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let p2: SignalNumber = "+910000000000".parse().unwrap();
    send(&mut bb, Sender::P2(p2.clone()), "menu");
    let own_number = NewP1 {
        signal_number: p2.clone(),
        display_name: "Desk".to_owned(),
        nickname: "Desk".to_owned(),
        ..bea()
    };
    bb.add_p1(own_number).unwrap().unwrap();
    answer_sends(&mut bb);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let ada = "+910000000001".parse().unwrap();
    let request = Request::Fiat(46_480.into());
    bb.open_sale(&ada, request, None, Time(0), &at_8000000())
        .unwrap();
    bb.mark_paid(&ada, Time(0)).unwrap().unwrap();
    bb.deactivate_p1(&p2).unwrap().unwrap();
    let notice = "North marked I've paid on a sale of Rs. 46,480. Check p2-lot@fixture, then confirm the fiat in Open sales.";
    assert_eq!(
        sends(&mut bb, Time(0)),
        [(Time(0), "+910000000000".to_owned(), notice.to_owned())]
    );
}

#[test]
fn a_bitcoin_address_from_910000000002_deactivated_at_an_offer_s_address_prompt_gets_no_reply_and_opens_no_sale()
 {
    let (_folder, mut bb) = with_an_offer_queued_to_910000000002();
    answer_sends(&mut bb);
    let prompt = send(&mut bb, other("+910000000002"), "1");
    bb.deactivate_p1(&"+910000000002".parse().unwrap())
        .unwrap()
        .unwrap();
    let address = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
    let reply = send(&mut bb, other("+910000000002"), address);
    assert_eq!(
        (prompt.as_deref(), reply, reservations(&bb)),
        (Some(ADDRESS_PROMPT), None, vec![(0, 0)])
    );
}

#[test]
fn with_910000000002_deactivated_trade_from_910000000001_gets_the_p1_menu() {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    let reply = send(&mut bb, other("+910000000001"), "trade");
    assert_eq!(reply.as_deref(), Some(P1_MENU));
}

#[test]
fn with_910000000002_deactivated_menu_from_p2_gets_the_p2_main_menu() {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    let p2 = Sender::P2("+910000000000".parse().unwrap());
    assert_eq!(send(&mut bb, p2, "menu").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn a_message_from_deactivated_910000000002_gets_no_reply() {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    assert_eq!(send(&mut bb, other("+910000000002"), "trade"), None);
}

#[test]
fn a_message_from_910000000009_which_is_neither_p2_nor_a_p1_gets_no_reply() {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    assert_eq!(send(&mut bb, other("+910000000009"), "trade"), None);
}

fn set_amount(bb: &mut Bb, number: &str, amount: u64) -> Option<P1Id> {
    let number = number.parse().unwrap();
    bb.set_default_trade_amount(&number, amount.into()).unwrap()
}

fn set_premium(bb: &mut Bb, number: &str, premium: &str) -> Option<P1Id> {
    let number = number.parse().unwrap();
    bb.set_base_premium(&number, premium.parse().unwrap())
        .unwrap()
}

#[test]
fn confirming_25000_for_910000000001_records_25000_and_910000000002_stays_5000() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_amount(&mut bb, "+910000000001", 25_000);
    assert_eq!(
        (set, p1s(&bb)),
        (
            Some(P1Id(1)),
            vec![
                "1 +910000000001 Ada North 3% 25000 custody".to_owned(),
                BEA.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ]
        )
    );
}

#[test]
fn confirming_8000_for_910000000009_creates_no_p1() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_amount(&mut bb, "+910000000009", 8_000);
    assert_eq!(
        (set, p1s(&bb)),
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

#[test]
fn after_910000000002_is_deactivated_confirming_8000_leaves_5000() {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    let set = set_amount(&mut bb, "+910000000002", 8_000);
    assert_eq!(
        (set, p1s(&bb)),
        (
            None,
            vec![
                ADA.to_owned(),
                BEA_DEACTIVATED.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ]
        )
    );
}

#[test]
fn confirming_50000_for_910000000001_records_50000() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_amount(&mut bb, "+910000000001", 50_000);
    let ada = "1 +910000000001 Ada North 3% 50000 custody";
    assert_eq!((set, p1s(&bb)[0].as_str()), (Some(P1Id(1)), ada));
}

#[test]
fn after_50000_confirming_50001_for_910000000001_leaves_50000() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    set_amount(&mut bb, "+910000000001", 50_000).unwrap();
    let set = set_amount(&mut bb, "+910000000001", 50_001);
    let ada = "1 +910000000001 Ada North 3% 50000 custody";
    assert_eq!((set, p1s(&bb)[0].as_str()), (None, ada));
}

#[test]
fn after_50000_confirming_999_for_910000000001_leaves_50000() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    set_amount(&mut bb, "+910000000001", 50_000).unwrap();
    let set = set_amount(&mut bb, "+910000000001", 999);
    let ada = "1 +910000000001 Ada North 3% 50000 custody";
    assert_eq!((set, p1s(&bb)[0].as_str()), (None, ada));
}

#[test]
fn confirming_1000_for_910000000002_records_1000() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_amount(&mut bb, "+910000000002", 1_000);
    let bea = "2 +910000000002 Bea East 5% 1000 self-custody";
    assert_eq!((set, p1s(&bb)[1].as_str()), (Some(P1Id(2)), bea));
}

#[test]
fn confirming_2499_for_910000000002_records_2499() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_amount(&mut bb, "+910000000002", 2_499);
    let bea = "2 +910000000002 Bea East 5% 2499 self-custody";
    assert_eq!((set, p1s(&bb)[1].as_str()), (Some(P1Id(2)), bea));
}

#[test]
fn confirming_4_percent_for_910000000001_records_4_percent_and_910000000002_stays_5_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_premium(&mut bb, "+910000000001", "4%");
    assert_eq!(
        (set, p1s(&bb)),
        (
            Some(P1Id(1)),
            vec![
                "1 +910000000001 Ada North 4% 10000 custody".to_owned(),
                BEA.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ]
        )
    );
}

#[test]
fn confirming_4_percent_for_910000000009_creates_no_p1() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_premium(&mut bb, "+910000000009", "4%");
    assert_eq!(
        (set, p1s(&bb)),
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

#[test]
fn after_910000000002_is_deactivated_confirming_4_percent_leaves_5_percent() {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    let set = set_premium(&mut bb, "+910000000002", "4%");
    assert_eq!(
        (set, p1s(&bb)),
        (
            None,
            vec![
                ADA.to_owned(),
                BEA_DEACTIVATED.to_owned(),
                CID_AFTER_ADA_AND_BEA.to_owned()
            ]
        )
    );
}

#[test]
fn confirming_2_5_percent_for_910000000001_records_2_5_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    let set = set_premium(&mut bb, "+910000000001", "2.5%");
    let ada = "1 +910000000001 Ada North 2.5% 10000 custody";
    assert_eq!((set, p1s(&bb)[0].as_str()), (Some(P1Id(1)), ada));
}

#[test]
fn after_2_5_percent_confirming_0_5_percent_for_910000000001_leaves_2_5_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    set_premium(&mut bb, "+910000000001", "2.5%").unwrap();
    let set = set_premium(&mut bb, "+910000000001", "0.5%");
    let ada = "1 +910000000001 Ada North 2.5% 10000 custody";
    assert_eq!((set, p1s(&bb)[0].as_str()), (None, ada));
}

#[test]
fn after_2_5_percent_confirming_6_percent_for_910000000001_leaves_2_5_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid();
    set_premium(&mut bb, "+910000000001", "2.5%").unwrap();
    let set = set_premium(&mut bb, "+910000000001", "6%");
    let ada = "1 +910000000001 Ada North 2.5% 10000 custody";
    assert_eq!((set, p1s(&bb)[0].as_str()), (None, ada));
}

fn note_png() -> File {
    File {
        id: "5c1e0b7a.png".to_owned(),
        name: "note.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

#[test]
fn announcing_desk_note_with_no_file_counts_2_and_queues_that_body_alone_to_910000000001_at_once_then_910000000003_15_seconds_later()
 {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    let count = bb.announce("Desk note", None, Time(0)).unwrap();
    assert_eq!(
        (count, answer_sends_until(&mut bb, None, Time(15_000))),
        (
            2,
            vec![
                (
                    Time(0),
                    "+910000000001".to_owned(),
                    "Desk note".to_owned(),
                    None
                ),
                (
                    Time(15_000),
                    "+910000000003".to_owned(),
                    "Desk note".to_owned(),
                    None
                ),
            ]
        )
    );
}

#[test]
fn announcing_desk_note_with_note_png_includes_that_file_in_the_send_to_910000000001_and_to_910000000003()
 {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    bb.announce("Desk note", Some(&note_png()), Time(0))
        .unwrap();
    let note_png = Some(SendFile::Held(note_png()));
    let sent = answer_sends_until(&mut bb, None, Time(15_000)).into_iter();
    assert_eq!(
        sent.map(|(_, to, body, file)| (to, body, file))
            .collect::<Vec<_>>(),
        vec![
            (
                "+910000000001".to_owned(),
                "Desk note".to_owned(),
                note_png.clone()
            ),
            ("+910000000003".to_owned(), "Desk note".to_owned(), note_png),
        ]
    );
}

#[test]
fn with_910000000001_and_910000000003_deactivated_as_well_announcing_desk_note_counts_0_and_queues_nothing()
 {
    let (_folder, mut bb) = after_910000000002_is_deactivated();
    for number in ["+910000000001", "+910000000003"] {
        bb.deactivate_p1(&number.parse().unwrap()).unwrap().unwrap();
    }
    let count = bb.announce("Desk note", None, Time(0)).unwrap();
    assert_eq!((count, answer_sends(&mut bb)), (0, vec![]));
}
