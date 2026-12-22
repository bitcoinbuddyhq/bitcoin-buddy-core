use serde_json::{Value, json};

use super::{
    ACKNOWLEDGEMENT_ROWS, ONCHAIN_FEE_PROMPT, PAYOUTS, State as Payouts, onchain_fee, restored_line,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::menu::{CONFIRM_ROWS, GO_BACK, NOT_ACCEPTED, ScreenText, row};
use crate::application::payout;
use crate::domain::MainnetAddress;
use crate::domain::lot::{CustodyReservePayout, Lot, LotId, Payout, Time};
use crate::domain::money::Sats;
use crate::ports::ElectrumRpc;

#[derive(Debug)]
pub(super) enum State {
    List(Vec<LotId>),
    Payout(LotId, Step),
}

#[derive(Debug)]
pub(super) enum Step {
    Address,
    ConfirmAddress {
        address: MainnetAddress,
        says_it_returns_payout: bool,
    },
    NotMade,
    Made,
    OnchainFee,
    ConfirmFee(Sats),
}

struct Owed<'a> {
    id: LotId,
    lot: &'a Lot,
    payout: CustodyReservePayout<'a>,
}

impl Owed<'_> {
    fn sats(&self) -> Sats {
        self.lot.custody_reserve_payout_sats()
    }

    /// Sent through the daemon, which reported its on-chain fee, so P2 enters none.
    fn is_sent(&self) -> bool {
        let CustodyReservePayout::Made { id, .. } = self.payout else {
            return false;
        };
        self.lot.payout(id).and_then(Payout::transaction).is_some()
    }

    fn sources(&self) -> String {
        let fee = self.lot.acquisition_fee();
        let fee = fee.map_or_else(|| "none".to_owned(), |sats| format!("{sats} sats"));
        format!(
            "Custodial sats: {}\nSend-later sats: {}\nAcquisition fee: {fee}",
            self.lot.custodial_sats(),
            self.lot.send_later_sats()
        )
    }

    fn open(&self) -> (Step, ScreenText) {
        let (step, address, line, row) = match self.payout {
            CustodyReservePayout::NoAddress => return (Step::Address, self.address_prompt()),
            CustodyReservePayout::NotMade { address } => (
                Step::NotMade,
                address,
                if self.lot.is_custody_reserve_payout_due() {
                    "\nNo payout is returned yet."
                } else {
                    "\nNo payout is returned yet. Acknowledge each payout batch of this lot first."
                },
                "1. Change the reserve address",
            ),
            CustodyReservePayout::Made { address, .. } => (
                Step::Made,
                address,
                restored_line(self.lot.is_restored()),
                "1. Acknowledge",
            ),
        };
        let above = format!(
            "Lot {} — custody-reserve payout of {} sats{line}\n\
             {}\n\
             Reserve address: {address}",
            self.id.0,
            self.sats(),
            self.sources()
        );
        (step, ScreenText::new(above, format!("{row}\n{GO_BACK}")))
    }

    fn prompt_or_confirm(&self, step: &Step) -> Option<ScreenText> {
        let is_made = matches!(self.payout, CustodyReservePayout::Made { .. });
        match step {
            Step::Address if !is_made => Some(self.address_prompt()),
            Step::ConfirmAddress {
                address,
                says_it_returns_payout,
            } if !is_made => Some(self.confirm_address(address, *says_it_returns_payout)),
            Step::OnchainFee if is_made => Some(ScreenText::new(ONCHAIN_FEE_PROMPT, GO_BACK)),
            Step::ConfirmFee(onchain_fee) if is_made => Some(self.confirm_fee(*onchain_fee)),
            _ => None,
        }
    }

    fn address_prompt(&self) -> ScreenText {
        let prompt = format!(
            "Enter lot {}'s reserve address, a new address outside the inventory wallet.",
            self.id.0
        );
        ScreenText::new(prompt, GO_BACK)
    }

    fn confirm_address(&self, address: &MainnetAddress, returns_payout: bool) -> ScreenText {
        let returns = if returns_payout {
            "\nConfirm returns this payout. \
             Its address and the acquisition fee cannot change after that."
        } else {
            ""
        };
        let above = format!(
            "Confirm this reserve address for lot {}.\n\
             {address}\n\
             {}{returns}",
            self.id.0,
            self.sources()
        );
        ScreenText::new(above, CONFIRM_ROWS)
    }

    fn confirm_fee(&self, onchain_fee: Sats) -> ScreenText {
        let above = format!(
            "Acknowledge this custody-reserve payout of lot {}.\n\
             Custody-reserve payout: {} sats\n\
             On-chain fee: {onchain_fee} sats",
            self.id.0,
            self.sats()
        );
        ScreenText::new(above, ACKNOWLEDGEMENT_ROWS)
    }
}

fn owed(lots: &[(LotId, Lot)]) -> impl Iterator<Item = Owed<'_>> {
    lots.iter().filter_map(|(id, lot)| {
        let payout = lot.custody_reserve_payout()?;
        let id = *id;
        Some(Owed { id, lot, payout })
    })
}

fn owed_by(lot: LotId, lots: &[(LotId, Lot)]) -> Option<Owed<'_>> {
    owed(lots).find(|owed| owed.id == lot)
}

pub(super) fn count(lots: &[(LotId, Lot)]) -> usize {
    owed(lots).count()
}

fn list(lots: &[(LotId, Lot)]) -> Option<(Payouts, ScreenText)> {
    let lines = owed(lots).zip(1..);
    let lines =
        lines.map(|(owed, number)| format!("{number}. Lot {} — {} sats\n", owed.id.0, owed.sats()));
    let rows = lines.collect::<String>() + GO_BACK;
    let screen = ScreenText::new("Choose the custody-reserve payout to open.", rows);
    let listed: Vec<_> = owed(lots).map(|owed| owed.id).collect();
    (!listed.is_empty()).then_some((Payouts::CustodyReserve(State::List(listed)), screen))
}

pub(super) fn open(lots: &[(LotId, Lot)]) -> (Payouts, ScreenText) {
    list(lots).unwrap_or_else(|| {
        let screen = ScreenText::new("There is no custody-reserve payout.", PAYOUTS);
        (Payouts::Payouts, screen)
    })
}

const fn at(lot: LotId, step: Step) -> Payouts {
    Payouts::CustodyReserve(State::Payout(lot, step))
}

fn open_payout(lot: LotId, lots: &[(LotId, Lot)]) -> (Payouts, ScreenText) {
    let Some(owed) = owed_by(lot, lots) else {
        return open(lots);
    };
    let (step, screen) = owed.open();
    (at(lot, step), screen)
}

fn show(lot: LotId, step: Step, lots: &[(LotId, Lot)]) -> (Payouts, ScreenText) {
    let screen = owed_by(lot, lots).and_then(|owed| owed.prompt_or_confirm(&step));
    match screen {
        Some(screen) => (at(lot, step), screen),
        None => open_payout(lot, lots),
    }
}

fn not_accepted((state, screen): (Payouts, ScreenText)) -> (Payouts, ScreenText) {
    (state, screen.below(NOT_ACCEPTED))
}

/// Whether the reserve address makes the payout due, and BB then returns it: with the plugin off,
/// and on a restored lot.
fn returns_payout(lot: LotId, lots: &[(LotId, Lot)], electrum: Option<&impl ElectrumRpc>) -> bool {
    let owed = owed_by(lot, lots);
    owed.is_some_and(|owed| {
        let returns = electrum.is_none() || owed.lot.is_restored();
        returns && owed.lot.reserve_address_makes_payout_due()
    })
}

fn give_address(
    lot: LotId,
    address: MainnetAddress,
    write: &mut Write<'_>,
    electrum: Option<&payout::InWrite<'_, impl ElectrumRpc>>,
    now: Time,
) -> Result<(Payouts, ScreenText), Error> {
    let given = payout::give_reserve_address(write, lot, address, electrum, now)?;
    let reply = match given.map(|given| given.returned_custody_reserve_sats) {
        None => NOT_ACCEPTED.to_owned(),
        Some(None) => "Reserve address recorded.".to_owned(),
        Some(Some(sats)) => format!("Custody-reserve payout of {sats} sats returned."),
    };
    let (state, screen) = open_payout(lot, &write.lots()?);
    Ok((state, screen.below(&reply)))
}

fn acknowledge(
    lot: LotId,
    onchain_fee: Option<Sats>,
    lots: &[(LotId, Lot)],
    write: &mut Write<'_>,
    electrum: Option<&payout::InWrite<'_, impl ElectrumRpc>>,
    now: Time,
) -> Result<(Payouts, ScreenText), Error> {
    let mut reply = NOT_ACCEPTED.to_owned();
    if let Some(owed) = owed_by(lot, lots)
        && let CustodyReservePayout::Made { id, .. } = owed.payout
        && payout::acknowledge(write, lot, id, onchain_fee, electrum, now)?.is_some()
    {
        reply = format!(
            "Custody-reserve payout of {} sats acknowledged.",
            owed.sats()
        );
    }
    let left = list(&write.lots()?);
    let (state, screen) = left.unwrap_or_else(|| (Payouts::Payouts, ScreenText::new("", PAYOUTS)));
    Ok((state, screen.below(&reply)))
}

impl State {
    pub(super) fn answer(
        self,
        text: &str,
        lots: &[(LotId, Lot)],
        write: &mut Write<'_>,
        electrum: Option<&payout::InWrite<'_, impl ElectrumRpc>>,
        now: Time,
    ) -> Result<(Payouts, ScreenText), Error> {
        let (lot, step) = match (self, text) {
            (Self::List(_), "0") => return Ok((Payouts::Payouts, ScreenText::new("", PAYOUTS))),
            (Self::List(rows), _) => {
                let opened = row(&rows, text).map(|lot| open_payout(*lot, lots));
                return Ok(opened.unwrap_or_else(|| open(lots)));
            }
            (Self::Payout(lot, step), _) => (lot, step),
        };
        let confirm = |address| {
            let step = Step::ConfirmAddress {
                address,
                says_it_returns_payout: returns_payout(lot, lots, electrum),
            };
            show(lot, step, lots)
        };
        Ok(match (step, text) {
            (Step::NotMade | Step::Made, "0") => open(lots),
            (Step::NotMade, "1") | (Step::ConfirmAddress { .. }, "0") => {
                show(lot, Step::Address, lots)
            }
            (Step::Made, "1") if owed_by(lot, lots).is_some_and(|owed| owed.is_sent()) => {
                acknowledge(lot, None, lots, write, electrum, now)?
            }
            (Step::Made, "1") | (Step::ConfirmFee(_), "0") => show(lot, Step::OnchainFee, lots),
            (Step::Address, "0") => match owed_by(lot, lots).map(|owed| owed.payout) {
                Some(CustodyReservePayout::NoAddress) => open(lots),
                _ => open_payout(lot, lots),
            },
            (Step::Address, _) => match text.parse() {
                Ok(address) => confirm(address),
                Err(_) => not_accepted(show(lot, Step::Address, lots)),
            },
            (
                Step::ConfirmAddress {
                    address,
                    says_it_returns_payout: false,
                },
                "1",
            ) if returns_payout(lot, lots, electrum) => confirm(address),
            (Step::ConfirmAddress { address, .. }, "1") => {
                give_address(lot, address, write, electrum, now)?
            }
            (Step::OnchainFee, "0") => open_payout(lot, lots),
            (Step::OnchainFee, _) => match onchain_fee(text) {
                Some(onchain_fee) => show(lot, Step::ConfirmFee(onchain_fee), lots),
                None => not_accepted(show(lot, Step::OnchainFee, lots)),
            },
            (Step::ConfirmFee(onchain_fee), "2") => {
                acknowledge(lot, Some(onchain_fee), lots, write, electrum, now)?
            }
            (step, _) => show(lot, step, lots),
        })
    }

    pub(super) fn stored(&self) -> Value {
        let (lot, step) = match self {
            Self::List(rows) => {
                let rows = rows.iter().map(|lot| lot.0);
                return json!({
                    "screen": "Custody-reserve payouts",
                    "rows": rows.collect::<Vec<_>>(),
                });
            }
            Self::Payout(lot, step) => (lot.0, step),
        };
        match step {
            Step::Address => json!({ "screen": "Reserve address", "lot": lot }),
            Step::ConfirmAddress {
                address,
                says_it_returns_payout,
            } => json!({
                "screen": "Reserve address confirm",
                "lot": lot,
                "address": address.as_str(),
                "returns payout": says_it_returns_payout,
            }),
            Step::NotMade => json!({ "screen": "Custody-reserve payout not made", "lot": lot }),
            Step::Made => json!({ "screen": "Custody-reserve payout", "lot": lot }),
            Step::OnchainFee => json!({ "screen": "Custody-reserve on-chain fee", "lot": lot }),
            Step::ConfirmFee(onchain_fee) => json!({
                "screen": "Custody-reserve payout acknowledgement",
                "lot": lot,
                "onchain fee": onchain_fee.get(),
            }),
        }
    }

    pub(super) fn from_stored(screen: &str, stored: &Value) -> Option<Self> {
        let lot = |value: &Value| Some(LotId(u32::try_from(value.as_u64()?).ok()?));
        if screen == "Custody-reserve payouts" {
            let rows = stored.get("rows")?.as_array()?.iter();
            return Some(Self::List(rows.map(lot).collect::<Option<_>>()?));
        }
        let step = match screen {
            "Reserve address" => Step::Address,
            "Reserve address confirm" => Step::ConfirmAddress {
                address: stored.get("address")?.as_str()?.parse().ok()?,
                says_it_returns_payout: stored.get("returns payout")?.as_bool()?,
            },
            "Custody-reserve payout not made" => Step::NotMade,
            "Custody-reserve payout" => Step::Made,
            "Custody-reserve on-chain fee" => Step::OnchainFee,
            "Custody-reserve payout acknowledgement" => {
                Step::ConfirmFee(stored.get("onchain fee")?.as_u64()?.into())
            }
            _ => return None,
        };
        Some(Self::Payout(lot(stored.get("lot")?)?, step))
    }
}
