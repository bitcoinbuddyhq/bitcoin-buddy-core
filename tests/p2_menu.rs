mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::{Message, Sender};
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const TO_BE_IMPLEMENTED_ON_P2_MAIN: &str = "\
To be implemented.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const NO_OPEN_SALE_ON_P2_MAIN: &str = "\
There is no open sale.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    let sender = Sender::P2(P2.parse().unwrap());
    let text = Some(text.to_owned());
    bb.receive(
        &Message {
            sender,
            text,
            files: vec![],
        },
        Time(0),
        &NoSpot,
    )
    .unwrap();
    answer_sends(bb).pop()
}

#[test]
fn menu_from_p2_shows_the_p2_main_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    assert_eq!(send(&mut bb, "menu").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn any_message_from_p2_with_no_screen_shows_the_p2_main_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    assert_eq!(send(&mut bb, "hello").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn a_digit_not_on_the_p2_main_menu_repeats_it() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "menu");
    assert_eq!(send(&mut bb, "9").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn text_on_the_p2_main_menu_repeats_it() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "menu");
    assert_eq!(send(&mut bb, "hello").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn trade_from_p2_shows_the_p2_main_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    assert_eq!(send(&mut bb, "trade").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn p2_main_reports_answers_to_be_implemented() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "menu");
    assert_eq!(
        send(&mut bb, "5").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_P2_MAIN)
    );
}

#[test]
fn p2_main_payouts_before_its_code_item_answers_to_be_implemented() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "menu");
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_P2_MAIN)
    );
}

#[test]
fn with_no_open_sale_p2_main_1_replies_there_is_no_open_sale_then_the_p2_main_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "menu");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(NO_OPEN_SALE_ON_P2_MAIN));
}
