mod friends;
mod inventory;

use crate::adapters::sqlite::{Error, Write};
use crate::domain::{File, Message, Sender};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum P1Screen {
    Main,
    More,
}

#[derive(Debug)]
enum P2Screen {
    Main,
    Inventory(inventory::Screen),
    Friends(friends::Screen),
}

#[derive(Debug)]
pub(super) struct Answer {
    pub(super) screen: Option<String>,
    pub(super) reply: Option<String>,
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
4. Friends
5. Reports
6. Desk";

fn to_be_implemented(menu: &str) -> String {
    format!("To be implemented.\n{menu}")
}

/// The line above a prompt that repeats on a value it rejects and gives no reason of its own. A
/// menu repeats with no such line.
const NOT_ACCEPTED: &str = "That was not accepted.";

/// The number P2 typed, in digits with or without commas.
fn number(text: &str) -> Option<u64> {
    let digits = text.replace(',', "");
    // `u64` also takes a leading `+`, which this number does not.
    let unsigned = digits.bytes().all(|byte| byte.is_ascii_digit());
    unsigned.then(|| digits.parse().ok()).flatten()
}

impl P1Screen {
    const fn stored(self) -> &'static str {
        match self {
            Self::Main => "P1 main",
            Self::More => "More",
        }
    }

    fn from_stored(name: &str) -> Option<Self> {
        match name {
            "P1 main" => Some(Self::Main),
            "More" => Some(Self::More),
            _ => None,
        }
    }

    const fn menu(self) -> &'static str {
        match self {
            Self::Main => P1_MAIN_MENU,
            Self::More => MORE_MENU,
        }
    }
}

impl P2Screen {
    fn stored(&self) -> String {
        match self {
            Self::Main => "P2 main".to_owned(),
            Self::Inventory(screen) => screen.stored(),
            Self::Friends(screen) => screen.stored(),
        }
    }

    fn from_stored(stored: &str) -> Option<Self> {
        match stored {
            "P2 main" => Some(Self::Main),
            _ => inventory::Screen::from_stored(stored)
                .map(Self::Inventory)
                .or_else(|| friends::Screen::from_stored(stored).map(Self::Friends)),
        }
    }
}

pub(super) fn answer(
    message: &Message,
    stored: Option<&str>,
    skipping: bool,
    write: &mut Write<'_>,
) -> Result<Answer, Error> {
    let text = message.text.as_deref().unwrap_or_default().trim();
    Ok(match &message.sender {
        Sender::P2(_) if !skipping || is_menu(text) => {
            let screen = stored.and_then(P2Screen::from_stored);
            let (screen, reply) = p2(screen, text, &message.files, write)?;
            Answer {
                screen: Some(screen.stored()),
                reply: Some(reply),
            }
        }
        Sender::Other(_) if !skipping => {
            let (screen, reply) = p1(stored.and_then(P1Screen::from_stored), text);
            Answer {
                screen: screen.map(|screen| screen.stored().to_owned()),
                reply: reply.map(str::to_owned),
            }
        }
        Sender::Other(_) if is_wake(text) => {
            let screen = stored
                .and_then(P1Screen::from_stored)
                .unwrap_or(P1Screen::Main);
            Answer {
                screen: Some(screen.stored().to_owned()),
                reply: Some(screen.menu().to_owned()),
            }
        }
        Sender::P2(_) | Sender::Other(_) => Answer {
            screen: stored.map(str::to_owned),
            reply: None,
        },
    })
}

fn p2(
    screen: Option<P2Screen>,
    text: &str,
    files: &[File],
    write: &mut Write<'_>,
) -> Result<(P2Screen, String), Error> {
    let main = (P2Screen::Main, P2_MAIN_MENU.to_owned());
    if is_menu(text) {
        return Ok(main);
    }
    Ok(match (screen, text) {
        (Some(P2Screen::Main), "3") => {
            let (screen, reply) = inventory::open(write)?;
            (P2Screen::Inventory(screen), reply)
        }
        (Some(P2Screen::Main), "4") => {
            let (screen, reply) = friends::open();
            (P2Screen::Friends(screen), reply)
        }
        (Some(P2Screen::Main), "1" | "2" | "5" | "6") => {
            (P2Screen::Main, to_be_implemented(P2_MAIN_MENU))
        }
        (Some(P2Screen::Main) | None, _) => main,
        (Some(P2Screen::Inventory(screen)), _) => match screen.answer(text, files, write)? {
            Some((screen, reply)) => (P2Screen::Inventory(screen), reply),
            None => main,
        },
        (Some(P2Screen::Friends(screen)), _) => match screen.answer(text, write)? {
            Some((screen, reply)) => (P2Screen::Friends(screen), reply),
            None => main,
        },
    })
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

fn is_menu(text: &str) -> bool {
    text.eq_ignore_ascii_case("menu")
}
