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

const WELCOME: &str = "\
Welcome to Bitcoin Buddy.

Cypherpunks write code. You get to run it.

This desk lives on your phone and answers only to you. No company in the middle, no server in the cloud. Just your keys, your friends, and your word.

Three choices set it up.

1/3 Pick the desk currency. It cannot be changed later.

1. US dollars
2. Indian rupees";

const PICK: &str = "\
1/3 Pick the desk currency. It cannot be changed later.

1. US dollars
2. Indian rupees";

const DOLLARS_SET: &str = "\
Desk currency set to US dollars.
2/3 Enter the default minimum buy, like 50. You can change it later in Desk.";

const RUPEES_SET: &str = "\
Desk currency set to Indian rupees.
2/3 Enter the default minimum buy, like 2,500. You can change it later in Desk.";

const MINIMUM_BUY: &str =
    "2/3 Enter the default minimum buy, like 2,500. You can change it later in Desk.";

const MINIMUM_BUY_SET: &str = "\
Default minimum buy set.
3/3 Enter the lowest and the highest base premium you give a friend, like 1 to 5. You can change them later in Desk.

0. Go back";

const RANGE: &str = "\
3/3 Enter the lowest and the highest base premium you give a friend, like 1 to 5. You can change them later in Desk.

0. Go back";

const READY: &str = "\
Your desk is ready. Add a friend in Friends, and record a lot in Inventory.

1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const DOLLAR_MINIMUM_BUY_PROMPT: &str = "\
Enter the default minimum buy, like 50.

0. Go back";

const REMINDER: &str =
    "No backup sent. Set the backup key and the backup holder in Desk → Backups.";

const BELOW: &str = "That is below the lowest default minimum buy of Rs. 1,000.";
const ABOVE: &str = "That is above the maximum buy of Rs. 50,000.";
const LIMITS: &str = "Base premiums go from 1% to 20%.";
const NOT_ACCEPTED: &str = "That was not accepted.";

/// From a fresh desk to each step, on a rupee desk.
const TO_THE_PICK: &str = "hello";
const TO_THE_MINIMUM_BUY: &str = "hello 2";
const TO_THE_RANGE: &str = "hello 2 2500";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

/// 1 March at `hour`:`minute`.
fn at(hour: i64, minute: i64) -> Time {
    Time((hour * 60 + minute) * 60_000)
}

fn send_at(bb: &mut Bb, text: &str, now: Time) -> String {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(now), &NoSpot).unwrap();
    answer_sends(bb).pop().expect("a reply")
}

fn send(bb: &mut Bb, text: &str) -> String {
    send_at(bb, text, Time(0))
}

fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let bb = open(&folder);
    (folder, bb)
}

/// A fresh desk after P2 sent `messages`.
fn after(messages: &str) -> (Folder, Bb) {
    let (folder, mut bb) = fresh();
    for text in messages.split(' ') {
        send(&mut bb, text);
    }
    (folder, bb)
}

/// The default minimum buy, and the lowest and the highest base premium.
fn set(bb: &Bb) -> (u64, String, String) {
    let range = bb.base_premium_range().unwrap();
    (
        bb.default_minimum_buy().unwrap().get().get(),
        range.lowest().to_string(),
        range.highest().to_string(),
    )
}

fn values(minimum: u64, lowest: &str, highest: &str) -> (u64, String, String) {
    (minimum, lowest.to_owned(), highest.to_owned())
}

/// The bodies the backup-due command at `now` queues.
fn queued_at(bb: &mut Bb, now: Time) -> Vec<String> {
    bb.backup_due(now).unwrap();
    let sent = answer_sends_until(bb, None, now).into_iter();
    sent.map(|(_, _, body, _)| body).collect()
}

#[test]
fn the_first_message_on_a_fresh_desk_shows_the_welcome_and_picks_nothing() {
    let replies = ["hello", "menu", "1", "2"].map(|text| {
        let (_folder, mut bb) = fresh();
        (send(&mut bb, text), send(&mut bb, "hello"))
    });
    let each = (WELCOME.to_owned(), PICK.to_owned());
    assert_eq!(replies, [(); 4].map(|()| each.clone()));
}

#[test]
fn hello_9_0_and_menu_on_the_pick_each_repeat_only_the_pick() {
    let (_folder, mut bb) = after(TO_THE_PICK);
    let replies = ["hello", "9", "0", "menu"].map(|text| send(&mut bb, text));
    assert_eq!(replies, [PICK; 4]);
}

#[test]
fn one_on_the_pick_sets_us_dollars_and_asks_for_the_default_minimum_buy() {
    let (_folder, mut bb) = after(TO_THE_PICK);
    assert_eq!(send(&mut bb, "1"), DOLLARS_SET);
}

#[test]
fn two_on_the_pick_sets_indian_rupees_and_asks_for_the_default_minimum_buy() {
    let (_folder, mut bb) = after(TO_THE_PICK);
    assert_eq!(send(&mut bb, "2"), RUPEES_SET);
}

#[test]
fn a_default_minimum_buy_of_2500_is_set_and_asks_for_the_base_premium_range() {
    let (_folder, mut bb) = after(TO_THE_MINIMUM_BUY);
    let reply = send(&mut bb, "2500");
    assert_eq!(
        (reply, set(&bb)),
        (MINIMUM_BUY_SET.to_owned(), values(2_500, "1%", "5%"))
    );
}

#[test]
fn zero_on_the_base_premium_range_asks_for_the_default_minimum_buy_again() {
    let (_folder, mut bb) = after(TO_THE_RANGE);
    assert_eq!(send(&mut bb, "0"), MINIMUM_BUY);
}

#[test]
fn a_base_premium_range_of_2_to_8_is_set_and_shows_the_p2_main_menu() {
    let (_folder, mut bb) = after(TO_THE_RANGE);
    let reply = send(&mut bb, "2 to 8");
    assert_eq!(
        (reply, set(&bb)),
        (READY.to_owned(), values(2_500, "2%", "8%"))
    );
}

#[test]
fn after_the_last_choice_a_digit_is_a_row_of_the_p2_main_menu() {
    let (_folder, mut bb) = after(TO_THE_RANGE);
    let replies = ["2 to 8", "1"].map(|text| send(&mut bb, text));
    let no_sale = format!("There is no open sale.\n\n{P2_MAIN_MENU}");
    assert_eq!(replies, [READY.to_owned(), no_sale]);
}

#[test]
fn the_default_minimum_buy_step_rejects_a_value_as_desk_does() {
    let (_folder, mut bb) = after(TO_THE_MINIMUM_BUY);
    let replies = ["999", "0", "50001", "abc"].map(|text| send(&mut bb, text));
    let rejected = [BELOW, BELOW, ABOVE, NOT_ACCEPTED].map(|line| format!("{line}\n{MINIMUM_BUY}"));
    assert_eq!((replies, set(&bb)), (rejected, values(1_000, "1%", "5%")));
}

#[test]
fn the_base_premium_range_step_rejects_a_value_as_desk_does() {
    let (_folder, mut bb) = after(TO_THE_RANGE);
    let replies = ["0.5 to 5", "5 to 1", "abc"].map(|text| send(&mut bb, text));
    let rejected = [LIMITS, NOT_ACCEPTED, NOT_ACCEPTED].map(|line| format!("{line}\n{RANGE}"));
    assert_eq!((replies, set(&bb)), (rejected, values(2_500, "1%", "5%")));
}

#[test]
fn menu_on_the_default_minimum_buy_step_shows_the_p2_main_menu_and_sets_nothing() {
    let (_folder, mut bb) = after(TO_THE_PICK);
    let replies = ["2", "menu", "hello"].map(|text| send(&mut bb, text));
    let shown = [RUPEES_SET, P2_MAIN_MENU, P2_MAIN_MENU].map(str::to_owned);
    assert_eq!((replies, set(&bb)), (shown, values(1_000, "1%", "5%")));
}

#[test]
fn menu_on_the_base_premium_range_step_shows_the_p2_main_menu_and_keeps_the_2500() {
    let (_folder, mut bb) = after(TO_THE_RANGE);
    let replies = ["menu", "hello"].map(|text| send(&mut bb, text));
    assert_eq!(
        (replies, set(&bb)),
        (
            [P2_MAIN_MENU; 2].map(str::to_owned),
            values(2_500, "1%", "5%")
        )
    );
}

#[test]
fn a_restart_on_each_choice_keeps_it() {
    let replies = [
        (TO_THE_PICK, "1"),
        (TO_THE_MINIMUM_BUY, "2500"),
        (TO_THE_RANGE, "2 to 8"),
    ]
    .map(|(messages, text)| {
        let (folder, bb) = after(messages);
        drop(bb);
        send(&mut open(&folder), text)
    });
    assert_eq!(replies, [DOLLARS_SET, MINIMUM_BUY_SET, READY]);
}

#[test]
fn on_a_fresh_desk_1_on_the_pick_makes_no_backup_or_reminder_due() {
    let (_folder, mut bb) = after(TO_THE_PICK);
    send(&mut bb, "1");
    assert_eq!(queued_at(&mut bb, at(1, 0)), Vec::<String>::new());
}

#[test]
fn each_value_on_a_fresh_desk_makes_a_reminder_due_one_hour_later() {
    let (_folder, mut bb) = after(TO_THE_MINIMUM_BUY);
    send_at(&mut bb, "2500", at(10, 0));
    let after_the_minimum_buy = [at(10, 59), at(11, 0)].map(|now| queued_at(&mut bb, now));
    send_at(&mut bb, "2 to 8", at(12, 0));
    let after_the_range = [at(12, 59), at(13, 0)].map(|now| queued_at(&mut bb, now));
    let an_hour_later = [vec![], vec![REMINDER.to_owned()]];
    assert_eq!(
        (after_the_minimum_buy, after_the_range),
        (an_hour_later.clone(), an_hour_later)
    );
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
        (outcome, prompt.as_str()),
        (
            DeskCurrencyOutcome::AlreadyPicked,
            DOLLAR_MINIMUM_BUY_PROMPT
        )
    );
}
