//! P2 turns the Electrum plugin on and off.

use super::payout::sent_payouts;
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{Lot, LotId, PayoutKind};
use crate::domain::money::Sats;
use crate::ports::{Confirmations, ElectrumRpc};

/// What BB knows of the payouts it sent, as P2 turns the Electrum plugin off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnedOff {
    /// Each sent payout with no confirmation, acknowledged or not, in the order BB recorded them.
    /// Empty when the plugin was already off.
    NotConfirmed(Vec<UnconfirmedPayout>),
    /// The daemon gave no answer about one of them, so BB cannot tell which are confirmed.
    CannotTell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnconfirmedPayout {
    pub lot: LotId,
    pub kind: PayoutKind,
    pub sats: Sats,
}

/// The plugin is on whether or not the daemon answers. Returns whether it did.
pub(super) fn turn_on(write: &mut Write<'_>, daemon: &impl ElectrumRpc) -> Result<bool, Error> {
    write.set_electrum_plugin(true)?;
    Ok(daemon.answers())
}

/// The plugin is off whatever the daemon answers.
pub(super) fn turn_off(
    write: &mut Write<'_>,
    daemon: &impl ElectrumRpc,
) -> Result<TurnedOff, Error> {
    if !write.electrum_plugin_is_on()? {
        return Ok(TurnedOff::NotConfirmed(vec![]));
    }
    let turned_off = not_confirmed(&write.lots()?, daemon);
    write.set_electrum_plugin(false)?;
    Ok(turned_off)
}

/// Asks the daemon about each sent payout, up to the first it gives no answer about.
fn not_confirmed(lots: &[(LotId, Lot)], daemon: &impl ElectrumRpc) -> TurnedOff {
    let mut not_confirmed = vec![];
    for (lot, payout) in sent_payouts(lots) {
        match daemon.confirmations(&payout.transaction.txid) {
            Confirmations::InWallet(1..) => {}
            Confirmations::InWallet(0) | Confirmations::NotInWallet => {
                not_confirmed.push(UnconfirmedPayout {
                    lot,
                    kind: payout.kind,
                    sats: payout.sats,
                });
            }
            Confirmations::NoAnswer => return TurnedOff::CannotTell,
        }
    }
    TurnedOff::NotConfirmed(not_confirmed)
}
