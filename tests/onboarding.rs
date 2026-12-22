mod sends;
mod support;

use bitcoin_buddy::adapters::signal_cli::{Answer, Reason};
use bitcoin_buddy::application::{Bb, Due};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use sends::answer_sends;
use support::Folder;

const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";

const ADA_S_FIRST_STEP: &str = "\
Ada, welcome to bitcoin.
Governments would rather you didn't hold it. Five things before your first buy.

1/5 Buy the same amount every month (a SIP). Don't time the market: buying low to sell high usually ends the other way round.
Reply: SIP";

const SECOND_STEP: &str = "\
2/5 Bitcoin can fall 70% or more and stay below your buy price for years. Put in only money you won't need for four years. Nobody can promise returns, me included.
Reply: 4 years";

const THIRD_STEP: &str = "\
3/5 Bitcoin, not crypto. Other coins are gambling. Retiring early is a long-term hope, not a promise.
Reply: Bitcoin only";

const FOURTH_STEP: &str = "\
4/5 Talk about bitcoin only on Signal. Look it up over a VPN or Tor.
Reply: Signal only";

const CUSTODY_FIFTH_STEP: &str = "\
5/5 I hold your bitcoin until you ask for it.
Reply: You hold it";

const SELF_CUSTODY_FIFTH_STEP: &str = "\
5/5 You hold your bitcoin. Lose the key, lose the bitcoin.
Reply: I hold it";

const FINISHED: &str =
    "You're set. trade or buy opens the menu. Anything else stays a chat with me.";

const MAIN_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const BUY: &str = "\
1. Rs. 2,500
2. Rs. 5,000
3. Rs. 10,000
4. Rs. 25,000
5. Other amount
0. Go back";

const BUY_BEFORE_ONBOARDING: &str = "\
Type start to begin your bitcoin journey.

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const TO_ADA_S_SECOND_STEP: [&str; 2] = ["start", "sip"];
const TO_THE_FOURTH_STEP: [&str; 4] = ["start", "sip", "4 years", "Bitcoin only"];
const THROUGH_ADA_S_ONBOARDING: [&str; 6] = [
    "start",
    "sip",
    "4 years",
    "Bitcoin only",
    "Signal only",
    "You hold it",
];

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
        introduction: None,
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

/// A new database with `p1` added and its welcome sent.
fn added(p1: NewP1) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.add_p1(p1).unwrap().unwrap();
    answer_sends(&mut bb);
    (folder, bb)
}

/// The price oracle at spot 8,000,000 per bitcoin.
fn at_8000000() -> FixedSpot {
    FixedSpot::new(Some(FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap()))
}

fn receive(bb: &mut Bb, from: &str, text: &str) {
    bb.receive(
        &Message {
            sender: Sender::Other(from.parse().unwrap()),
            text: Some(text.to_owned()),
            files: vec![],
        },
        &FakeClock::new(Time(0)),
        &at_8000000(),
    )
    .unwrap();
}

fn send(bb: &mut Bb, from: &str, text: &str) -> Option<String> {
    receive(bb, from, text);
    answer_sends(bb).pop()
}

/// signal-cli rejects the next queued send, with a rejection BB does not keep.
fn reject_the_next_send(bb: &mut Bb) {
    let Due::Send(send) = bb.due(Time(0)).unwrap() else {
        panic!("a send is queued");
    };
    let rejected = Answer::Rejected {
        code: -1,
        message: "Failed to send message".to_owned(),
        reason: Reason::Other,
    };
    bb.answered(send, &rejected, Time(0)).unwrap();
}

fn walk(bb: &mut Bb, from: &str, texts: &[&str]) {
    for text in texts {
        send(bb, from, text);
    }
}

fn replies(bb: &mut Bb, from: &str, texts: &[&str]) -> Vec<Option<String>> {
    texts.iter().map(|text| send(bb, from, text)).collect()
}

#[test]
fn start_in_capitals_shows_ada_the_first_onboarding_step() {
    let (_folder, mut bb) = added(ada());
    assert_eq!(
        send(&mut bb, ADA, "START").as_deref(),
        Some(ADA_S_FIRST_STEP)
    );
}

#[test]
fn ok_and_0_on_an_onboarding_step_get_no_reply_and_the_step_stays() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &["START"]);
    assert_eq!(
        replies(&mut bb, ADA, &["ok", "0", "sip"]),
        [None, None, Some(SECOND_STEP.to_owned())]
    );
}

#[test]
fn sip_with_a_space_before_it_shows_the_second_onboarding_step() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &["START"]);
    assert_eq!(send(&mut bb, ADA, " sip").as_deref(), Some(SECOND_STEP));
}

#[test]
fn an_earlier_step_s_reply_gets_no_reply_and_the_second_step_stays() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &TO_ADA_S_SECOND_STEP);
    assert_eq!(
        replies(&mut bb, ADA, &["SIP", "4 years"]),
        [None, Some(THIRD_STEP.to_owned())]
    );
}

#[test]
fn trade_on_an_onboarding_step_shows_the_p1_main_menu() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &TO_ADA_S_SECOND_STEP);
    assert_eq!(send(&mut bb, ADA, "trade").as_deref(), Some(MAIN_MENU));
}

#[test]
fn buy_before_onboarding_is_finished_replies_type_start_and_shows_the_p1_main_menu() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &TO_ADA_S_SECOND_STEP);
    walk(&mut bb, ADA, &["trade"]);
    assert_eq!(
        send(&mut bb, ADA, "1").as_deref(),
        Some(BUY_BEFORE_ONBOARDING)
    );
}

#[test]
fn start_on_the_p1_main_menu_shows_the_second_step_again() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &TO_ADA_S_SECOND_STEP);
    walk(&mut bb, ADA, &["trade", "1"]);
    assert_eq!(send(&mut bb, ADA, "start").as_deref(), Some(SECOND_STEP));
}

#[test]
fn each_reply_shows_the_next_step_through_the_custody_fifth_step() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &TO_ADA_S_SECOND_STEP);
    assert_eq!(
        replies(&mut bb, ADA, &["4 years", "Bitcoin only", "Signal only"]),
        [
            Some(THIRD_STEP.to_owned()),
            Some(FOURTH_STEP.to_owned()),
            Some(CUSTODY_FIFTH_STEP.to_owned())
        ]
    );
}

#[test]
fn on_the_custody_fifth_step_i_hold_it_gets_no_reply_and_you_hold_it_finishes_onboarding() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &THROUGH_ADA_S_ONBOARDING[..5]);
    assert_eq!(
        replies(&mut bb, ADA, &["I hold it", "You hold it"]),
        [None, Some(FINISHED.to_owned())]
    );
}

#[test]
fn after_onboarding_start_gets_no_reply() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &THROUGH_ADA_S_ONBOARDING);
    assert_eq!(send(&mut bb, ADA, "start"), None);
}

#[test]
fn after_onboarding_buy_on_the_p1_main_menu_shows_buy() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &THROUGH_ADA_S_ONBOARDING);
    assert_eq!(
        replies(&mut bb, ADA, &["trade", "1"]),
        [Some(MAIN_MENU.to_owned()), Some(BUY.to_owned())]
    );
}

#[test]
fn signal_only_shows_bea_the_self_custody_fifth_step() {
    let (_folder, mut bb) = added(bea());
    walk(&mut bb, BEA, &TO_THE_FOURTH_STEP);
    assert_eq!(
        send(&mut bb, BEA, "Signal only").as_deref(),
        Some(SELF_CUSTODY_FIFTH_STEP)
    );
}

#[test]
fn i_hold_it_on_the_self_custody_fifth_step_finishes_onboarding() {
    let (_folder, mut bb) = added(bea());
    walk(&mut bb, BEA, &TO_THE_FOURTH_STEP);
    walk(&mut bb, BEA, &["Signal only"]);
    assert_eq!(send(&mut bb, BEA, "I hold it").as_deref(), Some(FINISHED));
}

#[test]
fn start_shows_the_second_step_again_after_signal_cli_rejects_it() {
    let (_folder, mut bb) = added(ada());
    walk(&mut bb, ADA, &["start"]);
    receive(&mut bb, ADA, "sip");
    reject_the_next_send(&mut bb);
    assert_eq!(send(&mut bb, ADA, "start").as_deref(), Some(SECOND_STEP));
}
