mod rupee_desk;
mod sends;
mod support;
mod worked_lot;
mod wren;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{BasePremiumRange, Message, NewP1, NotABasePremiumRange, P1Id, Sender};
use rupee_desk::open;
use rusqlite::Connection;
use sends::answer_sends;
use support::Folder;
use worked_lot::worked_lot;
use wren::{WREN, wren};

const P2: &str = "+910000000000";
const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
0. Go back";

const PROMPT: &str = "\
Base premium range: 1% to 5%
Enter the lowest and the highest base premium, like 1 to 5.

0. Go back";

const SET: &str = "\
Base premium range set.

1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
0. Go back";

const OUTSIDE_THE_LIMITS: &str = "\
Base premiums go from 1% to 20%.
Base premium range: 1% to 5%
Enter the lowest and the highest base premium, like 1 to 5.

0. Go back";

const NOT_ACCEPTED: &str = "\
That was not accepted.
Base premium range: 1% to 5%
Enter the lowest and the highest base premium, like 1 to 5.

0. Go back";

const ADA_S_PROMPT_FROM_4_TO_10: &str =
    "Enter the base premium as a number from 4 to 10, like 4.\n\n0. Go back";
const ADA_S_PROMPT_FROM_1_5_TO_5: &str =
    "Enter the base premium as a number from 1.5 to 5, like 3.\n\n0. Go back";
const ADD_S_PROMPT_FROM_4_TO_10: &str =
    "4/8 Enter the base premium as a number from 4 to 10, like 4.\n\n0. Go back";

const INTRODUCTION_MENU: &str = "\
5/8 Did anyone refer North?

1. Yes
2. No
0. Go back";

const CONFIRM_AT_10_PERCENT: &str = "\
8/8 Confirm this friend.
Signal number: +910000000001
Display name: Ada
Nickname: North
Base premium: 10%
No introduction
Default trade amount: Rs. 10,000
Custody mode: custody

1. Confirm
0. Go back";

const TO_THE_PROMPT: &str = "menu 6 6";
const TO_ADA_S_BASE_PREMIUM_PROMPT: &str = "menu 4 2 1 4";
const TO_ADD_S_NICKNAME_PROMPT: &str = "menu 4 1 +910000000001 Ada";

fn ada() -> NewP1 {
    NewP1 {
        signal_number: ADA.parse().unwrap(),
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
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
        ..ada()
    }
}

fn ada_at(base_premium: &str) -> NewP1 {
    NewP1 {
        base_premium: base_premium.parse().unwrap(),
        ..ada()
    }
}

fn range(lowest: &str, highest: &str) -> Result<BasePremiumRange, NotABasePremiumRange> {
    BasePremiumRange::new(lowest.parse().unwrap(), highest.parse().unwrap())
}

fn confirms(bb: &mut Bb, lowest: &str, highest: &str) {
    bb.set_base_premium_range(range(lowest, highest).unwrap(), Time(0))
        .unwrap();
}

fn in_force(bb: &Bb) -> (String, String) {
    let range = bb.base_premium_range().unwrap();
    (range.lowest().to_string(), range.highest().to_string())
}

fn percents(lowest: &str, highest: &str) -> (String, String) {
    (lowest.to_owned(), highest.to_owned())
}

/// A desk where P2 set the range from `lowest` to `highest`.
fn desk_with(lowest: &str, highest: &str) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    confirms(&mut bb, lowest, highest);
    (folder, bb)
}

/// Ada at 3% and Bea at 5%, added before P2 set the range from `lowest` to `highest`.
fn with_ada_and_bea_and_then(lowest: &str, highest: &str) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    for p1 in [ada(), bea()] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    answer_sends(&mut bb);
    confirms(&mut bb, lowest, highest);
    (folder, bb)
}

fn set_premium(bb: &mut Bb, number: &str, premium: &str) -> Option<P1Id> {
    let number = number.parse().unwrap();
    bb.set_base_premium(&number, premium.parse().unwrap())
        .unwrap()
}

fn premiums(bb: &Bb) -> Vec<String> {
    let p1s = bb.p1s().unwrap().into_iter();
    p1s.map(|(_, p1)| p1.base_premium.get().to_string())
        .collect()
}

fn send(bb: &mut Bb, text: &str) -> String {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop().expect("a reply")
}

/// The reply to the last of `messages`.
fn send_all(bb: &mut Bb, messages: &str) -> String {
    let replies = messages.split(' ').map(|text| send(bb, text));
    replies.last().expect("a message")
}

/// The reply to `text` on Desk's prompt with the range P2 has not set, and the range after it.
fn at_the_prompt(text: &str) -> (String, (String, String)) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send_all(&mut bb, TO_THE_PROMPT);
    let reply = send(&mut bb, text);
    (reply, in_force(&bb))
}

fn takes(rows: [(u32, u32); 5]) -> Vec<(u32, u32)> {
    let folder = Folder::fresh();
    drop(open(&folder));
    let mut file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let mut takes = |row: &(u32, u32)| {
        let transaction = file.transaction().unwrap();
        let insert = "INSERT INTO base_premium_range (id, lowest, highest) VALUES (1, ?1, ?2)";
        let taken = transaction.execute(insert, *row).is_ok();
        transaction.rollback().unwrap();
        taken
    };
    rows.into_iter().filter(|row| takes(row)).collect()
}

#[test]
fn before_any_confirm_the_base_premium_range_is_1_through_5_percent() {
    let folder = Folder::fresh();
    assert_eq!(in_force(&open(&folder)), percents("1%", "5%"));
}

#[test]
fn confirming_2_and_8_percent_records_that_range_also_after_a_restart() {
    let (folder, bb) = desk_with("2%", "8%");
    let set = in_force(&bb);
    drop(bb);
    assert_eq!(
        (set, in_force(&open(&folder))),
        (percents("2%", "8%"), percents("2%", "8%"))
    );
}

#[test]
fn confirming_the_widest_range_or_equal_ends_records_it() {
    let recorded = [("1%", "20%"), ("3%", "3%")].map(|(lowest, highest)| {
        let (_folder, bb) = desk_with(lowest, highest);
        in_force(&bb)
    });
    assert_eq!(recorded, [percents("1%", "20%"), percents("3%", "3%")]);
}

#[test]
fn an_end_outside_1_through_20_percent_or_a_lowest_above_the_highest_is_no_base_premium_range() {
    let refused = [("0.99%", "5%"), ("1%", "20.01%"), ("5%", "4.99%")]
        .map(|(lowest, highest)| range(lowest, highest));
    assert_eq!(
        refused,
        [
            Err(NotABasePremiumRange::OutsideTheLimits),
            Err(NotABasePremiumRange::OutsideTheLimits),
            Err(NotABasePremiumRange::LowestAboveHighest)
        ]
    );
}

#[test]
fn with_an_open_sale_on_the_worked_lot_confirming_2_and_8_percent_records_that_range() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.add_p1(wren()).unwrap().unwrap();
    bb.record_lot(worked_lot(), Time(0)).unwrap().unwrap();
    let spot = FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap();
    let opened = bb.open_sale(
        &WREN.parse().unwrap(),
        Request::Fiat(46_480.into()),
        Some(
            "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"
                .parse()
                .unwrap(),
        ),
        Time(0),
        &FixedSpot::new(Some(spot)),
    );
    let opened = opened.unwrap();
    assert!(matches!(opened, Some(SaleOutcome::Opened { .. })));

    confirms(&mut bb, "2%", "8%");

    assert_eq!(in_force(&bb), percents("2%", "8%"));
}

#[test]
fn a_base_premium_outside_a_new_range_stays_until_p2_changes_it_to_one_inside() {
    let (_folder, mut bb) = with_ada_and_bea_and_then("2%", "4%");
    let kept = premiums(&bb);
    let to_5_percent = set_premium(&mut bb, ADA, "5%");
    let to_4_percent = set_premium(&mut bb, BEA, "4%");
    assert_eq!(
        (kept, to_5_percent, to_4_percent, premiums(&bb)),
        (
            vec!["3%".to_owned(), "5%".to_owned()],
            None,
            Some(P1Id(2)),
            vec!["3%".to_owned(), "4%".to_owned()]
        )
    );
}

#[test]
fn with_the_range_6_through_20_percent_5_percent_adds_no_p1_and_20_percent_adds_one() {
    let (_folder, mut bb) = desk_with("6%", "20%");
    let at_5_percent = bb.add_p1(ada_at("5%")).unwrap();
    let at_20_percent = bb.add_p1(ada_at("20%")).unwrap();
    assert_eq!(
        (at_5_percent, at_20_percent, premiums(&bb)),
        (None, Some(P1Id(1)), vec!["20%".to_owned()])
    );
}

#[test]
fn the_database_file_takes_a_range_inside_the_limits_in_order_and_refuses_any_other() {
    let rows = [(100, 2000), (500, 500), (99, 500), (100, 2001), (500, 499)];
    assert_eq!(takes(rows), [(100, 2000), (500, 500)]);
}

#[test]
fn with_the_range_set_the_database_file_refuses_a_second_row() {
    let (folder, bb) = desk_with("2%", "8%");
    drop(bb);
    let file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let taken: Vec<_> = [1, 2]
        .into_iter()
        .filter(|id| {
            let insert =
                "INSERT INTO base_premium_range (id, lowest, highest) VALUES (?1, 100, 500)";
            file.execute(insert, (id,)).is_ok()
        })
        .collect();
    assert_eq!(taken, [0; 0]);
}

#[test]
fn desk_6_prompts_with_the_range_in_force_and_0_there_shows_desk() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    let prompt = send_all(&mut bb, TO_THE_PROMPT);
    let back = send(&mut bb, "0");
    assert_eq!((prompt, back), (PROMPT.to_owned(), DESK.to_owned()));
}

#[test]
fn p2_sets_the_range_from_desk_with_to_or_a_hyphen_any_spaces_and_to_in_any_case() {
    let set = ["2 to 8", "2-8", "2 - 8", "2to8", "2  TO  8"].map(at_the_prompt);
    let each = (SET.to_owned(), percents("2%", "8%"));
    assert_eq!(set, [(); 5].map(|()| each.clone()));
}

#[test]
fn after_p2_sets_2_to_8_desk_6_prompts_with_that_range() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send_all(&mut bb, TO_THE_PROMPT);
    send(&mut bb, "2 to 8");
    let prompt = PROMPT.replace("1% to 5%", "2% to 8%");
    assert_eq!(send(&mut bb, "6"), prompt);
}

#[test]
fn p2_sets_1_5_to_5_from_desk() {
    assert_eq!(
        at_the_prompt("1.5 to 5"),
        (SET.to_owned(), percents("1.5%", "5%"))
    );
}

#[test]
fn a_restart_on_desk_s_prompt_then_2_to_8_sets_that_range() {
    let folder = Folder::fresh();
    send_all(&mut open(&folder), TO_THE_PROMPT);
    let mut bb = open(&folder);
    let reply = send(&mut bb, "2 to 8");
    assert_eq!(
        (reply, in_force(&bb)),
        (SET.to_owned(), percents("2%", "8%"))
    );
}

#[test]
fn desk_s_prompt_repeats_on_a_number_outside_1_through_20_and_says_the_limits() {
    let replies = ["0.5 to 5", "1 to 21", "21 to 1"].map(at_the_prompt);
    let each = (OUTSIDE_THE_LIMITS.to_owned(), percents("1%", "5%"));
    assert_eq!(replies, [(); 3].map(|()| each.clone()));
}

#[test]
fn desk_s_prompt_repeats_on_a_range_out_of_order_and_on_any_other_text() {
    let replies = ["5 to 1", "1% to 5%", "5", "1 to", "1 to 3 to 5", "abc"].map(at_the_prompt);
    let each = (NOT_ACCEPTED.to_owned(), percents("1%", "5%"));
    assert_eq!(replies, [(); 6].map(|()| each.clone()));
}

#[test]
fn with_the_range_4_to_10_ada_s_prompt_names_it_and_takes_10_and_not_3_or_10_5() {
    let (_folder, mut bb) = with_ada_and_bea_and_then("4%", "10%");
    let prompt = send_all(&mut bb, TO_ADA_S_BASE_PREMIUM_PROMPT);
    let rejected = ["3", "10.5"].map(|text| send(&mut bb, text));
    let kept = premiums(&bb);
    send(&mut bb, "10");
    let not_accepted = format!("That was not accepted.\n{ADA_S_PROMPT_FROM_4_TO_10}");
    assert_eq!(
        (prompt, rejected, kept, premiums(&bb)),
        (
            ADA_S_PROMPT_FROM_4_TO_10.to_owned(),
            [not_accepted.clone(), not_accepted],
            vec!["3%".to_owned(), "5%".to_owned()],
            vec!["10%".to_owned(), "5%".to_owned()]
        )
    );
}

#[test]
fn with_the_range_1_5_to_5_ada_s_prompt_gives_3_as_its_example() {
    let (_folder, mut bb) = with_ada_and_bea_and_then("1.5%", "5%");
    let prompt = send_all(&mut bb, TO_ADA_S_BASE_PREMIUM_PROMPT);
    assert_eq!(prompt, ADA_S_PROMPT_FROM_1_5_TO_5);
}

#[test]
fn with_the_range_4_to_10_add_s_prompt_names_it_and_takes_10_and_not_3() {
    let (_folder, mut bb) = desk_with("4%", "10%");
    send_all(&mut bb, TO_ADD_S_NICKNAME_PROMPT);
    let replies = ["North", "3", "10"].map(|text| send(&mut bb, text));
    assert_eq!(
        replies,
        [
            ADD_S_PROMPT_FROM_4_TO_10.to_owned(),
            format!("That was not accepted.\n{ADD_S_PROMPT_FROM_4_TO_10}"),
            INTRODUCTION_MENU.to_owned()
        ]
    );
}

#[test]
fn a_restart_on_add_s_introduction_menu_keeps_a_base_premium_of_10_percent() {
    let (folder, mut bb) = desk_with("4%", "10%");
    send_all(&mut bb, TO_ADD_S_NICKNAME_PROMPT);
    send_all(&mut bb, "North 10");
    drop(bb);
    assert_eq!(
        send_all(&mut open(&folder), "2 10000 1"),
        CONFIRM_AT_10_PERCENT
    );
}
