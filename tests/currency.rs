mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, DeskCurrencyOutcome};
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::{Message, Sender};
use sends::{answer_sends, answer_sends_until};
use support::Folder;

const P2: &str = "+910000000000";

const PICK: &str = "\
Pick the desk currency. It cannot be changed later.

1. US dollars
2. Indian rupees";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const DOLLARS_SET: &str = "\
Desk currency set to US dollars.

1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const DOLLAR_MINIMUM_BUY_PROMPT: &str = "\
Enter the default minimum buy, like 50.

0. Go back";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop()
}

fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let bb = open(&folder);
    (folder, bb)
}

/// P2 on the pick of a fresh desk.
fn on_the_pick(bb: &mut Bb) {
    send(bb, "menu");
}

#[test]
fn on_a_fresh_desk_menu_shows_the_pick() {
    let (_folder, mut bb) = fresh();
    assert_eq!(send(&mut bb, "menu").as_deref(), Some(PICK));
}

#[test]
fn hello_9_0_and_menu_each_repeat_the_pick() {
    let (_folder, mut bb) = fresh();
    on_the_pick(&mut bb);
    let replies: Vec<_> = ["hello", "9", "0", "menu"]
        .into_iter()
        .map(|text| send(&mut bb, text))
        .collect();
    assert_eq!(replies, vec![Some(PICK.to_owned()); 4]);
}

#[test]
fn one_on_the_pick_sets_us_dollars_above_the_p2_main_menu() {
    let (_folder, mut bb) = fresh();
    on_the_pick(&mut bb);
    assert_eq!(send(&mut bb, "1").as_deref(), Some(DOLLARS_SET));
}

#[test]
fn after_the_pick_menu_shows_the_p2_main_menu() {
    let (_folder, mut bb) = fresh();
    on_the_pick(&mut bb);
    send(&mut bb, "1");
    assert_eq!(send(&mut bb, "menu").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn two_on_the_pick_sets_indian_rupees_above_the_p2_main_menu() {
    let (_folder, mut bb) = fresh();
    on_the_pick(&mut bb);
    let reply = send(&mut bb, "2");
    let set = format!("Desk currency set to Indian rupees.\n\n{P2_MAIN_MENU}");
    assert_eq!(reply, Some(set));
}

#[test]
fn bb_restarts_on_the_pick_and_1_sets_us_dollars() {
    let folder = Folder::fresh();
    on_the_pick(&mut open(&folder));
    let mut started = open(&folder);
    assert_eq!(send(&mut started, "1").as_deref(), Some(DOLLARS_SET));
}

#[test]
fn on_a_fresh_desk_1_on_the_pick_makes_no_backup_or_reminder_due() {
    let (_folder, mut bb) = fresh();
    on_the_pick(&mut bb);
    send(&mut bb, "1");
    let an_hour_later = Time(60 * 60 * 1000);
    bb.backup_due(an_hour_later).unwrap();
    assert_eq!(answer_sends_until(&mut bb, None, an_hour_later), vec![]);
}

#[test]
fn given_us_dollars_picked_the_command_for_rupees_records_nothing_and_it_stays_us_dollars() {
    let (_folder, mut bb) = fresh();
    bb.set_desk_currency(Currency::Dollars).unwrap();
    let outcome = bb.set_desk_currency(Currency::Rupees).unwrap();
    for text in ["menu", "6"] {
        send(&mut bb, text);
    }
    let prompt = send(&mut bb, "2");
    assert_eq!(
        (outcome, prompt.as_deref()),
        (
            DeskCurrencyOutcome::AlreadyPicked,
            Some(DOLLAR_MINIMUM_BUY_PROMPT)
        )
    );
}
