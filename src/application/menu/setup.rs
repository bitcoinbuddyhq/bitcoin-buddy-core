//! The three choices BB asks P2 for on a fresh desk.

use super::{GO_BACK, P2Screen, ScreenText, desk, p2_main_menu};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::currency::Currency;
use crate::domain::lot::Time;

/// The name BB stores the pick by.
pub(super) const STORED_PICK: &str = "Desk currency pick";

const WELCOME: &str = "\
Welcome to Bitcoin Buddy.

Cypherpunks write code. You get to run it.

This desk lives on your phone and answers only to you. No company in the middle, no server in the cloud. Just your keys, your friends, and your word.

Three choices set it up.";

const PICK: &str = "1/3 Pick the desk currency. It cannot be changed later.";

const PICK_ROWS: &str = "\
1. US dollars
2. Indian rupees";

const READY: &str = "Your desk is ready. Add a friend in Friends, and record a lot in Inventory.";

/// P2's message on a desk with no desk currency. A digit picks only on the pick BB showed, and the
/// welcome comes only above the first one.
pub(super) fn pick(
    shown: bool,
    text: &str,
    write: &mut Write<'_>,
) -> Result<(P2Screen, ScreenText), Error> {
    let currency = match (shown, text) {
        (true, "1") => Currency::Dollars,
        (true, "2") => Currency::Rupees,
        _ => {
            let above = if shown {
                PICK.to_owned()
            } else {
                format!("{WELCOME}\n\n{PICK}")
            };
            let pick = ScreenText::new(above, PICK_ROWS);
            return Ok((P2Screen::DeskCurrencyPick { shown: true }, pick));
        }
    };
    let picked = write.pick_desk_currency(currency)?;
    assert!(picked, "BB shows the pick only before P2 picks");
    let name = match currency {
        Currency::Dollars => "US dollars",
        Currency::Rupees => "Indian rupees",
    };
    let set = format!("Desk currency set to {name}.");
    let next = Prompt::MinimumBuy;
    Ok((P2Screen::Setup(next), next.show(write)?.below(&set)))
}

/// A choice after the desk currency. P2 can leave it, and make it later in Desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Prompt {
    MinimumBuy,
    BasePremiumRange,
}

/// Each prompt with the name BB stores it by.
const NAMES: [(Prompt, &str); 2] = [
    (Prompt::MinimumBuy, "Setup: default minimum buy"),
    (Prompt::BasePremiumRange, "Setup: base premium range"),
];

impl Prompt {
    pub(super) fn answer(
        self,
        text: &str,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<(P2Screen, ScreenText), Error> {
        let (above, next) = match (self, text) {
            (Self::MinimumBuy, _) => match desk::set_minimum_buy(text, write, now)? {
                None => (desk::MINIMUM_BUY_SET.to_owned(), Self::BasePremiumRange),
                Some(rejected) => (rejected, self),
            },
            (Self::BasePremiumRange, "0") => {
                let back = Self::MinimumBuy;
                return Ok((P2Screen::Setup(back), back.show(write)?));
            }
            (Self::BasePremiumRange, _) => match desk::set_base_premium_range(text, write, now)? {
                None => return Ok((P2Screen::Main, p2_main_menu(write)?.below(READY))),
                Some(rejected) => (rejected, self),
            },
        };
        Ok((P2Screen::Setup(next), next.show(write)?.below(&above)))
    }

    fn show(self, write: &Write<'_>) -> Result<ScreenText, Error> {
        Ok(match self {
            // It has no row, because the desk currency cannot change.
            Self::MinimumBuy => {
                let prompt = desk::minimum_buy_prompt(write)?;
                ScreenText::new(format!("2/3 {prompt} You can change it later in Desk."), "")
            }
            Self::BasePremiumRange => ScreenText::new(
                "3/3 Enter the lowest and the highest base premium you give a friend, like 1 to 5. You can change them later in Desk.",
                GO_BACK,
            ),
        })
    }

    pub(super) fn stored(self) -> String {
        let named = NAMES.iter().find(|(prompt, _)| *prompt == self);
        named.expect("NAMES lists every prompt").1.to_owned()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let named = NAMES.iter().find(|(_, name)| *name == stored);
        named.map(|(prompt, _)| *prompt)
    }
}
