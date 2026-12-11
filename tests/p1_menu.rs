mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::signal_cli::Answer;
use bitcoin_buddy::application::{Bb, Due};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::answer_sends;
use support::Folder;

const SENDER: &str = "+910000000001";

const MAIN_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const MORE_MENU: &str = "\
1. Sell
2. Refer a friend
0. Go back";

const TO_BE_IMPLEMENTED_ON_MAIN: &str = "\
To be implemented.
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

const TO_BE_IMPLEMENTED_ON_MORE: &str = "\
To be implemented.
1. Sell
2. Refer a friend
0. Go back";

const BACK_REPLY: &str = "\
Thanks for securing generational wealth.
trade or buy opens the menu";

fn ada_onboarded() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    let ada = NewP1 {
        signal_number: SENDER.parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    };
    add_onboarded(&mut bb, ada);
    (folder, bb)
}

/// The price oracle at spot 8,000,000 per bitcoin.
fn at_8000000() -> FixedSpot {
    FixedSpot::new(Some(FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap()))
}

fn receive(bb: &mut Bb, text: &str) {
    let sender = Sender::Other(SENDER.parse().unwrap());
    let text = Some(text.to_owned());
    bb.receive(
        &Message {
            sender,
            text,
            files: vec![],
        },
        Time(0),
        &at_8000000(),
    )
    .unwrap();
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    receive(bb, text);
    answer_sends(bb).pop()
}

#[test]
fn wake_words_show_the_p1_main_menu() {
    let (_folder, mut bb) = ada_onboarded();
    assert_eq!(send(&mut bb, "trade").as_deref(), Some(MAIN_MENU));
    assert_eq!(send(&mut bb, "buy").as_deref(), Some(MAIN_MENU));
    assert_eq!(send(&mut bb, "TRADE").as_deref(), Some(MAIN_MENU));
}

#[test]
fn text_with_no_screen_gets_no_reply() {
    let (_folder, mut bb) = ada_onboarded();
    assert_eq!(send(&mut bb, "hello"), None);
}

#[test]
fn back_on_the_p1_main_menu_returns_to_chat() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    assert_eq!(send(&mut bb, "0").as_deref(), Some(BACK_REPLY));
    assert_eq!(send(&mut bb, "hello"), None);
}

#[test]
fn main_menu_more_shows_sell_and_refer() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    assert_eq!(send(&mut bb, "5").as_deref(), Some(MORE_MENU));
}

#[test]
fn back_on_more_shows_the_p1_main_menu() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    send(&mut bb, "5");
    let replies = [send(&mut bb, "0"), send(&mut bb, "1")];
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(MAIN_MENU), Some(BUY)]
    );
}

#[test]
fn purchases_on_the_p1_main_menu_answers_to_be_implemented() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    assert_eq!(
        send(&mut bb, "3").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MAIN)
    );
}

#[test]
fn more_sell_answers_to_be_implemented() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    send(&mut bb, "5");
    assert_eq!(
        send(&mut bb, "1").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn more_refer_a_friend_answers_to_be_implemented() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    send(&mut bb, "5");
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn wake_words_ignore_spaces_and_line_breaks_around_them() {
    let replies = [" trade", "trade ", "trade\n"].map(|text| {
        let (_folder, mut bb) = ada_onboarded();
        send(&mut bb, text)
    });
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(MAIN_MENU); 3]
    );
}

#[test]
fn a_digit_with_spaces_around_it_answers_like_the_digit() {
    let replies = [" 1", "1 "].map(|text| {
        let (_folder, mut bb) = ada_onboarded();
        send(&mut bb, "trade");
        send(&mut bb, text)
    });
    assert_eq!(replies.each_ref().map(Option::as_deref), [Some(BUY); 2]);
}

#[test]
fn digit_9_on_the_p1_main_menu_repeats_it() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    assert_eq!(send(&mut bb, "9").as_deref(), Some(MAIN_MENU));
}

#[test]
fn a_digit_not_on_more_repeats_more() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    send(&mut bb, "5");
    assert_eq!(send(&mut bb, "9").as_deref(), Some(MORE_MENU));
}

fn answer_the_oldest_send(bb: &mut Bb) -> Option<String> {
    let Due::Send(send) = bb.due(Time(0)).unwrap() else {
        return None;
    };
    let body = send.body().to_owned();
    bb.answered(send, &Answer::Accepted, Time(0)).unwrap();
    Some(body)
}

#[test]
fn trade_on_more_before_signal_cli_answers_the_send_that_showed_more_sends_more_again() {
    let (_folder, mut bb) = ada_onboarded();
    send(&mut bb, "trade");
    for text in ["5", "1", "trade"] {
        receive(&mut bb, text);
    }

    let first = answer_the_oldest_send(&mut bb);
    receive(&mut bb, "0");
    let after_the_first = answer_sends(&mut bb);
    assert_eq!(
        (
            first.as_deref(),
            after_the_first,
            send(&mut bb, "0").as_deref()
        ),
        (Some(MORE_MENU), vec![MORE_MENU.to_owned()], Some(MAIN_MENU))
    );
}
