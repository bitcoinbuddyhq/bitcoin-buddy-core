use rusqlite::{Connection, OptionalExtension};

use super::{Error, Write};
use crate::domain::currency::Currency;

/// Each desk currency with the name BB stores it by.
const NAMES: [(Currency, &str); 2] = [(Currency::Rupees, "rupees"), (Currency::Dollars, "dollars")];

impl Write<'_> {
    pub(crate) fn desk_currency(&self) -> Result<Currency, Error> {
        desk_currency(&self.transaction)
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
