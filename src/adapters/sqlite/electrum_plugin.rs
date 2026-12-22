use rusqlite::{Connection, OptionalExtension};

use super::{Database, Error, Write};

impl Database {
    pub(crate) fn electrum_plugin_is_on(&self) -> Result<bool, Error> {
        electrum_plugin_is_on(&self.connection)
    }
}

impl Write<'_> {
    pub(crate) fn electrum_plugin_is_on(&self) -> Result<bool, Error> {
        electrum_plugin_is_on(&self.transaction)
    }

    /// No backup falls due for this, because the daemon is on this phone.
    pub(crate) fn set_electrum_plugin(&mut self, is_on: bool) -> Result<(), Error> {
        self.transaction.execute(
            "INSERT INTO electrum_plugin (id, is_on) VALUES (1, ?1)
            ON CONFLICT (id) DO UPDATE SET is_on = excluded.is_on",
            (is_on,),
        )?;
        Ok(())
    }
}

/// Off until P2 turns it on.
fn electrum_plugin_is_on(connection: &Connection) -> Result<bool, Error> {
    let is_on = connection.query_row("SELECT is_on FROM electrum_plugin", (), |row| row.get(0));
    Ok(is_on.optional()?.unwrap_or(false))
}
