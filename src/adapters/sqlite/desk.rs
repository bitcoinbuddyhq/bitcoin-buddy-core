use rusqlite::Connection;

use super::{Database, Error, Write};
use crate::domain::DefaultMinimumBuy;
use crate::domain::lot::Time;
use crate::domain::money::Fiat;

impl Database {
    pub(crate) fn default_minimum_buy(&self) -> Result<DefaultMinimumBuy, Error> {
        default_minimum_buy(&self.connection)
    }
}

impl Write<'_> {
    pub(crate) fn default_minimum_buy(&self) -> Result<DefaultMinimumBuy, Error> {
        default_minimum_buy(&self.transaction)
    }

    /// Records `minimum` as a change at `at`, and raises each default trade amount below it to it,
    /// except a deactivated P1's.
    pub(crate) fn set_default_minimum_buy(
        &mut self,
        minimum: DefaultMinimumBuy,
        at: Time,
    ) -> Result<(), Error> {
        let minimum = minimum.get().get().cast_signed();
        self.transaction
            .execute("UPDATE desk SET default_minimum_buy = ?1", (minimum,))?;
        self.transaction.execute(
            "UPDATE p1 SET default_trade_amount = ?1
            WHERE deactivated = 0 AND default_trade_amount < ?1",
            (minimum,),
        )?;
        self.changed(at)
    }
}

fn default_minimum_buy(connection: &Connection) -> Result<DefaultMinimumBuy, Error> {
    let minimum = "SELECT default_minimum_buy FROM desk";
    let minimum: i64 = connection.query_row(minimum, (), |row| row.get(0))?;
    let minimum = DefaultMinimumBuy::try_from(Fiat::from(minimum.cast_unsigned()));
    Ok(minimum.expect("BB reads only the default minimum buys it wrote"))
}
