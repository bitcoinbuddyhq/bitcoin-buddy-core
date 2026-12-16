use serde_json::{Value, json};

use super::{NO_OPEN_SALE, P2Screen, TO_BE_IMPLEMENTED, p2_main_menu, row};
use crate::adapters::sqlite::{Error, Write};
use crate::application::sale::{self, Cancelled};
use crate::domain::lot::{LotEventId, LotId, Time};
use crate::domain::money::Rupees;
use crate::domain::sale::{OpenSale, SaleRef, open_sales};
use crate::domain::{P1, P1Id};

const SALE_ROWS: &str = "\
1. Confirm fiat
2. Cancel
0. Go back";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    Shown(Vec<SaleRef>),
    Sale(SaleRef),
}

/// Open sales, or that there is none above the P2 main menu.
pub(super) fn open(write: &Write<'_>) -> Result<(P2Screen, String), Error> {
    Ok(match list(write)? {
        Some(listed) => listed,
        None => (
            P2Screen::Main,
            format!("{NO_OPEN_SALE}\n{}", p2_main_menu(write)?),
        ),
    })
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<(P2Screen, String), Error> {
        let (above, sale) = match (self.0, text) {
            (State::Shown(_), "0") => return Ok((P2Screen::Main, p2_main_menu(write)?)),
            (State::Shown(rows), _) => (None, row(&rows, text).copied()),
            (State::Sale(_), "0") => (None, None),
            (State::Sale(sale), "1") => (Some(TO_BE_IMPLEMENTED), Some(sale)),
            (State::Sale(sale), "2") => match sale::cancel_sale(write, sale, now)? {
                Some(cancelled) => return after_cancelling(&cancelled, write),
                None => (None, None),
            },
            (State::Sale(sale), _) => (None, Some(sale)),
        };
        let lots = write.lots()?;
        let named = sale.and_then(|sale| open_sales(&lots).find(|open| open.sale == sale));
        let Some(open) = named else {
            return self::open(write);
        };
        let heading = heading(open, &write.p1s()?);
        let fiat_account = open.fiat_account;
        let screen = format!("{heading}\nFiat account: {fiat_account}\n{SALE_ROWS}");
        let reply = match above {
            Some(line) => format!("{line}\n{screen}"),
            None => screen,
        };
        Ok((P2Screen::OpenSales(Self(State::Sale(open.sale))), reply))
    }

    pub(super) fn stored(&self) -> String {
        let stored = match &self.0 {
            State::Shown(rows) => {
                let rows = rows.iter().map(|sale| json!([sale.lot.0, sale.sale.0]));
                json!({ "screen": "Open sales", "rows": rows.collect::<Vec<_>>() })
            }
            State::Sale(sale) => {
                json!({ "screen": "Open sale", "lot": sale.lot.0, "sale": sale.sale.0 })
            }
        };
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Value = serde_json::from_str(stored).ok()?;
        let small = |value: &Value| u32::try_from(value.as_u64()?).ok();
        let sale = |lot: &Value, sale: &Value| {
            Some(SaleRef {
                lot: LotId(small(lot)?),
                sale: LotEventId(small(sale)?),
            })
        };
        let state = match row.get("screen")?.as_str()? {
            "Open sales" => {
                let rows = row.get("rows")?.as_array()?.iter();
                let rows = rows.map(|pair| sale(pair.get(0)?, pair.get(1)?));
                State::Shown(rows.collect::<Option<_>>()?)
            }
            "Open sale" => State::Sale(sale(row.get("lot")?, row.get("sale")?)?),
            _ => return None,
        };
        Some(Self(state))
    }
}

fn after_cancelling(cancelled: &Cancelled, write: &Write<'_>) -> Result<(P2Screen, String), Error> {
    let (screen, below) = match list(write)? {
        Some(listed) => listed,
        None => (P2Screen::Main, p2_main_menu(write)?),
    };
    let (nickname, fiat) = (&cancelled.p1.nickname, Rupees(cancelled.fiat));
    let reply = format!("{nickname}'s sale of {fiat} cancelled.\n{below}");
    Ok((screen, reply))
}

/// Open sales. None when no sale is open.
fn list(write: &Write<'_>) -> Result<Option<(P2Screen, String)>, Error> {
    let lots = write.lots()?;
    let p1s = write.p1s()?;
    let open: Vec<_> = open_sales(&lots).collect();
    if open.is_empty() {
        return Ok(None);
    }
    let lines = open.iter().zip(1..);
    let lines = lines.map(|(open, number)| format!("\n{number}. {}", heading(*open, &p1s)));
    let list = format!(
        "Choose the sale to open.{}\n0. Go back",
        lines.collect::<String>()
    );
    let shown = State::Shown(open.iter().map(|open| open.sale).collect());
    Ok(Some((P2Screen::OpenSales(Screen(shown)), list)))
}

fn heading(open: OpenSale<'_>, p1s: &[(P1Id, P1)]) -> String {
    let p1 = p1s.iter().find(|(id, _)| *id == open.opened.p1);
    let (_, p1) = p1.expect("an open sale's P1 is recorded");
    format!("{} — {}", p1.nickname, Rupees(open.opened.fiat))
}
