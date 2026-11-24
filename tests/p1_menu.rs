use bitcoin_buddy::application::{Bb, Outbox};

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

#[test]
fn wake_words_show_the_p1_main_menu() {
    let mut bb = Bb::new();
    assert_eq!(bb.receive(SENDER, "trade").reply(), Some(MAIN_MENU));
    assert_eq!(bb.receive(SENDER, "buy").reply(), Some(MAIN_MENU));
    assert_eq!(bb.receive(SENDER, "TRADE").reply(), Some(MAIN_MENU));
}

#[test]
fn text_with_no_screen_gets_no_reply() {
    let mut bb = Bb::new();
    assert_eq!(bb.receive(SENDER, "hello").reply(), None);
}

#[test]
fn back_on_the_p1_main_menu_returns_to_chat() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    assert_eq!(bb.receive(SENDER, "0").reply(), Some(BACK_REPLY));
    assert_eq!(bb.receive(SENDER, "hello").reply(), None);
}

#[test]
fn main_menu_more_shows_sell_and_refer() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    assert_eq!(bb.receive(SENDER, "5").reply(), Some(MORE_MENU));
}

#[test]
fn back_on_more_shows_the_p1_main_menu() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let _ = bb.receive(SENDER, "5");
    let outboxes = [bb.receive(SENDER, "0"), bb.receive(SENDER, "1")];
    assert_eq!(
        outboxes.each_ref().map(Outbox::reply),
        [Some(MAIN_MENU), Some(TO_BE_IMPLEMENTED_ON_MAIN)]
    );
}

#[test]
fn main_menu_rows_before_their_code_items_answer_to_be_implemented() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let outboxes = ["1", "2", "3", "4"].map(|digit| bb.receive(SENDER, digit));
    assert_eq!(
        outboxes.each_ref().map(Outbox::reply),
        [Some(TO_BE_IMPLEMENTED_ON_MAIN); 4]
    );
}

#[test]
fn more_sell_answers_to_be_implemented() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let _ = bb.receive(SENDER, "5");
    assert_eq!(
        bb.receive(SENDER, "1").reply(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn more_refer_a_friend_answers_to_be_implemented() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let _ = bb.receive(SENDER, "5");
    assert_eq!(
        bb.receive(SENDER, "2").reply(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn wake_words_ignore_spaces_and_line_breaks_around_them() {
    let outboxes = [" trade", "trade ", "trade\n"].map(|text| Bb::new().receive(SENDER, text));
    assert_eq!(outboxes.each_ref().map(Outbox::reply), [Some(MAIN_MENU); 3]);
}

#[test]
fn a_digit_with_spaces_around_it_answers_like_the_digit() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let outboxes = [" 1", "1 "].map(|text| bb.receive(SENDER, text));
    assert_eq!(
        outboxes.each_ref().map(Outbox::reply),
        [Some(TO_BE_IMPLEMENTED_ON_MAIN); 2]
    );
}

#[test]
fn a_digit_not_on_more_repeats_more() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let _ = bb.receive(SENDER, "5");
    assert_eq!(bb.receive(SENDER, "9").reply(), Some(MORE_MENU));
}
