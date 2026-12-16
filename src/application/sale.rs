use super::{SpotSource, menu};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::{
    CustodyMode, LotEvent, LotId, NoAcceptance, OpenedBy, SaleCustody, SaleOpened, Time,
};
use crate::domain::money::{Fiat, Rupees};
use crate::domain::pricing::{self, NoSale, Priced};
use crate::domain::sale::{self, SaleRef};
use crate::domain::{MainnetAddress, SignalNumber};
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

/// What the accept-an-offer command did. Only `Opened` changes the lot ledger and drops the offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptanceOutcome {
    /// A sale opened on the offered lot, at the offer's fiat and sats.
    Opened(SaleRef),
    /// The P1 is in self-custody and gave no destination.
    AddressNeeded,
    /// This P1 already has an open sale, on this lot or another.
    HasOpenSale(SaleRef),
    NoOffer,
    NoSale(NoAcceptance),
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
    let minimum = write.default_minimum_buy()?;
    let opening = match pricing::opening(p1.base_premium, request.fiat(), minimum, spot, &lots) {
        Ok(opening) => opening,
        Err(why) => return Ok(Some(SaleOutcome::NoSale(why))),
    };
    let priced = opening.priced;
    if !request.is_at(priced) {
        return Ok(Some(SaleOutcome::PriceMoved(priced)));
    }
    let Some(custody) = custody(p1.custody_mode, destination) else {
        return Ok(Some(SaleOutcome::AddressNeeded));
    };
    let opened = SaleOpened {
        opened_by: OpenedBy::P1,
        p1: id,
        custody,
        fiat: priced.fiat,
        sats: priced.sats(),
        price: priced.price,
    };
    let sale = append_sale_and_drop_offer(write, number, opening.lot, opened, now)?;
    Ok(Some(SaleOutcome::Opened { sale, priced }))
}

pub(super) fn accept_offer(
    write: &mut Write<'_>,
    number: &SignalNumber,
    destination: Option<MainnetAddress>,
    now: Time,
) -> Result<Option<AcceptanceOutcome>, Error> {
    let Some(p1) = write.p1(number)?.filter(|p1| !p1.deactivated) else {
        return Ok(None);
    };
    let id = write.p1_id(number)?.expect("a recorded P1 has an id");
    if let Some(open) = sale::open_sale_of(id, &write.lots()?) {
        return Ok(Some(AcceptanceOutcome::HasOpenSale(open.sale)));
    }
    let Some((lot, priced)) = menu::stored_offer(write, number)? else {
        return Ok(Some(AcceptanceOutcome::NoOffer));
    };
    let (fiat, sats) = (priced.fiat, priced.sats());
    let offered = write.lot(lot)?.expect("BB offers only a recorded lot");
    if let Err(why) = offered.takes_offer_acceptance(fiat, sats, now) {
        return Ok(Some(AcceptanceOutcome::NoSale(why)));
    }
    let Some(custody) = custody(p1.custody_mode, destination) else {
        return Ok(Some(AcceptanceOutcome::AddressNeeded));
    };
    let opened = SaleOpened {
        opened_by: OpenedBy::OfferAcceptance,
        p1: id,
        custody,
        fiat,
        sats,
        price: priced.price,
    };
    let sale = append_sale_and_drop_offer(write, number, lot, opened, now)?;
    Ok(Some(AcceptanceOutcome::Opened(sale)))
}

fn custody(mode: CustodyMode, destination: Option<MainnetAddress>) -> Option<SaleCustody> {
    match mode {
        CustodyMode::Custody => Some(SaleCustody::Custody),
        CustodyMode::SelfCustody => {
            destination.map(|destination| SaleCustody::SelfCustody { destination })
        }
    }
}

fn append_sale_and_drop_offer(
    write: &mut Write<'_>,
    number: &SignalNumber,
    lot: LotId,
    opened: SaleOpened,
    now: Time,
) -> Result<SaleRef, Error> {
    let sale = write.append(lot, now, LotEvent::SaleOpened(opened))?;
    menu::drop_offer(write, number)?;
    Ok(SaleRef { lot, sale })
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
