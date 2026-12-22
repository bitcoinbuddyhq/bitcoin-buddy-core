use serde_json::{Value, json};

use super::{
    CONFIRM_ON_2_ROWS, CONFIRM_ROWS, GO_BACK, NO_OPEN_SALE, P2Screen, ScreenText, p2_main_menu, row,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::sale::{self, EndedSale};
use crate::domain::currency::Currency;
use crate::domain::lot::{LotEventId, LotId, Time};
use crate::domain::money::Fiat;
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
    ConfirmFiat(SaleRef),
    Cancel(SaleRef),
}

pub(super) fn open(write: &Write<'_>) -> Result<(P2Screen, ScreenText), Error> {
    Ok(match list(write)? {
        Some(listed) => listed,
        None => (P2Screen::Main, p2_main_menu(write)?.below(NO_OPEN_SALE)),
    })
}

pub(super) fn open_on(sale: SaleRef, above: &str) -> (P2Screen, ScreenText) {
    let screen = P2Screen::OpenSales(Screen(State::Sale(sale)));
    (screen, ScreenText::new(above, SALE_ROWS))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<(P2Screen, ScreenText), Error> {
        let state = match (self.0, text) {
            (State::Shown(_), "0") => return Ok((P2Screen::Main, p2_main_menu(write)?)),
            (State::Shown(rows), _) => row(&rows, text).copied().map(State::Sale),
            (State::Sale(_), "0") => None,
            (State::Sale(sale), "1") => Some(State::ConfirmFiat(sale)),
            (State::Sale(sale), "2") => Some(State::Cancel(sale)),
            (State::ConfirmFiat(sale) | State::Cancel(sale), "0") => Some(State::Sale(sale)),
            (State::ConfirmFiat(sale), "2") => match sale::confirm_fiat(write, sale, now)? {
                Some(confirmed) => return after_ending(&confirmed, "confirmed", write),
                None => None,
            },
            (State::Cancel(sale), "1") => match sale::cancel_sale(write, sale, now)? {
                Some(cancelled) => return after_ending(&cancelled, "cancelled", write),
                None => None,
            },
            (state @ (State::Sale(_) | State::ConfirmFiat(_) | State::Cancel(_)), _) => Some(state),
        };
        let lots = write.lots()?;
        let p1s = write.p1s()?;
        let currency = write.desk_currency()?;
        let named = |sale: &SaleRef| open_sales(&lots).find(|open| open.sale == *sale);
        let screen = match &state {
            Some(State::Sale(sale)) => named(sale).map(|open| {
                let heading = heading(open, &p1s, currency);
                let fiat_account = open.fiat_account;
                let above = format!("{heading}\nFiat account: {fiat_account}");
                ScreenText::new(above, SALE_ROWS)
            }),
            Some(State::ConfirmFiat(sale)) => named(sale).map(|open| {
                let nickname = &p1_of(open, &p1s).nickname;
                let fiat = currency.show(open.opened.fiat);
                let above = format!("Did {fiat} from {nickname} arrive?");
                ScreenText::new(above, CONFIRM_ON_2_ROWS)
            }),
            Some(State::Cancel(sale)) => named(sale).map(|open| {
                let sale = sale_of(p1_of(open, &p1s), open.opened.fiat, currency);
                ScreenText::new(format!("Cancel {sale}?"), CONFIRM_ROWS)
            }),
            Some(State::Shown(_)) | None => None,
        };
        let (Some(state), Some(screen)) = (state, screen) else {
            return self::open(write);
        };
        Ok((P2Screen::OpenSales(Self(state)), screen))
    }

    pub(super) fn stored(&self) -> String {
        let stored = match &self.0 {
            State::Shown(rows) => {
                let rows = rows.iter().map(|sale| json!([sale.lot.0, sale.sale.0]));
                json!({ "screen": "Open sales", "rows": rows.collect::<Vec<_>>() })
            }
            State::Sale(sale) => stored_on("Open sale", *sale),
            State::ConfirmFiat(sale) => stored_on("Confirm fiat", *sale),
            State::Cancel(sale) => stored_on("Cancel a sale", *sale),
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
            "Confirm fiat" => State::ConfirmFiat(sale(row.get("lot")?, row.get("sale")?)?),
            "Cancel a sale" => State::Cancel(sale(row.get("lot")?, row.get("sale")?)?),
            _ => return None,
        };
        Some(Self(state))
    }
}

fn stored_on(screen: &str, sale: SaleRef) -> Value {
    json!({ "screen": screen, "lot": sale.lot.0, "sale": sale.sale.0 })
}

fn after_ending(
    ended: &EndedSale,
    how: &str,
    write: &Write<'_>,
) -> Result<(P2Screen, ScreenText), Error> {
    let (screen, shown) = match list(write)? {
        Some(listed) => listed,
        None => (P2Screen::Main, p2_main_menu(write)?),
    };
    let sale = sale_of(&ended.p1, ended.fiat, write.desk_currency()?);
    Ok((screen, shown.below(&format!("{sale} {how}."))))
}

fn list(write: &Write<'_>) -> Result<Option<(P2Screen, ScreenText)>, Error> {
    let lots = write.lots()?;
    let p1s = write.p1s()?;
    let currency = write.desk_currency()?;
    let open: Vec<_> = open_sales(&lots).collect();
    if open.is_empty() {
        return Ok(None);
    }
    let lines = open.iter().zip(1..);
    let lines =
        lines.map(|(open, number)| format!("{number}. {}\n", heading(*open, &p1s, currency)));
    let rows = lines.collect::<String>() + GO_BACK;
    let list = ScreenText::new("Choose the sale to open.", rows);
    let shown = State::Shown(open.iter().map(|open| open.sale).collect());
    Ok(Some((P2Screen::OpenSales(Screen(shown)), list)))
}

fn heading(open: OpenSale<'_>, p1s: &[(P1Id, P1)], currency: Currency) -> String {
    let nickname = &p1_of(open, p1s).nickname;
    format!("{nickname} — {}", currency.show(open.opened.fiat))
}

fn sale_of(p1: &P1, fiat: Fiat, currency: Currency) -> String {
    format!("{}'s sale of {}", p1.nickname, currency.show(fiat))
}

fn p1_of<'a>(open: OpenSale<'_>, p1s: &'a [(P1Id, P1)]) -> &'a P1 {
    let p1 = p1s.iter().find(|(id, _)| *id == open.opened.p1);
    let (_, p1) = p1.expect("an open sale's P1 is recorded");
    p1
}
