use rusqlite::{Connection, OptionalExtension};

use super::{Database, Error, Write};
use crate::domain::BasePremiumRange;
use crate::domain::lot::Time;
use crate::domain::money::Percent;

impl Database {
    pub(crate) fn base_premium_range(&self) -> Result<BasePremiumRange, Error> {
        base_premium_range(&self.connection)
    }
}

impl Write<'_> {
    pub(crate) fn base_premium_range(&self) -> Result<BasePremiumRange, Error> {
        base_premium_range(&self.transaction)
    }

    /// Changes no recorded base premium.
    pub(crate) fn replace_base_premium_range(
        &mut self,
        range: BasePremiumRange,
        at: Time,
    ) -> Result<(), Error> {
        self.transaction.execute(
            "INSERT INTO base_premium_range (id, lowest, highest) VALUES (1, ?1, ?2)
            ON CONFLICT (id) DO UPDATE SET lowest = excluded.lowest, highest = excluded.highest",
            (
                range.lowest().to_hundredths(),
                range.highest().to_hundredths(),
            ),
        )?;
        self.changed(at)
    }
}

fn base_premium_range(connection: &Connection) -> Result<BasePremiumRange, Error> {
    let range = connection.query_row(
        "SELECT lowest, highest FROM base_premium_range",
        (),
        |row| <(u32, u32)>::try_from(row),
    );
    let Some((lowest, highest)) = range.optional()? else {
        return Ok(BasePremiumRange::default());
    };
    let range = BasePremiumRange::new(Percent::hundredths(lowest), Percent::hundredths(highest));
    Ok(range.expect("BB reads only the base premium range it wrote"))
}
