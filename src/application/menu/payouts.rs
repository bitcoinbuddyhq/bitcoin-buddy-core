mod custody_reserve;

use serde_json::{Value, json};

use super::{
    GO_BACK, NOT_ACCEPTED, P2Screen, ScreenText, TO_BE_IMPLEMENTED, number, p2_main_menu, row,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::payout;
use crate::domain::lot::{Lot, LotEventId, LotId, Payout, PayoutOutput, Time};
use crate::domain::money::Sats;
use crate::ports::ElectrumRpc;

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

const ACKNOWLEDGEMENT_ROWS: &str = "\
2. Confirm
0. Go back";

const ONCHAIN_FEE_PROMPT: &str = "Enter the on-chain fee in sats.";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    Payouts,
    Batches(Vec<LotEventId>),
    Batch(LotEventId),
    OnchainFee(LotEventId),
    Confirm(LotEventId, Sats),
    CustodyReserve(custody_reserve::State),
}

/// A payout batch P2 has not acknowledged.
struct Batch<'a> {
    id: LotEventId,
    lot: LotId,
    is_restored: bool,
    /// Sent through the daemon, which reported its on-chain fee, so P2 enters none.
    is_sent: bool,
    outputs: Vec<PayoutOutput<'a>>,
}

impl Batch<'_> {
    fn sats(&self) -> Sats {
        self.outputs.iter().map(|output| output.sats).sum()
    }

    fn show(&self) -> ScreenText {
        let restored = restored_line(self.is_restored);
        let outputs = self.outputs.iter();
        let outputs = outputs.map(|output| format!("\n{} — {} sats", output.address, output.sats));
        let above = format!(
            "Lot {} — payout batch of {} sats{restored}{}",
            self.lot.0,
            self.sats(),
            outputs.collect::<String>()
        );
        ScreenText::new(above, BATCH_ROWS)
    }

    fn confirm(&self, onchain_fee: Sats) -> ScreenText {
        let above = format!(
            "Acknowledge this payout batch of lot {}.\n\
             Payout batch: {} sats\n\
             On-chain fee: {onchain_fee} sats",
            self.lot.0,
            self.sats()
        );
        ScreenText::new(above, ACKNOWLEDGEMENT_ROWS)
    }
}

const fn restored_line(is_restored: bool) -> &'static str {
    if is_restored {
        "\nThis lot was restored. Check the inventory wallet before you pay."
    } else {
        ""
    }
}

fn onchain_fee(text: &str) -> Option<Sats> {
    number(text).filter(|sats| *sats > 0).map(Sats::from)
}

pub(super) fn open() -> (Screen, ScreenText) {
    (Screen(State::Payouts), ScreenText::new("", PAYOUTS))
}

pub(super) fn count(lots: &[(LotId, Lot)]) -> usize {
    unacknowledged(lots).len() + custody_reserve::count(lots)
}

/// In the order BB returned them, which can take turns between lots.
fn unacknowledged(lots: &[(LotId, Lot)]) -> Vec<Batch<'_>> {
    let batches = lots.iter().flat_map(|(id, lot)| {
        let batches = lot.unacknowledged_payout_batches();
        batches.map(|(batch, outputs)| Batch {
            id: batch,
            lot: *id,
            is_restored: lot.is_restored(),
            is_sent: lot.payout(batch).and_then(Payout::transaction).is_some(),
            outputs,
        })
    });
    let mut batches: Vec<_> = batches.collect();
    batches.sort_by_key(|batch| batch.id);
    batches
}

fn list(batches: &[Batch<'_>]) -> (State, ScreenText) {
    if batches.is_empty() {
        let screen = ScreenText::new("There is no payout batch.", PAYOUTS);
        return (State::Payouts, screen);
    }
    let lines = batches.iter().zip(1..);
    let lines = lines.map(|(batch, number)| {
        let (lot, sats) = (batch.lot.0, batch.sats());
        format!("{number}. Lot {lot} — {sats} sats\n")
    });
    let rows = lines.collect::<String>() + GO_BACK;
    let screen = ScreenText::new("Choose the payout batch to open.", rows);
    let listed = batches.iter().map(|batch| batch.id).collect();
    (State::Batches(listed), screen)
}

fn is_sent(id: LotEventId, batches: &[Batch<'_>]) -> bool {
    batches.iter().any(|batch| batch.id == id && batch.is_sent)
}

fn show_or_list(state: State, batches: &[Batch<'_>]) -> (State, ScreenText) {
    let find = |id: &LotEventId| batches.iter().find(|batch| batch.id == *id);
    let screen = match &state {
        State::Payouts => Some(ScreenText::new("", PAYOUTS)),
        State::Batches(_) | State::CustodyReserve(_) => None,
        State::Batch(id) => find(id).map(Batch::show),
        State::OnchainFee(id) => find(id).map(|_| ScreenText::new(ONCHAIN_FEE_PROMPT, GO_BACK)),
        State::Confirm(id, onchain_fee) => find(id).map(|batch| batch.confirm(*onchain_fee)),
    };
    match screen {
        Some(screen) => (state, screen),
        None => list(batches),
    }
}

fn acknowledge(
    id: LotEventId,
    onchain_fee: Option<Sats>,
    batches: &[Batch<'_>],
    write: &mut Write<'_>,
    electrum: Option<&payout::InWrite<'_, impl ElectrumRpc>>,
    now: Time,
) -> Result<(State, ScreenText), Error> {
    let mut reply = NOT_ACCEPTED.to_owned();
    if let Some(batch) = batches.iter().find(|batch| batch.id == id)
        && let Some(recorded) =
            payout::acknowledge(write, batch.lot, id, onchain_fee, electrum, now)?
    {
        let returned = recorded.returned_custody_reserve_sats;
        let returned = returned.map_or_else(String::new, |sats| {
            format!("\nCustody-reserve payout of {sats} sats returned. It is in Payouts.")
        });
        reply = format!(
            "Payout batch of {} sats acknowledged.{returned}",
            batch.sats()
        );
    }
    let lots = write.lots()?;
    let left = unacknowledged(&lots);
    let (state, screen) = if left.is_empty() {
        show_or_list(State::Payouts, &left)
    } else {
        list(&left)
    };
    Ok((state, screen.below(&reply)))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        write: &mut Write<'_>,
        now: Time,
        electrum: Option<&payout::InWrite<'_, impl ElectrumRpc>>,
    ) -> Result<(P2Screen, ScreenText), Error> {
        let lots = write.lots()?;
        let batches = unacknowledged(&lots);
        let (state, screen) = match (self.0, text) {
            (State::Payouts, "0") => return Ok((P2Screen::Main, p2_main_menu(write)?)),
            (State::Payouts, "1") | (State::Batch(_), "0") => list(&batches),
            (State::Payouts, "2") => custody_reserve::open(&lots),
            (State::Payouts, "3" | "4") => {
                (State::Payouts, ScreenText::new(TO_BE_IMPLEMENTED, PAYOUTS))
            }
            (State::Payouts, _) | (State::Batches(_), "0") => {
                show_or_list(State::Payouts, &batches)
            }
            (State::Batches(rows), _) => match row(&rows, text) {
                Some(batch) => show_or_list(State::Batch(*batch), &batches),
                None => list(&batches),
            },
            (State::Batch(batch), "1") if is_sent(batch, &batches) => {
                acknowledge(batch, None, &batches, write, electrum, now)?
            }
            (State::Batch(batch), "1") | (State::Confirm(batch, _), "0") => {
                show_or_list(State::OnchainFee(batch), &batches)
            }
            (State::Batch(batch), "2" | "3") => {
                let (state, screen) = show_or_list(State::Batch(batch), &batches);
                (state, screen.below(TO_BE_IMPLEMENTED))
            }
            (State::OnchainFee(batch), "0") => show_or_list(State::Batch(batch), &batches),
            (State::OnchainFee(batch), _) => match onchain_fee(text) {
                None => {
                    let (state, screen) = show_or_list(State::OnchainFee(batch), &batches);
                    (state, screen.below(NOT_ACCEPTED))
                }
                Some(sats) => show_or_list(State::Confirm(batch, sats), &batches),
            },
            (State::Confirm(batch, onchain_fee), "2") => {
                acknowledge(batch, Some(onchain_fee), &batches, write, electrum, now)?
            }
            (State::CustodyReserve(state), _) => state.answer(text, &lots, write, electrum, now)?,
            (state @ (State::Batch(_) | State::Confirm(..)), _) => show_or_list(state, &batches),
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
            State::OnchainFee(batch) => json!({ "screen": "On-chain fee", "batch": batch.0 }),
            State::Confirm(batch, onchain_fee) => json!({
                "screen": "Payout acknowledgement",
                "batch": batch.0,
                "onchain fee": onchain_fee.get(),
            }),
            State::CustodyReserve(state) => state.stored(),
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
            "On-chain fee" => State::OnchainFee(batch(row.get("batch")?)?),
            "Payout acknowledgement" => State::Confirm(
                batch(row.get("batch")?)?,
                row.get("onchain fee")?.as_u64()?.into(),
            ),
            screen => State::CustodyReserve(custody_reserve::State::from_stored(screen, &row)?),
        };
        Some(Self(state))
    }
}
