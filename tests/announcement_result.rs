mod per_bitcoin;
mod rupee_desk;
mod support;
mod worked_lot;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::{Answer, Reason};
use bitcoin_buddy::application::{Bb, Due, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use per_bitcoin::per_bitcoin;
use rupee_desk::open;
use support::Folder;
use worked_lot::worked_lot;

const P2: &str = "+910000000000";
const NORTH: &str = "+910000000001";
const EAST: &str = "+910000000002";
const WEST: &str = "+910000000003";

const SENT_TO_2: &str = "Announcement sent to 2 friends.";
const SENT_TO_1: &str = "Announcement sent to 1 friend.";
const FAILED_FOR_WEST: &str = "\
Announcement sent to 1 friend.
1 failed:
West";

fn p1(signal_number: &str, nickname: &str) -> NewP1 {
    NewP1 {
        signal_number: signal_number.parse().unwrap(),
        display_name: nickname.to_owned(),
        nickname: nickname.to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

/// North, East, and West added, East deactivated, P2 on the P2 main menu, and every send answered.
fn with_east_deactivated() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    p2_sends(&mut bb, "menu");
    for (number, nickname) in [(NORTH, "North"), (EAST, "East"), (WEST, "West")] {
        bb.add_p1(p1(number, nickname)).unwrap().unwrap();
    }
    deactivate(&mut bb, EAST);
    accepts_each(&mut bb, Time(0));
    (folder, bb)
}

/// That, with `Desk note` announced at time 0.
fn with_desk_note_announced() -> (Folder, Bb) {
    let (folder, mut bb) = with_east_deactivated();
    bb.announce("Desk note", None, Time(0)).unwrap();
    (folder, bb)
}

fn p2_sends(bb: &mut Bb, text: &str) {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
}

fn deactivate(bb: &mut Bb, number: &str) {
    bb.deactivate_p1(&number.parse().unwrap()).unwrap().unwrap();
}

fn rejected(reason: Reason) -> Answer {
    Answer::Rejected {
        code: -1,
        message: "Failed to send message".to_owned(),
        reason,
    }
}

/// signal-cli answers each send due at `now` with `answer` to its recipient and its body. What P2
/// got.
fn answers(bb: &mut Bb, now: Time, answer: impl Fn(&str, &str) -> Answer) -> Vec<String> {
    let mut to_p2 = vec![];
    while let Due::Send(send) = bb.due(now).unwrap() {
        let (to, body) = (send.to().to_string(), send.body().to_owned());
        bb.answered(send, &answer(&to, &body), now).unwrap();
        if to == P2 {
            to_p2.push(body);
        }
    }
    to_p2
}

fn accepts_each(bb: &mut Bb, now: Time) -> Vec<String> {
    answers(bb, now, |_, _| Answer::Accepted)
}

/// signal-cli rejects each copy to one of `numbers` for `reason`, and accepts every other send.
fn rejects_to(bb: &mut Bb, now: Time, numbers: &[&str], reason: Reason) -> Vec<String> {
    answers(bb, now, |to, _| {
        if numbers.contains(&to) {
            rejected(reason)
        } else {
            Answer::Accepted
        }
    })
}

#[test]
fn p2_gets_the_result_once_signal_cli_accepts_the_last_copy_and_nothing_before() {
    let (_folder, mut bb) = with_desk_note_announced();
    let to_p2 = [0, 15_000].map(|at| accepts_each(&mut bb, Time(at)));
    assert_eq!(to_p2, [vec![], vec![SENT_TO_2.to_owned()]]);
}

#[test]
fn a_copy_signal_cli_rejects_is_named_as_failed() {
    let (_folder, mut bb) = with_desk_note_announced();
    accepts_each(&mut bb, Time(0));
    let to_p2 = rejects_to(&mut bb, Time(15_000), &[WEST], Reason::Other);
    assert_eq!(to_p2, [FAILED_FOR_WEST]);
}

#[test]
fn with_every_copy_rejected_the_result_names_each_friend_in_the_order_p2_added_them() {
    let (_folder, mut bb) = with_desk_note_announced();
    let to_p2 = [0, 15_000]
        .map(|at| rejects_to(&mut bb, Time(at), &[NORTH, WEST], Reason::Other))
        .concat();
    assert_eq!(
        to_p2,
        ["Announcement sent to 0 friends.\n2 failed:\nNorth\nWest"]
    );
}

#[test]
fn a_copy_that_failed_on_the_network_holds_the_result_until_signal_cli_accepts_it() {
    let (_folder, mut bb) = with_desk_note_announced();
    let failed = rejects_to(&mut bb, Time(0), &[NORTH], Reason::NetworkFailure);
    let to_p2 = [15_000, 60_000].map(|at| accepts_each(&mut bb, Time(at)));
    assert_eq!(
        (failed, to_p2),
        (vec![], [vec![], vec![SENT_TO_2.to_owned()]])
    );
}

#[test]
fn deactivating_the_p1_of_the_last_waiting_copy_gives_p2_the_result_without_that_p1() {
    let (_folder, mut bb) = with_desk_note_announced();
    accepts_each(&mut bb, Time(0));
    deactivate(&mut bb, WEST);
    assert_eq!(accepts_each(&mut bb, Time(0)), [SENT_TO_1]);
}

#[test]
fn signal_cli_s_answer_to_a_copy_whose_p1_was_deactivated_meanwhile_changes_no_result() {
    let (_folder, mut bb) = with_desk_note_announced();
    accepts_each(&mut bb, Time(0));
    let Due::Send(copy_to_west) = bb.due(Time(15_000)).unwrap() else {
        panic!("the copy to West is due");
    };
    deactivate(&mut bb, WEST);
    let result = accepts_each(&mut bb, Time(15_000));
    bb.answered(copy_to_west, &Answer::Accepted, Time(15_000))
        .unwrap();
    assert_eq!(
        (result, accepts_each(&mut bb, Time(15_000))),
        (vec![SENT_TO_1.to_owned()], vec![])
    );
}

#[test]
fn a_copy_signal_cli_accepts_after_its_p1_was_deactivated_is_not_counted_with_the_last_one() {
    let (_folder, mut bb) = with_desk_note_announced();
    let Due::Send(copy_to_north) = bb.due(Time(0)).unwrap() else {
        panic!("the copy to North is due");
    };
    deactivate(&mut bb, NORTH);
    bb.answered(copy_to_north, &Answer::Accepted, Time(0))
        .unwrap();
    let to_p2 = [0, 15_000].map(|at| accepts_each(&mut bb, Time(at)));
    assert_eq!(to_p2, [vec![], vec![SENT_TO_1.to_owned()]]);
}

#[test]
fn with_every_copy_s_p1_deactivated_the_result_is_0_friends() {
    let (_folder, mut bb) = with_desk_note_announced();
    rejects_to(&mut bb, Time(0), &[NORTH], Reason::NetworkFailure);
    deactivate(&mut bb, NORTH);
    deactivate(&mut bb, WEST);
    assert_eq!(
        accepts_each(&mut bb, Time(0)),
        ["Announcement sent to 0 friends."]
    );
}

#[test]
fn two_announcements_at_once_each_get_their_own_result() {
    let (_folder, mut bb) = with_desk_note_announced();
    bb.announce("Rate note", None, Time(0)).unwrap();
    let to_p2 = [0, 15_000].map(|at| {
        answers(&mut bb, Time(at), |to, body| match (to, body) {
            (WEST, "Rate note") => rejected(Reason::Other),
            _ => Answer::Accepted,
        })
    });
    assert_eq!(to_p2.concat(), [SENT_TO_2, FAILED_FOR_WEST]);
}

#[test]
fn when_bb_stops_before_each_answer_and_after_the_last_p2_gets_the_result_once() {
    let (folder, bb) = with_desk_note_announced();
    drop(bb);
    for at in [0, 15_000] {
        let unanswered = open(&folder).due(Time(at)).unwrap();
        assert!(matches!(unanswered, Due::Send(_)));
        let mut bb = open(&folder);
        let Due::Send(copy) = bb.due(Time(at)).unwrap() else {
            panic!("the copy is due again");
        };
        bb.answered(copy, &Answer::Accepted, Time(at)).unwrap();
    }
    let to_p2 = [(); 2].map(|()| accepts_each(&mut open(&folder), Time(15_000)));
    assert_eq!(to_p2, [vec![SENT_TO_2.to_owned()], vec![]]);
}

#[test]
fn before_signal_cli_answers_the_result_p2_s_4_on_the_p2_main_menu_shows_friends() {
    let (_folder, mut bb) = with_desk_note_announced();
    accepts_each(&mut bb, Time(0));
    let Due::Send(copy) = bb.due(Time(15_000)).unwrap() else {
        panic!("the copy to West is due");
    };
    bb.answered(copy, &Answer::Accepted, Time(15_000)).unwrap();
    p2_sends(&mut bb, "4");
    let to_p2 = accepts_each(&mut bb, Time(15_000));
    let friends = "Total friends: 2\n\n1. Add\n2. Open a friend\n3. Announce\n0. Go back";
    assert_eq!(to_p2, [SENT_TO_2, friends]);
}

#[test]
fn cancelling_a_sale_whose_pay_screen_the_announcement_matches_leaves_that_copy_to_go() {
    let (_folder, mut bb) = with_east_deactivated();
    bb.record_lot(worked_lot(), Time(0)).unwrap().unwrap();
    let west = WEST.parse().unwrap();
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let request = Request::Fiat(10_000.into());
    let opened = bb.open_sale(&west, request, None, Time(0), &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("West's sale opens");
    };
    let pay_screen = "Pay Rs. 10,000 to p2-lot@fixture.\n\n1. I've paid\n2. Cancel";
    bb.announce(pay_screen, None, Time(0)).unwrap();
    bb.cancel_sale(sale, Time(0)).unwrap().unwrap();
    let to_p2 = [0, 15_000].map(|at| accepts_each(&mut bb, Time(at)));
    assert_eq!(to_p2.concat(), [SENT_TO_2]);
}
