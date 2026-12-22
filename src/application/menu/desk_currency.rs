use super::{P2Screen, ScreenText, p2_main_menu};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::currency::Currency;

/// The name BB stores the pick by.
pub(super) const STORED: &str = "Desk currency pick";

const PICK: &str = "Pick the desk currency. It cannot be changed later.";

const PICK_ROWS: &str = "\
1. US dollars
2. Indian rupees";

/// P2's message on a desk with no desk currency. A digit picks only on the pick BB showed.
pub(super) fn answer(
    shown: bool,
    text: &str,
    write: &mut Write<'_>,
) -> Result<(P2Screen, ScreenText), Error> {
    let currency = match (shown, text) {
        (true, "1") => Currency::Dollars,
        (true, "2") => Currency::Rupees,
        _ => {
            let pick = ScreenText::new(PICK, PICK_ROWS);
            return Ok((P2Screen::DeskCurrencyPick { shown: true }, pick));
        }
    };
    let picked = write.pick_desk_currency(currency)?;
    assert!(picked, "BB shows the pick only before P2 picks");
    let name = match currency {
        Currency::Dollars => "US dollars",
        Currency::Rupees => "Indian rupees",
    };
    let main = p2_main_menu(write)?;
    let set = format!("Desk currency set to {name}.");
    Ok((P2Screen::Main, main.below(&set)))
}
