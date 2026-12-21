mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    ExternalSale, Lot, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{File, Message, Sender};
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

const NO_LOCKED_LOT: &str = "\
There is no locked lot.
1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const NET_SATS_PROMPT: &str = "1/7 Enter the sats to sell.\n0. Go back";
const ACQUISITION_PRICE_PROMPT: &str =
    "2/7 Enter the acquisition price per bitcoin, like 92,00,000.\n0. Go back";
const BASE_PRICE_PROMPT: &str = "3/7 Enter the base price per bitcoin, like 95,00,000.\n0. Go back";
const HOW_PAID_MENU: &str = "\
4/7 How is this lot paid?
1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back";
const FIAT_ACCOUNT_PROMPT: &str = "4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.\n0. Go back";
const COMMENT_PROMPT: &str = "6/7 Enter the comment.\n0. Go back";
const LOT_NUMBER_PROMPT: &str = "Enter the lot number.";
const SATS_PROMPT: &str = "Enter the sats sold.\n0. Go back";

const OFFERED_MENU: &str = "\
5/7 Offer this lot to your friends?
1. Yes
2. No
0. Go back";

const SCREENSHOT_PROMPT: &str = "5/7 Send a screenshot of the base price.\n0. Go back";

const COMMENT_MENU: &str = "\
6/7 Add a comment? You can skip it.
1. Enter
2. Skip
0. Go back";

const CONFIRM: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat account: p2-lot@fixture
Not offered
No comment
1. Confirm
0. Go back";

const OFFERED_CONFIRM: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat account: p2-lot@fixture
Offered
Screenshot: rate.png
No comment
1. Confirm
0. Go back";

const OFFERED_LOT_1_RECORDED: &str = "\
Lot 1 recorded.
Lot 1: offered
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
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

const LOT_1_SCREEN: &str = "\
Lot 1: open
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

const LOT_2_RECORDED: &str = "\
Lot 2 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

Lot 2: open
Lot Opening: 266,666 sats, Rs. 20,000 purchased
Current: 266,666 sats left, Rs. 20,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const INVENTORY_AFTER_AN_EXTERNAL_SALE_OF_795720_FOR_79572: &str = "\
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 270,946 sats left, Rs. 428 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const TO_INVENTORY: &str = "menu 3";
const TO_THE_BASE_PRICE_PROMPT: &str = "menu 3 1 1066666 7500000";
const TO_THE_OFFERED_MENU: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture";
const TO_THE_SCREENSHOT_PROMPT: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 1";
const TO_THE_COMMENT_MENU: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2";
const TO_THE_CONFIRM: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2";
const TO_INVENTORY_WITH_LOT_1: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2 1";
const TO_LOT_1S_SCREEN: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2 1 2";
const A_SECOND_LOT: &str = "1 266666 7500000 8000000 1 p2-lot@fixture 2 2 1";

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn receive(bb: &mut Bb, text: Option<&str>, files: Vec<File>) -> Option<String> {
    let sender = Sender::P2(P2.parse().unwrap());
    let text = text.map(str::to_owned);
    bb.receive(
        &Message {
            sender,
            text,
            files,
        },
        &FakeClock::new(Time(0)),
        &NoSpot,
    )
    .unwrap();
    answer_sends(bb).pop()
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    receive(bb, Some(text), vec![])
}

fn send_file(bb: &mut Bb, file: File) -> Option<String> {
    receive(bb, None, vec![file])
}

fn rate_png() -> File {
    File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn spot_png() -> File {
    File {
        id: "71e0a4d9.png".to_owned(),
        name: "spot.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn qr_png() -> File {
    File {
        id: "c41e9b07.png".to_owned(),
        name: "qr.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn notes_pdf() -> File {
    File {
        id: "5c03e7aa.pdf".to_owned(),
        name: "notes.pdf".to_owned(),
        content_type: "application/pdf".to_owned(),
    }
}

fn bb_at_the_comment_menu_of_an_offered_lot() -> (Folder, Bb) {
    let (folder, mut bb) = bb_at(TO_THE_SCREENSHOT_PROMPT);
    send_file(&mut bb, rate_png());
    (folder, bb)
}

fn send_all(bb: &mut Bb, messages: &str) -> Option<String> {
    let replies = messages.split(' ').map(|message| send(bb, message));
    replies.last().flatten()
}

fn bb_at(messages: &str) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send_all(&mut bb, messages);
    (folder, bb)
}

fn bb_with_both_lots() -> (Folder, Bb) {
    let (folder, mut bb) = bb_at(TO_INVENTORY_WITH_LOT_1);
    send_all(&mut bb, A_SECOND_LOT);
    (folder, bb)
}

fn without_its_first_line(reply: &str) -> &str {
    reply.split_once('\n').unwrap().1
}

fn line_starting<'r>(reply: Option<&'r str>, start: &str) -> Option<&'r str> {
    reply?.lines().find(|line| line.starts_with(start))
}

fn to_be_implemented(screen: &str) -> String {
    format!("To be implemented.\n{screen}")
}

fn not_accepted(prompt: &str) -> String {
    format!("That was not accepted.\n{prompt}")
}

fn outside_the_price_range(prompt: &str) -> String {
    format!("A price is from Rs. 1,00,000 to Rs. 10,00,00,000 per bitcoin.\n{prompt}")
}

fn lot_1_screen_with_the_comment() -> String {
    let fiat_account = "p2-lot@fixture\n";
    LOT_1_SCREEN.replace(fiat_account, "p2-lot@fixture\nComment: March buy\n")
}

fn lot_2_screen() -> String {
    LOT_1_SCREEN
        .replace("Lot 1", "Lot 2")
        .replace("1,066,666", "266,666")
        .replace("Rs. 80,000", "Rs. 20,000")
}

fn walk(bb: &mut Bb, steps: &[(&str, &str)]) {
    for (nth, (message, reply)) in steps.iter().enumerate() {
        let got = send(bb, message);
        assert_eq!(got.as_deref(), Some(*reply), "step {nth}, `{message}`");
    }
}

fn walk_with_restarts(folder: &Folder, steps: &[(&str, &str)]) {
    for step in steps {
        walk(&mut open(folder), &[*step]);
    }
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

fn lots(bb: &Bb) -> Vec<(LotId, LotState, Fiat, Sats)> {
    let figures = |(id, lot): &(LotId, Lot)| {
        let purchase_cost = lot.recorded().purchase_cost;
        (*id, lot.state(), purchase_cost, lot.net_sats())
    };
    bb.lots().unwrap().iter().map(figures).collect()
}

fn lots_with_screenshots(bb: &Bb) -> Vec<(LotId, LotState, Fiat, Sats, Option<File>)> {
    let figures = |(id, lot): &(LotId, Lot)| {
        let recorded = lot.recorded();
        let screenshot = match &recorded.offering {
            Offering::Offered(screenshot) => Some(screenshot.file().clone()),
            Offering::NotOffered => None,
        };
        let (cost, sats) = (recorded.purchase_cost, lot.net_sats());
        (*id, lot.state(), cost, sats, screenshot)
    };
    bb.lots().unwrap().iter().map(figures).collect()
}

#[test]
fn p2_main_3_shows_inventory() {
    let (_folder, mut bb) = bb_at("menu");
    assert_eq!(send(&mut bb, "3").as_deref(), Some(INVENTORY));
}

#[test]
fn open_a_lot_with_no_lot_says_there_is_no_lot_to_open() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(NO_LOT_TO_OPEN));
}

#[test]
fn archive_with_no_lot_says_there_is_no_locked_lot() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY);
    assert_eq!(send(&mut bb, "3").as_deref(), Some(NO_LOCKED_LOT));
}

#[test]
fn a_digit_or_text_not_on_inventory_repeats_it() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY);
    let replies = ["9", "hello"].map(|text| send(&mut bb, text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(INVENTORY); 2]
    );
}

#[test]
fn zero_or_menu_in_either_case_on_inventory_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at("menu");
    walk(
        &mut bb,
        &[
            ("3", INVENTORY),
            ("0", P2_MAIN_MENU),
            ("3", INVENTORY),
            ("menu", P2_MAIN_MENU),
            ("3", INVENTORY),
            ("Menu", P2_MAIN_MENU),
        ],
    );
}

#[test]
fn menu_at_a_prompt_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at(TO_THE_BASE_PRICE_PROMPT);
    walk(
        &mut bb,
        &[
            ("8000000", HOW_PAID_MENU),
            ("1", FIAT_ACCOUNT_PROMPT),
            ("Menu", P2_MAIN_MENU),
            ("3", INVENTORY),
        ],
    );
}

#[test]
fn record_a_lot_shows_its_seven_steps_in_order() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY);
    walk(
        &mut bb,
        &[
            ("1", NET_SATS_PROMPT),
            ("1066666", ACQUISITION_PRICE_PROMPT),
            ("7500000", BASE_PRICE_PROMPT),
            ("8000000", HOW_PAID_MENU),
            ("1", FIAT_ACCOUNT_PROMPT),
            ("p2-lot@fixture", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM),
        ],
    );
}

#[test]
fn an_empty_value_repeats_the_fiat_account_prompt() {
    let (_folder, mut bb) = bb_at(TO_THE_BASE_PRICE_PROMPT);
    send_all(&mut bb, "8000000 1");
    let replies = [send(&mut bb, "   "), send_file(&mut bb, qr_png())];
    let prompt = Some(not_accepted(FIAT_ACCOUNT_PROMPT));
    assert_eq!(replies, [prompt.clone(), prompt]);
}

#[test]
fn an_empty_value_repeats_the_comment_prompt() {
    let (_folder, mut bb) = bb_at(TO_THE_COMMENT_MENU);
    send(&mut bb, "1");
    let replies = [send(&mut bb, "   "), send_file(&mut bb, qr_png())];
    let prompt = Some(not_accepted(COMMENT_PROMPT));
    assert_eq!(replies, [prompt.clone(), prompt]);
}

#[test]
fn a_value_a_prompt_rejects_repeats_the_prompt_and_is_not_kept() {
    let (_folder, mut bb) = bb_at("menu 3 1");
    let net_sats = not_accepted(NET_SATS_PROMPT);
    let acquisition_price = not_accepted(ACQUISITION_PRICE_PROMPT);
    let base_price = not_accepted(BASE_PRICE_PROMPT);
    walk(
        &mut bb,
        &[
            ("-1", &net_sats),
            ("+5", &net_sats),
            ("abc", &net_sats),
            ("1.5", &net_sats),
            ("00", &net_sats),
            ("1066666", ACQUISITION_PRICE_PROMPT),
            ("abc", &acquisition_price),
            ("00", &acquisition_price),
            ("Rs. 75,00,000", &acquisition_price),
            ("7500000", BASE_PRICE_PROMPT),
            ("abc", &base_price),
            ("00", &base_price),
            ("Rs. 75,00,000", &base_price),
            ("8000000", HOW_PAID_MENU),
            ("1", FIAT_ACCOUNT_PROMPT),
            ("p2-lot@fixture", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM),
        ],
    );
}

#[test]
fn the_reply_to_abc_at_the_net_sats_prompt_is_not_accepted_above_the_prompt() {
    let (_folder, mut bb) = bb_at("menu 3 1");
    assert_eq!(
        send(&mut bb, "abc").as_deref(),
        Some("That was not accepted.\n1/7 Enter the sats to sell.\n0. Go back")
    );
}

#[test]
fn the_acquisition_price_prompt_repeats_on_a_price_outside_the_range_with_the_range_above_it() {
    let (_folder, mut bb) = bb_at("menu 3 1 1066666");
    let replies = ["1", "99999", "100000001"].map(|text| send(&mut bb, text));
    let expected = outside_the_price_range(ACQUISITION_PRICE_PROMPT);
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(&*expected); 3]
    );
}

#[test]
fn the_base_price_prompt_repeats_on_a_price_outside_the_range_with_the_range_above_it() {
    let (_folder, mut bb) = bb_at(TO_THE_BASE_PRICE_PROMPT);
    let replies = ["1", "99999", "100000001"].map(|text| send(&mut bb, text));
    let expected = outside_the_price_range(BASE_PRICE_PROMPT);
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(&*expected); 3]
    );
}

#[test]
fn the_lowest_acquisition_price_and_the_highest_base_price_show_the_confirm() {
    let (_folder, mut bb) = bb_at("menu 3 1 1066666");
    let confirm = send_all(&mut bb, "100000 100000000 1 p2-lot@fixture 2 2");
    assert_eq!(
        line_starting(confirm.as_deref(), "Base price"),
        Some("Base price: Rs. 10,00,00,000 per bitcoin")
    );
}

#[test]
fn the_highest_acquisition_price_and_the_lowest_base_price_show_the_confirm() {
    let (_folder, mut bb) = bb_at("menu 3 1 1066666");
    let confirm = send_all(&mut bb, "100000000 100000 1 p2-lot@fixture 2 2");
    assert_eq!(
        line_starting(confirm.as_deref(), "Base price"),
        Some("Base price: Rs. 1,00,000 per bitcoin")
    );
}

#[test]
fn net_sats_and_prices_entered_with_commas_show_the_confirm_of_the_worked_lot() {
    let (_folder, mut bb) = bb_at("menu 3 1");
    let confirm = send_all(
        &mut bb,
        "10,66,666 75,00,000 80,00,000 1 p2-lot@fixture 2 2",
    );
    assert_eq!(confirm.as_deref(), Some(CONFIRM));
}

#[test]
fn the_acquisition_price_prompt_repeats_on_a_price_at_which_the_purchase_cost_would_be_0() {
    let (_folder, mut bb) = bb_at("menu 3 1 1");
    assert_eq!(
        send(&mut bb, "7500000"),
        Some(not_accepted(ACQUISITION_PRICE_PROMPT))
    );
}

#[test]
fn the_confirm_shows_the_purchase_cost_of_1000001_net_sats_as_75000() {
    let (_folder, mut bb) = bb_at("menu 3 1");
    let confirm = send_all(&mut bb, "1000001 7500000 8000000 1 p2-lot@fixture 2 2");
    let shown = CONFIRM
        .replace("Net sats: 1,066,666", "Net sats: 1,000,001")
        .replace("Purchase cost: Rs. 80,000", "Purchase cost: Rs. 75,000");
    assert_eq!(confirm, Some(shown));
}

#[test]
fn a_recorded_lot_keeps_the_net_sats_p2_entered() {
    let (_folder, mut bb) = bb_at("menu 3 1");
    let recorded = send_all(&mut bb, "1000001 7500000 8000000 1 p2-lot@fixture 2 2 1");
    assert_eq!(
        line_starting(recorded.as_deref(), "Lot Opening"),
        Some("Lot Opening: 1,000,001 sats, Rs. 75,000 purchased")
    );
}

#[test]
fn the_confirm_shows_the_purchase_cost_of_20_net_sats_as_2() {
    let (_folder, mut bb) = bb_at("menu 3 1");
    let confirm = send_all(&mut bb, "20 7500000 8000000 1 p2-lot@fixture 2 2");
    assert_eq!(
        line_starting(confirm.as_deref(), "Purchase cost"),
        Some("Purchase cost: Rs. 2")
    );
}

#[test]
fn the_confirm_shows_a_base_price_of_12500000_in_indian_grouping() {
    let (_folder, mut bb) = bb_at(TO_THE_BASE_PRICE_PROMPT);
    let confirm = send_all(&mut bb, "12500000 1 p2-lot@fixture 2 2");
    let base_price = "Base price: Rs. 1,25,00,000 per bitcoin";
    let shown = CONFIRM.replace("Base price: Rs. 80,00,000 per bitcoin", base_price);
    assert_eq!(confirm, Some(shown));
}

#[test]
fn zero_goes_back_one_screen_from_each_screen_of_record_a_lot() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    walk(
        &mut bb,
        &[
            ("0", COMMENT_MENU),
            ("0", OFFERED_MENU),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", HOW_PAID_MENU),
            ("0", BASE_PRICE_PROMPT),
            ("0", ACQUISITION_PRICE_PROMPT),
            ("0", NET_SATS_PROMPT),
            ("0", INVENTORY),
        ],
    );
}

#[test]
fn back_keeps_the_values_entered_before_the_screen_it_returns_to() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    send_all(&mut bb, "0 0 0");
    let again = send_all(&mut bb, "p2-lot@fixture 2 2");
    assert_eq!(again.as_deref(), Some(CONFIRM));
}

#[test]
fn yes_on_the_offered_menu_prompts_for_the_screenshot() {
    let (_folder, mut bb) = bb_at(TO_THE_OFFERED_MENU);
    assert_eq!(send(&mut bb, "1").as_deref(), Some(SCREENSHOT_PROMPT));
}

#[test]
fn text_or_a_file_that_is_not_an_image_repeats_the_screenshot_prompt() {
    let (_folder, mut bb) = bb_at(TO_THE_SCREENSHOT_PROMPT);
    let replies = [send(&mut bb, "hello"), send_file(&mut bb, notes_pdf())];
    let prompt = Some(not_accepted(SCREENSHOT_PROMPT));
    assert_eq!(replies, [prompt.clone(), prompt]);
}

#[test]
fn zero_at_the_screenshot_prompt_returns_to_the_offered_menu() {
    let (_folder, mut bb) = bb_at(TO_THE_SCREENSHOT_PROMPT);
    assert_eq!(send(&mut bb, "0").as_deref(), Some(OFFERED_MENU));
}

#[test]
fn an_image_with_no_text_at_the_screenshot_prompt_shows_the_comment_menu() {
    let (_folder, mut bb) = bb_at(TO_THE_SCREENSHOT_PROMPT);
    assert_eq!(
        send_file(&mut bb, rate_png()).as_deref(),
        Some(COMMENT_MENU)
    );
}

#[test]
fn zero_on_the_comment_menu_of_an_offered_lot_returns_to_the_screenshot_prompt() {
    let (_folder, mut bb) = bb_at_the_comment_menu_of_an_offered_lot();
    assert_eq!(send(&mut bb, "0").as_deref(), Some(SCREENSHOT_PROMPT));
}

#[test]
fn the_first_image_in_a_message_is_the_screenshot() {
    let (_folder, mut bb) = bb_at(TO_THE_SCREENSHOT_PROMPT);
    receive(&mut bb, None, vec![notes_pdf(), spot_png(), rate_png()]);
    let confirm = OFFERED_CONFIRM.replace("Screenshot: rate.png", "Screenshot: spot.png");
    assert_eq!(send(&mut bb, "2"), Some(confirm));
}

#[test]
fn the_confirm_of_an_offered_lot_shows_offered_and_its_screenshot() {
    let (_folder, mut bb) = bb_at_the_comment_menu_of_an_offered_lot();
    assert_eq!(send(&mut bb, "2").as_deref(), Some(OFFERED_CONFIRM));
}

#[test]
fn confirm_records_the_worked_lot_offered_with_its_screenshot() {
    let (_folder, mut bb) = bb_at_the_comment_menu_of_an_offered_lot();
    send_all(&mut bb, "2 1");
    let (id, state, cost, sats) = (LotId(1), LotState::Offered, 80_000.into(), 1_066_666.into());
    assert_eq!(
        lots_with_screenshots(&bb),
        [(id, state, cost, sats, Some(rate_png()))]
    );
}

#[test]
fn confirm_of_an_offered_lot_replies_with_it_offered_on_inventory() {
    let (_folder, mut bb) = bb_at_the_comment_menu_of_an_offered_lot();
    send(&mut bb, "2");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(OFFERED_LOT_1_RECORDED));
}

#[test]
fn zero_on_the_confirm_of_an_offered_lot_then_skip_shows_that_confirm_again() {
    let (_folder, mut bb) = bb_at_the_comment_menu_of_an_offered_lot();
    send(&mut bb, "2");
    walk(&mut bb, &[("0", COMMENT_MENU), ("2", OFFERED_CONFIRM)]);
}

#[test]
fn a_digit_not_on_a_menu_of_record_a_lot_repeats_it() {
    let (_folder, mut bb) = bb_at(TO_THE_OFFERED_MENU);
    walk(
        &mut bb,
        &[
            ("9", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("9", COMMENT_MENU),
            ("2", CONFIRM),
            ("9", CONFIRM),
        ],
    );
}

#[test]
fn a_comment_whose_whole_text_is_0_returns_to_the_comment_menu() {
    let (_folder, mut bb) = bb_at(TO_THE_COMMENT_MENU);
    walk(&mut bb, &[("1", COMMENT_PROMPT), ("0", COMMENT_MENU)]);
}

#[test]
fn an_entered_comment_is_on_the_confirm() {
    let (_folder, mut bb) = bb_at(TO_THE_COMMENT_MENU);
    send(&mut bb, "1");
    let confirm = send(&mut bb, "March buy");
    let with_the_comment = CONFIRM.replace("No comment", "Comment: March buy");
    assert_eq!(confirm, Some(with_the_comment));
}

#[test]
fn skip_after_back_from_the_confirm_leaves_no_comment() {
    let (_folder, mut bb) = bb_at(TO_THE_COMMENT_MENU);
    send(&mut bb, "1");
    send(&mut bb, "March buy");
    walk(&mut bb, &[("0", COMMENT_MENU), ("2", CONFIRM)]);
}

#[test]
fn confirm_records_the_worked_lot_open() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    send(&mut bb, "1");
    let worked = (LotId(1), LotState::Open, 80_000.into(), 1_066_666.into());
    assert_eq!(lots(&bb), [worked]);
}

#[test]
fn confirm_replies_with_the_lot_on_inventory() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    assert_eq!(send(&mut bb, "1").as_deref(), Some(LOT_1_RECORDED));
}

#[test]
fn a_digit_not_on_inventory_repeats_it_with_its_lot() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY_WITH_LOT_1);
    assert_eq!(
        send(&mut bb, "9").as_deref(),
        Some(without_its_first_line(LOT_1_RECORDED))
    );
}

#[test]
fn archive_with_an_open_lot_says_there_is_no_locked_lot_above_inventory_with_that_lot() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY_WITH_LOT_1);
    let listed = format!(
        "There is no locked lot.\n{}",
        without_its_first_line(LOT_1_RECORDED)
    );
    assert_eq!(send(&mut bb, "3"), Some(listed));
}

#[test]
fn open_a_lot_with_one_lot_shows_that_lots_screen() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY_WITH_LOT_1);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(LOT_1_SCREEN));
}

#[test]
fn a_digit_or_text_not_on_a_lots_screen_repeats_it() {
    let (_folder, mut bb) = bb_at(TO_LOT_1S_SCREEN);
    let replies = ["6", "7", "9", "hello"].map(|text| send(&mut bb, text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(LOT_1_SCREEN); 4]
    );
}

#[test]
fn lot_sales_with_no_sale_on_the_lot_says_so_above_the_lots_screen() {
    let (_folder, mut bb) = bb_at(TO_LOT_1S_SCREEN);
    assert_eq!(
        send(&mut bb, "2"),
        Some(format!("There is no sale on this lot.\n{LOT_1_SCREEN}"))
    );
}

#[test]
fn a_later_row_on_a_lots_screen_answers_to_be_implemented() {
    let (_folder, mut bb) = bb_at(TO_LOT_1S_SCREEN);
    let replies = ["3", "4", "5"].map(|digit| send(&mut bb, digit));
    let expected = to_be_implemented(LOT_1_SCREEN);
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(&*expected); 3]
    );
}

#[test]
fn zero_on_a_lots_screen_shows_inventory_with_that_lot() {
    let (_folder, mut bb) = bb_at(TO_LOT_1S_SCREEN);
    assert_eq!(
        send(&mut bb, "0").as_deref(),
        Some(without_its_first_line(LOT_1_RECORDED))
    );
}

#[test]
fn menu_on_a_lots_screen_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at(TO_LOT_1S_SCREEN);
    assert_eq!(send(&mut bb, "Menu").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn a_second_lot_is_listed_under_the_first() {
    let (_folder, mut bb) = bb_at(TO_INVENTORY_WITH_LOT_1);
    let recorded = send_all(&mut bb, A_SECOND_LOT);
    assert_eq!(recorded.as_deref(), Some(LOT_2_RECORDED));
}

#[test]
fn open_a_lot_with_two_lots_prompts_for_the_lot_number() {
    let (_folder, mut bb) = bb_with_both_lots();
    assert_eq!(send(&mut bb, "2").as_deref(), Some(LOT_NUMBER_PROMPT));
}

#[test]
fn a_lot_number_that_is_not_a_listed_lot_repeats_the_prompt() {
    let (_folder, mut bb) = bb_with_both_lots();
    send(&mut bb, "2");
    let replies = ["3", "abc"].map(|text| send(&mut bb, text));
    let prompt = Some(not_accepted(LOT_NUMBER_PROMPT));
    assert_eq!(replies, [prompt.clone(), prompt]);
}

#[test]
fn the_lot_number_of_the_second_lot_shows_that_lots_screen() {
    let (_folder, mut bb) = bb_with_both_lots();
    send(&mut bb, "2");
    assert_eq!(send(&mut bb, "2"), Some(lot_2_screen()));
}

#[test]
fn zero_on_the_second_lots_screen_shows_inventory_with_both_lots() {
    let (_folder, mut bb) = bb_with_both_lots();
    send_all(&mut bb, "2 2");
    assert_eq!(
        send(&mut bb, "0").as_deref(),
        Some(without_its_first_line(LOT_2_RECORDED))
    );
}

#[test]
fn the_lot_number_of_the_first_lot_shows_that_lots_screen() {
    let (_folder, mut bb) = bb_with_both_lots();
    send(&mut bb, "2");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(LOT_1_SCREEN));
}

#[test]
fn zero_at_the_lot_number_prompt_shows_inventory_with_both_lots() {
    let (_folder, mut bb) = bb_with_both_lots();
    send(&mut bb, "2");
    assert_eq!(
        send(&mut bb, "0").as_deref(),
        Some(without_its_first_line(LOT_2_RECORDED))
    );
}

#[test]
fn inventory_shows_no_comment_of_a_lot_recorded_with_one() {
    let (_folder, mut bb) = bb_at(TO_THE_COMMENT_MENU);
    send(&mut bb, "1");
    send(&mut bb, "March buy");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(LOT_1_RECORDED));
}

#[test]
fn a_lots_screen_shows_its_comment_below_the_fiat_account() {
    let (_folder, mut bb) = bb_at(TO_THE_COMMENT_MENU);
    for message in ["1", "March buy", "1"] {
        send(&mut bb, message);
    }
    assert_eq!(send(&mut bb, "2"), Some(lot_1_screen_with_the_comment()));
}

#[test]
fn the_record_command_records_the_worked_lot_open() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let worked = (LotId(1), LotState::Open, 80_000.into(), 1_066_666.into());
    assert_eq!(lots(&bb), [worked]);
}

#[test]
fn the_record_command_records_the_worked_lot_offered_with_its_screenshot() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    let screenshot = Screenshot::try_from(&rate_png()).unwrap();
    let offered = Recorded {
        offering: Offering::Offered(screenshot),
        ..worked_lot()
    };
    bb.record_lot(offered, Time(0)).unwrap();
    let (id, state, cost, sats) = (LotId(1), LotState::Offered, 80_000.into(), 1_066_666.into());
    assert_eq!(
        lots_with_screenshots(&bb),
        [(id, state, cost, sats, Some(rate_png()))]
    );
}

#[test]
fn a_restart_before_every_message_of_record_a_lot_and_open_a_lot_changes_no_reply() {
    let (skipped, entered) = (Folder::fresh(), Folder::fresh());
    let to_the_comment_menu = [
        ("menu", P2_MAIN_MENU),
        ("3", INVENTORY),
        ("1", NET_SATS_PROMPT),
        ("1066666", ACQUISITION_PRICE_PROMPT),
        ("7500000", BASE_PRICE_PROMPT),
        ("8000000", HOW_PAID_MENU),
        ("1", FIAT_ACCOUNT_PROMPT),
        ("p2-lot@fixture", OFFERED_MENU),
        ("2", COMMENT_MENU),
    ];
    let with_the_comment_skipped = [
        ("2", CONFIRM),
        ("1", LOT_1_RECORDED),
        ("2", LOT_1_SCREEN),
        ("1", SATS_PROMPT),
        ("0", LOT_1_SCREEN),
    ];
    walk_with_restarts(&skipped, &to_the_comment_menu);
    walk_with_restarts(&skipped, &with_the_comment_skipped);
    let confirm = CONFIRM.replace("No comment", "Comment: March buy");
    let screen = lot_1_screen_with_the_comment();
    let with_the_comment = [
        ("1", COMMENT_PROMPT),
        ("March buy", &*confirm),
        ("1", LOT_1_RECORDED),
        ("2", &*screen),
        ("1", SATS_PROMPT),
        ("0", &*screen),
    ];
    walk_with_restarts(&entered, &to_the_comment_menu);
    walk_with_restarts(&entered, &with_the_comment);
}

#[test]
fn inventory_after_an_external_sale_of_795720_sats_for_79572_fiat_shows_270946_sats_left_and_rs_428_to_recover()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 79_572.into(),
        sats: 795_720.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), sale, Time(0)).unwrap();
    send(&mut bb, "menu");
    assert_eq!(
        send(&mut bb, "3").as_deref(),
        Some(INVENTORY_AFTER_AN_EXTERNAL_SALE_OF_795720_FOR_79572)
    );
}
