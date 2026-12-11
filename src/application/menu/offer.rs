use serde_json::{Value, json};

use super::buy::{decode_priced, decode_rate, encode_priced, encode_rate};
use super::{P1Answer, P1Screen, is_digit, priced_line, to_be_implemented};
use crate::adapters::sqlite::{decode_file, encode_file};
use crate::domain::File;
use crate::domain::lot::{LotId, Screenshot};
use crate::domain::money::{FiatPerBitcoin, Rupees};
use crate::domain::pricing::Priced;

const ROWS: &str = "\
1. Accept
0. Back";

const BACK: &str = "trade or buy opens the menu";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Screen {
    lot: LotId,
    base_price: FiatPerBitcoin,
    priced: Priced,
    screenshot: Screenshot,
}

impl Screen {
    pub(super) const fn new(
        lot: LotId,
        base_price: FiatPerBitcoin,
        priced: Priced,
        screenshot: Screenshot,
    ) -> Self {
        Self {
            lot,
            base_price,
            priced,
            screenshot,
        }
    }

    pub(super) const fn screenshot(&self) -> &File {
        self.screenshot.file()
    }

    pub(super) fn show(&self) -> String {
        format!(
            "{}\nBase price: {} per bitcoin\n{ROWS}",
            priced_line(self.priced),
            Rupees(self.base_price.nearest_per_bitcoin()),
        )
    }

    pub(super) fn stored(&self) -> String {
        let mut stored = encode_priced(self.priced);
        stored["screen"] = json!("Offer");
        stored["lot"] = json!(self.lot.0);
        stored["base price"] = encode_rate(self.base_price);
        stored["screenshot"] = encode_file(self.screenshot.file());
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Value = serde_json::from_str(stored).ok()?;
        if row.get("screen")?.as_str()? != "Offer" {
            return None;
        }
        Some(Self {
            lot: LotId(u32::try_from(row.get("lot")?.as_u64()?).ok()?),
            base_price: decode_rate(row.get("base price")?)?,
            priced: decode_priced(&row)?,
            screenshot: Screenshot::try_from(&decode_file(row.get("screenshot")?)?).ok()?,
        })
    }

    pub(super) fn answer(self, text: &str) -> P1Answer<'static> {
        match text {
            "0" => P1Answer::replies(None, BACK),
            "1" => {
                let reply = to_be_implemented(&self.show());
                P1Answer::replies(Some(P1Screen::Offer(self)), reply)
            }
            _ if is_digit(text) => P1Answer::shows(P1Screen::Offer(self)),
            _ => P1Answer::stays(Some(P1Screen::Offer(self))),
        }
    }
}
