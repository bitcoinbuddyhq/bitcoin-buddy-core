use bitcoin_buddy::application::menu::{Menu, dispatch, later_row, route_reply, show_menu};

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
    let mut menu = Menu::new();
    assert_eq!(show_menu(&mut menu, SENDER, "trade"), Some(MAIN_MENU));
    assert_eq!(show_menu(&mut menu, SENDER, "buy"), Some(MAIN_MENU));
    assert_eq!(show_menu(&mut menu, SENDER, "TRADE"), Some(MAIN_MENU));
}

#[test]
fn text_with_no_screen_gets_no_reply() {
    let mut menu = Menu::new();
    assert_eq!(show_menu(&mut menu, SENDER, "hello"), None);
}

#[test]
fn back_on_the_p1_main_menu_returns_to_chat() {
    let mut menu = Menu::new();
    let _ = show_menu(&mut menu, SENDER, "trade");
    assert_eq!(route_reply(&mut menu, SENDER, "0"), Some(BACK_REPLY));
    assert_eq!(show_menu(&mut menu, SENDER, "hello"), None);
}

#[test]
fn main_menu_more_shows_sell_and_refer() {
    let mut menu = Menu::new();
    let _ = show_menu(&mut menu, SENDER, "trade");
    assert_eq!(route_reply(&mut menu, SENDER, "5"), Some(MORE_MENU));
}

#[test]
fn more_sell_answers_later() {
    let mut menu = Menu::new();
    let _ = show_menu(&mut menu, SENDER, "trade");
    let _ = route_reply(&mut menu, SENDER, "5");
    assert_eq!(later_row(&mut menu, SENDER, "1"), Some(LATER_ON_MORE));
}

#[test]
fn more_refer_a_friend_answers_later() {
    let mut menu = Menu::new();
    let _ = show_menu(&mut menu, SENDER, "trade");
    let _ = route_reply(&mut menu, SENDER, "5");
    assert_eq!(later_row(&mut menu, SENDER, "2"), Some(LATER_ON_MORE));
}

#[test]
fn dispatch_tries_the_wake_word_then_the_route_then_the_later_row() {
    let mut menu = Menu::new();
    assert_eq!(dispatch(&mut menu, SENDER, "trade"), Some(MAIN_MENU));
    assert_eq!(dispatch(&mut menu, SENDER, "5"), Some(MORE_MENU));
    assert_eq!(dispatch(&mut menu, SENDER, "1"), Some(LATER_ON_MORE));
}
