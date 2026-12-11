use super::SpotSource;
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{CustodyMode, LotEvent, OpenedBy, SaleCustody, SaleOpened, Time};
use crate::domain::money::{Fiat, Rupees};
use crate::domain::pricing::{self, NoSale, Priced};
use crate::domain::sale::{self, SaleRef};
use crate::domain::{DefaultMinimumBuy, MainnetAddress, SignalNumber};
use crate::ports::PriceOracle;

/// What a P1 asks the open-a-sale command to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// A named fiat amount, at the price now.
    Fiat(Fiat),
    /// A fiat amount at the price the P1 last saw. At any other price no sale opens.
    AtPrice(Priced),
}

impl Request {
    const fn fiat(self) -> Fiat {
        match self {
            Self::Fiat(fiat) => fiat,
            Self::AtPrice(priced) => priced.fiat,
        }
    }

    fn is_at(self, priced: Priced) -> bool {
        let Self::AtPrice(asked) = self else {
            return true;
        };
        asked.fiat == priced.fiat
            && asked.premium == priced.premium
            && asked.price.is_same_rate(priced.price)
    }
}

/// What the open-a-sale command did. Only `Opened` changes the lot ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaleOutcome {
    /// A sale opened on `sale.lot`. Its fiat is reserved, and its sale allocation is taken.
    Opened {
        sale: SaleRef,
        priced: Priced,
    },
    /// The P1 is in self-custody and gave no destination, at the price asked.
    AddressNeeded,
    /// The price now is not the one asked at. It is the one here.
    PriceMoved(Priced),
    /// This P1 already has an open sale, on this lot or another.
    HasOpenSale(SaleRef),
    NoSale(NoSale),
}

pub(super) fn open_sale(
    write: &mut Write<'_>,
    spot: SpotSource<'_, impl PriceOracle>,
    number: &SignalNumber,
    request: Request,
    destination: Option<MainnetAddress>,
) -> Result<Option<SaleOutcome>, Error> {
    let Some(p1) = write.p1(number)?.filter(|p1| !p1.deactivated) else {
        return Ok(None);
    };
    let id = write.p1_id(number)?.expect("a recorded P1 has an id");
    let lots = write.lots()?;
    if let Some(open) = sale::open_sale_of(id, &lots) {
        return Ok(Some(SaleOutcome::HasOpenSale(open.sale)));
    }
    let now = spot.now;
    let spot = spot.spot(write)?;
    let minimum = DefaultMinimumBuy::default();
    let opening = match pricing::opening(p1.base_premium, request.fiat(), spot, &lots, minimum) {
        Ok(opening) => opening,
        Err(why) => return Ok(Some(SaleOutcome::NoSale(why))),
    };
    let priced = opening.priced;
    if !request.is_at(priced) {
        return Ok(Some(SaleOutcome::PriceMoved(priced)));
    }
    let custody = match (p1.custody_mode, destination) {
        (CustodyMode::Custody, _) => SaleCustody::Custody,
        (CustodyMode::SelfCustody, Some(destination)) => SaleCustody::SelfCustody { destination },
        (CustodyMode::SelfCustody, None) => return Ok(Some(SaleOutcome::AddressNeeded)),
    };
    let opened = SaleOpened {
        opened_by: OpenedBy::P1,
        p1: id,
        custody,
        fiat: priced.fiat,
        sats: priced.sats(),
        price: priced.price,
    };
    let place = write.append(opening.lot, now, LotEvent::SaleOpened(opened))?;
    super::menu::drop_offer(write, number)?;
    let sale = SaleRef {
        lot: opening.lot,
        sale: place,
    };
    Ok(Some(SaleOutcome::Opened { sale, priced }))
}

pub(super) fn mark_paid(
    write: &mut Write<'_>,
    number: &SignalNumber,
    now: Time,
) -> Result<Option<SaleRef>, Error> {
    let Some(p1) = write.p1(number)? else {
        return Ok(None);
    };
    let id = write.p1_id(number)?.expect("a recorded P1 has an id");
    let lots = write.lots()?;
    let Some(open) = sale::open_sale_of(id, &lots).filter(|open| !open.marked_paid) else {
        return Ok(None);
    };
    let notice = format!(
        "{} marked I've paid on a sale of {}. Check {}, then confirm the fiat in Open sales.",
        p1.nickname,
        Rupees(open.opened.fiat),
        open.fiat_account,
    );
    let sale = open.sale;
    write.append(sale.lot, now, LotEvent::IvePaid { sale: sale.sale })?;
    if let Some(p2) = write.p2()? {
        write.queue(&p2, &notice, None)?;
    }
    Ok(Some(sale))
}
