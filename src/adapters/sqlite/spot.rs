use rusqlite::OptionalExtension;

use super::{Error, Write};
use crate::domain::lot::Time;
use crate::domain::money::{Fiat, FiatPerBitcoin, Sats};
use crate::domain::pricing::KeptSpot;

impl Write<'_> {
    /// The last spot BB fetched, or none before the first.
    pub(crate) fn kept_spot(&self) -> Result<Option<KeptSpot>, Error> {
        let kept =
            self.transaction
                .query_row("SELECT fiat, sats, fetched FROM kept_spot", (), |row| {
                    <(i64, i64, i64)>::try_from(row)
                });
        Ok(kept.optional()?.map(|(fiat, sats, fetched)| {
            let (fiat, sats) = (Fiat::from(fiat.cast_unsigned()), sats.cast_unsigned());
            let spot = FiatPerBitcoin::new(fiat, Sats::from(sats));
            KeptSpot {
                spot: spot.expect("BB keeps only the spots it fetched"),
                fetched: Time(fetched),
            }
        }))
    }

    pub(crate) fn forget_kept_spot(&mut self) -> Result<(), Error> {
        self.transaction.execute("DELETE FROM kept_spot", ())?;
        Ok(())
    }

    /// Keeps `kept` in place of the spot kept before it.
    pub(crate) fn keep_spot(&mut self, kept: KeptSpot) -> Result<(), Error> {
        let (fiat, sats) = kept.spot.ratio();
        let sats = u64::try_from(sats.get()).expect("a rate's sats fit a u64");
        self.transaction.execute(
            "INSERT INTO kept_spot (id, fiat, sats, fetched) VALUES (1, ?1, ?2, ?3)
            ON CONFLICT (id) DO UPDATE
            SET fiat = excluded.fiat, sats = excluded.sats, fetched = excluded.fetched",
            (fiat.get().cast_signed(), sats.cast_signed(), kept.fetched.0),
        )?;
        Ok(())
    }
}
