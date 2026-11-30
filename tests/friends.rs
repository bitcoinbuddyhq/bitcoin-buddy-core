mod sends;
mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::CustodyMode;
use bitcoin_buddy::domain::{Message, Sender};
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const ADA: &str = "+910000000001";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const FRIENDS: &str = "\
1. Add
2. Open a friend
3. Announce
0. Go back";

const SIGNAL_NUMBER_PROMPT: &str =
    "1/7 Enter the Signal number, with the country code.\n0. Go back";
const DISPLAY_NAME_PROMPT: &str = "2/7 Enter the display name. They see this name.\n0. Go back";
const NICKNAME_PROMPT: &str = "3/7 Enter the nickname. Only you see this name.\n0. Go back";
const BASE_PREMIUM_PROMPT: &str = "4/7 Enter the base premium, from 1% to 5%, like 3%.\n0. Go back";
const DEFAULT_TRADE_AMOUNT_PROMPT: &str =
    "5/7 Enter the default trade amount, like 10,000.\n0. Go back";

const CUSTODY_MODE_MENU: &str = "\
6/7 Choose the custody mode.
1. Custody (You hold sats on their behalf)
2. Self-custody (You send to their wallet)
0. Go back";

const CONFIRM: &str = "\
7/7 Confirm this friend.
Signal number: +910000000001
Display name: Ada
Nickname: North
Base premium: 3%
Default trade amount: Rs. 10,000
Custody mode: custody
1. Confirm
0. Go back";

const WELCOME: &str = "\
Ada
trade or buy opens the menu
Anything else stays a chat with me";

const TO_FRIENDS: &str = "menu 4";
const TO_THE_SIGNAL_NUMBER_PROMPT: &str = "menu 4 1";
const TO_THE_BASE_PREMIUM_PROMPT: &str = "menu 4 1 +910000000001 Ada North";
const TO_THE_DEFAULT_TRADE_AMOUNT_PROMPT: &str = "menu 4 1 +910000000001 Ada North 3%";
const TO_THE_CUSTODY_MODE_MENU: &str = "menu 4 1 +910000000001 Ada North 3% 10000";
const TO_THE_CONFIRM: &str = "menu 4 1 +910000000001 Ada North 3% 10000 1";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn message(text: &str) -> Message {
    Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    }
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    bb.receive(&message(text)).unwrap();
    answer_sends(bb).pop()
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

fn walk(bb: &mut Bb, steps: &[(&str, &str)]) {
    for (nth, (message, reply)) in steps.iter().enumerate() {
        let got = send(bb, message);
        assert_eq!(got.as_deref(), Some(*reply), "step {nth}, `{message}`");
    }
}

fn above(line: &str, screen: &str) -> String {
    format!("{line}\n{screen}")
}

fn not_accepted(prompt: &str) -> String {
    above("That was not accepted.", prompt)
}

fn custody_modes(bb: &Bb) -> Vec<CustodyMode> {
    let p1s = bb.p1s().unwrap();
    p1s.into_iter().map(|(_, p1)| p1.custody_mode).collect()
}

fn repeats(bb: &mut Bb, texts: &[&str]) -> Vec<Option<String>> {
    texts.iter().map(|text| send(bb, text)).collect()
}

#[test]
fn p2_main_4_shows_friends() {
    let (_folder, mut bb) = bb_at("menu");
    assert_eq!(send(&mut bb, "4").as_deref(), Some(FRIENDS));
}

#[test]
fn a_digit_or_text_not_on_friends_repeats_it() {
    let (_folder, mut bb) = bb_at(TO_FRIENDS);
    let friends = Some(FRIENDS.to_owned());
    assert_eq!(
        repeats(&mut bb, &["9", "hello"]),
        [friends.clone(), friends]
    );
}

#[test]
fn zero_or_menu_on_friends_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at("menu");
    walk(
        &mut bb,
        &[
            ("4", FRIENDS),
            ("0", P2_MAIN_MENU),
            ("4", FRIENDS),
            ("menu", P2_MAIN_MENU),
        ],
    );
}

#[test]
fn friends_rows_2_and_3_answer_to_be_implemented() {
    let (_folder, mut bb) = bb_at(TO_FRIENDS);
    let replies = repeats(&mut bb, &["2", "3"]);
    let to_be_implemented = Some(above("To be implemented.", FRIENDS));
    assert_eq!(replies, vec![to_be_implemented; 2]);
}

#[test]
fn add_shows_its_seven_steps_in_order() {
    let (_folder, mut bb) = bb_at(TO_FRIENDS);
    walk(
        &mut bb,
        &[
            ("1", SIGNAL_NUMBER_PROMPT),
            (ADA, DISPLAY_NAME_PROMPT),
            ("Ada", NICKNAME_PROMPT),
            ("North", BASE_PREMIUM_PROMPT),
            ("3%", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("10000", CUSTODY_MODE_MENU),
            ("1", CONFIRM),
        ],
    );
}

#[test]
fn confirm_queues_the_welcome_to_ada_and_replies_north_added_then_friends() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    bb.receive(&message("1")).unwrap();
    let added = above("North added.", FRIENDS);
    assert_eq!(
        answer_sends_with_recipients(&mut bb),
        [(ADA.to_owned(), WELCOME.to_owned()), (P2.to_owned(), added)]
    );
}

#[test]
fn self_custody_on_the_custody_mode_menu_shows_the_confirm_with_self_custody() {
    let (_folder, mut bb) = bb_at(TO_THE_CUSTODY_MODE_MENU);
    let confirm = CONFIRM.replace("Custody mode: custody", "Custody mode: self-custody");
    assert_eq!(send(&mut bb, "2"), Some(confirm));
}

#[test]
fn confirm_after_self_custody_adds_ada_in_self_custody() {
    let (_folder, mut bb) = bb_at(TO_THE_CUSTODY_MODE_MENU);
    send_all(&mut bb, "2 1");
    assert_eq!(custody_modes(&bb), [CustodyMode::SelfCustody]);
}

#[test]
fn the_confirm_shows_the_base_premium_with_its_percent() {
    let confirms = ["2.5%", "3"].map(|base_premium| {
        let (_folder, mut bb) = bb_at(TO_THE_BASE_PREMIUM_PROMPT);
        send_all(&mut bb, &format!("{base_premium} 10000 1"))
    });
    let two_and_a_half = CONFIRM.replace("Base premium: 3%", "Base premium: 2.5%");
    assert_eq!(confirms, [Some(two_and_a_half), Some(CONFIRM.to_owned())]);
}

#[test]
fn a_default_trade_amount_with_a_comma_shows_the_confirm() {
    let (_folder, mut bb) = bb_at(TO_THE_DEFAULT_TRADE_AMOUNT_PROMPT);
    assert_eq!(send_all(&mut bb, "10,000 1").as_deref(), Some(CONFIRM));
}

#[test]
fn default_trade_amounts_1000_and_2499_record() {
    let amounts = ["1000", "2499"].map(|amount| {
        let (_folder, mut bb) = bb_at(TO_THE_DEFAULT_TRADE_AMOUNT_PROMPT);
        send_all(&mut bb, &format!("{amount} 1 1"));
        let p1s = bb.p1s().unwrap();
        let amounts = p1s
            .iter()
            .map(|(_, p1)| p1.default_trade_amount.get().get());
        amounts.collect::<Vec<_>>()
    });
    assert_eq!(amounts, [[1_000], [2_499]]);
}

#[test]
fn a_91_number_without_10_more_digits_repeats_the_signal_number_prompt_and_says_so() {
    let (_folder, mut bb) = bb_at(TO_THE_SIGNAL_NUMBER_PROMPT);
    let replies = repeats(&mut bb, &["+9100000000011", "+91000000"]);
    let why = above(
        "A +91 number has 10 digits after +91.",
        SIGNAL_NUMBER_PROMPT,
    );
    assert_eq!(replies, vec![Some(why); 2]);
}

#[test]
fn a_text_that_is_not_a_signal_number_repeats_the_prompt() {
    let (_folder, mut bb) = bb_at(TO_THE_SIGNAL_NUMBER_PROMPT);
    let replies = repeats(&mut bb, &["910000000001", "+0123"]);
    assert_eq!(replies, vec![Some(not_accepted(SIGNAL_NUMBER_PROMPT)); 2]);
}

#[test]
fn a_signal_number_from_another_country_prompts_for_the_display_name() {
    let (_folder, mut bb) = bb_at(TO_THE_SIGNAL_NUMBER_PROMPT);
    assert_eq!(
        send(&mut bb, "+10000000001").as_deref(),
        Some(DISPLAY_NAME_PROMPT)
    );
}

#[test]
fn after_ada_is_added_that_signal_number_repeats_the_prompt_and_says_so() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    let why = above(
        "That Signal number is already a friend.",
        SIGNAL_NUMBER_PROMPT,
    );
    assert_eq!(send_all(&mut bb, "1 1 +910000000001"), Some(why));
}

#[test]
fn three_spaces_repeat_the_display_name_and_nickname_prompts() {
    let (_folder, mut bb) = bb_at(TO_THE_SIGNAL_NUMBER_PROMPT);
    let (display_name, nickname) = (
        not_accepted(DISPLAY_NAME_PROMPT),
        not_accepted(NICKNAME_PROMPT),
    );
    walk(
        &mut bb,
        &[
            (ADA, DISPLAY_NAME_PROMPT),
            ("   ", &display_name),
            ("Ada", NICKNAME_PROMPT),
            ("   ", &nickname),
        ],
    );
}

#[test]
fn menu_at_the_display_name_prompt_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at("menu 4 1 +910000000001");
    assert_eq!(send(&mut bb, "Menu").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn the_base_premium_prompt_repeats_on_0_5_percent_6_percent_and_abc() {
    let (_folder, mut bb) = bb_at(TO_THE_BASE_PREMIUM_PROMPT);
    let replies = repeats(&mut bb, &["0.5%", "6%", "abc"]);
    assert_eq!(replies, vec![Some(not_accepted(BASE_PREMIUM_PROMPT)); 3]);
}

#[test]
fn the_default_trade_amount_prompt_repeats_on_a_value_it_rejects_and_says_why() {
    let (_folder, mut bb) = bb_at(TO_THE_DEFAULT_TRADE_AMOUNT_PROMPT);
    let below = "That is below the default minimum buy of Rs. 1,000.";
    let above_the_maximum = "That is above the maximum buy of Rs. 50,000.";
    let prompt = DEFAULT_TRADE_AMOUNT_PROMPT;
    assert_eq!(
        repeats(&mut bb, &["999", "50001", "abc"]),
        [
            Some(above(below, prompt)),
            Some(above(above_the_maximum, prompt)),
            Some(not_accepted(prompt)),
        ]
    );
}

#[test]
fn nine_repeats_the_custody_mode_menu_and_the_confirm() {
    let (_folder, mut bb) = bb_at(TO_THE_CUSTODY_MODE_MENU);
    walk(
        &mut bb,
        &[("9", CUSTODY_MODE_MENU), ("1", CONFIRM), ("9", CONFIRM)],
    );
}

#[test]
fn zero_goes_back_one_screen_from_each_screen_of_add() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    walk(
        &mut bb,
        &[
            ("0", CUSTODY_MODE_MENU),
            ("0", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("0", BASE_PREMIUM_PROMPT),
            ("0", NICKNAME_PROMPT),
            ("0", DISPLAY_NAME_PROMPT),
            ("0", SIGNAL_NUMBER_PROMPT),
            ("0", FRIENDS),
        ],
    );
}

#[test]
fn back_keeps_the_values_entered_before_the_screen_it_returns_to() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    send_all(&mut bb, "0 0 0 0");
    assert_eq!(
        send_all(&mut bb, "North 3% 10000 1").as_deref(),
        Some(CONFIRM)
    );
}

#[test]
fn a_restart_before_every_message_of_add_changes_no_reply_and_adds_one_p1_in_that_custody_mode() {
    let added = above("North added.", FRIENDS);
    let self_custody = CONFIRM.replace("Custody mode: custody", "Custody mode: self-custody");
    let recorded = [("1", CONFIRM), ("2", &self_custody)].map(|(digit, confirm)| {
        let folder = Folder::fresh();
        send(&mut open(&folder), "menu");
        let steps = [
            ("4", FRIENDS),
            ("1", SIGNAL_NUMBER_PROMPT),
            (ADA, DISPLAY_NAME_PROMPT),
            ("Ada", NICKNAME_PROMPT),
            ("North", BASE_PREMIUM_PROMPT),
            ("3%", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("10000", CUSTODY_MODE_MENU),
            (digit, confirm),
            ("1", &added),
        ];
        for step in steps {
            walk(&mut open(&folder), &[step]);
        }
        custody_modes(&open(&folder))
    });
    assert_eq!(
        recorded,
        [[CustodyMode::Custody], [CustodyMode::SelfCustody]]
    );
}
