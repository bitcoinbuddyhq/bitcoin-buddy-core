use rusqlite::{Connection, OptionalExtension};

use super::{Error, Write};
use crate::domain::currency::Currency;

/// Each desk currency with the name BB stores it by.
const NAMES: [(Currency, &str); 2] = [(Currency::Rupees, "rupees"), (Currency::Dollars, "dollars")];

impl Write<'_> {
    /// The desk currency P2 picked, or none before P2 picks.
    pub(crate) fn picked_desk_currency(&self) -> Result<Option<Currency>, Error> {
        picked_desk_currency(&self.transaction)
    }

    /// The desk currency. Rupees before P2 picks, when BB shows and records nothing in it.
    pub(crate) fn desk_currency(&self) -> Result<Currency, Error> {
        desk_currency(&self.transaction)
    }

    /// Records `currency` as the desk currency unless P2 picked one before, and says whether it
    /// did.
    pub(crate) fn pick_desk_currency(&mut self, currency: Currency) -> Result<bool, Error> {
        let named = NAMES.iter().find(|(each, _)| *each == currency);
        let name = named.expect("NAMES lists every desk currency").1;
        let picked = self.transaction.execute(
            "INSERT INTO desk_currency (id, name) VALUES (1, ?1) ON CONFLICT (id) DO NOTHING",
            (name,),
        )?;
        Ok(picked == 1)
    }
}

pub(super) fn desk_currency(connection: &Connection) -> Result<Currency, Error> {
    Ok(picked_desk_currency(connection)?.unwrap_or_default())
}

fn picked_desk_currency(connection: &Connection) -> Result<Option<Currency>, Error> {
    let name = connection.query_row("SELECT name FROM desk_currency", (), |row| {
        row.get::<_, String>(0)
    });
    Ok(name.optional()?.map(|name| {
        let named = NAMES.iter().find(|(_, each)| *each == name);
        named.expect("BB reads only the desk currency it wrote").0
    }))
}
