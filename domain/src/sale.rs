//! Which sale is open, across every lot.

use crate::P1Id;
use crate::lot::{Lot, LotEventId, LotId, SaleOpened, SaleState};

/// A sale, by the lot that holds it and the lot event that opened it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaleRef {
    pub lot: LotId,
    pub sale: LotEventId,
}

#[derive(Clone, Copy, Debug)]
pub struct OpenSale<'a> {
    pub sale: SaleRef,
    pub opened: &'a SaleOpened,
    pub fiat_account: &'a str,
    pub marked_paid: bool,
}

/// Each open sale of every lot, oldest lot first.
pub fn open_sales(lots: &[(LotId, Lot)]) -> impl Iterator<Item = OpenSale<'_>> {
    lots.iter().flat_map(|(lot, held)| {
        held.open_sales().map(move |(sale, opened)| OpenSale {
            sale: SaleRef { lot: *lot, sale },
            opened,
            fiat_account: &held.recorded().fiat_account,
            marked_paid: held.sale_state(sale) == Some(SaleState::Open { marked_paid: true }),
        })
    })
}

/// The open sale of `p1`, on any lot.
#[must_use]
pub fn open_sale_of(p1: P1Id, lots: &[(LotId, Lot)]) -> Option<OpenSale<'_>> {
    open_sales(lots).find(|open| open.opened.p1 == p1)
}
