mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{CustodyMode, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use bitcoin_buddy::ports::PriceOracle;
use sends::{answer_sends, answer_sends_until};
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Currency
0. Go back";

const CURRENCY: &str = "\
Currency: rupees
1. Rupees
2. US dollars
0. Go back";

const DOLLARS_SET: &str = "\
Currency set to US dollars.
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Currency
0. Go back";

const RUPEES_SET: &str = "\
Currency set to rupees.
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Currency
0. Go back";

const FIXED: &str = "\
The currency is fixed once a lot or a friend is recorded.
Currency: rupees
1. Rupees
2. US dollars
0. Go back";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    send_with(bb, text, &NoSpot)
}

fn send_with(bb: &mut Bb, text: &str, oracle: &impl PriceOracle) -> Option<String> {
    send_at(bb, text, oracle, Time(0))
}

fn send_at(bb: &mut Bb, text: &str, oracle: &impl PriceOracle, now: Time) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(now), oracle).unwrap();
    answer_sends_until(bb, None, now)
        .pop()
        .map(|(_, _, body, _)| body)
}

/// P2 on Desk.
fn on_desk(bb: &mut Bb) {
    for text in ["menu", "6"] {
        send(bb, text);
    }
}

fn on_currency(bb: &mut Bb) {
    for text in ["menu", "6", "6"] {
        send(bb, text);
    }
}

fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let bb = open(&folder);
    (folder, bb)
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn the_worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn wren() -> NewP1 {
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

#[test]
fn p2_main_6_shows_desk_with_currency() {
    let (_folder, mut bb) = fresh();
    send(&mut bb, "menu");
    assert_eq!(send(&mut bb, "6").as_deref(), Some(DESK));
}

#[test]
fn desk_6_shows_currency() {
    let (_folder, mut bb) = fresh();
    on_desk(&mut bb);
    assert_eq!(send(&mut bb, "6").as_deref(), Some(CURRENCY));
}

#[test]
fn zero_on_currency_shows_desk() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    assert_eq!(send(&mut bb, "0").as_deref(), Some(DESK));
}

#[test]
fn nine_on_currency_repeats_it() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    assert_eq!(send(&mut bb, "9").as_deref(), Some(CURRENCY));
}

#[test]
fn with_no_lot_and_no_p1_2_sets_us_dollars_and_shows_desk() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(DOLLARS_SET));
}

#[test]
fn once_us_dollars_are_set_currency_shows_us_dollars() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    send(&mut bb, "2");
    let shown = send(&mut bb, "6").unwrap();
    assert_eq!(shown.lines().next(), Some("Currency: US dollars"));
}

#[test]
fn on_a_dollar_desk_1_sets_rupees_and_shows_desk() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    send(&mut bb, "2");
    send(&mut bb, "6");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(RUPEES_SET));
}

#[test]
fn on_a_rupee_desk_1_sets_rupees_and_shows_desk() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    assert_eq!(send(&mut bb, "1").as_deref(), Some(RUPEES_SET));
}

#[test]
fn bb_restarts_on_currency_and_2_sets_us_dollars() {
    let folder = Folder::fresh();
    on_currency(&mut open(&folder));
    let mut started = open(&folder);
    assert_eq!(send(&mut started, "2").as_deref(), Some(DOLLARS_SET));
}

#[test]
fn with_the_default_minimum_buy_2500_2_sets_it_to_20() {
    let (_folder, mut bb) = fresh();
    bb.set_default_minimum_buy(2_500.into(), Time(0)).unwrap();
    on_currency(&mut bb);
    send(&mut bb, "2");
    assert_eq!(bb.default_minimum_buy().unwrap().get(), 20.into());
}

#[test]
fn two_drops_the_kept_spot_and_status_fetches_spot_again() {
    let (_folder, mut bb) = fresh();
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    for text in ["menu", "6", "1", "0", "6", "2", "1"] {
        send_with(&mut bb, text, &oracle);
    }
    assert_eq!(oracle.fetches(), 2);
}

#[test]
fn with_one_recorded_lot_2_repeats_currency_and_it_stays_rupees() {
    let (_folder, mut bb) = fresh();
    bb.record_lot(the_worked_lot(), Time(0)).unwrap().unwrap();
    on_currency(&mut bb);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(FIXED));
}

#[test]
fn with_one_deactivated_p1_and_no_lot_2_repeats_currency_and_it_stays_rupees() {
    let (_folder, mut bb) = fresh();
    bb.add_p1(wren()).unwrap().unwrap();
    bb.deactivate_p1(&WREN.parse().unwrap()).unwrap().unwrap();
    answer_sends(&mut bb);
    on_currency(&mut bb);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(FIXED));
}

#[test]
fn on_a_fresh_desk_2_on_currency_makes_no_backup_or_reminder_due() {
    let (_folder, mut bb) = fresh();
    on_currency(&mut bb);
    send(&mut bb, "2");
    let an_hour_later = Time(60 * 60 * 1000);
    bb.backup_due(an_hour_later).unwrap();
    assert_eq!(answer_sends_until(&mut bb, None, an_hour_later), vec![]);
}

#[test]
fn after_a_set_default_minimum_buy_2_on_currency_makes_the_reminder_due_an_hour_later() {
    let hour = |hours: i64| Time(hours * 60 * 60 * 1000);
    let (_folder, mut bb) = fresh();
    for text in ["menu", "6", "2", "2500"] {
        send_at(&mut bb, text, &NoSpot, hour(0));
    }
    bb.backup_due(hour(1)).unwrap();
    answer_sends_until(&mut bb, None, hour(1));
    for text in ["menu", "6", "6", "2"] {
        send_at(&mut bb, text, &NoSpot, hour(2));
    }
    bb.backup_due(hour(3)).unwrap();
    let queued = answer_sends_until(&mut bb, None, hour(3));
    let queued: Vec<_> = queued
        .into_iter()
        .map(|(_, to, body, _)| (to, body))
        .collect();
    let reminder = "No backup sent. Set the backup key and the backup holder in Desk → Backups.";
    assert_eq!(queued, vec![(P2.to_owned(), reminder.to_owned())]);
}
