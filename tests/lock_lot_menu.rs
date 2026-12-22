#[expect(dead_code, reason = "these cases read no figures")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, Sender};
use case_desk::{Desk, WREN, last_to};
use sends::answer_sends_with_recipients;

const INVENTORY: &str = "\
1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const NO_LOT_TO_OPEN: &str = "\
There is no lot to open.

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const ARCHIVE: &str = "\
Lot 1: locked
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 186,666 sats left, Rs. 0 to recover

0. Go back";

const INVENTORY_WITH_LOT_2: &str = "\
Lot 2: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const LOT_2_SCREEN: &str = "\
Lot 2: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const LOT_NUMBER_PROMPT_NOT_ACCEPTED: &str = "\
That was not accepted.
Enter the lot number.";

const CANNOT_FILL: &str = "\
I can't fill this right now. Try a smaller amount, or check back later.

2. Change amount
0. Go back";

fn shown(desk: &mut Desk, texts: &str) -> Option<String> {
    let replies = texts.split(' ').map(|text| desk.p2(text));
    replies.last().flatten()
}

fn on_inventory(given: &str) -> Desk {
    let mut desk = Desk::at(given);
    shown(&mut desk, "menu 3");
    desk
}

fn wren_at_spot_8000000(desk: &mut Desk, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    let spot = FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap();
    let oracle = FixedSpot::new(Some(spot));
    desk.bb
        .receive(&message, &FakeClock::new(desk.now), &oracle)
        .unwrap();
    last_to(WREN, answer_sends_with_recipients(&mut desk.bb))
}

#[test]
fn with_the_worked_lot_locked_p2_main_3_shows_inventory_with_no_lot() {
    let mut desk = Desk::at("locked");
    assert_eq!(shown(&mut desk, "menu 3").as_deref(), Some(INVENTORY));
}

#[test]
fn with_the_worked_lot_locked_open_a_lot_says_there_is_no_lot_to_open() {
    let mut desk = on_inventory("locked");
    assert_eq!(desk.p2("2").as_deref(), Some(NO_LOT_TO_OPEN));
}

#[test]
fn with_the_worked_lot_locked_archive_lists_it() {
    let mut desk = on_inventory("locked");
    assert_eq!(desk.p2("3").as_deref(), Some(ARCHIVE));
}

#[test]
fn a_digit_or_text_not_on_archive_repeats_it() {
    let mut desk = on_inventory("locked");
    desk.p2("3");
    let replies = ["9", "hello"].map(|text| desk.p2(text));
    assert_eq!(replies.each_ref().map(Option::as_deref), [Some(ARCHIVE); 2]);
}

#[test]
fn zero_on_archive_shows_inventory() {
    let mut desk = on_inventory("locked");
    desk.p2("3");
    assert_eq!(desk.p2("0").as_deref(), Some(INVENTORY));
}

#[test]
fn archive_stays_p2_s_screen_after_a_restart() {
    let mut desk = on_inventory("locked");
    desk.p2("3");
    let mut desk = desk.restart();
    assert_eq!(desk.p2("9").as_deref(), Some(ARCHIVE));
}

#[test]
fn with_a_later_lot_recorded_inventory_lists_only_it_and_open_a_lot_shows_its_screen() {
    let mut desk = Desk::at("later_lot_recorded");
    desk.p2("menu");
    let replies = ["3", "2"].map(|text| desk.p2(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(INVENTORY_WITH_LOT_2), Some(LOT_2_SCREEN)]
    );
}

#[test]
fn with_a_later_lot_recorded_the_p2_main_menu_counts_only_it_on_inventory() {
    let mut desk = Desk::at("later_lot_recorded");
    let main_menu = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (1)
4. Friends (2)
5. Reports
6. Desk";
    assert_eq!(desk.p2("menu").as_deref(), Some(main_menu));
}

#[test]
fn with_a_later_lot_recorded_archive_lists_only_the_locked_lot() {
    let mut desk = on_inventory("later_lot_recorded");
    assert_eq!(desk.p2("3").as_deref(), Some(ARCHIVE));
}

#[test]
fn the_lot_number_of_a_locked_lot_repeats_the_prompt() {
    let mut desk = Desk::at("locked");
    for _ in 0..2 {
        assert!(desk.records("record_later_lot"));
    }
    shown(&mut desk, "menu 3 2");
    assert_eq!(
        desk.p2("1").as_deref(),
        Some(LOT_NUMBER_PROMPT_NOT_ACCEPTED)
    );
}

#[test]
fn when_the_lot_p2_s_inventory_lists_locks_open_a_lot_says_there_is_no_lot_to_open() {
    let mut desk = on_inventory("custody_reserve_payout_returned");
    assert!(desk.records("acknowledge_custody_reserve_payout"));
    assert_eq!(desk.p2("2").as_deref(), Some(NO_LOT_TO_OPEN));
}

#[test]
fn on_the_locked_worked_lot_other_amount_46480_says_bb_cannot_fill_it_and_opens_no_sale() {
    let mut desk = Desk::at("locked");
    desk.p2("menu");
    for text in ["trade", "1", "5"] {
        wren_at_spot_8000000(&mut desk, text);
    }
    let reply = wren_at_spot_8000000(&mut desk, "46480");
    let lot = desk.lot();
    assert_eq!(
        (
            reply.as_deref(),
            lot.reserved_fiat().get(),
            lot.recovered_fiat().get()
        ),
        (Some(CANNOT_FILL), 0, 80_000)
    );
}
