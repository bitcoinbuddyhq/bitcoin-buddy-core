use super::{SpotSource, menu, open_screen, purchase};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::fiat_account::FiatAccountId;
use crate::domain::lot::{
    CancelledBy, CustodyMode, LotEvent, LotId, NoAcceptance, OpenedBy, SaleCustody, SaleOpened,
    Time,
};
use crate::domain::money::Fiat;
use crate::domain::pricing::{self, NoSale, P1Premium, Priced};
use crate::domain::sale::{self, OpenSale, SaleRef};
use crate::domain::{MainnetAddress, P1, SignalNumber};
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
            && asked.rate.is_same_rate(priced.rate)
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
    /// BB holds no offer for this P1, or the payment slot named is not one that offer lists.
    NoOffer,
    NoSale(NoAcceptance),
}

#[derive(Debug)]
pub(super) struct EndedSale {
    pub(super) sale: SaleRef,
    pub(super) fiat: Fiat,
    pub(super) p1: P1,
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
    let premium = P1Premium::new(p1.base_premium, id, &lots, now, minimum.currency());
    let opening = match pricing::opening(premium, request.fiat(), minimum, spot, &lots) {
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
        fiat_account: opening.fiat_account,
        fiat: priced.fiat,
        sats: priced.sats(),
        price: priced.price(),
    };
    let sale = append_sale_and_drop_offer(write, number, opening.lot, opened, now)?;
    Ok(Some(SaleOutcome::Opened { sale, priced }))
}

pub(super) fn accept_offer(
    write: &mut Write<'_>,
    number: &SignalNumber,
    payment_slot: Option<FiatAccountId>,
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
    let Some((lot, priced)) = menu::stored_offer(write, number, payment_slot)? else {
        return Ok(Some(AcceptanceOutcome::NoOffer));
    };
    let (fiat, sats) = (priced.fiat, priced.sats());
    let offered = write.lot(lot)?.expect("BB offers only a recorded lot");
    let fiat_account = match offered.takes_offer_acceptance(payment_slot, fiat, sats, now) {
        Ok(fiat_account) => fiat_account,
        Err(why) => return Ok(Some(AcceptanceOutcome::NoSale(why))),
    };
    let Some(custody) = custody(p1.custody_mode, destination) else {
        return Ok(Some(AcceptanceOutcome::AddressNeeded));
    };
    let opened = SaleOpened {
        opened_by: OpenedBy::OfferAcceptance,
        p1: id,
        custody,
        fiat_account,
        fiat,
        sats,
        price: priced.price(),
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
    let sale = open.sale;
    write.append(sale.lot, now, LotEvent::IvePaid { sale: sale.sale })?;
    if let Some(p2) = write.p2()? {
        let fiat = write.desk_currency()?.show(open.opened.fiat);
        let marked = format!("{} marked {fiat} as paid.", p1.nickname);
        let check = format!("Check {}", open.fiat_account);
        let alert = menu::paid_alert(write, &p2, sale, &format!("{marked}\n{check}."))?;
        if let Some(alert) = alert {
            open_screen(write, &p2, &alert)?;
        } else {
            let notice = format!("{marked} {check}, then confirm the fiat in Open sales.");
            write.queue(&p2, &notice, None)?;
        }
    }
    Ok(Some(sale))
}

pub(super) fn cancel_own_sale(
    write: &mut Write<'_>,
    number: &SignalNumber,
    now: Time,
) -> Result<Option<EndedSale>, Error> {
    let Some(id) = write.p1_id(number)? else {
        return Ok(None);
    };
    let lots = write.lots()?;
    let Some(open) = sale::open_sale_of(id, &lots).filter(|open| !open.marked_paid) else {
        return Ok(None);
    };
    let cancellation = LotEvent::Cancellation {
        sale: open.sale.sale,
        by: CancelledBy::P1,
    };
    end(write, open, cancellation, now).map(Some)
}

pub(super) fn cancel_sale(
    write: &mut Write<'_>,
    sale: SaleRef,
    now: Time,
) -> Result<Option<EndedSale>, Error> {
    let lots = write.lots()?;
    let Some(open) = sale::open_sales(&lots).find(|open| open.sale == sale) else {
        return Ok(None);
    };
    let cancellation = LotEvent::Cancellation {
        sale: sale.sale,
        by: CancelledBy::P2,
    };
    let cancelled = end(write, open, cancellation, now)?;
    let told = format!(
        "I cancelled your sale of {}. Do not pay it. If you already paid, message me.",
        write.desk_currency()?.show(cancelled.fiat)
    );
    let told = format!("{told}\ntrade or buy opens the menu");
    tell(write, &cancelled.p1, told)?;
    Ok(Some(cancelled))
}

pub(super) fn confirm_fiat(
    write: &mut Write<'_>,
    sale: SaleRef,
    now: Time,
) -> Result<Option<EndedSale>, Error> {
    let lots = write.lots()?;
    let Some(open) = sale::open_sales(&lots).find(|open| open.sale == sale) else {
        return Ok(None);
    };
    let confirmation = LotEvent::FiatConfirmation { sale: sale.sale };
    let confirmed = end(write, open, confirmation, now)?;
    let p1 = (open.opened.p1, &confirmed.p1);
    let told = purchase::confirmed(write, p1, sale.sale, now)?;
    tell(write, &confirmed.p1, told)?;
    Ok(Some(confirmed))
}

pub(super) fn expire(write: &mut Write<'_>, open: OpenSale<'_>, now: Time) -> Result<(), Error> {
    let expiry = LotEvent::SaleExpiry {
        sale: open.sale.sale,
    };
    let EndedSale { fiat, p1, .. } = end(write, open, expiry, now)?;
    let fiat = write.desk_currency()?.show(fiat);
    let told = format!("Your sale of {fiat} expired. You did not mark I've paid within 24 hours.");
    open_screen(write, &p1.signal_number, &menu::p1_main_menu_below(&told))?;
    let notice = format!(
        "{}'s sale of {fiat} expired. I've paid was not marked within 24 hours.",
        p1.nickname
    );
    if let Some(p2) = write.p2()? {
        write.queue(&p2, &notice, None)?;
    }
    Ok(())
}

fn tell(write: &mut Write<'_>, p1: &P1, told: String) -> Result<(), Error> {
    let answer = menu::Answer {
        screen: None,
        reply: Some(told),
        file: None,
    };
    open_screen(write, &p1.signal_number, &answer)?;
    Ok(())
}

fn end(
    write: &mut Write<'_>,
    open: OpenSale<'_>,
    ending: LotEvent,
    now: Time,
) -> Result<EndedSale, Error> {
    let sale = open.sale;
    let p1s = write.p1s()?;
    let p1 = p1s.into_iter().find(|(id, _)| *id == open.opened.p1);
    let (_, p1) = p1.expect("an open sale's P1 is recorded");
    write.append(sale.lot, now, ending)?;
    let pay_screen = menu::pay_screen_text(open, write.desk_currency()?);
    write.dequeue_each_but_an_announcement(&p1.signal_number, &pay_screen)?;
    write.screen(&p1.signal_number, None)?;
    Ok(EndedSale {
        sale,
        fiat: open.opened.fiat,
        p1,
    })
}
