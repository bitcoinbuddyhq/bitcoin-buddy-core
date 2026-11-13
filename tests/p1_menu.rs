use bitcoin_buddy::application::Bb;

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
2. Refer a friend";

const LATER_ON_MORE: &str = "\
later
1. Sell
2. Refer a friend";

const BACK_REPLY: &str = "trade or buy opens the menu";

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
fn more_sell_answers_later() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let _ = bb.receive(SENDER, "5");
    assert_eq!(bb.receive(SENDER, "1").reply(), Some(LATER_ON_MORE));
}

#[test]
fn more_refer_a_friend_answers_later() {
    let mut bb = Bb::new();
    let _ = bb.receive(SENDER, "trade");
    let _ = bb.receive(SENDER, "5");
    assert_eq!(bb.receive(SENDER, "2").reply(), Some(LATER_ON_MORE));
}
