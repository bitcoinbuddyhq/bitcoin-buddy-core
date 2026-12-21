use rusqlite::{Connection, OptionalExtension};

use super::currency::desk_currency;
use super::{Database, Error, Write};
use crate::domain::lot::Time;
use crate::domain::minimum_buy::DefaultMinimumBuy;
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

    pub(crate) fn forget_default_minimum_buy(&mut self, at: Time) -> Result<(), Error> {
        let forgotten = self
            .transaction
            .execute("DELETE FROM default_minimum_buy", ())?;
        if forgotten > 0 {
            self.changed(at)?;
        }
        Ok(())
    }

    /// Also raises each lower default trade amount to `minimum`, except a deactivated P1's.
    pub(crate) fn replace_default_minimum_buy(
        &mut self,
        minimum: DefaultMinimumBuy,
        at: Time,
    ) -> Result<(), Error> {
        let fiat = minimum.get().get().cast_signed();
        self.transaction.execute(
            "INSERT INTO default_minimum_buy (id, fiat) VALUES (1, ?1)
            ON CONFLICT (id) DO UPDATE SET fiat = excluded.fiat",
            (fiat,),
        )?;
        self.transaction.execute(
            "UPDATE p1 SET default_trade_amount = ?1
            WHERE default_trade_amount < ?1 AND deactivated = 0",
            (fiat,),
        )?;
        self.changed(at)
    }
}

fn default_minimum_buy(connection: &Connection) -> Result<DefaultMinimumBuy, Error> {
    let fiat = connection.query_row("SELECT fiat FROM default_minimum_buy", (), |row| {
        row.get::<_, i64>(0)
    });
    let currency = desk_currency(connection)?;
    let Some(fiat) = fiat.optional()? else {
        return Ok(DefaultMinimumBuy::lowest(currency));
    };
    let minimum = DefaultMinimumBuy::new(Fiat::from(fiat.cast_unsigned()), currency);
    Ok(minimum.expect("BB reads only the default minimum buy it wrote"))
}
