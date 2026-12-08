//! Which sale is open, across every lot.

use crate::P1Id;
use crate::lot::{Lot, LotEventId, LotId, SaleOpened};

/// A sale, by the lot that holds it and the lot event that opened it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaleRef {
    pub lot: LotId,
    pub sale: LotEventId,
}

/// Each open sale of every lot, oldest lot first.
pub fn open_sales(lots: &[(LotId, Lot)]) -> impl Iterator<Item = (SaleRef, &SaleOpened)> {
    lots.iter().flat_map(|(lot, held)| {
        let open = held.open_sales();
        open.map(|(sale, opened)| (SaleRef { lot: *lot, sale }, opened))
    })
}

/// The open sale of `p1`, on any lot.
#[must_use]
pub fn open_sale_of(p1: P1Id, lots: &[(LotId, Lot)]) -> Option<(SaleRef, &SaleOpened)> {
    open_sales(lots).find(|(_, opened)| opened.p1 == p1)
}
