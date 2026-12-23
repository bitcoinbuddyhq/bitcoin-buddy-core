//! An inventory lot, read by replay of its lot ledger.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;

use crate::fiat_account::{FiatAccountId, FiatAccounts, Takes};
use crate::money::{Fiat, FiatPerBitcoin, Percent, Sats, SignedSats};
use crate::{File, MainnetAddress, P1Id};

/// An inventory lot, by the order the lots were recorded in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LotId(pub u32);

/// A lot event, by its place in the append order of every lot's lot events.
///
/// It also names the sale, external sale, or payout that lot event made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LotEventId(pub u32);

const MILLIS_BETWEEN_AUTOMATIC_BATCHES: i64 = 168 * 60 * 60 * 1000;

/// When a lot event was appended, in milliseconds since the Unix epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time(pub i64);

impl Time {
    fn in_24_hours(self) -> Option<Self> {
        self.0.checked_add(24 * 60 * 60 * 1000).map(Self)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LotEvent {
    Recorded(Recorded),
    Restored,
    SaleOpened(SaleOpened),
    IvePaid {
        sale: LotEventId,
    },
    Cancellation {
        sale: LotEventId,
        by: CancelledBy,
    },
    SaleExpiry {
        sale: LotEventId,
    },
    FiatConfirmation {
        sale: LotEventId,
    },
    ExternalSale(ExternalSale),
    OfferExpiry,
    AcquisitionFee {
        sats: Sats,
    },
    ReserveAddress {
        address: MainnetAddress,
    },
    PayoutBatch {
        allocations: BTreeSet<LotEventId>,
        sent: Option<PayoutTransaction>,
    },
    CustodyReservePayout {
        sent: Option<PayoutTransaction>,
    },
    PayoutAcknowledgement {
        payout: LotEventId,
        onchain_fee: Option<Sats>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub net_sats: Sats,
    pub purchase_cost: Fiat,
    pub acquisition_price: FiatPerBitcoin,
    pub base_price: FiatPerBitcoin,
    pub fiat_accounts: FiatAccounts,
    pub offering: Offering,
    pub comment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offering {
    NotOffered,
    Offered(Screenshot),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screenshot(File);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAnImage;

impl TryFrom<&File> for Screenshot {
    type Error = NotAnImage;

    fn try_from(file: &File) -> Result<Self, NotAnImage> {
        if file.content_type.starts_with("image/") {
            Ok(Self(file.clone()))
        } else {
            Err(NotAnImage)
        }
    }
}

impl Screenshot {
    #[must_use]
    pub const fn file(&self) -> &File {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaleOpened {
    pub opened_by: OpenedBy,
    pub p1: P1Id,
    pub custody: SaleCustody,
    pub fiat_account: FiatAccountId,
    pub fiat: Fiat,
    pub sats: Sats,
    pub price: FiatPerBitcoin,
}

/// The P1's custody mode when the sale opened. A self-custody purchase is paid to its destination,
/// and a custody purchase has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaleCustody {
    Custody,
    SelfCustody { destination: MainnetAddress },
}

impl SaleCustody {
    #[must_use]
    pub const fn mode(&self) -> CustodyMode {
        match self {
            Self::Custody => CustodyMode::Custody,
            Self::SelfCustody { .. } => CustodyMode::SelfCustody,
        }
    }

    #[must_use]
    pub const fn destination(&self) -> Option<&MainnetAddress> {
        match self {
            Self::Custody => None,
            Self::SelfCustody { destination } => Some(destination),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedBy {
    P1,
    OfferAcceptance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustodyMode {
    Custody,
    SelfCustody,
}

/// A text that is not a [`CustodyMode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotACustodyMode;

impl fmt::Display for CustodyMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Custody => "custody",
            Self::SelfCustody => "self-custody",
        })
    }
}

impl FromStr for CustodyMode {
    type Err = NotACustodyMode;

    fn from_str(text: &str) -> Result<Self, NotACustodyMode> {
        match text {
            "custody" => Ok(Self::Custody),
            "self-custody" => Ok(Self::SelfCustody),
            _ => Err(NotACustodyMode),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelledBy {
    P1,
    P2,
}

/// The fewest sats a send-now external sale takes: Bitcoin Core's highest default dust limit, so
/// its output never holds its payout batch.
pub const LOWEST_SEND_NOW: Sats = Sats::whole(546);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalSale {
    pub fiat_account: FiatAccountId,
    pub fiat: Fiat,
    pub sats: Sats,
    pub send: Sending,
    pub note: Option<String>,
}

impl ExternalSale {
    /// That fiat for those sats, as fiat per bitcoin. None for 0 fiat or 0 sats.
    #[must_use]
    pub fn price(&self) -> Option<FiatPerBitcoin> {
        FiatPerBitcoin::new(self.fiat, self.sats).ok()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sending {
    Now { recipient: MainnetAddress },
    Later,
}

/// What a sent payout carries. A returned payout has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayoutTransaction {
    pub signed: String,
    pub txid: String,
    pub onchain_fee: Sats,
}

/// A payout that BB told the Electrum daemon to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SentPayout<'a> {
    pub id: LotEventId,
    pub kind: PayoutKind,
    pub sats: Sats,
    pub transaction: &'a PayoutTransaction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayoutKind {
    Batch,
    CustodyReserve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LotState {
    Offered,
    Open,
    Closing,
    SettlementPending,
    Locked,
    ClosedAtLoss,
}

/// Why a lot takes no offer acceptance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAcceptance {
    OfferExpired,
    ClosedAtLoss,
    PaymentSlotTaken,
    DoesNotFit,
}

/// The lot ledger refuses a lot event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaleState {
    Open { marked_paid: bool },
    CompletedPurchase { confirmed: Time },
    Cancelled,
    Expired,
}

/// A sale or an external sale that takes sats from its lot, as Lot sales lists it.
#[derive(Clone, Copy, Debug)]
pub enum LotSale<'a> {
    OpenSale {
        opened: &'a SaleOpened,
        marked_paid: bool,
    },
    CompletedPurchase(&'a SaleOpened),
    ExternalSale(&'a ExternalSale),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Sale {
    opened: SaleOpened,
    opened_at: Time,
    state: SaleState,
}

impl Sale {
    const fn is_open(&self) -> bool {
        matches!(self.state, SaleState::Open { .. })
    }

    fn holds_its_fiat_and_sats(&self) -> bool {
        self.is_open() || self.is_completed_purchase()
    }

    fn is_completed_purchase(&self) -> bool {
        matches!(self.state, SaleState::CompletedPurchase { .. })
    }

    fn is_purchase_in(&self, mode: CustodyMode) -> bool {
        self.is_completed_purchase() && self.opened.custody.mode() == mode
    }

    fn is_marked_paid(&self) -> bool {
        self.state == SaleState::Open { marked_paid: true }
    }

    fn cancel(&mut self, by: CancelledBy) -> Result<(), Refused> {
        accept_if(by == CancelledBy::P2 || !self.is_marked_paid())?;
        self.state = SaleState::Cancelled;
        Ok(())
    }

    fn expiry_due(&self) -> Option<Time> {
        let waits = self.state == SaleState::Open { marked_paid: false };
        waits.then_some(self.opened_at)?.in_24_hours()
    }

    fn expire(&mut self, at: Time) -> Result<(), Refused> {
        accept_if(self.expiry_due().is_some_and(|due| due <= at))?;
        self.state = SaleState::Expired;
        Ok(())
    }
}

/// What a payout batch pays for one sale allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayoutOutput<'a> {
    pub address: &'a MainnetAddress,
    pub sats: Sats,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Moves {
    Allocations(BTreeSet<LotEventId>),
    CustodyReserve,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payout {
    moves: Moves,
    transaction: Option<PayoutTransaction>,
    onchain_fee: Option<Sats>,
    acknowledged: bool,
}

impl Payout {
    fn new(moves: Moves, transaction: Option<PayoutTransaction>) -> Self {
        Self {
            moves,
            onchain_fee: transaction.as_ref().map(|sent| sent.onchain_fee),
            transaction,
            acknowledged: false,
        }
    }

    fn pays(&self, allocation: LotEventId) -> bool {
        self.allocations()
            .is_some_and(|paid| paid.contains(&allocation))
    }

    /// The on-chain fee, once P2 entered it or the daemon reported it.
    #[must_use]
    pub const fn onchain_fee(&self) -> Option<Sats> {
        self.onchain_fee
    }

    /// The payout transaction of a sent payout.
    #[must_use]
    pub const fn transaction(&self) -> Option<&PayoutTransaction> {
        self.transaction.as_ref()
    }

    /// The sale allocations a payout batch pays. None for a custody-reserve payout.
    #[must_use]
    pub const fn allocations(&self) -> Option<&BTreeSet<LotEventId>> {
        match &self.moves {
            Moves::Allocations(paid) => Some(paid),
            Moves::CustodyReserve => None,
        }
    }

    /// Whether the lot ledger takes an acknowledgement of this payout. P2 enters the on-chain fee
    /// of a returned payout, and none for a sent one.
    #[must_use]
    pub const fn takes_acknowledgement(&self, onchain_fee: Option<Sats>) -> bool {
        !self.acknowledged && onchain_fee.is_some() == self.transaction.is_none()
    }

    fn acknowledge(&mut self, entered: Option<Sats>) -> Result<(), Refused> {
        accept_if(self.takes_acknowledgement(entered))?;
        self.acknowledged = true;
        self.onchain_fee = self.onchain_fee.or(entered);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustodyReservePayout<'a> {
    NoAddress,
    NotMade {
        address: &'a MainnetAddress,
    },
    /// Returned or sent, and not yet acknowledged.
    Made {
        id: LotEventId,
        address: &'a MainnetAddress,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lot {
    recorded: Recorded,
    recorded_at: Time,
    restored: bool,
    on_offer: bool,
    sales: BTreeMap<LotEventId, Sale>,
    external_sales: BTreeMap<LotEventId, (ExternalSale, Time)>,
    acquisition_fee: Option<Sats>,
    reserve_address: Option<MainnetAddress>,
    payouts: BTreeMap<LotEventId, Payout>,
}

impl Lot {
    /// The lot after one more lot event. Replay is this over a lot ledger, from none.
    ///
    /// # Errors
    ///
    /// The lot ledger refuses the lot event.
    pub fn after(
        lot: Option<Self>,
        id: LotEventId,
        at: Time,
        event: LotEvent,
    ) -> Result<Self, Refused> {
        match (lot, event) {
            (None, LotEvent::Recorded(recorded)) => Ok(Self {
                on_offer: recorded.offering != Offering::NotOffered,
                recorded,
                recorded_at: at,
                restored: false,
                sales: BTreeMap::new(),
                external_sales: BTreeMap::new(),
                acquisition_fee: None,
                reserve_address: None,
                payouts: BTreeMap::new(),
            }),
            (None, _) => Err(Refused),
            (Some(mut lot), event) => {
                lot.accept(id, at, event)?;
                Ok(lot)
            }
        }
    }

    fn accept(&mut self, id: LotEventId, at: Time, event: LotEvent) -> Result<(), Refused> {
        match event {
            LotEvent::Recorded(_) => return Err(Refused),
            LotEvent::Restored => self.restored = true,
            LotEvent::SaleOpened(opened) => {
                let (fiat, sats) = (opened.fiat, opened.sats);
                let on = opened.fiat_account;
                accept_if(match opened.opened_by {
                    OpenedBy::P1 => {
                        self.takes_p1_sale(fiat, sats).is_some() && self.account_takes(on, fiat)
                    }
                    OpenedBy::OfferAcceptance => {
                        let takes = self.takes_offer_acceptance(Some(on), fiat, sats, at);
                        takes.is_ok()
                    }
                })?;
                let sale = Sale {
                    opened,
                    opened_at: at,
                    state: SaleState::Open { marked_paid: false },
                };
                self.sales.insert(id, sale);
            }
            LotEvent::IvePaid { sale } => {
                self.open_sale(sale)?.state = SaleState::Open { marked_paid: true };
            }
            LotEvent::Cancellation { sale, by } => self.open_sale(sale)?.cancel(by)?,
            LotEvent::SaleExpiry { sale } => self.open_sale(sale)?.expire(at)?,
            LotEvent::FiatConfirmation { sale } => {
                self.open_sale(sale)?.state = SaleState::CompletedPurchase { confirmed: at };
            }
            LotEvent::ExternalSale(sale) => {
                accept_if(self.records_external_sale(&sale))?;
                self.external_sales.insert(id, (sale, at));
            }
            LotEvent::OfferExpiry => {
                accept_if(self.is_offer_expiry_due(at))?;
                self.on_offer = false;
            }
            LotEvent::AcquisitionFee { sats } => {
                accept_if(self.takes_acquisition_fee(sats))?;
                self.acquisition_fee = Some(sats);
            }
            LotEvent::ReserveAddress { address } => {
                accept_if(self.takes_reserve_address())?;
                self.reserve_address = Some(address);
            }
            LotEvent::PayoutBatch { allocations, sent } => {
                let unpaid = self.unpaid_allocations();
                let mut paid = allocations.iter();
                accept_if(!allocations.is_empty() && paid.all(|id| unpaid.contains_key(id)))?;
                let batch = Payout::new(Moves::Allocations(allocations), sent);
                self.payouts.insert(id, batch);
            }
            LotEvent::CustodyReservePayout { sent } => {
                accept_if(self.is_custody_reserve_payout_due())?;
                self.payouts
                    .insert(id, Payout::new(Moves::CustodyReserve, sent));
            }
            LotEvent::PayoutAcknowledgement {
                payout,
                onchain_fee,
            } => {
                let payout = self.payouts.get_mut(&payout).ok_or(Refused)?;
                payout.acknowledge(onchain_fee)?;
            }
        }
        Ok(())
    }

    fn is_in(&self, states: &[LotState]) -> bool {
        states.contains(&self.state())
    }

    fn is_offer_expiry_due(&self, at: Time) -> bool {
        self.offer_expiry_due().is_some_and(|due| due <= at)
    }

    fn fits(&self, fiat: Fiat, sats: Sats) -> bool {
        fiat <= self.purchase_cost_left() && Sats::default() < sats && sats <= self.saleable_sats()
    }

    fn fits_sale(&self, fiat: Fiat, sats: Sats) -> bool {
        Fiat::default() < fiat && self.fits(fiat, sats)
    }

    fn account_takes(&self, account: FiatAccountId, fiat: Fiat) -> bool {
        let account = self.recorded.fiat_accounts.get(account);
        account.is_some_and(|account| match account.takes {
            Takes::AnyFiat => true,
            Takes::UpTo(cap) => fiat <= cap - self.fiat_on(account.id),
            Takes::Exactly(slot) => fiat == slot && self.is_free(account.id),
        })
    }

    fn is_free(&self, account: FiatAccountId) -> bool {
        self.each_fiat_on(account).next().is_none()
    }

    fn fiat_on(&self, account: FiatAccountId) -> Fiat {
        self.each_fiat_on(account).sum()
    }

    fn each_fiat_on(&self, account: FiatAccountId) -> impl Iterator<Item = Fiat> {
        let sales = self.sales.values();
        let sales = sales.filter(|sale| sale.holds_its_fiat_and_sats());
        let sales = sales.map(|sale| (sale.opened.fiat_account, sale.opened.fiat));
        let external = self.external_sales();
        let external = external.map(|(_, sale)| (sale.fiat_account, sale.fiat));
        let on_it = sales.chain(external).filter(move |(on, _)| *on == account);
        on_it.map(|(_, fiat)| fiat)
    }

    fn open_sale(&mut self, id: LotEventId) -> Result<&mut Sale, Refused> {
        let sale = self.sales.get_mut(&id).filter(|sale| sale.is_open());
        sale.ok_or(Refused)
    }

    /// Each sale allocation a payout batch pays, with when it falls due.
    fn allocations_a_batch_pays(&self) -> BTreeMap<LotEventId, (PayoutOutput<'_>, Time)> {
        let purchases = self.completed_purchases();
        let purchases = purchases.filter_map(|(id, opened, confirmed)| {
            let address = opened.custody.destination()?;
            Some((id, address, opened.sats, confirmed))
        });
        let external = self.external_sales.iter();
        let send_now = external.filter_map(|(id, (sale, recorded))| match &sale.send {
            Sending::Now { recipient } => Some((*id, recipient, sale.sats, *recorded)),
            Sending::Later => None,
        });
        let allocations = purchases.chain(send_now);
        let allocations = allocations.map(|(id, address, sats, since)| {
            let output = PayoutOutput { address, sats };
            (id, (output, self.first_automatic_batch_after(since)))
        });
        allocations.collect()
    }

    fn first_automatic_batch_after(&self, time: Time) -> Time {
        let start = self.recorded_at.0;
        let elapsed = time.0.saturating_sub(start).max(0);
        let passed = elapsed / MILLIS_BETWEEN_AUTOMATIC_BATCHES;
        Time(start + (passed + 1) * MILLIS_BETWEEN_AUTOMATIC_BATCHES)
    }

    fn unpaid(&self) -> impl Iterator<Item = (LotEventId, (PayoutOutput<'_>, Time))> {
        let allocations = self.allocations_a_batch_pays().into_iter();
        allocations.filter(|(id, _)| !self.payouts.values().any(|payout| payout.pays(*id)))
    }

    fn made_custody_reserve_payout(&self) -> Option<(LotEventId, &Payout)> {
        let mut payouts = self.payouts.iter();
        let made = payouts.find(|(_, payout)| payout.moves == Moves::CustodyReserve);
        made.map(|(id, payout)| (*id, payout))
    }

    /// Every payout batch the lot owes, and the custody-reserve payout once it is made.
    fn payouts_acknowledged(&self) -> bool {
        self.unpaid().next().is_none() && self.payouts.values().all(|payout| payout.acknowledged)
    }

    fn owes_custody_reserve_payout(&self) -> bool {
        self.custody_reserve_payout_sats() > Sats::default()
    }

    #[must_use]
    pub const fn recorded(&self) -> &Recorded {
        &self.recorded
    }

    #[must_use]
    pub const fn is_restored(&self) -> bool {
        self.restored
    }

    #[must_use]
    pub fn state(&self) -> LotState {
        let open_sale = self.sales.values().any(Sale::is_open);
        if self.recovered_fiat() == self.recorded.purchase_cost {
            let made =
                self.made_custody_reserve_payout().is_some() || !self.owes_custody_reserve_payout();
            if made && self.payouts_acknowledged() {
                LotState::Locked
            } else {
                LotState::SettlementPending
            }
        } else if self.saleable_sats() == Sats::default() && !open_sale {
            LotState::ClosedAtLoss
        } else if self.purchase_cost_left() == Fiat::default() {
            LotState::Closing
        } else if self.on_offer {
            LotState::Offered
        } else {
            LotState::Open
        }
    }

    #[must_use]
    pub fn sale_state(&self, id: LotEventId) -> Option<SaleState> {
        Some(self.sales.get(&id)?.state)
    }

    /// When the sale expiry of sale `id` falls due, 24 hours after the sale opened. None when the
    /// sale is marked I've paid or not open.
    #[must_use]
    pub fn sale_expiry_due(&self, id: LotEventId) -> Option<Time> {
        self.sales.get(&id)?.expiry_due()
    }

    /// The cap left on `account`. None when it has no account cap.
    #[must_use]
    pub fn cap_left(&self, account: FiatAccountId) -> Option<Fiat> {
        match self.recorded.fiat_accounts.get(account)?.takes {
            Takes::UpTo(cap) => Some(cap - self.fiat_on(account)),
            Takes::AnyFiat | Takes::Exactly(_) => None,
        }
    }

    /// Each free payment slot and its fiat, in the order P2 entered them. A split lot has none.
    pub fn free_payment_slots(&self) -> impl Iterator<Item = (FiatAccountId, Fiat)> {
        let accounts = self.recorded.fiat_accounts.each();
        accounts.filter_map(|account| match account.takes {
            Takes::Exactly(fiat) if self.is_free(account.id) => Some((account.id, fiat)),
            Takes::AnyFiat | Takes::UpTo(_) | Takes::Exactly(_) => None,
        })
    }

    /// The fiat account BB puts a sale of `fiat` on: of those that can still take it, the one with
    /// the least recovered fiat and reserved fiat, and on a tie the one P2 entered first.
    #[must_use]
    pub fn fiat_account_for(&self, fiat: Fiat) -> Option<FiatAccountId> {
        let accounts = self.recorded.fiat_accounts.each();
        let fitting = accounts
            .map(|account| account.id)
            .filter(|account| self.account_takes(*account, fiat));
        fitting.min_by_key(|account| self.fiat_on(*account))
    }

    /// The fiat account a sale a P1 opens with `fiat` and `sats` goes on. None when this lot's lot
    /// ledger does not take it.
    #[must_use]
    pub fn takes_p1_sale(&self, fiat: Fiat, sats: Sats) -> Option<FiatAccountId> {
        let fits = self.is_in(&[LotState::Open]) && self.fits_sale(fiat, sats);
        fits.then(|| self.fiat_account_for(fiat)).flatten()
    }

    /// When this lot's offer expiry falls due, 24 hours after the lot was offered. None when it was
    /// not offered, or its lot ledger already holds its offer expiry.
    #[must_use]
    pub fn offer_expiry_due(&self) -> Option<Time> {
        self.on_offer.then_some(self.recorded_at)?.in_24_hours()
    }

    /// Whether this lot was offered, and its offers have expired at `at`.
    #[must_use]
    pub fn has_expired_offers(&self, at: Time) -> bool {
        let still_on_offer = self.on_offer && !self.is_offer_expiry_due(at);
        self.recorded.offering != Offering::NotOffered && !still_on_offer
    }

    /// The fiat account the sale of an offer acceptance of `fiat` for `sats` at `at` goes on: `on`,
    /// or with none, the one BB picks.
    ///
    /// # Errors
    ///
    /// Why this lot's lot ledger does not take it.
    pub fn takes_offer_acceptance(
        &self,
        on: Option<FiatAccountId>,
        fiat: Fiat,
        sats: Sats,
        at: Time,
    ) -> Result<FiatAccountId, NoAcceptance> {
        if self.has_expired_offers(at) {
            return Err(NoAcceptance::OfferExpired);
        }
        let named = on.and_then(|on| self.recorded.fiat_accounts.get(on));
        let is_taken = named.is_some_and(|account| {
            matches!(account.takes, Takes::Exactly(_)) && !self.is_free(account.id)
        });
        match self.state() {
            LotState::ClosedAtLoss => Err(NoAcceptance::ClosedAtLoss),
            _ if is_taken => Err(NoAcceptance::PaymentSlotTaken),
            LotState::Offered if self.fits_sale(fiat, sats) => {
                let account = match on {
                    Some(on) => Some(on).filter(|on| self.account_takes(*on, fiat)),
                    None => self.fiat_account_for(fiat),
                };
                account.ok_or(NoAcceptance::DoesNotFit)
            }
            _ => Err(NoAcceptance::DoesNotFit),
        }
    }

    /// Whether `account` takes an external sale of `fiat` for `sats`, when the lot does. A free
    /// payment slot also takes less than its fiat for the last saleable sats while no open sale
    /// remains.
    #[must_use]
    pub fn account_takes_external_sale(
        &self,
        account: FiatAccountId,
        fiat: Fiat,
        sats: Sats,
    ) -> bool {
        let closes_at_loss = sats == self.saleable_sats() && self.open_sales().next().is_none();
        let mut free = self.free_payment_slots();
        self.account_takes(account, fiat)
            || closes_at_loss && free.any(|(slot, exact)| slot == account && fiat < exact)
    }

    /// Whether this lot takes an external sale of `fiat` for `sats` on `account`, before P2 picks
    /// send now or send later. A price a [`Fiat`] cannot hold is refused, so every external sale's
    /// price can be shown.
    #[must_use]
    pub fn takes_external_sale(&self, account: FiatAccountId, fiat: Fiat, sats: Sats) -> bool {
        let price = FiatPerBitcoin::new(fiat, sats).ok();
        self.is_in(&[LotState::Offered, LotState::Open])
            && self.fits(fiat, sats)
            && self.account_takes_external_sale(account, fiat, sats)
            && price.is_none_or(|price| price.checked_nearest_per_bitcoin().is_some())
    }

    /// Whether this lot's lot ledger takes `sale`.
    #[must_use]
    pub fn records_external_sale(&self, sale: &ExternalSale) -> bool {
        let enough = sale.send == Sending::Later || LOWEST_SEND_NOW <= sale.sats;
        enough && self.takes_external_sale(sale.fiat_account, sale.fiat, sale.sats)
    }

    /// Whether P2 can still enter this lot's acquisition fee.
    #[must_use]
    pub fn awaits_acquisition_fee(&self) -> bool {
        use LotState::{ClosedAtLoss, Closing, SettlementPending};
        self.is_in(&[Closing, SettlementPending, ClosedAtLoss])
            && self.acquisition_fee.is_none()
            && self.made_custody_reserve_payout().is_none()
    }

    /// Whether this lot's lot ledger takes an acquisition fee of `sats`. A fee of 0 is refused.
    #[must_use]
    pub fn takes_acquisition_fee(&self, sats: Sats) -> bool {
        Sats::default() < sats && self.awaits_acquisition_fee()
    }

    /// Each external sale of this lot, in the order P2 recorded them.
    pub fn external_sales(&self) -> impl Iterator<Item = (LotEventId, &ExternalSale)> {
        self.external_sales
            .iter()
            .map(|(id, (sale, _))| (*id, sale))
    }

    /// Each sale of this lot that is open or a completed purchase, and each external sale, in the
    /// order they opened or were recorded.
    pub fn lot_sales(&self) -> impl Iterator<Item = LotSale<'_>> {
        let sales = self.sales.iter().filter_map(|(id, sale)| {
            let opened = &sale.opened;
            let listed = match sale.state {
                SaleState::Open { marked_paid } => LotSale::OpenSale {
                    opened,
                    marked_paid,
                },
                SaleState::CompletedPurchase { .. } => LotSale::CompletedPurchase(opened),
                SaleState::Cancelled | SaleState::Expired => return None,
            };
            Some((*id, listed))
        });
        let external = self.external_sales();
        let external = external.map(|(id, sale)| (id, LotSale::ExternalSale(sale)));
        let by_id: BTreeMap<_, _> = sales.chain(external).collect();
        by_id.into_values()
    }

    /// Each open sale of this lot, in the order they opened.
    pub fn open_sales(&self) -> impl Iterator<Item = (LotEventId, &SaleOpened)> {
        let open = self.sales.iter().filter(|(_, sale)| sale.is_open());
        open.map(|(id, sale)| (*id, &sale.opened))
    }

    /// Each completed purchase of this lot and when P2 confirmed its fiat, in the order the sales
    /// opened.
    pub fn completed_purchases(&self) -> impl Iterator<Item = (LotEventId, &SaleOpened, Time)> {
        self.sales.iter().filter_map(|(id, sale)| match sale.state {
            SaleState::CompletedPurchase { confirmed } => Some((*id, &sale.opened, confirmed)),
            SaleState::Open { .. } | SaleState::Cancelled | SaleState::Expired => None,
        })
    }

    #[must_use]
    pub fn payout(&self, id: LotEventId) -> Option<&Payout> {
        self.payouts.get(&id)
    }

    /// Each sent payout, acknowledged or not, in append order.
    pub fn sent_payouts(&self) -> impl Iterator<Item = SentPayout<'_>> {
        let allocations = self.allocations_a_batch_pays();
        self.payouts.iter().filter_map(move |(id, payout)| {
            let (kind, sats) = match &payout.moves {
                Moves::Allocations(paid) => {
                    let sats = paid.iter().map(|allocation| allocations[allocation].0.sats);
                    (PayoutKind::Batch, sats.sum())
                }
                Moves::CustodyReserve => (
                    PayoutKind::CustodyReserve,
                    self.custody_reserve_payout_sats(),
                ),
            };
            payout.transaction().map(|transaction| SentPayout {
                id: *id,
                kind,
                sats,
                transaction,
            })
        })
    }

    /// Each sale allocation that a payout batch pays and that is in none, in the order the sales
    /// opened and the external sales were recorded.
    #[must_use]
    pub fn unpaid_allocations(&self) -> BTreeMap<LotEventId, PayoutOutput<'_>> {
        let unpaid = self.unpaid();
        unpaid.map(|(id, (output, _))| (id, output)).collect()
    }

    /// Those of [`Lot::unpaid_allocations`] that have fallen due at `at`.
    #[must_use]
    pub fn due_allocations(&self, at: Time) -> BTreeMap<LotEventId, PayoutOutput<'_>> {
        let due = self.unpaid().filter(|(_, (_, due))| *due <= at);
        due.map(|(id, (output, _))| (id, output)).collect()
    }

    /// When this lot's next payout batch after `at` falls due. None when nothing unpaid is left.
    #[must_use]
    pub fn next_payout_batch_due(&self, at: Time) -> Option<Time> {
        let due = self.unpaid().map(|(_, (_, due))| due);
        due.filter(|due| *due > at).min()
    }

    /// Whether P2 can ask at `at` for a payout batch that is not yet due.
    #[must_use]
    pub fn takes_pay_now(&self, at: Time) -> bool {
        self.unpaid().next().is_some() && self.due_allocations(at).is_empty()
    }

    /// Each payout batch that P2 has not acknowledged, with one output for each sale and external
    /// sale in it, in the order [`Lot::unpaid_allocations`] had them.
    pub fn unacknowledged_payout_batches(
        &self,
    ) -> impl Iterator<Item = (LotEventId, Vec<PayoutOutput<'_>>)> {
        let allocations = self.allocations_a_batch_pays();
        self.payouts.iter().filter_map(move |(id, payout)| {
            let Moves::Allocations(paid) = &payout.moves else {
                return None;
            };
            let outputs = paid.iter().map(|allocation| allocations[allocation].0);
            (!payout.acknowledged).then(|| (*id, outputs.collect()))
        })
    }

    /// The custody-reserve payout this lot owes. None once P2 has acknowledged it.
    #[must_use]
    pub fn custody_reserve_payout(&self) -> Option<CustodyReservePayout<'_>> {
        let settles = self.is_in(&[LotState::SettlementPending, LotState::ClosedAtLoss]);
        if !settles || !self.owes_custody_reserve_payout() {
            return None;
        }
        let Some(address) = &self.reserve_address else {
            return Some(CustodyReservePayout::NoAddress);
        };
        match self.made_custody_reserve_payout() {
            None => Some(CustodyReservePayout::NotMade { address }),
            Some((id, payout)) => {
                (!payout.acknowledged).then_some(CustodyReservePayout::Made { id, address })
            }
        }
    }

    /// Whether P2 can give this lot's reserve address, or replace the one given before.
    #[must_use]
    pub fn takes_reserve_address(&self) -> bool {
        use CustodyReservePayout::{NoAddress, NotMade};
        matches!(
            self.custody_reserve_payout(),
            Some(NoAddress | NotMade { .. })
        )
    }

    #[must_use]
    pub fn reserve_address_makes_payout_due(&self) -> bool {
        self.takes_reserve_address() && self.payouts_acknowledged()
    }

    #[must_use]
    pub fn is_custody_reserve_payout_due(&self) -> bool {
        let payout = self.custody_reserve_payout();
        matches!(payout, Some(CustodyReservePayout::NotMade { .. })) && self.payouts_acknowledged()
    }

    #[must_use]
    pub const fn net_sats(&self) -> Sats {
        self.recorded.net_sats
    }

    #[must_use]
    pub fn saleable_sats(&self) -> Sats {
        let sales = self.sales.values();
        let sales = sales.filter(|sale| sale.holds_its_fiat_and_sats());
        let sales = sales.map(|sale| sale.opened.sats);
        let external = self.external_sales().map(|(_, sale)| sale.sats);
        self.net_sats() - sales.chain(external).sum()
    }

    #[must_use]
    pub fn purchase_cost_left(&self) -> Fiat {
        self.recorded.purchase_cost - self.recovered_fiat() - self.reserved_fiat()
    }

    #[must_use]
    pub fn recovered_fiat(&self) -> Fiat {
        let sales = self.sales.values();
        let purchases = sales.filter(|sale| sale.is_completed_purchase());
        let external = self.external_sales().map(|(_, sale)| sale.fiat);
        purchases.map(|sale| sale.opened.fiat).chain(external).sum()
    }

    #[must_use]
    pub fn reserved_fiat(&self) -> Fiat {
        let open = self.sales.values().filter(|sale| sale.is_open());
        open.map(|sale| sale.opened.fiat).sum()
    }

    #[must_use]
    pub fn custodial_sats(&self) -> Sats {
        let sales = self.sales.values();
        let purchases = sales.filter(|sale| sale.is_purchase_in(CustodyMode::Custody));
        purchases.map(|sale| sale.opened.sats).sum()
    }

    #[must_use]
    pub const fn acquisition_fee(&self) -> Option<Sats> {
        self.acquisition_fee
    }

    #[must_use]
    pub fn send_later_sats(&self) -> Sats {
        let external = self.external_sales();
        let send_later = external.filter(|(_, sale)| sale.send == Sending::Later);
        send_later.map(|(_, sale)| sale.sats).sum()
    }

    /// The sats the custody-reserve payout moves, without its on-chain fee.
    #[must_use]
    pub fn custody_reserve_payout_sats(&self) -> Sats {
        let allocations = [self.custodial_sats(), self.send_later_sats()];
        allocations.into_iter().chain(self.acquisition_fee).sum()
    }

    #[must_use]
    pub fn gross_profit_sats(&self) -> SignedSats {
        let onchain_fees = self.payouts.values().filter_map(Payout::onchain_fee);
        let spent = onchain_fees.chain(self.acquisition_fee).sum();
        self.saleable_sats().less(spent)
    }

    /// Each P1C sale's referral commission sats, in the order the sales opened. `share` is the
    /// referral share of a sale's P1, or None for a P1 who is not a P1C. When they would sum to
    /// more than the gross profit sats, each is cut by the same fraction, to 0 when those are not
    /// positive.
    #[must_use]
    pub fn referral_commission_sats(
        &self,
        share: impl Fn(P1Id) -> Option<Percent>,
    ) -> BTreeMap<LotEventId, Sats> {
        let base_price = self.recorded.base_price;
        let shares = self.completed_purchases().filter_map(|(id, sale, _)| {
            let bought = sale.fiat.sats_at(base_price);
            let premium_sats = bought.max(sale.sats) - sale.sats;
            Some((id, premium_sats.share(share(sale.p1)?)))
        });
        let shares: BTreeMap<_, _> = shares.collect();
        let sum = shares.values().copied().sum();
        let gross_profit_sats = self.gross_profit_sats().positive();
        let allocate = |sats: Sats| match gross_profit_sats {
            None => Sats::default(),
            Some(gross) if sum <= gross => sats,
            Some(gross) => sats.cut(gross, sum),
        };
        let allocated = shares.into_iter().map(|(id, sats)| (id, allocate(sats)));
        allocated.collect()
    }
}

fn accept_if(accepted: bool) -> Result<(), Refused> {
    accepted.then_some(()).ok_or(Refused)
}
