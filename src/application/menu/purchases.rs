use serde_json::{Value, json};

use super::{
    P1_MAIN_MENU, P1Answer, P1Screen, ScreenText, TO_BE_IMPLEMENTED, is_digit, priced_line,
};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::SignalNumber;
use crate::domain::currency::Currency;
use crate::domain::lot::Time;
use crate::domain::sale::{CompletedPurchase, completed_purchases_of};
use crate::ports::Clock;

const PURCHASES_PER_PAGE: usize = 10;

const MENU: &str = "\
1. Next page
2. Add from CSV
3. Export to CSV
0. Go back";

const NONE_YET: &str = "There are no purchases yet.";

const NO_MORE: &str = "There are no more purchases.";

const DAY_MILLIS: i64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Screen {
    page: usize,
    rows: String,
}

pub(super) fn open(
    number: &SignalNumber,
    write: &Write<'_>,
    clock: &impl Clock,
) -> Result<P1Answer<'static>, Error> {
    Ok(match Screen::at(0, number, write, clock)? {
        Some(first) => P1Answer::shows(P1Screen::Purchases(first)),
        None => P1Answer::replies(
            Some(P1Screen::Main),
            ScreenText::new(NONE_YET, P1_MAIN_MENU),
        ),
    })
}

impl Screen {
    /// `clock` reads the phone's calendar each date is on.
    fn at(
        page: usize,
        number: &SignalNumber,
        write: &Write<'_>,
        clock: &impl Clock,
    ) -> Result<Option<Self>, Error> {
        let id = write.p1_id(number)?;
        let id = id.expect("the menu answers only a recorded P1");
        let lots = write.lots()?;
        let purchases = completed_purchases_of(id, &lots);
        let shown = purchases.chunks(PURCHASES_PER_PAGE).nth(page);
        let currency = write.desk_currency()?;
        let rows = |shown: &[CompletedPurchase<'_>]| {
            let rows = shown.iter().map(|purchase| row(purchase, currency, clock));
            rows.collect::<Vec<_>>().join("\n")
        };
        Ok(shown.map(|shown| Self {
            page,
            rows: rows(shown),
        }))
    }

    pub(super) fn answer(
        self,
        text: &str,
        number: &SignalNumber,
        write: &Write<'_>,
        clock: &impl Clock,
    ) -> Result<P1Answer<'static>, Error> {
        Ok(match text {
            "0" => P1Answer::shows(P1Screen::Main),
            "1" => match Self::at(self.page + 1, number, write, clock)? {
                Some(next) => P1Answer::shows(P1Screen::Purchases(next)),
                None => self.repeats_below(NO_MORE),
            },
            "2" | "3" => self.repeats_below(TO_BE_IMPLEMENTED),
            _ if is_digit(text) => P1Answer::shows(P1Screen::Purchases(self)),
            _ => P1Answer::stays(Some(P1Screen::Purchases(self))),
        })
    }

    fn repeats_below(self, line: &str) -> P1Answer<'static> {
        let reply = self.show().below(line);
        P1Answer::replies(Some(P1Screen::Purchases(self)), reply)
    }

    pub(super) fn show(&self) -> ScreenText {
        ScreenText::new(self.rows.as_str(), MENU)
    }

    pub(super) fn stored(&self) -> String {
        json!({ "screen": "Purchases", "page": self.page, "rows": self.rows }).to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let stored: Value = serde_json::from_str(stored).ok()?;
        if stored.get("screen")?.as_str()? != "Purchases" {
            return None;
        }
        Some(Self {
            page: usize::try_from(stored.get("page")?.as_u64()?).ok()?,
            rows: stored.get("rows")?.as_str()?.to_owned(),
        })
    }
}

fn row(purchase: &CompletedPurchase<'_>, currency: Currency, clock: &impl Clock) -> String {
    let opened = purchase.opened;
    let figures = priced_line(opened.fiat, opened.sats, opened.price, currency);
    format!("{figures}, {}", date(purchase.confirmed, clock))
}

/// The date on the phone's calendar at `time`.
fn date(time: Time, clock: &impl Clock) -> String {
    let local = time.0 + clock.offset_from_utc(time).millis();
    let mut day = local.div_euclid(DAY_MILLIS);
    for (year, month, days) in months_from_january_1970() {
        if day < days {
            return format!("{} {month} {year}", day + 1);
        }
        day -= days;
    }
    unreachable!("the months do not end")
}

fn months_from_january_1970() -> impl Iterator<Item = (i64, &'static str, i64)> {
    (1970..).flat_map(|year| {
        let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let months = [
            ("Jan", 31),
            ("Feb", if is_leap { 29 } else { 28 }),
            ("Mar", 31),
            ("Apr", 30),
            ("May", 31),
            ("Jun", 30),
            ("Jul", 31),
            ("Aug", 31),
            ("Sep", 30),
            ("Oct", 31),
            ("Nov", 30),
            ("Dec", 31),
        ];
        months.map(|(month, days)| (year, month, days))
    })
}
