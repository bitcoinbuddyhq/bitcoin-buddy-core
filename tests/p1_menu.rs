mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::Answer;
use bitcoin_buddy::application::{Due, Bb};
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::{Message, Sender};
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

const TO_BE_IMPLEMENTED_ON_MORE: &str = "\
To be implemented.
1. Sell
2. Refer a friend
0. Go back";

const BACK_REPLY: &str = "\
Thanks for securing generational wealth.
trade or buy opens the menu";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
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
        &NoSpot,
    )
    .unwrap();
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    receive(bb, text);
    answer_sends(bb).pop()
}

#[test]
fn wake_words_show_the_p1_main_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    assert_eq!(send(&mut bb, "trade").as_deref(), Some(MAIN_MENU));
    assert_eq!(send(&mut bb, "buy").as_deref(), Some(MAIN_MENU));
    assert_eq!(send(&mut bb, "TRADE").as_deref(), Some(MAIN_MENU));
}

#[test]
fn text_with_no_screen_gets_no_reply() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    assert_eq!(send(&mut bb, "hello"), None);
}

#[test]
fn back_on_the_p1_main_menu_returns_to_chat() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    assert_eq!(send(&mut bb, "0").as_deref(), Some(BACK_REPLY));
    assert_eq!(send(&mut bb, "hello"), None);
}

#[test]
fn main_menu_more_shows_sell_and_refer() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    assert_eq!(send(&mut bb, "5").as_deref(), Some(MORE_MENU));
}

#[test]
fn back_on_more_shows_the_p1_main_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    send(&mut bb, "5");
    let replies = [send(&mut bb, "0"), send(&mut bb, "1")];
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(MAIN_MENU), Some(TO_BE_IMPLEMENTED_ON_MAIN)]
    );
}

#[test]
fn main_menu_rows_before_their_code_items_answer_to_be_implemented() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    let replies = ["1", "3", "4"].map(|digit| send(&mut bb, digit));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(TO_BE_IMPLEMENTED_ON_MAIN); 3]
    );
}

#[test]
fn more_sell_answers_to_be_implemented() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    send(&mut bb, "5");
    assert_eq!(
        send(&mut bb, "1").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn more_refer_a_friend_answers_to_be_implemented() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    send(&mut bb, "5");
    assert_eq!(
        send(&mut bb, "2").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn wake_words_ignore_spaces_and_line_breaks_around_them() {
    let replies =
        [" trade", "trade ", "trade\n"].map(|text| send(&mut open(&Folder::fresh()), text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(MAIN_MENU); 3]
    );
}

#[test]
fn a_digit_with_spaces_around_it_answers_like_the_digit() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    send(&mut bb, "trade");
    let replies = [" 1", "1 "].map(|text| send(&mut bb, text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(TO_BE_IMPLEMENTED_ON_MAIN); 2]
    );
}

#[test]
fn a_digit_not_on_more_repeats_more() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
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
    let folder = Folder::fresh();
    let mut bb = open(&folder);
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
