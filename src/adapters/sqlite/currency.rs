use rusqlite::{Connection, OptionalExtension};

use super::{Error, Write};
use crate::domain::currency::Currency;
use crate::domain::lot::Time;

/// Each desk currency with the name BB stores it by.
const NAMES: [(Currency, &str); 2] = [(Currency::Rupees, "rupees"), (Currency::Dollars, "dollars")];

impl Write<'_> {
    pub(crate) fn desk_currency(&self) -> Result<Currency, Error> {
        desk_currency(&self.transaction)
    }

    /// Also sets the default minimum buy to the lowest of `currency`, and drops the kept spot.
    pub(crate) fn replace_desk_currency(
        &mut self,
        currency: Currency,
        at: Time,
    ) -> Result<(), Error> {
        let named = NAMES.iter().find(|(each, _)| *each == currency);
        let name = named.expect("NAMES lists every desk currency").1;
        self.transaction.execute(
            "INSERT INTO desk_currency (id, name) VALUES (1, ?1)
            ON CONFLICT (id) DO UPDATE SET name = excluded.name",
            (name,),
        )?;
        self.transaction
            .execute("DELETE FROM default_minimum_buy", ())?;
        self.transaction.execute("DELETE FROM kept_spot", ())?;
        self.changed(at)
    }
}

pub(super) fn desk_currency(connection: &Connection) -> Result<Currency, Error> {
    let name = connection.query_row("SELECT name FROM desk_currency", (), |row| {
        row.get::<_, String>(0)
    });
    let Some(name) = name.optional()? else {
        return Ok(Currency::default());
    };
    let named = NAMES.iter().find(|(_, each)| *each == name);
    Ok(named.expect("BB reads only the desk currency it wrote").0)
}
