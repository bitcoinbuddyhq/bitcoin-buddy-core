use crate::domain::Sender;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum P1Screen {
    Main,
    More,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum P2Screen {
    Main,
}

#[derive(Debug)]
pub(super) struct Answer {
    pub(super) screen: Option<&'static str>,
    pub(super) reply: Option<&'static str>,
}

const P1_MAIN_MENU: &str = "\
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

const TO_BE_IMPLEMENTED_ON_P1_MAIN: &str = "\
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

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. P1s
5. Reports
6. Desk";

const TO_BE_IMPLEMENTED_ON_P2_MAIN: &str = "\
To be implemented.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. P1s
5. Reports
6. Desk";

impl P1Screen {
    const fn stored(self) -> &'static str {
        match self {
            Self::Main => "P1 main",
            Self::More => "More",
        }
    }

    fn from_stored(name: &str) -> Self {
        match name {
            "P1 main" => Self::Main,
            "More" => Self::More,
            _ => panic!("BB reads only the screens it wrote, and `{name}` is not a P1 screen"),
        }
    }
}

impl P2Screen {
    const fn stored(self) -> &'static str {
        match self {
            Self::Main => "P2 main",
        }
    }

    fn from_stored(name: &str) -> Self {
        match name {
            "P2 main" => Self::Main,
            _ => panic!("BB reads only the screens it wrote, and `{name}` is not a P2 screen"),
        }
    }
}

#[must_use]
pub(super) fn answer(sender: &Sender, stored: Option<&str>, text: &str) -> Answer {
    match sender {
        Sender::P2(_) => {
            let (screen, reply) = p2(stored.map(P2Screen::from_stored), text);
            Answer {
                screen: Some(screen.stored()),
                reply: Some(reply),
            }
        }
        Sender::Other(_) => {
            let (screen, reply) = p1(stored.map(P1Screen::from_stored), text);
            Answer {
                screen: screen.map(P1Screen::stored),
                reply,
            }
        }
    }
}

#[must_use]
fn p2(screen: Option<P2Screen>, text: &str) -> (P2Screen, &'static str) {
    match (screen, text) {
        (Some(P2Screen::Main), "1" | "2" | "3" | "4" | "5" | "6") => {
            (P2Screen::Main, TO_BE_IMPLEMENTED_ON_P2_MAIN)
        }
        (Some(P2Screen::Main) | None, _) => (P2Screen::Main, P2_MAIN_MENU),
    }
}

#[must_use]
fn p1(screen: Option<P1Screen>, text: &str) -> (Option<P1Screen>, Option<&'static str>) {
    if is_wake(text) {
        return (Some(P1Screen::Main), Some(P1_MAIN_MENU));
    }
    match (screen, text) {
        (Some(P1Screen::Main), "0") => (None, Some(BACK_REPLY)),
        (Some(P1Screen::Main), "1" | "2" | "3" | "4") => {
            (screen, Some(TO_BE_IMPLEMENTED_ON_P1_MAIN))
        }
        (Some(P1Screen::Main), "5") => (Some(P1Screen::More), Some(MORE_MENU)),
        (Some(P1Screen::More), "0") => (Some(P1Screen::Main), Some(P1_MAIN_MENU)),
        (Some(P1Screen::More), "1" | "2") => (screen, Some(TO_BE_IMPLEMENTED_ON_MORE)),
        (Some(P1Screen::More), "3" | "4" | "5" | "6" | "7" | "8" | "9") => {
            (screen, Some(MORE_MENU))
        }
        (Some(P1Screen::Main | P1Screen::More) | None, _) => (screen, None),
    }
}

fn is_wake(text: &str) -> bool {
    text.eq_ignore_ascii_case("trade") || text.eq_ignore_ascii_case("buy")
}
