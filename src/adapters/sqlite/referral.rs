use std::collections::BTreeMap;

use super::{Database, Error, Write};
use crate::domain::lot::{LotEventId, LotId};
use crate::domain::money::Sats;

impl Database {
    /// Each P1C sale's referral commission sats, as `lot` allocated them when it locked.
    pub(crate) fn referral_commission_sats(
        &self,
        lot: LotId,
    ) -> Result<BTreeMap<LotEventId, Sats>, Error> {
        let mut sales = self.connection.prepare_cached(
            "SELECT referral_commission.sale, referral_commission.sats
            FROM referral_commission JOIN lot_event ON lot_event.place = referral_commission.sale
            WHERE lot_event.lot = ?1",
        )?;
        let rows = sales.query_map((lot.0,), |row| {
            let (sale, sats) = <(u32, i64)>::try_from(row)?;
            Ok((LotEventId(sale), Sats::from(sats.cast_unsigned())))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

impl Write<'_> {
    pub(crate) fn allocate_referral_commission_sats(
        &mut self,
        sales: &BTreeMap<LotEventId, Sats>,
    ) -> Result<(), Error> {
        let mut insert = self
            .transaction
            .prepare_cached("INSERT INTO referral_commission (sale, sats) VALUES (?1, ?2)")?;
        for (sale, sats) in sales {
            let sats = u64::try_from(sats.get()).expect("referral commission sats fit a u64");
            insert.execute((sale.0, sats.cast_signed()))?;
        }
        Ok(())
    }
}
