//! What BB tells a P1 about a purchase whose fiat P2 has confirmed.

use std::collections::BTreeSet;

use crate::adapters::sqlite::{Error, Write};
use crate::domain::currency::Currency;
use crate::domain::lot::{Lot, LotEventId, LotId, SaleCustody, SaleOpened, Time};
use crate::domain::pricing::P1Premium;
use crate::domain::sale::completed_purchases_of;
use crate::domain::{P1, P1Id};

/// A P1's first completed purchase has the first, and after the last they start again.
const SAYINGS: [&str; 6] = [
    "The more bitcoin we buy, the less politicians matter.",
    "It’s inevitable that all governments will print their own fiat currency to shreds to buy \
     Bitcoin.",
    "The only way to know that the #Bitcoin you bought really exists is to withdraw from the \
     exchange or service to your own wallet.",
    "Do you realize how stupid we are going to look to future generations when they find out most \
     of us believed the only way for money to work is to have a banking cartel that can create it \
     out of thin air?",
    "Bitcoin is not a scam. The real scam is going to a 9-5 for 40 years.",
    "Separation of money and state is a moral imperative.",
];

/// One P1's completed purchases, in the order P2 confirmed them.
struct Purchases<'a> {
    completed: Vec<(LotEventId, &'a SaleOpened)>,
    premium: P1Premium,
    currency: Currency,
}

impl<'a> Purchases<'a> {
    fn of(id: P1Id, p1: &P1, lots: &'a [(LotId, Lot)], currency: Currency, now: Time) -> Self {
        let newest_first = completed_purchases_of(id, lots).into_iter();
        let completed = newest_first.rev();
        Self {
            completed: completed
                .map(|purchase| (purchase.sale, purchase.opened))
                .collect(),
            premium: P1Premium::new(p1.base_premium, id, lots, now, currency),
            currency,
        }
    }

    /// Each purchase among `sales`, with the saying of its place among all of them.
    fn among(
        &self,
        sales: &BTreeSet<LotEventId>,
    ) -> impl Iterator<Item = (&'a SaleOpened, &'static str)> {
        let with_sayings = self.completed.iter().zip(SAYINGS.into_iter().cycle());
        with_sayings
            .filter(|((sale, _), _)| sales.contains(sale))
            .map(|((_, opened), saying)| (*opened, saying))
    }

    /// The purchase-complete message with `figures` at its top.
    fn complete(&self, figures: &str, saying: &str) -> String {
        let volume = self.currency.show(self.premium.purchased_in_the_30_days());
        let next_lower = self.premium.next_lower().map(|(fiat, premium)| {
            let fiat = self.currency.show(fiat);
            format!("\n{fiat} more in the next 30 days drops your premium to {premium}.")
        });
        let next_lower = next_lower.unwrap_or_default();
        format!(
            "✅ Purchase complete.\n\n{figures}\n\n\
            30-day volume: {volume}{next_lower}\n\n“{saying}”"
        )
    }
}

/// What BB tells `p1` once P2 has confirmed the fiat of `sale`.
pub(super) fn confirmed(
    write: &Write<'_>,
    (id, p1): (P1Id, &P1),
    sale: LotEventId,
    now: Time,
) -> Result<String, Error> {
    let currency = write.desk_currency()?;
    let lots = write.lots()?;
    let purchases = Purchases::of(id, p1, &lots, currency, now);
    let (opened, saying) = purchases
        .among(&BTreeSet::from([sale]))
        .next()
        .expect("a sale whose fiat P2 confirmed is its P1's completed purchase");
    let (fiat, sats) = (currency.show(opened.fiat), opened.sats);
    Ok(match &opened.custody {
        SaleCustody::Custody => {
            let figures =
                format!("Amount: {fiat}\nBitcoin: {sats} sats\nHeld by: me, until you ask for it");
            purchases.complete(&figures, saying)
        }
        SaleCustody::SelfCustody { destination } => format!(
            "✅ I received your {fiat}.\n\n\
            Your {sats} sats go out in my next payout, to:\n{destination}\n\n\
            You'll get a message when they are sent."
        ),
    })
}

/// Queues the purchase-complete message of each P1's purchase among `allocations`, whose sats are
/// sent. An external sale's allocation has no P1.
pub(super) fn tell_sent(
    write: &mut Write<'_>,
    allocations: &BTreeSet<LotEventId>,
    now: Time,
) -> Result<(), Error> {
    let currency = write.desk_currency()?;
    let lots = write.lots()?;
    let p1s = write.p1s()?;
    for (id, p1) in p1s.iter().filter(|(_, p1)| !p1.deactivated) {
        let purchases = Purchases::of(*id, p1, &lots, currency, now);
        for (opened, saying) in purchases.among(allocations) {
            let SaleCustody::SelfCustody { destination } = &opened.custody else {
                unreachable!("a payout batch pays no custodial sats");
            };
            let figures = format!("{} sats sent to:\n{destination}", opened.sats);
            let complete = purchases.complete(&figures, saying);
            write.queue(&p1.signal_number, &complete, None)?;
        }
    }
    Ok(())
}
