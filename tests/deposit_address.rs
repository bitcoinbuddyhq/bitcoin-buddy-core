mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Deposit, RecordedLot};
use bitcoin_buddy::dev::{FakeClock, FixtureDaemon};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{Lot, LotId, LotState, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{Message, Sender};
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";
const DEPOSIT_ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const SECOND_DEPOSIT_ADDRESS: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const COMMENT_MENU: &str = "\
6/7 Add a comment? You can skip it.
1. Enter
2. Skip
0. Go back";

const COMMENT_PROMPT: &str = "6/7 Enter the comment.\n0. Go back";

const CONFIRM_WITH_THE_DEPOSIT_ADDRESS: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat account: p2-lot@fixture
Not offered
No comment
Deposit address: bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh
1. Confirm
0. Go back";

const NO_DEPOSIT_ADDRESS: &str = "\
7/7 Electrum gave no deposit address.
1. Retry
0. Go back";

const LOT_1_RECORDED: &str = "\
Lot 1 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const TO_THE_COMMENT_MENU: [&str; 9] = [
    "menu",
    "3",
    "1",
    "1066666",
    "7500000",
    "8000000",
    "1",
    "p2-lot@fixture",
    "2",
];

fn daemon_giving(address: Option<&str>) -> FixtureDaemon {
    FixtureDaemon::new(address.map(|address| address.parse().unwrap()))
}

/// A desk where P2 picked rupees.
fn database(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn open_on(folder: &Folder, daemon: &FixtureDaemon) -> Bb<FixtureDaemon> {
    database(folder).with_electrum_plugin(daemon.clone())
}

fn send(bb: &mut Bb<FixtureDaemon>, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop()
}

fn walk(bb: &mut Bb<FixtureDaemon>, steps: &[(&str, &str)]) {
    for (nth, (message, reply)) in steps.iter().enumerate() {
        let got = send(bb, message);
        assert_eq!(got.as_deref(), Some(*reply), "step {nth}, `{message}`");
    }
}

fn walk_with_restarts(folder: &Folder, daemon: &FixtureDaemon, steps: &[(&str, &str)]) {
    for step in steps {
        walk(&mut open_on(folder, daemon), &[*step]);
    }
}

/// P2 at Record a lot's comment menu, with the worked lot's values entered.
fn at_the_comment_menu(daemon: &FixtureDaemon) -> (Folder, Bb<FixtureDaemon>) {
    let folder = Folder::fresh();
    let mut bb = open_on(&folder, daemon);
    for message in TO_THE_COMMENT_MENU {
        send(&mut bb, message);
    }
    (folder, bb)
}

fn worked_lot() -> Recorded {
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

fn lots(bb: &Bb<FixtureDaemon>) -> Vec<(LotId, LotState, Fiat, Sats)> {
    let figures = |(id, lot): &(LotId, Lot)| {
        let purchase_cost = lot.recorded().purchase_cost;
        (*id, lot.state(), purchase_cost, lot.net_sats())
    };
    bb.lots().unwrap().iter().map(figures).collect()
}

#[test]
fn with_the_plugin_on_skip_shows_the_confirm_with_the_deposit_address_after_no_comment() {
    let (_folder, mut bb) = at_the_comment_menu(&daemon_giving(Some(DEPOSIT_ADDRESS)));
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(CONFIRM_WITH_THE_DEPOSIT_ADDRESS)
    );
}

#[test]
fn with_the_plugin_on_a_comment_shows_the_confirm_with_the_comment_and_the_deposit_address() {
    let (_folder, mut bb) = at_the_comment_menu(&daemon_giving(Some(DEPOSIT_ADDRESS)));
    send(&mut bb, "1");
    let confirm = CONFIRM_WITH_THE_DEPOSIT_ADDRESS.replace("No comment", "Comment: March buy");
    assert_eq!(send(&mut bb, "March buy"), Some(confirm));
}

#[test]
fn with_the_plugin_on_confirm_records_the_worked_lot_and_replies_lot_1_recorded() {
    let (_folder, mut bb) = at_the_comment_menu(&daemon_giving(Some(DEPOSIT_ADDRESS)));
    walk(
        &mut bb,
        &[
            ("2", CONFIRM_WITH_THE_DEPOSIT_ADDRESS),
            ("1", LOT_1_RECORDED),
        ],
    );
}

#[test]
fn nine_and_a_restart_on_the_confirm_show_the_same_deposit_address_and_ask_the_daemon_once() {
    let daemon = daemon_giving(Some(DEPOSIT_ADDRESS));
    let (folder, bb) = at_the_comment_menu(&daemon);
    drop(bb);
    walk_with_restarts(
        &folder,
        &daemon,
        &[
            ("2", CONFIRM_WITH_THE_DEPOSIT_ADDRESS),
            ("9", CONFIRM_WITH_THE_DEPOSIT_ADDRESS),
        ],
    );
    assert_eq!(daemon.asks(), 1);
}

#[test]
fn zero_on_the_confirm_returns_to_the_comment_menu_and_skip_asks_the_daemon_again() {
    let daemon = daemon_giving(Some(DEPOSIT_ADDRESS));
    let (_folder, mut bb) = at_the_comment_menu(&daemon);
    walk(
        &mut bb,
        &[("2", CONFIRM_WITH_THE_DEPOSIT_ADDRESS), ("0", COMMENT_MENU)],
    );
    daemon.set(Some(SECOND_DEPOSIT_ADDRESS.parse().unwrap()));
    let confirm = CONFIRM_WITH_THE_DEPOSIT_ADDRESS.replace(DEPOSIT_ADDRESS, SECOND_DEPOSIT_ADDRESS);
    assert_eq!(send(&mut bb, "2"), Some(confirm));
}

#[test]
fn with_the_plugin_on_and_no_address_skip_says_electrum_gave_no_deposit_address() {
    let (_folder, mut bb) = at_the_comment_menu(&daemon_giving(None));
    assert_eq!(send(&mut bb, "2").as_deref(), Some(NO_DEPOSIT_ADDRESS));
}

#[test]
fn retry_asks_the_daemon_again_and_shows_that_screen_or_the_confirm() {
    let daemon = daemon_giving(None);
    let (_folder, mut bb) = at_the_comment_menu(&daemon);
    walk(
        &mut bb,
        &[("2", NO_DEPOSIT_ADDRESS), ("1", NO_DEPOSIT_ADDRESS)],
    );
    daemon.set(Some(DEPOSIT_ADDRESS.parse().unwrap()));
    assert_eq!(
        send(&mut bb, "1").as_deref(),
        Some(CONFIRM_WITH_THE_DEPOSIT_ADDRESS)
    );
}

#[test]
fn zero_on_no_deposit_address_returns_to_the_comment_menu() {
    let (_folder, mut bb) = at_the_comment_menu(&daemon_giving(None));
    walk(&mut bb, &[("2", NO_DEPOSIT_ADDRESS), ("0", COMMENT_MENU)]);
}

#[test]
fn nine_hello_and_a_restart_repeat_no_deposit_address() {
    let daemon = daemon_giving(None);
    let (folder, bb) = at_the_comment_menu(&daemon);
    drop(bb);
    walk_with_restarts(
        &folder,
        &daemon,
        &[
            ("2", NO_DEPOSIT_ADDRESS),
            ("9", NO_DEPOSIT_ADDRESS),
            ("hello", NO_DEPOSIT_ADDRESS),
        ],
    );
}

#[test]
fn no_deposit_address_keeps_the_comment_entered_before_it() {
    let daemon = daemon_giving(None);
    let (_folder, mut bb) = at_the_comment_menu(&daemon);
    walk(
        &mut bb,
        &[("1", COMMENT_PROMPT), ("March buy", NO_DEPOSIT_ADDRESS)],
    );
    daemon.set(Some(DEPOSIT_ADDRESS.parse().unwrap()));
    let confirm = CONFIRM_WITH_THE_DEPOSIT_ADDRESS.replace("No comment", "Comment: March buy");
    assert_eq!(send(&mut bb, "1"), Some(confirm));
}

#[test]
fn with_the_plugin_on_the_record_command_returns_the_deposit_address_and_the_net_sats_p2_will_send()
{
    let folder = Folder::fresh();
    let mut bb = open_on(&folder, &daemon_giving(Some(DEPOSIT_ADDRESS)));
    let recorded = bb.record_lot(worked_lot(), Time(0)).unwrap();
    let deposit = Deposit {
        address: DEPOSIT_ADDRESS.parse().unwrap(),
        net_sats: 1_066_666.into(),
    };
    assert_eq!(
        recorded.and_then(|recorded| recorded.deposit),
        Some(deposit)
    );
}

#[test]
fn with_the_plugin_on_the_record_command_records_the_worked_lot_open_and_sends_no_offer() {
    let folder = Folder::fresh();
    let mut bb = open_on(&folder, &daemon_giving(Some(DEPOSIT_ADDRESS)));
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let worked = (LotId(1), LotState::Open, 80_000.into(), 1_066_666.into());
    assert_eq!((lots(&bb), answer_sends(&mut bb)), (vec![worked], vec![]));
}

#[test]
fn with_the_plugin_off_the_record_command_returns_no_deposit_address() {
    let folder = Folder::fresh();
    let recorded = database(&folder).record_lot(worked_lot(), Time(0)).unwrap();
    let lot = RecordedLot {
        lot: LotId(1),
        deposit: None,
    };
    assert_eq!(recorded, Some(lot));
}

#[test]
fn with_the_plugin_on_and_no_address_the_record_command_records_nothing() {
    let folder = Folder::fresh();
    let mut bb = open_on(&folder, &daemon_giving(None));
    let recorded = bb.record_lot(worked_lot(), Time(0)).unwrap();
    assert_eq!((recorded, lots(&bb)), (None, vec![]));
}
