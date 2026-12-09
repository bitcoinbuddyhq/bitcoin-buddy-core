use crate::lot::{Lot, LotId, LotState};
use crate::money::{Fiat, Sats};
use crate::sale;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    /// Summed over the lot set.
    pub saleable_sats: Sats,
    /// Across every lot, the same count as Open sales `(n)`.
    pub open_sales: usize,
    /// Summed over the lot set.
    pub reserved_fiat: Fiat,
    /// Summed over the open lots, the ones a P1 can still buy from.
    pub purchase_cost_left: Fiat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LotSet {
    OpenOrWithAnOpenSale,
    LotsWithAnOpenSale,
    OfferedLots,
    EndedLots,
}

impl LotSet {
    fn of(lots: &[(LotId, Lot)]) -> Self {
        let any = |holds: fn(&Lot) -> bool| lots.iter().any(|(_, lot)| holds(lot));
        if any(|lot| lot.state() == LotState::Open) {
            Self::OpenOrWithAnOpenSale
        } else if any(has_an_open_sale) {
            Self::LotsWithAnOpenSale
        } else if any(|lot| lot.state() == LotState::Offered) {
            Self::OfferedLots
        } else {
            Self::EndedLots
        }
    }

    fn holds(self, lot: &Lot) -> bool {
        match self {
            Self::OpenOrWithAnOpenSale => lot.state() == LotState::Open || has_an_open_sale(lot),
            Self::LotsWithAnOpenSale => has_an_open_sale(lot),
            Self::OfferedLots => lot.state() == LotState::Offered,
            Self::EndedLots => matches!(
                lot.state(),
                LotState::SettlementPending | LotState::Locked | LotState::ClosedAtLoss
            ),
        }
    }
}

fn has_an_open_sale(lot: &Lot) -> bool {
    lot.open_sales().next().is_some()
}

impl Status {
    #[must_use]
    pub fn of(lots: &[(LotId, Lot)]) -> Self {
        let set = LotSet::of(lots);
        let each = || lots.iter().map(|(_, lot)| lot);
        let in_set = || each().filter(|lot| set.holds(lot));
        let open = each().filter(|lot| lot.state() == LotState::Open);
        Self {
            saleable_sats: in_set().map(Lot::saleable_sats).sum(),
            open_sales: sale::open_sales(lots).count(),
            reserved_fiat: in_set().map(Lot::reserved_fiat).sum(),
            purchase_cost_left: open.map(Lot::purchase_cost_left).sum(),
        }
    }
}
