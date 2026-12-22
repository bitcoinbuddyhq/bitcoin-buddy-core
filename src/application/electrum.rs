//! P2 turns the Electrum plugin on and off.

use crate::adapters::sqlite::{Error, Write};
use crate::ports::ElectrumRpc;

/// The plugin is on whether or not the daemon answers. Returns whether it did.
pub(super) fn turn_on(write: &mut Write<'_>, daemon: &impl ElectrumRpc) -> Result<bool, Error> {
    write.set_electrum_plugin(true)?;
    Ok(daemon.answers())
}

pub(super) fn turn_off(write: &mut Write<'_>) -> Result<(), Error> {
    write.set_electrum_plugin(false)
}
