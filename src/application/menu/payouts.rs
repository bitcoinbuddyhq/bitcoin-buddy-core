use serde_json::{Value, json};

use super::{P2Screen, p2_main_menu, row, to_be_implemented};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{Lot, LotEventId, LotId, PayoutOutput};
use crate::domain::money::Sats;

const PAYOUTS: &str = "\
1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back";

const BATCH_ROWS: &str = "\
1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    Payouts,
    Batches(Vec<LotEventId>),
    Batch(LotEventId),
}

/// A payout batch P2 has not acknowledged.
struct Batch<'a> {
    id: LotEventId,
    lot: LotId,
    is_restored: bool,
    outputs: Vec<PayoutOutput<'a>>,
}

impl Batch<'_> {
    fn sats(&self) -> Sats {
        self.outputs.iter().map(|output| output.sats).sum()
    }

    fn show(&self) -> String {
        let restored = if self.is_restored {
            "This lot was restored. Check the inventory wallet before you pay.\n"
        } else {
            ""
        };
        let outputs = self.outputs.iter();
        let outputs = outputs.map(|output| format!("{} — {} sats\n", output.address, output.sats));
        format!(
            "Lot {} — payout batch of {} sats\n{restored}{}{BATCH_ROWS}",
            self.lot.0,
            self.sats(),
            outputs.collect::<String>()
        )
    }
}

pub(super) fn open() -> (Screen, String) {
    (Screen(State::Payouts), PAYOUTS.to_owned())
}

pub(super) fn count(lots: &[(LotId, Lot)]) -> usize {
    unacknowledged(lots).len()
}

/// In the order BB returned them, which can take turns between lots.
fn unacknowledged(lots: &[(LotId, Lot)]) -> Vec<Batch<'_>> {
    let batches = lots.iter().flat_map(|(id, lot)| {
        let batches = lot.unacknowledged_payout_batches();
        batches.map(|(batch, outputs)| Batch {
            id: batch,
            lot: *id,
            is_restored: lot.is_restored(),
            outputs,
        })
    });
    let mut batches: Vec<_> = batches.collect();
    batches.sort_by_key(|batch| batch.id);
    batches
}

fn list(batches: &[Batch<'_>]) -> (State, String) {
    if batches.is_empty() {
        let screen = format!("There is no payout batch.\n{PAYOUTS}");
        return (State::Payouts, screen);
    }
    let lines = batches.iter().zip(1..);
    let lines = lines.map(|(batch, number)| {
        let (lot, sats) = (batch.lot.0, batch.sats());
        format!("\n{number}. Lot {lot} — {sats} sats")
    });
    let screen = format!(
        "Choose the payout batch to open.{}\n0. Go back",
        lines.collect::<String>()
    );
    let rows = batches.iter().map(|batch| batch.id).collect();
    (State::Batches(rows), screen)
}

fn show(id: LotEventId, batches: &[Batch<'_>]) -> (State, String) {
    match batches.iter().find(|batch| batch.id == id) {
        Some(batch) => (State::Batch(id), batch.show()),
        None => list(batches),
    }
}

impl Screen {
    pub(super) fn answer(self, text: &str, write: &Write<'_>) -> Result<(P2Screen, String), Error> {
        let lots = write.lots()?;
        let batches = unacknowledged(&lots);
        let (state, screen) = match (self.0, text) {
            (State::Payouts, "0") => return Ok((P2Screen::Main, p2_main_menu(write)?)),
            (State::Payouts, "1") | (State::Batch(_), "0") => list(&batches),
            (State::Payouts, "2" | "3" | "4") => (State::Payouts, to_be_implemented(PAYOUTS)),
            (State::Payouts, _) | (State::Batches(_), "0") => (State::Payouts, PAYOUTS.to_owned()),
            (State::Batches(rows), _) => match row(&rows, text) {
                Some(batch) => show(*batch, &batches),
                None => list(&batches),
            },
            (State::Batch(batch), "1" | "2" | "3") => {
                let (state, screen) = show(batch, &batches);
                (state, to_be_implemented(&screen))
            }
            (State::Batch(batch), _) => show(batch, &batches),
        };
        Ok((P2Screen::Payouts(Self(state)), screen))
    }

    pub(super) fn stored(&self) -> String {
        let stored = match &self.0 {
            State::Payouts => json!({ "screen": "Payouts" }),
            State::Batches(rows) => {
                let rows = rows.iter().map(|batch| batch.0);
                json!({ "screen": "Payout batches", "rows": rows.collect::<Vec<_>>() })
            }
            State::Batch(batch) => json!({ "screen": "Payout batch", "batch": batch.0 }),
        };
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Value = serde_json::from_str(stored).ok()?;
        let batch = |value: &Value| Some(LotEventId(u32::try_from(value.as_u64()?).ok()?));
        let state = match row.get("screen")?.as_str()? {
            "Payouts" => State::Payouts,
            "Payout batches" => {
                let rows = row.get("rows")?.as_array()?.iter();
                State::Batches(rows.map(batch).collect::<Option<_>>()?)
            }
            "Payout batch" => State::Batch(batch(row.get("batch")?)?),
            _ => return None,
        };
        Some(Self(state))
    }
}
