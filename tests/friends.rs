mod rupee_desk;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{CustodyMode, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{File, Message, P1, SendFile, Sender};
use rupee_desk::open;
use sends::{answer_sends, answer_sends_until, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";
const CID: &str = "+910000000003";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const FRIENDS: &str = "\
Total friends: 0

1. Add
2. Open a friend
3. Announce
0. Go back";

const SIGNAL_NUMBER_PROMPT: &str =
    "1/8 Enter the Signal number, with the country code, like +91 00000 00000.\n\n0. Go back";
const DISPLAY_NAME_PROMPT: &str = "2/8 Enter the display name. They see this name.\n\n0. Go back";
const NICKNAME_PROMPT: &str = "3/8 Enter the nickname. Only you see this name.\n\n0. Go back";
const BASE_PREMIUM_PROMPT: &str =
    "4/8 Enter the base premium as a number from 1 to 5, like 3.\n\n0. Go back";
const REFERRAL_SHARE_PROMPT: &str =
    "5/8 Enter the referral share, from 0% to 100%, like 50%.\n\n0. Go back";
const DEFAULT_TRADE_AMOUNT_PROMPT: &str =
    "6/8 Enter the default trade amount, like 10,000.\n\n0. Go back";

const INTRODUCTION_MENU: &str = "\
5/8 Did anyone refer North?

1. Yes
2. No
0. Go back";

const INTRODUCTION_MENU_FOR_WEST: &str = "\
5/8 Did anyone refer West?

1. Yes
2. No
0. Go back";

const FRIEND_LIST: &str = "\
5/8 Who referred West?

1. North
0. Go back";

const CUSTODY_MODE_MENU: &str = "\
7/8 Choose the custody mode.

1. Custody (You hold sats on their behalf)
2. Self-custody (You send to their wallet)
0. Go back";

const CONFIRM: &str = "\
8/8 Confirm this friend.
Signal number: +910000000001
Display name: Ada
Nickname: North
Base premium: 3%
No introduction
Default trade amount: Rs. 10,000
Custody mode: custody

1. Confirm
0. Go back";

const CID_S_CONFIRM: &str = "\
8/8 Confirm this friend.
Signal number: +910000000003
Display name: Cid
Nickname: West
Base premium: 3%
Introduced by: North
Referral share: 50%
Default trade amount: Rs. 10,000
Custody mode: custody

1. Confirm
0. Go back";

const WELCOME: &str = "\
Hi Ada,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 3%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and I hold your sats until you ask for them. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.";

const BEA_S_WELCOME: &str = "\
Hi Bea,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 5%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and your sats go to your wallet. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.";

const CID_S_WELCOME: &str = "\
Hi Cid,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 3%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and I hold your sats until you ask for them. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.";

const TO_FRIENDS: &str = "menu 4";
const TO_THE_SIGNAL_NUMBER_PROMPT: &str = "menu 4 1";
const TO_THE_BASE_PREMIUM_PROMPT: &str = "menu 4 1 +910000000001 Ada North";
const TO_THE_INTRODUCTION_MENU: &str = "menu 4 1 +910000000001 Ada North 3";
const TO_THE_DEFAULT_TRADE_AMOUNT_PROMPT: &str = "menu 4 1 +910000000001 Ada North 3 2";
const TO_THE_CUSTODY_MODE_MENU: &str = "menu 4 1 +910000000001 Ada North 3 2 10000";
const TO_THE_CONFIRM: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1";
const ADA_ADDED: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1 1";

const ADA_BEA_AND_CID_ADDED: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1 1 \
    1 +910000000002 Bea East 5 2 5000 2 1 \
    1 +910000000003 Cid West 3 1 2 50% 10000 1 1";

const OPEN_A_FRIEND: &str = "\
Choose the friend to open.

1. North, base premium 3%
2. East, base premium 5%
3. West, base premium 3%, referral share 50%
0. Go back";

const OPEN_A_FRIEND_WITH_EAST_DEACTIVATED: &str = "\
Choose the friend to open.

1. North, base premium 3%
2. East, base premium 5%, deactivated
3. West, base premium 3%, referral share 50%
0. Go back";

const OPEN_A_FRIEND_WITH_WEST_DEACTIVATED: &str = "\
Choose the friend to open.

1. North, base premium 3%
2. East, base premium 5%
3. West, base premium 3%, referral share 50%, deactivated
0. Go back";

const OPEN_A_FRIEND_WITH_ONLY_ADA: &str = "\
Choose the friend to open.

1. North, base premium 3%
0. Go back";

const ADA_S_SCREEN: &str = "\
Nickname: North
Display name: Ada
Signal number: +910000000001
Base premium: 3%
Default trade amount: Rs. 10,000
Custody mode: custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back";

const BEA_S_SCREEN: &str = "\
Nickname: East
Display name: Bea
Signal number: +910000000002
Base premium: 5%
Default trade amount: Rs. 5,000
Custody mode: self-custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back";

const CID_S_SCREEN: &str = "\
Nickname: West
Display name: Cid
Signal number: +910000000003
Base premium: 3%
Default trade amount: Rs. 10,000
Custody mode: custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
5. Referral share
0. Go back";

const DEACTIVATE_EAST: &str = "\
Deactivate East?

1. Confirm
0. Go back";

const BEA_S_DEACTIVATED_SCREEN: &str = "\
Nickname: East
Display name: Bea
Signal number: +910000000002
Base premium: 5%
Default trade amount: Rs. 5,000
Custody mode: self-custody
Status: deactivated

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back";

const CID_S_DEACTIVATED_SCREEN: &str = "\
Nickname: West
Display name: Cid
Signal number: +910000000003
Base premium: 3%
Default trade amount: Rs. 10,000
Custody mode: custody
Status: deactivated

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
5. Referral share
0. Go back";

const NEW_DEFAULT_TRADE_AMOUNT_PROMPT: &str =
    "Enter the default trade amount, like 10,000.\n\n0. Go back";
const NEW_BASE_PREMIUM_PROMPT: &str =
    "Enter the base premium as a number from 1 to 5, like 3.\n\n0. Go back";

const DEFAULT_TRADE_AMOUNT_SET: &str = "\
Default trade amount set.
Nickname: North
Display name: Ada
Signal number: +910000000001
Base premium: 3%
Default trade amount: Rs. 25,000
Custody mode: custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back";

const SENDING_TO_2: &str = "Sending to 2 friends. The result comes when the last one is done.";
const SENDING_TO_1: &str = "Sending to 1 friend. The result comes when the last one is done.";
const SENT_TO_2: &str = "Announcement sent to 2 friends.";

const ANNOUNCEMENT_PROMPT: &str = "1/3 Enter the announcement.\n\n0. Go back";

const FILE_MENU: &str = "\
2/3 Add a file? You can skip it.

1. Enter
2. Skip
0. Go back";

const FILE_PROMPT: &str = "2/3 Send the file.\n\n0. Go back";

const ANNOUNCE_CONFIRM: &str = "\
3/3 Confirm this announcement.
Announcement: Desk note
No file
Recipients: 2

1. Confirm
0. Go back";

const TO_CID_S_INTRODUCTION_MENU: &str = "1 +910000000003 Cid West 3";
const TO_CID_S_FRIEND_LIST: &str = "1 +910000000003 Cid West 3 1";
const TO_CID_S_REFERRAL_SHARE_PROMPT: &str = "1 +910000000003 Cid West 3 1 1";
const TO_CID_S_CONFIRM: &str = "1 +910000000003 Cid West 3 1 1 50% 10000 1";
const BEA_ADDED_AS_EAST: &str = "1 +910000000002 Bea east 3 2 10000 1 1";

fn message(text: &str) -> Message {
    Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    }
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    bb.receive(&message(text), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop()
}

fn send_files(bb: &mut Bb, files: Vec<File>) -> Option<String> {
    let message = Message {
        text: None,
        files,
        ..message("")
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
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

fn after_ada(messages: &str) -> (Folder, Bb) {
    bb_at(&format!("{ADA_ADDED} {messages}"))
}

fn after_ada_bea_and_cid(messages: &str) -> (Folder, Bb) {
    bb_at(&format!("{ADA_BEA_AND_CID_ADDED} {messages}"))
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

fn friends(total: u32) -> String {
    FRIENDS.replace("Total friends: 0", &format!("Total friends: {total}"))
}

fn main_menu_with_friends(count: u32) -> String {
    P2_MAIN_MENU.replace("Friends (0)", &format!("Friends ({count})"))
}

fn not_accepted(prompt: &str) -> String {
    above("That was not accepted.", prompt)
}

fn custody_modes(bb: &Bb) -> Vec<CustodyMode> {
    let p1s = bb.p1s().unwrap();
    p1s.into_iter().map(|(_, p1)| p1.custody_mode).collect()
}

fn deactivated(bb: &Bb) -> Vec<bool> {
    let p1s = bb.p1s().unwrap();
    p1s.into_iter().map(|(_, p1)| p1.deactivated).collect()
}

fn amounts(bb: &Bb) -> Vec<u64> {
    let p1s = bb.p1s().unwrap();
    let amount = |(_, p1): (_, P1)| p1.default_trade_amount.get().get();
    p1s.into_iter().map(amount).collect()
}

fn premiums(bb: &Bb) -> Vec<String> {
    let p1s = bb.p1s().unwrap();
    let premium = |(_, p1): (_, P1)| p1.base_premium.get().to_string();
    p1s.into_iter().map(premium).collect()
}

fn base_premium_set() -> String {
    let at_4_percent = ADA_S_SCREEN.replace("Base premium: 3%", "Base premium: 4%");
    above("Base premium set.", &at_4_percent)
}

fn introductions(bb: &Bb) -> Vec<Option<(String, String)>> {
    let p1s = bb.p1s().unwrap();
    let introduction = |(_, p1): (_, P1)| {
        let introduction = p1.introduction?;
        let share = introduction.referral_share.get();
        Some((introduction.referring_p1.to_string(), share.to_string()))
    };
    p1s.into_iter().map(introduction).collect()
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
fn with_no_p1_friends_2_says_there_is_no_friend_to_open() {
    let (_folder, mut bb) = bb_at(TO_FRIENDS);
    let no_friend = above("There is no friend to open.", FRIENDS);
    assert_eq!(send(&mut bb, "2"), Some(no_friend));
}

#[test]
fn with_ada_added_the_p2_main_menu_shows_friends_1() {
    let (_folder, mut bb) = bb_at(ADA_ADDED);
    assert_eq!(send(&mut bb, "menu"), Some(main_menu_with_friends(1)));
}

#[test]
fn with_ada_bea_and_cid_added_the_p2_main_menu_shows_friends_3_and_with_bea_deactivated_2() {
    let (_folder, mut bb) = bb_at(ADA_BEA_AND_CID_ADDED);
    let with_all_three = send(&mut bb, "menu");
    send_all(&mut bb, "4 2 2 2 1");
    assert_eq!(
        (with_all_three, send(&mut bb, "menu")),
        (
            Some(main_menu_with_friends(3)),
            Some(main_menu_with_friends(2))
        )
    );
}

#[test]
fn with_bea_deactivated_friends_shows_total_friends_2() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2 1 0");
    assert_eq!(send(&mut bb, "0"), Some(friends(2)));
}

#[test]
fn add_shows_its_eight_steps_in_order() {
    let (_folder, mut bb) = bb_at(TO_FRIENDS);
    walk(
        &mut bb,
        &[
            ("1", SIGNAL_NUMBER_PROMPT),
            (ADA, DISPLAY_NAME_PROMPT),
            ("Ada", NICKNAME_PROMPT),
            ("North", BASE_PREMIUM_PROMPT),
            ("3", INTRODUCTION_MENU),
            ("2", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("10000", CUSTODY_MODE_MENU),
            ("1", CONFIRM),
        ],
    );
}

#[test]
fn confirm_queues_the_welcome_to_ada_and_replies_north_added_then_friends() {
    let (_folder, mut bb) = bb_at(TO_THE_CONFIRM);
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let added = above("North added.", &friends(1));
    assert_eq!(
        answer_sends_with_recipients(&mut bb),
        [(ADA.to_owned(), WELCOME.to_owned()), (P2.to_owned(), added)]
    );
}

#[test]
fn confirm_for_bea_in_self_custody_queues_a_welcome_with_her_base_premium_and_her_wallet() {
    let (_folder, mut bb) = bb_at("menu 4 1 +910000000002 Bea East 5 2 5000 2");
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let welcome = answer_sends_with_recipients(&mut bb).swap_remove(0);
    assert_eq!(welcome, (BEA.to_owned(), BEA_S_WELCOME.to_owned()));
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
    let confirms = ["2.5", "3"].map(|base_premium| {
        let (_folder, mut bb) = bb_at(TO_THE_BASE_PREMIUM_PROMPT);
        send_all(&mut bb, &format!("{base_premium} 2 10000 1"))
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
    let replies = repeats(&mut bb, &["+9100000000011", "+91000000", "+91 00000 0000"]);
    let why = above(
        "A +91 number has 10 digits after +91.",
        SIGNAL_NUMBER_PROMPT,
    );
    assert_eq!(replies, vec![Some(why); 3]);
}

#[test]
fn the_signal_number_prompt_ignores_spaces_hyphens_and_parentheses_and_the_confirm_shows_none() {
    let shown = [
        "+91 00000 00001",
        "+91\u{a0}00000\u{a0}00001",
        "+1 (202) 555-0123",
    ]
    .map(|typed| {
        let (_folder, mut bb) = bb_at(TO_THE_SIGNAL_NUMBER_PROMPT);
        let next = send(&mut bb, typed);
        (next, send_all(&mut bb, "Ada North 3 2 10000 1"))
    });
    let display_name = Some(DISPLAY_NAME_PROMPT.to_owned());
    let in_the_us = CONFIRM.replace("+910000000001", "+12025550123");
    assert_eq!(
        shown,
        [
            (display_name.clone(), Some(CONFIRM.to_owned())),
            (display_name.clone(), Some(CONFIRM.to_owned())),
            (display_name, Some(in_the_us))
        ]
    );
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
    send_all(&mut bb, "1 1");
    assert_eq!(
        repeats(&mut bb, &["+910000000001", "+91 00000 00001"]),
        vec![Some(why); 2]
    );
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
fn after_ada_is_added_north_in_either_case_repeats_the_nickname_prompt_and_says_it_is_taken() {
    let (_folder, mut bb) = after_ada("1 +910000000002 Bea");
    let taken = above("That nickname is already taken.", NICKNAME_PROMPT);
    assert_eq!(
        repeats(&mut bb, &["North", "north"]),
        [Some(taken.clone()), Some(taken)]
    );
}

#[test]
fn menu_at_the_display_name_prompt_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at("menu 4 1 +910000000001");
    assert_eq!(send(&mut bb, "Menu").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn the_base_premium_prompt_repeats_on_0_5_6_3_percent_and_abc() {
    let (_folder, mut bb) = bb_at(TO_THE_BASE_PREMIUM_PROMPT);
    let replies = repeats(&mut bb, &["0.5", "6", "3%", "abc"]);
    assert_eq!(replies, vec![Some(not_accepted(BASE_PREMIUM_PROMPT)); 4]);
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
            ("0", INTRODUCTION_MENU),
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
    send_all(&mut bb, "0 0 0 0 0");
    assert_eq!(
        send_all(&mut bb, "North 3 2 10000 1").as_deref(),
        Some(CONFIRM)
    );
}

#[test]
fn a_restart_before_every_message_of_add_changes_no_reply_and_adds_one_p1_in_that_custody_mode() {
    let added = above("North added.", &friends(1));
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
            ("3", INTRODUCTION_MENU),
            ("2", DEFAULT_TRADE_AMOUNT_PROMPT),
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

#[test]
fn adding_cid_shows_the_introduction_menu_the_friend_list_and_prompts_then_cid_s_confirm() {
    let (_folder, mut bb) = bb_at(ADA_ADDED);
    walk(
        &mut bb,
        &[
            ("1", SIGNAL_NUMBER_PROMPT),
            (CID, DISPLAY_NAME_PROMPT),
            ("Cid", NICKNAME_PROMPT),
            ("West", BASE_PREMIUM_PROMPT),
            ("3", INTRODUCTION_MENU_FOR_WEST),
            ("1", FRIEND_LIST),
            ("1", REFERRAL_SHARE_PROMPT),
            ("50%", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("10000", CUSTODY_MODE_MENU),
            ("1", CID_S_CONFIRM),
        ],
    );
}

#[test]
fn confirm_queues_the_welcome_to_cid_and_replies_west_added_then_friends() {
    let (_folder, mut bb) = after_ada(TO_CID_S_CONFIRM);
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let added = above("West added.", &friends(2));
    assert_eq!(
        answer_sends_with_recipients(&mut bb),
        [
            (CID.to_owned(), CID_S_WELCOME.to_owned()),
            (P2.to_owned(), added)
        ]
    );
}

#[test]
fn zero_percent_is_the_referral_share_and_the_confirm_shows_referral_share_0_percent() {
    let (_folder, mut bb) = after_ada(TO_CID_S_REFERRAL_SHARE_PROMPT);
    let confirm = CID_S_CONFIRM.replace("Referral share: 50%", "Referral share: 0%");
    walk(
        &mut bb,
        &[
            ("0%", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("10000", CUSTODY_MODE_MENU),
            ("1", &confirm),
        ],
    );
}

#[test]
fn two_on_the_introduction_menu_skips_the_introduction_and_prompts_for_the_default_trade_amount() {
    let (_folder, mut bb) = after_ada(TO_CID_S_INTRODUCTION_MENU);
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(DEFAULT_TRADE_AMOUNT_PROMPT)
    );
}

#[test]
fn text_that_is_no_row_s_number_on_the_friend_list_repeats_it() {
    let (_folder, mut bb) = after_ada(TO_CID_S_FRIEND_LIST);
    let replies = repeats(&mut bb, &["2", "abc", "1,"]);
    assert_eq!(replies, vec![Some(FRIEND_LIST.to_owned()); 3]);
}

#[test]
fn with_bea_added_after_ada_as_east_the_friend_list_shows_east_then_north() {
    let (_folder, mut bb) = after_ada(BEA_ADDED_AS_EAST);
    let friend_list = "\
5/8 Who referred West?

1. east
2. North
0. Go back";
    assert_eq!(
        send_all(&mut bb, TO_CID_S_FRIEND_LIST).as_deref(),
        Some(friend_list)
    );
}

#[test]
fn with_bea_added_after_ada_as_east_2_on_the_friend_list_names_ada_on_the_confirm() {
    let (_folder, mut bb) = after_ada(&format!("{BEA_ADDED_AS_EAST} {TO_CID_S_FRIEND_LIST}"));
    assert_eq!(
        send_all(&mut bb, "2 50% 10000 1").as_deref(),
        Some(CID_S_CONFIRM)
    );
}

#[test]
fn with_no_p1_recorded_1_on_the_introduction_menu_repeats_it_and_says_so() {
    let (_folder, mut bb) = bb_at(TO_THE_INTRODUCTION_MENU);
    let why = above("There is no friend to choose.", INTRODUCTION_MENU);
    assert_eq!(send(&mut bb, "1"), Some(why));
}

#[test]
fn the_referral_share_prompt_repeats_on_101_percent_and_abc() {
    let (_folder, mut bb) = after_ada(TO_CID_S_REFERRAL_SHARE_PROMPT);
    let replies = repeats(&mut bb, &["101%", "abc"]);
    assert_eq!(replies, vec![Some(not_accepted(REFERRAL_SHARE_PROMPT)); 2]);
}

#[test]
fn zero_goes_back_one_screen_from_each_screen_of_adding_cid() {
    let (_folder, mut bb) = after_ada(TO_CID_S_CONFIRM);
    walk(
        &mut bb,
        &[
            ("0", CUSTODY_MODE_MENU),
            ("0", DEFAULT_TRADE_AMOUNT_PROMPT),
            ("0", REFERRAL_SHARE_PROMPT),
            ("0", FRIEND_LIST),
            ("0", INTRODUCTION_MENU_FOR_WEST),
            ("0", BASE_PREMIUM_PROMPT),
        ],
    );
}

#[test]
fn back_keeps_the_introduction_entered_before_the_screen_it_returns_to() {
    let (_folder, mut bb) = after_ada(TO_CID_S_CONFIRM);
    send_all(&mut bb, "0 0 0");
    assert_eq!(
        send_all(&mut bb, "50% 10000 1").as_deref(),
        Some(CID_S_CONFIRM)
    );
}

#[test]
fn after_a_restart_at_the_introduction_menu_2_prompts_for_the_default_trade_amount() {
    let (folder, bb) = bb_at("menu 4 1 +910000000003 Cid West 3");
    drop(bb);
    assert_eq!(
        send(&mut open(&folder), "2").as_deref(),
        Some(DEFAULT_TRADE_AMOUNT_PROMPT)
    );
}

#[test]
fn confirm_adds_cid_as_a_p1c_introduced_by_ada_with_referral_share_50_percent() {
    let (_folder, mut bb) = after_ada(TO_CID_S_CONFIRM);
    send(&mut bb, "1");
    let introduced_by_ada = Some((ADA.to_owned(), "50%".to_owned()));
    assert_eq!(introductions(&bb), [None, introduced_by_ada]);
}

#[test]
fn confirm_after_a_referral_share_of_0_percent_records_0_percent() {
    let (_folder, mut bb) = after_ada(TO_CID_S_REFERRAL_SHARE_PROMPT);
    send_all(&mut bb, "0% 10000 1 1");
    let introduced_by_ada = Some((ADA.to_owned(), "0%".to_owned()));
    assert_eq!(introductions(&bb), [None, introduced_by_ada]);
}

#[test]
fn a_restart_before_every_message_of_adding_cid_changes_no_reply_and_adds_cid_as_a_p1c() {
    let folder = Folder::fresh();
    send_all(&mut open(&folder), &format!("{ADA_ADDED} 0"));
    let confirm = CID_S_CONFIRM.replace("Referral share: 50%", "Referral share: 2.5%");
    let added = above("West added.", &friends(2));
    let friends = friends(1);
    let steps = [
        ("4", &*friends),
        ("1", SIGNAL_NUMBER_PROMPT),
        (CID, DISPLAY_NAME_PROMPT),
        ("Cid", NICKNAME_PROMPT),
        ("West", BASE_PREMIUM_PROMPT),
        ("3", INTRODUCTION_MENU_FOR_WEST),
        ("1", FRIEND_LIST),
        ("1", REFERRAL_SHARE_PROMPT),
        ("2.5%", DEFAULT_TRADE_AMOUNT_PROMPT),
        ("10000", CUSTODY_MODE_MENU),
        ("1", &confirm),
        ("1", &added),
    ];
    for step in steps {
        walk(&mut open(&folder), &[step]);
    }
    let introduced_by_ada = Some((ADA.to_owned(), "2.5%".to_owned()));
    assert_eq!(introductions(&open(&folder)), [None, introduced_by_ada]);
}

#[test]
fn given_ada_bea_and_cid_friends_2_shows_open_a_friend_s_list() {
    let (_folder, mut bb) = bb_at(ADA_BEA_AND_CID_ADDED);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(OPEN_A_FRIEND));
}

#[test]
fn text_that_is_no_row_s_number_on_open_a_friend_s_list_repeats_it() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2");
    let replies = repeats(&mut bb, &["4", "abc", "1,"]);
    assert_eq!(replies, vec![Some(OPEN_A_FRIEND.to_owned()); 3]);
}

#[test]
fn zero_on_open_a_friend_s_list_shows_friends() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2");
    assert_eq!(send(&mut bb, "0"), Some(friends(3)));
}

#[test]
fn one_on_open_a_friend_s_list_shows_ada_s_screen() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(ADA_S_SCREEN));
}

#[test]
fn five_nine_and_hello_on_ada_s_screen_each_repeat_it() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1");
    let replies = repeats(&mut bb, &["5", "9", "hello"]);
    assert_eq!(replies, vec![Some(ADA_S_SCREEN.to_owned()); 3]);
}

#[test]
fn three_on_a_friend_s_screen_answers_to_be_implemented() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1");
    let to_be_implemented = above("To be implemented.", ADA_S_SCREEN);
    assert_eq!(send(&mut bb, "3"), Some(to_be_implemented));
}

#[test]
fn zero_on_a_friend_s_screen_shows_open_a_friend_s_list() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1");
    assert_eq!(send(&mut bb, "0").as_deref(), Some(OPEN_A_FRIEND));
}

#[test]
fn menu_on_a_friend_s_screen_shows_the_p2_main_menu() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2");
    let main_menu = main_menu_with_friends(3);
    walk(&mut bb, &[("1", ADA_S_SCREEN), ("Menu", &main_menu)]);
}

#[test]
fn two_on_open_a_friend_s_list_shows_bea_s_screen() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2");
    assert_eq!(send(&mut bb, "2").as_deref(), Some(BEA_S_SCREEN));
}

#[test]
fn three_on_open_a_friend_s_list_shows_cid_s_screen() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2");
    assert_eq!(send(&mut bb, "3").as_deref(), Some(CID_S_SCREEN));
}

#[test]
fn five_on_a_p1c_s_screen_answers_to_be_implemented() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 3");
    let to_be_implemented = above("To be implemented.", CID_S_SCREEN);
    assert_eq!(send(&mut bb, "5"), Some(to_be_implemented));
}

#[test]
fn given_only_ada_friends_2_shows_open_a_friend_s_list_with_one_row() {
    let (_folder, mut bb) = bb_at(ADA_ADDED);
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(OPEN_A_FRIEND_WITH_ONLY_ADA)
    );
}

#[test]
fn given_only_ada_2_on_open_a_friend_s_list_repeats_it() {
    let (_folder, mut bb) = after_ada("2");
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(OPEN_A_FRIEND_WITH_ONLY_ADA)
    );
}

#[test]
fn a_restart_on_open_a_friend_s_list_and_on_cid_s_screen_changes_no_reply() {
    let folder = Folder::fresh();
    send_all(&mut open(&folder), &format!("{ADA_BEA_AND_CID_ADDED} 2"));
    walk(&mut open(&folder), &[("3", CID_S_SCREEN)]);
    walk(&mut open(&folder), &[("9", CID_S_SCREEN)]);
}

#[test]
fn two_on_bea_s_screen_shows_the_deactivate_confirm() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2");
    assert_eq!(send(&mut bb, "2").as_deref(), Some(DEACTIVATE_EAST));
}

#[test]
fn two_and_abc_on_the_deactivate_confirm_each_repeat_it() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2");
    let replies = repeats(&mut bb, &["2", "abc"]);
    assert_eq!(replies, vec![Some(DEACTIVATE_EAST.to_owned()); 2]);
}

#[test]
fn zero_on_the_deactivate_confirm_shows_bea_s_screen() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2");
    assert_eq!(send(&mut bb, "0").as_deref(), Some(BEA_S_SCREEN));
}

#[test]
fn one_on_the_deactivate_confirm_deactivates_910000000002_and_replies_east_deactivated() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2");
    let reply = send(&mut bb, "1");
    let east_deactivated = above("East deactivated.", BEA_S_DEACTIVATED_SCREEN);
    assert_eq!(
        (reply, deactivated(&bb)),
        (Some(east_deactivated), vec![false, true, false])
    );
}

#[test]
fn two_on_a_deactivated_p1_s_screen_says_east_is_already_deactivated_and_records_nothing() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2 1");
    let reply = send(&mut bb, "2");
    let already = above("East is already deactivated.", BEA_S_DEACTIVATED_SCREEN);
    assert_eq!(
        (reply, deactivated(&bb)),
        (Some(already), vec![false, true, false])
    );
}

#[test]
fn zero_on_a_deactivated_p1_s_screen_shows_open_a_friend_s_list_with_east_deactivated() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2 1");
    assert_eq!(
        send(&mut bb, "0").as_deref(),
        Some(OPEN_A_FRIEND_WITH_EAST_DEACTIVATED)
    );
}

#[test]
fn two_then_one_on_cid_s_screen_deactivates_910000000003_and_replies_west_deactivated() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 3");
    let reply = send_all(&mut bb, "2 1");
    let west_deactivated = above("West deactivated.", CID_S_DEACTIVATED_SCREEN);
    assert_eq!(
        (reply, deactivated(&bb)),
        (Some(west_deactivated), vec![false, false, true])
    );
}

#[test]
fn zero_on_cid_s_deactivated_screen_shows_open_a_friend_s_list_with_west_deactivated() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 3 2 1");
    assert_eq!(
        send(&mut bb, "0").as_deref(),
        Some(OPEN_A_FRIEND_WITH_WEST_DEACTIVATED)
    );
}

fn open_ada_s_sale_of_46480(bb: &mut Bb) {
    let rate = |fiat: u64| FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap();
    bb.record_lot(
        Recorded {
            net_sats: 1_066_666.into(),
            acquisition_price: rate(7_500_000),
            purchase_cost: 80_000.into(),
            base_price: rate(8_000_000),
            fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
            offering: Offering::NotOffered,
            comment: None,
        },
        Time(0),
    )
    .unwrap();
    let oracle = FixedSpot::new(Some(rate(8_000_000)));
    let request = Request::Fiat(46_480.into());
    bb.open_sale(&ADA.parse().unwrap(), request, None, Time(0), &oracle)
        .unwrap();
}

#[test]
fn given_ada_s_open_sale_2_then_1_on_ada_s_screen_says_north_has_an_open_sale_and_stays_active() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1");
    open_ada_s_sale_of_46480(&mut bb);
    let reply = send_all(&mut bb, "2 1");
    let lots = bb.lots().unwrap();
    let reserved: Vec<_> = lots
        .iter()
        .map(|(_, lot)| lot.reserved_fiat().get())
        .collect();
    let stays_active = above("North has an open sale and stays active.", ADA_S_SCREEN);
    assert_eq!(
        (reply, deactivated(&bb), reserved),
        (Some(stays_active), vec![false, false, false], vec![46_480])
    );
}

#[test]
fn confirming_bea_s_deactivation_removes_desk_note_queued_to_bea_and_ada_and_cid_get_theirs() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2");
    bb.announce("Desk note", None, Time(0)).unwrap();
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let sent = answer_sends_until(&mut bb, None, Time(30_000)).into_iter();
    let desk_notes = sent.filter(|(_, _, body, _)| body == "Desk note");
    let recipients: Vec<_> = desk_notes.map(|(_, to, ..)| to).collect();
    assert_eq!(recipients, [ADA, CID]);
}

#[test]
fn a_restart_on_bea_s_deactivate_confirm_then_1_deactivates_910000000002() {
    let folder = Folder::fresh();
    send_all(
        &mut open(&folder),
        &format!("{ADA_BEA_AND_CID_ADDED} 2 2 2"),
    );
    let mut bb = open(&folder);
    let reply = send(&mut bb, "1");
    let east_deactivated = above("East deactivated.", BEA_S_DEACTIVATED_SCREEN);
    assert_eq!(
        (reply, deactivated(&bb)),
        (Some(east_deactivated), vec![false, true, false])
    );
}

#[test]
fn one_on_ada_s_screen_prompts_for_the_default_trade_amount() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1");
    assert_eq!(
        send(&mut bb, "1").as_deref(),
        Some(NEW_DEFAULT_TRADE_AMOUNT_PROMPT)
    );
}

#[test]
fn zero_on_ada_s_default_trade_amount_prompt_shows_ada_s_screen() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    assert_eq!(send(&mut bb, "0").as_deref(), Some(ADA_S_SCREEN));
}

#[test]
fn ada_s_default_trade_amount_prompt_records_25000_and_replies_default_trade_amount_set() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    let reply = send(&mut bb, "25000");
    assert_eq!(
        (reply.as_deref(), amounts(&bb)),
        (Some(DEFAULT_TRADE_AMOUNT_SET), vec![25_000, 5_000, 10_000])
    );
}

#[test]
fn ada_s_default_trade_amount_prompt_records_25_000_with_a_comma() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    let reply = send(&mut bb, "25,000");
    assert_eq!(
        (reply.as_deref(), amounts(&bb)),
        (Some(DEFAULT_TRADE_AMOUNT_SET), vec![25_000, 5_000, 10_000])
    );
}

#[test]
fn ada_s_default_trade_amount_prompt_repeats_on_999_and_says_below_the_default_minimum_buy() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    let reply = send(&mut bb, "999");
    let below = above(
        "That is below the default minimum buy of Rs. 1,000.",
        NEW_DEFAULT_TRADE_AMOUNT_PROMPT,
    );
    assert_eq!(
        (reply, amounts(&bb)),
        (Some(below), vec![10_000, 5_000, 10_000])
    );
}

#[test]
fn ada_s_default_trade_amount_prompt_records_1000() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    send(&mut bb, "1000");
    assert_eq!(amounts(&bb), [1_000, 5_000, 10_000]);
}

#[test]
fn ada_s_default_trade_amount_prompt_repeats_on_50001_and_says_above_the_maximum_buy() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    let reply = send(&mut bb, "50001");
    let above_the_maximum = above(
        "That is above the maximum buy of Rs. 50,000.",
        NEW_DEFAULT_TRADE_AMOUNT_PROMPT,
    );
    assert_eq!(
        (reply, amounts(&bb)),
        (Some(above_the_maximum), vec![10_000, 5_000, 10_000])
    );
}

#[test]
fn ada_s_default_trade_amount_prompt_repeats_on_abc() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 1");
    assert_eq!(
        send(&mut bb, "abc"),
        Some(not_accepted(NEW_DEFAULT_TRADE_AMOUNT_PROMPT))
    );
}

#[test]
fn four_on_ada_s_screen_prompts_for_the_base_premium() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1");
    assert_eq!(send(&mut bb, "4").as_deref(), Some(NEW_BASE_PREMIUM_PROMPT));
}

#[test]
fn zero_on_ada_s_base_premium_prompt_shows_ada_s_screen() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 4");
    assert_eq!(send(&mut bb, "0").as_deref(), Some(ADA_S_SCREEN));
}

#[test]
fn ada_s_base_premium_prompt_records_4_percent_and_replies_base_premium_set() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 4");
    let reply = send(&mut bb, "4");
    assert_eq!(
        (reply, premiums(&bb)),
        (
            Some(base_premium_set()),
            vec!["4%".to_owned(), "5%".to_owned(), "3%".to_owned()]
        )
    );
}

#[test]
fn zero_after_base_premium_set_shows_open_a_friend_s_list_with_north_at_4_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 4 4");
    let list = OPEN_A_FRIEND.replace("1. North, base premium 3%", "1. North, base premium 4%");
    assert_eq!(send(&mut bb, "0"), Some(list));
}

#[test]
fn ada_s_base_premium_prompt_records_2_5_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 4");
    send(&mut bb, "2.5");
    assert_eq!(premiums(&bb), ["2.5%", "5%", "3%"]);
}

#[test]
fn ada_s_base_premium_prompt_repeats_on_0_5_6_4_percent_and_abc_and_leaves_3_percent() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 1 4");
    let replies = repeats(&mut bb, &["0.5", "6", "4%", "abc"]);
    assert_eq!(
        (replies, premiums(&bb)),
        (
            vec![Some(not_accepted(NEW_BASE_PREMIUM_PROMPT)); 4],
            vec!["3%".to_owned(), "5%".to_owned(), "3%".to_owned()]
        )
    );
}

#[test]
fn one_on_a_deactivated_p1_s_screen_says_east_is_deactivated_and_records_nothing() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2 1");
    let reply = send(&mut bb, "1");
    let deactivated = above("East is deactivated.", BEA_S_DEACTIVATED_SCREEN);
    assert_eq!(
        (reply, amounts(&bb)),
        (Some(deactivated), vec![10_000, 5_000, 10_000])
    );
}

#[test]
fn four_on_a_deactivated_p1_s_screen_says_east_is_deactivated_and_records_nothing() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2 1");
    let reply = send(&mut bb, "4");
    let deactivated = above("East is deactivated.", BEA_S_DEACTIVATED_SCREEN);
    assert_eq!(
        (reply, premiums(&bb)),
        (
            Some(deactivated),
            vec!["3%".to_owned(), "5%".to_owned(), "3%".to_owned()]
        )
    );
}

#[test]
fn a_restart_at_ada_s_default_trade_amount_prompt_then_25000_replies_default_trade_amount_set() {
    let folder = Folder::fresh();
    send_all(
        &mut open(&folder),
        &format!("{ADA_BEA_AND_CID_ADDED} 2 1 1"),
    );
    assert_eq!(
        send(&mut open(&folder), "25000").as_deref(),
        Some(DEFAULT_TRADE_AMOUNT_SET)
    );
}

#[test]
fn a_restart_at_ada_s_base_premium_prompt_then_4_replies_base_premium_set() {
    let folder = Folder::fresh();
    send_all(
        &mut open(&folder),
        &format!("{ADA_BEA_AND_CID_ADDED} 2 1 4"),
    );
    assert_eq!(send(&mut open(&folder), "4"), Some(base_premium_set()));
}

fn note_png() -> File {
    File {
        id: "5c1e0b7a.png".to_owned(),
        name: "note.png".to_owned(),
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

/// Ada, Bea, and Cid, with Bea deactivated, and P2 on Friends.
fn on_friends_with_bea_deactivated() -> (Folder, Bb) {
    after_ada_bea_and_cid("2 2 2 1 0 0")
}

/// That, with P2 on Announce's file menu after `Desk note`.
fn on_the_file_menu() -> (Folder, Bb) {
    let (folder, mut bb) = on_friends_with_bea_deactivated();
    send(&mut bb, "3");
    send(&mut bb, "Desk note");
    (folder, bb)
}

fn on_the_file_menu_with_ada_and_cid_deactivated_as_well() -> (Folder, Bb) {
    let (folder, mut bb) = after_ada_bea_and_cid("2 2 2 1 0 1 2 1 0 3 2 1 0 0 3");
    send(&mut bb, "Desk note");
    (folder, bb)
}

fn announce_confirm_with(file: &str) -> String {
    ANNOUNCE_CONFIRM.replace("No file", file)
}

#[test]
fn friends_3_prompts_for_the_announcement_desk_note_shows_the_file_menu_and_2_shows_the_confirm() {
    let (_folder, mut bb) = on_friends_with_bea_deactivated();
    walk(
        &mut bb,
        &[
            ("3", ANNOUNCEMENT_PROMPT),
            ("Desk note", FILE_MENU),
            ("2", ANNOUNCE_CONFIRM),
        ],
    );
}

#[test]
fn confirm_queues_desk_note_to_910000000001_at_once_and_to_910000000003_15_seconds_later_and_replies_sending_to_2_friends_then_friends()
 {
    let (_folder, mut bb) = on_the_file_menu();
    send(&mut bb, "2");
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let announced = above(SENDING_TO_2, &friends(2));
    assert_eq!(
        answer_sends_until(&mut bb, None, Time(15_000)),
        [
            (Time(0), ADA.to_owned(), "Desk note".to_owned(), None),
            (Time(0), P2.to_owned(), announced, None),
            (Time(15_000), CID.to_owned(), "Desk note".to_owned(), None),
            (Time(15_000), P2.to_owned(), SENT_TO_2.to_owned(), None),
        ]
    );
}

#[test]
fn with_cid_deactivated_as_well_the_confirm_shows_recipients_1_and_1_replies_sending_to_1_friend() {
    let (_folder, mut bb) = after_ada_bea_and_cid("2 2 2 1 0 3 2 1 0 0 3");
    send(&mut bb, "Desk note");
    let recipients_1 = ANNOUNCE_CONFIRM.replace("Recipients: 2", "Recipients: 1");
    let confirm = send(&mut bb, "2");
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let sent = answer_sends_with_recipients(&mut bb);
    let sending = above(SENDING_TO_1, &friends(1));
    assert_eq!(
        (confirm, sent.contains(&(P2.to_owned(), sending))),
        (Some(recipients_1), true)
    );
}

#[test]
fn one_on_the_file_menu_prompts_for_the_file() {
    let (_folder, mut bb) = on_the_file_menu();
    assert_eq!(send(&mut bb, "1").as_deref(), Some(FILE_PROMPT));
}

#[test]
fn note_png_with_no_text_on_the_file_prompt_shows_the_confirm_with_file_note_png() {
    let (_folder, mut bb) = on_the_file_menu();
    send(&mut bb, "1");
    assert_eq!(
        send_files(&mut bb, vec![note_png()]),
        Some(announce_confirm_with("File: note.png"))
    );
}

#[test]
fn confirm_with_note_png_queues_desk_note_with_that_file_to_910000000001_and_910000000003() {
    let (_folder, mut bb) = on_the_file_menu();
    send(&mut bb, "1");
    send_files(&mut bb, vec![note_png()]);
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let note_png = Some(SendFile::Held(note_png()));
    let announced = above(SENDING_TO_2, &friends(2));
    assert_eq!(
        answer_sends_until(&mut bb, None, Time(15_000)),
        [
            (
                Time(0),
                ADA.to_owned(),
                "Desk note".to_owned(),
                note_png.clone()
            ),
            (Time(0), P2.to_owned(), announced, None),
            (
                Time(15_000),
                CID.to_owned(),
                "Desk note".to_owned(),
                note_png
            ),
            (Time(15_000), P2.to_owned(), SENT_TO_2.to_owned(), None),
        ]
    );
}

#[test]
fn notes_pdf_and_note_png_in_one_message_with_no_text_show_the_confirm_with_file_notes_pdf() {
    let (_folder, mut bb) = on_the_file_menu();
    send(&mut bb, "1");
    assert_eq!(
        send_files(&mut bb, vec![notes_pdf(), note_png()]),
        Some(announce_confirm_with("File: notes.pdf"))
    );
}

#[test]
fn with_ada_and_cid_deactivated_as_well_the_confirm_shows_recipients_0() {
    let (_folder, mut bb) = on_the_file_menu_with_ada_and_cid_deactivated_as_well();
    let recipients_0 = ANNOUNCE_CONFIRM.replace("Recipients: 2", "Recipients: 0");
    assert_eq!(send(&mut bb, "2"), Some(recipients_0));
}

#[test]
fn with_ada_and_cid_deactivated_as_well_confirm_queues_nothing_and_says_there_is_no_friend_to_announce_to()
 {
    let (_folder, mut bb) = on_the_file_menu_with_ada_and_cid_deactivated_as_well();
    send(&mut bb, "2");
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let announced = above("There is no friend to announce to.", &friends(0));
    assert_eq!(
        answer_sends_with_recipients(&mut bb),
        [(P2.to_owned(), announced)]
    );
}

#[test]
fn three_spaces_or_note_png_with_no_text_repeat_the_announcement_prompt_and_say_so() {
    let (_folder, mut bb) = on_friends_with_bea_deactivated();
    send(&mut bb, "3");
    let replies = [send(&mut bb, "   "), send_files(&mut bb, vec![note_png()])];
    let repeated = Some(not_accepted(ANNOUNCEMENT_PROMPT));
    assert_eq!(replies, [repeated.clone(), repeated]);
}

#[test]
fn hello_repeats_the_file_prompt_and_says_so() {
    let (_folder, mut bb) = on_the_file_menu();
    send(&mut bb, "1");
    assert_eq!(send(&mut bb, "hello"), Some(not_accepted(FILE_PROMPT)));
}

#[test]
fn nine_repeats_the_file_menu_and_the_confirm() {
    let (_folder, mut bb) = on_the_file_menu();
    walk(
        &mut bb,
        &[
            ("9", FILE_MENU),
            ("2", ANNOUNCE_CONFIRM),
            ("9", ANNOUNCE_CONFIRM),
        ],
    );
}

#[test]
fn zero_goes_back_one_screen_from_each_screen_of_announce() {
    let (_folder, mut bb) = on_the_file_menu();
    walk(
        &mut bb,
        &[
            ("2", ANNOUNCE_CONFIRM),
            ("0", FILE_MENU),
            ("1", FILE_PROMPT),
            ("0", FILE_MENU),
            ("0", ANNOUNCEMENT_PROMPT),
            ("0", &friends(2)),
        ],
    );
}

#[test]
fn zero_on_the_confirm_with_note_png_then_2_shows_the_confirm_with_no_file() {
    let (_folder, mut bb) = on_the_file_menu();
    send(&mut bb, "1");
    send_files(&mut bb, vec![note_png()]);
    walk(&mut bb, &[("0", FILE_MENU), ("2", ANNOUNCE_CONFIRM)]);
}

#[test]
fn a_restart_before_every_message_of_announce_with_note_png_changes_no_reply_and_queues_one_announcement_with_that_file_to_each()
 {
    let folder = Folder::fresh();
    send_all(
        &mut open(&folder),
        &format!("{ADA_BEA_AND_CID_ADDED} 2 2 2 1 0 0"),
    );
    for step in [
        ("3", ANNOUNCEMENT_PROMPT),
        ("Desk note", FILE_MENU),
        ("1", FILE_PROMPT),
    ] {
        walk(&mut open(&folder), &[step]);
    }
    let confirm = send_files(&mut open(&folder), vec![note_png()]);
    let mut bb = open(&folder);
    bb.receive(&message("1"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let note_png = Some(SendFile::Held(note_png()));
    let announced = above(SENDING_TO_2, &friends(2));
    let sent = answer_sends_until(&mut bb, None, Time(15_000)).into_iter();
    assert_eq!(
        (
            confirm,
            sent.map(|(_, to, body, file)| (to, body, file))
                .collect::<Vec<_>>()
        ),
        (
            Some(announce_confirm_with("File: note.png")),
            vec![
                (ADA.to_owned(), "Desk note".to_owned(), note_png.clone()),
                (P2.to_owned(), announced, None),
                (CID.to_owned(), "Desk note".to_owned(), note_png),
                (P2.to_owned(), SENT_TO_2.to_owned(), None),
            ]
        )
    );
}
