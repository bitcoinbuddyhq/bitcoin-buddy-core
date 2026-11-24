use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(super) struct Menu {
    screens: BTreeMap<String, Screen>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Main,
    More,
}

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

impl Menu {
    #[must_use]
    pub(super) const fn new() -> Self {
        Self {
            screens: BTreeMap::new(),
        }
    }
}

#[must_use]
pub(super) fn dispatch(menu: &mut Menu, sender: &str, text: &str) -> Option<&'static str> {
    show_menu(menu, sender, text).or_else(|| route_reply(menu, sender, text))
}

#[must_use]
fn show_menu(menu: &mut Menu, sender: &str, text: &str) -> Option<&'static str> {
    is_wake(text).then(|| {
        menu.screens.insert(sender.to_owned(), Screen::Main);
        MAIN_MENU
    })
}

#[must_use]
fn route_reply(menu: &mut Menu, sender: &str, text: &str) -> Option<&'static str> {
    match (menu.screens.get(sender).copied(), text) {
        (Some(Screen::Main), "0") => {
            menu.screens.remove(sender);
            Some(BACK_REPLY)
        }
        (Some(Screen::Main), "1" | "2" | "3" | "4") => Some(TO_BE_IMPLEMENTED_ON_MAIN),
        (Some(Screen::Main), "5") => {
            menu.screens.insert(sender.to_owned(), Screen::More);
            Some(MORE_MENU)
        }
        (Some(Screen::More), "0") => {
            menu.screens.insert(sender.to_owned(), Screen::Main);
            Some(MAIN_MENU)
        }
        (Some(Screen::More), "1" | "2") => Some(TO_BE_IMPLEMENTED_ON_MORE),
        (Some(Screen::More), "3" | "4" | "5" | "6" | "7" | "8" | "9") => Some(MORE_MENU),
        (Some(Screen::Main | Screen::More) | None, _) => None,
    }
}

fn is_wake(text: &str) -> bool {
    text.eq_ignore_ascii_case("trade") || text.eq_ignore_ascii_case("buy")
}
