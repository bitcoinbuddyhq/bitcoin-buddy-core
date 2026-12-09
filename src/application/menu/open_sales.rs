use serde_json::{Value, json};

use super::{TO_BE_IMPLEMENTED, row};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{LotEventId, LotId};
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

pub(super) fn open(write: &Write<'_>) -> Result<Option<(Screen, String)>, Error> {
    if open_sales(&write.lots()?).next().is_none() {
        return Ok(None);
    }
    let (state, list) = show(None, write)?;
    Ok(Some((Screen(state), list)))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        write: &Write<'_>,
    ) -> Result<Option<(Self, String)>, Error> {
        let (above, sale) = match (self.0, text) {
            (State::Shown(_), "0") => return Ok(None),
            (State::Shown(rows), _) => (None, row(&rows, text).copied()),
            (State::Sale(_), "0") => (None, None),
            (State::Sale(sale), "1" | "2") => (Some(TO_BE_IMPLEMENTED), Some(sale)),
            (State::Sale(sale), _) => (None, Some(sale)),
        };
        let (state, screen) = show(sale, write)?;
        let reply = match above {
            Some(line) => format!("{line}\n{screen}"),
            None => screen,
        };
        Ok(Some((Self(state), reply)))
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

fn show(sale: Option<SaleRef>, write: &Write<'_>) -> Result<(State, String), Error> {
    let lots = write.lots()?;
    let p1s = write.p1s()?;
    let named = sale.and_then(|sale| open_sales(&lots).find(|open| open.sale == sale));
    if let Some(open) = named {
        let heading = heading(open, &p1s);
        let fiat_account = open.fiat_account;
        let screen = format!("{heading}\nFiat account: {fiat_account}\n{SALE_ROWS}");
        return Ok((State::Sale(open.sale), screen));
    }
    let open: Vec<_> = open_sales(&lots).collect();
    let lines = open.iter().zip(1..);
    let lines = lines.map(|(open, number)| format!("\n{number}. {}", heading(*open, &p1s)));
    let list = format!(
        "Choose the sale to open.{}\n0. Go back",
        lines.collect::<String>()
    );
    Ok((
        State::Shown(open.iter().map(|open| open.sale).collect()),
        list,
    ))
}

fn heading(open: OpenSale<'_>, p1s: &[(P1Id, P1)]) -> String {
    let p1 = p1s.iter().find(|(id, _)| *id == open.opened.p1);
    let (_, p1) = p1.expect("an open sale's P1 is recorded");
    format!("{} — {}", p1.nickname, Rupees(open.opened.fiat))
}
