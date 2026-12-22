//! Use cases. They call ports and contain no transport code.

mod backup;
mod currency;
mod electrum;
mod menu;
mod minimum_buy;
mod outbound;
mod payout;
mod purchase;
mod restore;
mod sale;

use std::collections::BTreeMap;
use std::path::Path;
use std::slice;

use crate::adapters::clock;
use crate::adapters::electrum_rpc::NoDaemon;
use crate::adapters::signal_cli::{Answer, MessageTimer, Reason};
use crate::adapters::sqlite::{self, ActiveSender, AnnouncementResult, Database, SendId, Write};
use crate::domain::currency::Currency;
use crate::domain::fiat_account::{FiatAccountId, FiatAccounts};
use crate::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotEvent, LotEventId, LotId, LotState, Offering, PayoutOutput,
    Recorded, Screenshot, Time,
};
use crate::domain::minimum_buy::DefaultMinimumBuy;
use crate::domain::money::{Fiat, FiatPerBitcoin, Percent, Sats, SignedSats};
use crate::domain::pricing::{self, KeptSpot, P1Premium, SpotNeed};
use crate::domain::sale::{SaleRef, open_sale_of, open_sales};
use crate::domain::{
    Attachment, BasePremium, BasePremiumRange, DefaultTradeAmount, File, MainnetAddress, Message,
    NewP1, P1, P1Id, P1Setting, Sender, SignalNumber,
};
use crate::ports::{Clock, ElectrumRpc, PriceOracle};

pub use backup::{BackUpNow, BackupHolder, BackupKey, NotABackupKey, OwnNumber, Reminder};
pub use currency::DeskCurrencyOutcome;
pub use electrum::{TurnedOff, UnconfirmedPayout};
pub use minimum_buy::DefaultMinimumBuyOutcome;
pub use outbound::{Due, Outbound};
pub use restore::{NotRestored, restore};
pub use sale::{AcceptanceOutcome, Request, SaleOutcome};

use payout::InWrite;

const RETRY_AFTER_MILLIS: i64 = 60_000;
const ONE_P1_AT_A_TIME_MILLIS: i64 = 15_000;
const HOUR_MILLIS: i64 = 60 * 60 * 1000;

/// Seam tests and transports reach the menus only through [`Bb::receive`] and [`Bb::answer_read`].
/// `E` is the Electrum daemon BB asks while the Electrum plugin is on.
#[derive(Debug)]
pub struct Bb<E = NoDaemon> {
    database: Database,
    /// The file of the latest backup BB made, with its send. BB keeps it in memory only.
    backup_file: Option<(SendId, Attachment)>,
    electrum: E,
    /// When this BB last ran the payout clock. None at start.
    last_payout_clock: Option<Time>,
    /// Due payouts the daemon did not sign, with the time of the last attempt. Kept in memory.
    unsigned: BTreeMap<LotId, PayoutRetry>,
}

#[derive(Debug)]
enum PayoutRetry {
    Batch(BTreeMap<LotEventId, Time>),
    CustodyReserve(Time),
}

impl PayoutRetry {
    fn next(&self) -> Time {
        let last_attempt = match self {
            Self::Batch(allocations) => *allocations.values().min().expect("an unsigned batch"),
            Self::CustodyReserve(at) => *at,
        };
        Time(last_attempt.0 + HOUR_MILLIS)
    }
}

/// What the record command recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedLot {
    pub lot: LotId,
    /// None while the Electrum plugin is off.
    pub deposit: Option<Deposit>,
}

/// Where P2 sends a lot's net sats while the Electrum plugin is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deposit {
    pub address: MainnetAddress,
    pub net_sats: Sats,
}

impl Bb {
    /// Open the database file, or create it. BB then has no Electrum daemon to ask.
    ///
    /// # Errors
    ///
    /// SQLite cannot open the file.
    pub fn open(path: &Path) -> Result<Self, sqlite::Error> {
        let database = Database::open(path)?;
        Ok(Self {
            database,
            backup_file: None,
            electrum: NoDaemon,
            last_payout_clock: None,
            unsigned: BTreeMap::new(),
        })
    }

    /// BB that asks `daemon` while the Electrum plugin is on.
    #[must_use]
    pub fn with_electrum<D: ElectrumRpc>(self, daemon: D) -> Bb<D> {
        Bb {
            database: self.database,
            backup_file: self.backup_file,
            electrum: daemon,
            last_payout_clock: self.last_payout_clock,
            unsigned: self.unsigned,
        }
    }
}

impl<E: ElectrumRpc> Bb<E> {
    /// Record `message`, then answer each message BB has not answered, this one last.
    ///
    /// # Errors
    ///
    /// A write does not complete. A message it had not answered stays, and BB answers it first
    /// the next time.
    pub fn receive(
        &mut self,
        message: &Message,
        clock: &impl Clock,
        oracle: &impl PriceOracle,
    ) -> Result<(), sqlite::Error> {
        self.read(message)?;
        self.answer_read(clock.now(), clock, oracle)
    }

    /// Record `message`, for [`Bb::answer_read`] to answer.
    ///
    /// BB answers only P2 and a recorded P1 who is not deactivated. A message from any other
    /// sender is not written and gets no reply.
    ///
    /// # Errors
    ///
    /// The write does not complete. BB then does not answer `message`.
    pub fn read(&mut self, message: &Message) -> Result<(), sqlite::Error> {
        if self.database.active_sender(&message.sender)?.is_some() {
            self.database.store_unanswered(message)?;
        }
        Ok(())
    }

    /// Answer each message BB has not answered, oldest first. What a message
    /// records, its sender's screen, its reply, and its removal share one write (ADR-0075).
    ///
    /// BB skips a sender's message while signal-cli has not answered, with a timestamp, the send
    /// that shows that sender the screen BB holds. A skipped message gets no reply and leaves that
    /// screen, except P2's `menu` and a P1's wake word, which sends that screen again, or the
    /// onboarding step to answer.
    ///
    /// A screen that needs spot reads the kept spot at `now`, or fetches spot from `oracle` in
    /// that message's write (ADR-0080). A date a screen shows is on the phone's calendar that
    /// `clock` reads.
    ///
    /// A message whose sender BB no longer answers gets no reply and leaves that sender's screen.
    ///
    /// With the Electrum plugin on, a payout the message's write sends is added and broadcast once
    /// that write commits, and a due custody-reserve payout for an addressed lot or an acknowledged
    /// batch is sent in a write of its own.
    ///
    /// # Errors
    ///
    /// A write does not complete. That message stays, and BB answers it first the next time.
    pub fn answer_read(
        &mut self,
        now: Time,
        clock: &impl Clock,
        oracle: &impl PriceOracle,
    ) -> Result<(), sqlite::Error> {
        while let Some((id, message)) = self.database.oldest_unanswered()? {
            let number = message.sender.number();
            let stored = self.database.screen(number)?;
            let skipping = self.database.awaiting_screen(number)?;
            let spot = SpotSource { oracle, now };
            self.in_sending_write(now, |write, daemon| {
                if matches!(message.sender, Sender::P2(_)) {
                    write.remember_p2(number)?;
                }
                let stored = stored.as_deref();
                let answer = menu::answer(&message, stored, skipping, write, spot, clock, daemon)?;
                open_screen(write, number, &answer)?;
                write.answered_message(id)
            })?;
        }
        Ok(())
    }

    /// P2's record-an-inventory-lot command. None, and nothing recorded, when an account cap or a
    /// payment slot is out of bounds, or they do not add up to the purchase cost. With
    /// the Electrum plugin on, BB then asks the daemon for a deposit address in this command's
    /// write. None, and nothing recorded, when it gives none. An offered lot's offers go on the
    /// outbound queue in the same write, one P1 at a time from `now`.
    ///
    /// # Errors
    ///
    /// The write does not complete. No lot is then recorded, and no offer is queued.
    pub fn record_lot(
        &mut self,
        recorded: Recorded,
        now: Time,
    ) -> Result<Option<RecordedLot>, sqlite::Error> {
        let mut write = self.database.write()?;
        if !fiat_accounts_fit(&write, &recorded)? {
            return Ok(None);
        }
        let deposit = if write.electrum_plugin_is_on()? {
            let Some(address) = self.electrum.deposit_address() else {
                return Ok(None);
            };
            Some(Deposit {
                address,
                net_sats: recorded.net_sats,
            })
        } else {
            None
        };
        let lot = record_lot(&mut write, recorded, now)?;
        write.commit()?;
        Ok(Some(RecordedLot { lot, deposit }))
    }

    /// P2's record-an-external-sale command. Its fiat is recovered fiat from then on. None, and
    /// nothing recorded, when that lot's lot ledger does not take it.
    ///
    /// # Errors
    ///
    /// The write does not complete. No external sale is then recorded.
    pub fn record_external_sale(
        &mut self,
        lot: LotId,
        sale: ExternalSale,
        now: Time,
    ) -> Result<Option<LotEventId>, sqlite::Error> {
        let mut write = self.database.write()?;
        let recorded = record_external_sale(&mut write, lot, sale, now)?;
        write.commit()?;
        Ok(recorded)
    }

    /// P2's enter-the-acquisition-fee command. None, and nothing recorded, when that lot's lot
    /// ledger does not take it.
    ///
    /// # Errors
    ///
    /// The write does not complete. No acquisition fee is then recorded.
    pub fn enter_acquisition_fee(
        &mut self,
        lot: LotId,
        sats: Sats,
    ) -> Result<Option<LotEventId>, sqlite::Error> {
        let mut write = self.database.write()?;
        let entered = enter_acquisition_fee(&mut write, lot, sats, clock::now())?;
        write.commit()?;
        Ok(entered)
    }

    /// P2's Pay now command. It returns one manual payout batch of every unpaid sale allocation of
    /// `lot`, or with the Electrum plugin on has the daemon send it, except a restored lot's. The
    /// write that records a sent one queues each P1's purchase-complete message. None, and nothing
    /// recorded, when that lot has none, or the daemon signs nothing.
    ///
    /// # Errors
    ///
    /// The write does not complete. No payout batch is then returned or sent.
    pub fn pay_now(&mut self, lot: LotId, now: Time) -> Result<Option<LotEventId>, sqlite::Error> {
        let paid = self.in_sending_write(now, |write, daemon| {
            payout::pay_now(write, lot, daemon.while_on(), now)
        })?;
        Ok(paid.batch())
    }

    /// P2's give-the-reserve-address command. A later address replaces the one given before. When
    /// the custody-reserve payout is then due, it returns that manual payout in the same write.
    /// With the Electrum plugin on, the daemon sends it in a write of its own once that one
    /// commits, except a restored lot's. None, and nothing recorded, when that lot's lot ledger
    /// does not take the address.
    ///
    /// # Errors
    ///
    /// A write does not complete. No reserve address is then recorded, and no payout is returned,
    /// or the payout it made due stays due.
    pub fn give_reserve_address(
        &mut self,
        lot: LotId,
        address: MainnetAddress,
        now: Time,
    ) -> Result<Option<LotEventId>, sqlite::Error> {
        let given = self.in_sending_write(now, |write, daemon| {
            payout::give_reserve_address(write, lot, address, daemon.while_on(), now)
        })?;
        Ok(given.map(|given| given.id))
    }

    /// P2's acknowledge-a-payout command. When the custody-reserve payout is then due, it returns
    /// that manual payout in the same write. With the Electrum plugin on, the daemon sends it in a
    /// write of its own once that one commits, except a restored lot's. The acknowledgement of a
    /// returned payout batch queues each P1's purchase-complete message in the same write. None,
    /// and nothing recorded, when that lot's lot ledger does not take it.
    ///
    /// # Errors
    ///
    /// A write does not complete. The payout then stays unacknowledged, or the payout it made due
    /// stays due.
    pub fn acknowledge_payout(
        &mut self,
        lot: LotId,
        payout: LotEventId,
        onchain_fee: Option<Sats>,
        now: Time,
    ) -> Result<Option<LotEventId>, sqlite::Error> {
        let acknowledged = self.in_sending_write(now, |write, daemon| {
            payout::acknowledge(write, lot, payout, onchain_fee, daemon.while_on(), now)
        })?;
        Ok(acknowledged.map(|acknowledged| acknowledged.id))
    }

    /// The offer-expiry clock command. The offers of each lot offered 24 hours before `now` or
    /// earlier expire, in that lot's own write. Returns when the next offer expiry falls due, or
    /// None when no other is left.
    ///
    /// # Errors
    ///
    /// A write does not complete. That lot's offer expiry then stays due.
    pub fn offer_expiry_due(&mut self, now: Time) -> Result<Option<Time>, sqlite::Error> {
        let mut next = None;
        for (id, lot) in self.database.lots()? {
            match lot.offer_expiry_due() {
                Some(due) if due <= now => {
                    self.database.append(id, now, LotEvent::OfferExpiry)?;
                }
                due => next = next.into_iter().chain(due).min(),
            }
        }
        Ok(next)
    }

    /// The sale-expiry clock command. Each open sale that opened 24 hours before `now` or earlier
    /// and is not marked I've paid expires, and its P1 and P2 are told, in one write for each lot.
    /// Returns when the next sale expiry falls due, or None when no other is left.
    ///
    /// # Errors
    ///
    /// A write does not complete. That lot's sale expiries then stay due, and no one is told.
    pub fn sale_expiry_due(&mut self, now: Time) -> Result<Option<Time>, sqlite::Error> {
        let mut next = None;
        for lot in &self.database.lots()? {
            let (due, later): (Vec<_>, Vec<_>) = open_sales(slice::from_ref(lot))
                .partition(|open| open.expires.is_some_and(|due| due <= now));
            if !due.is_empty() {
                let mut write = self.database.write()?;
                for open in due {
                    sale::expire(&mut write, open, now)?;
                }
                write.commit()?;
            }
            let later = later.iter().filter_map(|open| open.expires);
            next = next.into_iter().chain(later).min();
        }
        Ok(next)
    }

    /// Run payout-batch-due before retry-due-payouts. First take batches that fell due since the
    /// last clock step, or that fall due at start. Then take batches that fell due while BB was
    /// stopped, retry unsigned allocations, and make due custody-reserve payouts. Each payout has
    /// its own write. With the Electrum plugin on, the daemon sends it instead, except a restored
    /// lot's, and the write that records a sent batch queues each P1's purchase-complete message.
    /// Returns when the next batch or hourly retry falls due.
    ///
    /// # Errors
    ///
    /// A write does not complete. That lot's payout then stays due.
    pub fn payouts_due(&mut self, now: Time) -> Result<Option<Time>, sqlite::Error> {
        let lots = self.database.lots()?;
        let retry_through = self
            .last_payout_clock
            .unwrap_or(Time(now.0.saturating_sub(1)))
            .min(now);
        let mut retries = Vec::with_capacity(lots.len());
        let mut next = None;
        for (id, lot) in &lots {
            let due = lot.due_allocations(now);
            let earlier = lot.due_allocations(retry_through);
            if let Some(PayoutRetry::Batch(unsigned)) = self.unsigned.get_mut(id) {
                let unpaid = lot.unpaid_allocations();
                unsigned.retain(|allocation, _| unpaid.contains_key(allocation));
                if unsigned.is_empty() {
                    self.unsigned.remove(id);
                }
            }
            let retry = self.unsigned.get(id);
            let falling_due = due.keys().any(|allocation| {
                !earlier.contains_key(allocation)
                    && !matches!(retry, Some(PayoutRetry::Batch(unsigned)) if unsigned.contains_key(allocation))
            });
            if falling_due {
                self.send_batch(*id, lot, due, now)?;
            } else {
                retries.push((*id, lot, earlier));
            }
            next = next.into_iter().chain(lot.next_payout_batch_due(now)).min();
        }
        for (id, lot, mut due) in retries {
            let retry = self.unsigned.get(&id);
            if let Some(PayoutRetry::Batch(unsigned)) = retry {
                due.retain(|allocation, _| {
                    unsigned
                        .get(allocation)
                        .is_none_or(|at| at.0 + HOUR_MILLIS <= now.0)
                });
            }
            if !due.is_empty() {
                self.send_batch(id, lot, due, now)?;
            } else if lot.is_custody_reserve_payout_due()
                && retry.is_none_or(|retry| retry.next() <= now)
            {
                self.send_custody_reserve_payout(id, now)?;
            }
        }
        self.last_payout_clock = Some(now);
        let retry = self.unsigned.values().map(PayoutRetry::next);
        Ok(next.into_iter().chain(retry).min())
    }

    fn send_batch(
        &mut self,
        id: LotId,
        lot: &Lot,
        due: BTreeMap<LotEventId, PayoutOutput<'_>>,
        now: Time,
    ) -> Result<(), sqlite::Error> {
        let attempted: Vec<_> = due.keys().copied().collect();
        let made = self.in_sending_write(now, |write, daemon| {
            payout::make_batch(write, id, lot, due, daemon.while_on(), now)
        })?;
        let mut unsigned = match self.unsigned.remove(&id) {
            Some(PayoutRetry::Batch(unsigned)) => unsigned,
            _ => BTreeMap::new(),
        };
        if made.is_some() {
            for allocation in attempted {
                unsigned.remove(&allocation);
            }
        } else {
            unsigned.extend(attempted.into_iter().map(|allocation| (allocation, now)));
        }
        if !unsigned.is_empty() {
            self.unsigned.insert(id, PayoutRetry::Batch(unsigned));
        }
        Ok(())
    }

    /// The broadcast-again clock command. With the Electrum plugin on, the daemon adds and
    /// broadcasts again each recorded payout transaction it does not report as confirmed,
    /// acknowledged or not (ADR-0066). Returns when it is next due, an hour after `now`, also with
    /// the plugin off, because P2 can turn it on before then.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn broadcast_again(&self, now: Time) -> Result<Time, sqlite::Error> {
        if self.database.electrum_plugin_is_on()? {
            payout::broadcast_again(&self.database.lots()?, &self.electrum);
        }
        Ok(Time(now.0 + HOUR_MILLIS))
    }

    fn send_custody_reserve_payout(&mut self, lot: LotId, now: Time) -> Result<(), sqlite::Error> {
        let made = self.in_sending_write(now, |write, daemon| {
            payout::make_custody_reserve_payout_if_due(write, lot, daemon.while_on(), now)
        })?;
        if made.is_some() {
            self.unsigned.remove(&lot);
        } else {
            self.unsigned.insert(lot, PayoutRetry::CustodyReserve(now));
        }
        Ok(())
    }

    /// Once a sending write commits, broadcast what the daemon signed or send the custody-reserve
    /// payout the command made due.
    fn in_sending_write<T>(
        &mut self,
        now: Time,
        act: impl FnOnce(&mut Write<'_>, &InWrite<'_, E>) -> Result<T, sqlite::Error>,
    ) -> Result<T, sqlite::Error> {
        let mut write = self.database.write()?;
        let daemon = InWrite::new(&self.electrum, write.electrum_plugin_is_on()?);
        let done = act(&mut write, &daemon)?;
        write.commit()?;
        if let Some(lot) = daemon.committed() {
            self.send_custody_reserve_payout(lot, now)?;
        }
        Ok(done)
    }

    /// Each lot, in the order the lots were recorded, with its state and figures.
    ///
    /// # Errors
    ///
    /// A lot ledger cannot be read.
    pub fn lots(&self) -> Result<Vec<(LotId, Lot)>, sqlite::Error> {
        self.database.lots()
    }

    /// P2 profit sats of `lot` once it is locked or closed at a loss, and None before.
    ///
    /// # Errors
    ///
    /// The lot ledger cannot be read.
    pub fn p2_profit_sats(&self, lot: LotId) -> Result<Option<SignedSats>, sqlite::Error> {
        let Some(held) = self.at_lock(lot)? else {
            return Ok(None);
        };
        let sales = self.database.referral_commission_sats(lot)?;
        let gross_profit_sats = held.gross_profit_sats();
        Ok(Some(gross_profit_sats.less(sales.into_values().sum())))
    }

    /// Each P1C sale's referral commission sats once `lot` is locked or closed at a loss, in the
    /// order the sales opened, and None before. A lot closed at a loss has none.
    ///
    /// # Errors
    ///
    /// The lot ledger cannot be read.
    pub fn referral_commission_sats(
        &self,
        lot: LotId,
    ) -> Result<Option<BTreeMap<LotEventId, Sats>>, sqlite::Error> {
        if self.at_lock(lot)?.is_none() {
            return Ok(None);
        }
        Ok(Some(self.database.referral_commission_sats(lot)?))
    }

    /// `lot` once it is locked or closed at a loss.
    fn at_lock(&self, lot: LotId) -> Result<Option<Lot>, sqlite::Error> {
        let held = self.database.lot(lot)?;
        Ok(held.filter(|held| matches!(held.state(), LotState::Locked | LotState::ClosedAtLoss)))
    }

    /// P2's add-a-P1 command. The welcome to that P1 goes on the outbound queue in the same write.
    /// It adds none when a figure is out of range, a P1 already has that Signal number, or the
    /// introduction names a Signal number that is not a P1.
    ///
    /// # Errors
    ///
    /// The write does not complete. No P1 is then added, and no welcome is queued.
    pub fn add_p1(&mut self, p1: NewP1) -> Result<Option<P1Id>, sqlite::Error> {
        let mut write = self.database.write()?;
        let Some(p1) = p1.checked(write.default_minimum_buy()?, write.base_premium_range()?) else {
            return Ok(None);
        };
        let added = add_p1(&mut write, &p1, clock::now())?;
        write.commit()?;
        Ok(added)
    }

    /// P2's deactivate-a-P1 command. The P1 stays recorded, introduction included. BB drops their
    /// screen, an offer included, and each send still queued to them, except a backup. For P2's own
    /// number, it drops neither. When the last copy of an announcement goes this way, P2 gets its
    /// result in the same write. None for a Signal number that is no P1's, and for a P1 with an
    /// open sale, who stays active.
    ///
    /// # Errors
    ///
    /// The write does not complete. No P1 is then deactivated.
    pub fn deactivate_p1(&mut self, number: &SignalNumber) -> Result<Option<P1Id>, sqlite::Error> {
        let mut write = self.database.write()?;
        let Some(id) = write.p1_id(number)? else {
            return Ok(None);
        };
        let deactivation = deactivate_p1(&mut write, id, number, clock::now())?;
        write.commit()?;
        Ok((deactivation == Deactivation::Deactivated).then_some(id))
    }

    /// A P1's open-a-sale command. The sale opens on the oldest open lot the amount fits, reserves
    /// its fiat, and takes its sale allocation from that lot. None for a Signal number that is no
    /// P1's, or a deactivated P1. Spot is the kept spot at `now`, or a fetch from `oracle` in this
    /// command's write (ADR-0080).
    ///
    /// A self-custody P1's sale is paid to `destination`. A custody P1's sale has none, and one
    /// given is not kept.
    ///
    /// # Errors
    ///
    /// The write does not complete. No sale is then opened.
    pub fn open_sale(
        &mut self,
        p1: &SignalNumber,
        request: Request,
        destination: Option<MainnetAddress>,
        now: Time,
        oracle: &impl PriceOracle,
    ) -> Result<Option<SaleOutcome>, sqlite::Error> {
        let mut write = self.database.write()?;
        let spot = SpotSource { oracle, now };
        let outcome = sale::open_sale(&mut write, spot, p1, request, destination)?;
        write.commit()?;
        Ok(outcome)
    }

    /// A P1's accept-an-offer command. A sale opens on the offered lot at the fiat and the sats of
    /// the offer BB holds for that P1. On a slot lot's offer, `payment_slot` names the one that P1
    /// takes. None for a Signal number that is no P1's, or a deactivated P1.
    ///
    /// A self-custody P1's sale is paid to `destination`. A custody P1's sale has none, and one
    /// given is not kept.
    ///
    /// # Errors
    ///
    /// The write does not complete. No sale is then opened, and the offer stays.
    pub fn accept_offer(
        &mut self,
        p1: &SignalNumber,
        payment_slot: Option<FiatAccountId>,
        destination: Option<MainnetAddress>,
        now: Time,
    ) -> Result<Option<AcceptanceOutcome>, sqlite::Error> {
        let mut write = self.database.write()?;
        let outcome = sale::accept_offer(&mut write, p1, payment_slot, destination, now)?;
        write.commit()?;
        Ok(outcome)
    }

    /// A P1's I've-paid command on that P1's open sale. The sale stays open. P2's alert goes
    /// on the outbound queue in the same write, and opens that sale when P2 has no screen or is on
    /// the P2 main menu. None, with nothing recorded and nothing queued, for a Signal number with
    /// no open sale, or one already marked paid.
    ///
    /// # Errors
    ///
    /// The write does not complete. The sale is then not marked paid, and P2 is not told.
    pub fn mark_paid(
        &mut self,
        p1: &SignalNumber,
        now: Time,
    ) -> Result<Option<SaleRef>, sqlite::Error> {
        let mut write = self.database.write()?;
        let marked = sale::mark_paid(&mut write, p1, now)?;
        write.commit()?;
        Ok(marked)
    }

    /// A P1's cancel-a-sale command on that P1's open sale. BB drops each pay screen of that sale
    /// still queued to that P1, and leaves that P1 no screen, in the same write. None, with
    /// nothing recorded, for a Signal number with no open sale, or one marked I've paid.
    ///
    /// # Errors
    ///
    /// The write does not complete. The sale then stays open.
    pub fn cancel_own_sale(
        &mut self,
        p1: &SignalNumber,
        now: Time,
    ) -> Result<Option<SaleRef>, sqlite::Error> {
        let mut write = self.database.write()?;
        let cancelled = sale::cancel_own_sale(&mut write, p1, now)?;
        write.commit()?;
        Ok(cancelled.map(|cancelled| cancelled.sale))
    }

    /// P2's cancel-a-sale command on any open sale, before or after I've paid. It ends the sale as
    /// [`Bb::cancel_own_sale`] does, and the message that tells that P1 not to pay goes on the
    /// outbound queue in the same write. None, with nothing recorded and nothing queued, for a
    /// sale that is not open.
    ///
    /// # Errors
    ///
    /// The write does not complete. The sale then stays open, and that P1 is not told.
    pub fn cancel_sale(
        &mut self,
        sale: SaleRef,
        now: Time,
    ) -> Result<Option<SaleRef>, sqlite::Error> {
        let mut write = self.database.write()?;
        let cancelled = sale::cancel_sale(&mut write, sale, now)?;
        write.commit()?;
        Ok(cancelled.map(|cancelled| cancelled.sale))
    }

    /// P2's confirm-fiat command on any open sale, before or after I've paid. The sale becomes a
    /// completed purchase. Its P1's pay screens and screen go as [`Bb::cancel_own_sale`] leaves
    /// them, and the message that tells that P1 the fiat arrived, or in custody mode that the
    /// purchase is complete, goes on the outbound queue in the same write. None, with nothing
    /// recorded and nothing queued, for a sale that is not open.
    ///
    /// # Errors
    ///
    /// The write does not complete. The sale then stays open, and that P1 is not told.
    pub fn confirm_fiat(
        &mut self,
        sale: SaleRef,
        now: Time,
    ) -> Result<Option<SaleRef>, sqlite::Error> {
        let mut write = self.database.write()?;
        let confirmed = sale::confirm_fiat(&mut write, sale, now)?;
        write.commit()?;
        Ok(confirmed.map(|confirmed| confirmed.sale))
    }

    /// P2's set-the-default-minimum-buy command. Nothing is recorded unless the outcome is
    /// [`DefaultMinimumBuyOutcome::Replaced`].
    ///
    /// # Errors
    ///
    /// The write does not complete. The default minimum buy and each default trade amount then
    /// stay as they were.
    pub fn set_default_minimum_buy(
        &mut self,
        fiat: Fiat,
        now: Time,
    ) -> Result<DefaultMinimumBuyOutcome, sqlite::Error> {
        let mut write = self.database.write()?;
        let outcome = minimum_buy::set_default(&mut write, fiat, now)?;
        write.commit()?;
        Ok(outcome)
    }

    /// P2's turn-on-Electrum command. It applies from BB's next call to the daemon. Returns whether
    /// the daemon answers, and the Electrum plugin is on either way.
    ///
    /// # Errors
    ///
    /// The write does not complete. The plugin then stays as it was.
    pub fn turn_on_electrum(&mut self) -> Result<bool, sqlite::Error> {
        let mut write = self.database.write()?;
        let answers = electrum::turn_on(&mut write, &self.electrum)?;
        write.commit()?;
        Ok(answers)
    }

    /// Whether the Electrum plugin is on and the daemon does not answer. BB asks this as it
    /// starts. With the plugin off, it asks the daemon nothing.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn electrum_is_on_with_no_answer(&self) -> Result<bool, sqlite::Error> {
        Ok(self.database.electrum_plugin_is_on()? && !self.electrum.answers())
    }

    /// P2's turn-off-Electrum command. Before the Electrum plugin goes off, BB asks the daemon
    /// which sent payouts are not confirmed. BB then calls no daemon.
    ///
    /// # Errors
    ///
    /// The write does not complete. The plugin then stays as it was.
    pub fn turn_off_electrum(&mut self) -> Result<TurnedOff, sqlite::Error> {
        let mut write = self.database.write()?;
        let turned_off = electrum::turn_off(&mut write, &self.electrum)?;
        write.commit()?;
        Ok(turned_off)
    }

    /// P2's set-the-desk-currency command. Nothing is recorded once P2 has picked the desk
    /// currency.
    ///
    /// # Errors
    ///
    /// The write does not complete. The desk currency then stays as it was.
    pub fn set_desk_currency(
        &mut self,
        currency: Currency,
    ) -> Result<DeskCurrencyOutcome, sqlite::Error> {
        let mut write = self.database.write()?;
        let picked = write.pick_desk_currency(currency)?;
        write.commit()?;
        Ok(if picked {
            DeskCurrencyOutcome::Set
        } else {
            DeskCurrencyOutcome::AlreadyPicked
        })
    }

    /// The default minimum buy in force.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn default_minimum_buy(&self) -> Result<DefaultMinimumBuy, sqlite::Error> {
        self.database.default_minimum_buy()
    }

    /// P2's set-a-default-trade-amount command. None, and nothing recorded, for an amount below
    /// the default minimum buy or above the maximum buy, a Signal number that is no P1's, or a
    /// deactivated P1.
    ///
    /// # Errors
    ///
    /// The write does not complete. The default trade amount then stays as it was.
    pub fn set_default_trade_amount(
        &mut self,
        number: &SignalNumber,
        amount: Fiat,
    ) -> Result<Option<P1Id>, sqlite::Error> {
        let mut write = self.database.write()?;
        let Ok(amount) = DefaultTradeAmount::new(amount, write.default_minimum_buy()?) else {
            return Ok(None);
        };
        let set = set_p1(&mut write, number, P1Setting::DefaultTradeAmount(amount))?;
        write.commit()?;
        Ok(set)
    }

    /// P2's set-the-base-premium-range command. Each recorded base premium stays as it was, also
    /// one outside `range`.
    ///
    /// # Errors
    ///
    /// The write does not complete. The base premium range then stays as it was.
    pub fn set_base_premium_range(
        &mut self,
        range: BasePremiumRange,
        now: Time,
    ) -> Result<(), sqlite::Error> {
        let mut write = self.database.write()?;
        write.replace_base_premium_range(range, now)?;
        write.commit()
    }

    /// The base premium range in force.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn base_premium_range(&self) -> Result<BasePremiumRange, sqlite::Error> {
        self.database.base_premium_range()
    }

    /// P2's set-a-base-premium command. None, and nothing recorded, for a percent outside the
    /// base premium range, a Signal number that is no P1's, or a deactivated P1.
    ///
    /// # Errors
    ///
    /// The write does not complete. The base premium then stays as it was.
    pub fn set_base_premium(
        &mut self,
        number: &SignalNumber,
        premium: Percent,
    ) -> Result<Option<P1Id>, sqlite::Error> {
        let mut write = self.database.write()?;
        let Ok(premium) = BasePremium::new(premium, write.base_premium_range()?) else {
            return Ok(None);
        };
        let set = set_p1(&mut write, number, P1Setting::BasePremium(premium))?;
        write.commit()?;
        Ok(set)
    }

    /// P2's announce command (ADR-0064). Queues `body`, with `file` when P2 gave one, to every P1
    /// who is not deactivated, in one write, and returns how many. P2 gets its result once the last
    /// copy leaves the outbound queue ([`Bb::answered`], [`Bb::deactivate_p1`]).
    ///
    /// # Errors
    ///
    /// The write does not complete. Nothing is then queued.
    pub fn announce(
        &mut self,
        body: &str,
        file: Option<&File>,
        now: Time,
    ) -> Result<usize, sqlite::Error> {
        let mut write = self.database.write()?;
        let count = announce(&mut write, body, file, now)?;
        write.commit()?;
        Ok(count)
    }

    /// Each P1, in the order P2 added them.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn p1s(&self) -> Result<Vec<(P1Id, P1)>, sqlite::Error> {
        self.database.p1s()
    }

    /// What the clock driver sends at `now`: the oldest send that no send before it to the same
    /// recipient holds back, or when the next one falls due.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn due(&self, now: Time) -> Result<Due, sqlite::Error> {
        let queue = self.database.outbound()?;
        Ok(outbound::release(queue, self.backup_file.as_ref(), now))
    }

    /// signal-cli answered `send`. A timestamp removes it. A network failure keeps it for 60
    /// seconds from `now`, and any other rejection drops it, with the offer it shows. An offer
    /// whose address prompt was rejected stays. A rejected backup or reminder falls due again an
    /// hour after BB made it, and a rejected backup gets P2 a note. When `send` is the last copy of
    /// an announcement and leaves the queue, P2 gets its result in the same write.
    ///
    /// # Errors
    ///
    /// The write does not complete. The send then goes again when BB next starts.
    pub fn answered(
        &mut self,
        send: Outbound,
        answer: &Answer,
        now: Time,
    ) -> Result<(), sqlite::Error> {
        let id = send.queued.id;
        let to = send.queued.to.clone();
        drop(send);
        let mut write = self.database.write()?;
        match answer {
            Answer::Accepted => {
                write.dequeue_answered(id, true)?;
                write.stop_awaiting(id)?;
                backup::accepted(&mut write, id)?;
            }
            Answer::Rejected {
                reason: Reason::NetworkFailure,
                ..
            } => write.hold_until(id, Time(now.0 + RETRY_AFTER_MILLIS))?,
            Answer::Rejected {
                reason: Reason::Other,
                ..
            } => {
                write.dequeue_answered(id, false)?;
                if write.awaits(id)? {
                    menu::drop_shown_offer(&mut write, &to)?;
                }
                backup::rejected(&mut write, id)?;
            }
        }
        tell_finished_announcements(&mut write)?;
        write.commit()
    }

    /// The timer the bot read for the chat that [`Outbound::message_timer_to_read`] names, once
    /// signal-cli accepted a backup. When disappearing messages are on, P2 gets the warning.
    ///
    /// # Errors
    ///
    /// The write does not complete. P2 then gets no warning.
    pub fn backup_holder_chat_timer(&mut self, timer: MessageTimer) -> Result<(), sqlite::Error> {
        let mut write = self.database.write()?;
        backup::holder_chat_timer(&mut write, timer)?;
        write.commit()
    }

    /// P2's set-the-backup-key command. A backup falls due at once.
    ///
    /// # Errors
    ///
    /// The write does not complete. The backup key then stays as it was.
    pub fn set_backup_key(&mut self, key: &BackupKey) -> Result<(), sqlite::Error> {
        let mut write = self.database.write()?;
        backup::set_key(&mut write, key)?;
        write.commit()
    }

    /// P2's set-the-backup-holder command. A backup falls due at once.
    ///
    /// # Errors
    ///
    /// The write does not complete. The backup holder then stays as it was.
    pub fn set_backup_holder(&mut self, holder: &BackupHolder) -> Result<(), sqlite::Error> {
        let mut write = self.database.write()?;
        backup::set_holder(&mut write, holder)?;
        write.commit()
    }

    /// P2's back-up-now command. A backup falls due at once, unless the backup key or the backup
    /// holder is not set.
    ///
    /// # Errors
    ///
    /// The write does not complete. No backup then falls due.
    pub fn back_up_now(&mut self) -> Result<BackUpNow, sqlite::Error> {
        let mut write = self.database.write()?;
        let backed_up = backup::back_up_now(&mut write)?;
        write.commit()?;
        Ok(backed_up)
    }

    /// The backup-due clock command. While a backup is due and no backup or reminder waits for
    /// signal-cli's answer, it queues the backup, or the reminder in its place. Returns when the
    /// next backup falls due, or None while one waits for signal-cli's answer or nothing names a
    /// time.
    ///
    /// # Errors
    ///
    /// The write does not complete. The backup then stays due.
    pub fn backup_due(&mut self, now: Time) -> Result<Option<Time>, sqlite::Error> {
        if self.database.backup_due_at()?.is_some_and(|at| at <= now) {
            let mut write = self.database.write()?;
            let file = backup::due(&mut write, now)?;
            write.commit()?;
            self.backup_file = file;
        }
        self.database.backup_due_at()
    }
}

/// The price oracle at the time BB answers one message, through the kept spot.
struct SpotSource<'o, O> {
    oracle: &'o O,
    now: Time,
}

impl<O: PriceOracle> SpotSource<'_, O> {
    /// Spot for a screen. A fetch that gives a spot is kept in `write`.
    fn spot(self, write: &mut Write<'_>) -> Result<Option<FiatPerBitcoin>, sqlite::Error> {
        Ok(match pricing::spot_need(write.kept_spot()?, self.now) {
            SpotNeed::Kept(spot) => Some(spot),
            SpotNeed::Fetch { or_kept } => match self.oracle.spot(self.now, write.desk_currency()?)
            {
                Some(spot) => {
                    write.keep_spot(KeptSpot {
                        spot,
                        fetched: self.now,
                    })?;
                    Some(spot)
                }
                None => or_kept,
            },
        })
    }
}

fn fiat_accounts_fit(write: &Write<'_>, recorded: &Recorded) -> Result<bool, sqlite::Error> {
    let (accounts, purchase_cost) = (&recorded.fiat_accounts, recorded.purchase_cost);
    Ok(accounts.fit(purchase_cost, write.default_minimum_buy()?))
}

fn record_lot(
    write: &mut Write<'_>,
    recorded: Recorded,
    now: Time,
) -> Result<LotId, sqlite::Error> {
    let fit = fiat_accounts_fit(write, &recorded)?;
    assert!(fit, "the fiat accounts fit the lot");
    let lot = write.next_lot_id()?;
    let (base_price, offering) = (recorded.base_price, recorded.offering.clone());
    write.append(lot, now, LotEvent::Recorded(recorded))?;
    if let Offering::Offered(screenshot) = &offering {
        send_offers(write, lot, base_price, screenshot, now)?;
    }
    Ok(lot)
}

fn send_offers(
    write: &mut Write<'_>,
    lot: LotId,
    base_price: FiatPerBitcoin,
    screenshot: &Screenshot,
    now: Time,
) -> Result<(), sqlite::Error> {
    let lots = write.lots()?;
    let (_, offered) = lots
        .iter()
        .find(|(id, _)| *id == lot)
        .expect("BB offers only a recorded lot");
    let currency = write.desk_currency()?;
    let mut at = now;
    for (id, p1) in write.p1s()? {
        let sender = Sender::Other(p1.signal_number.clone());
        let active_and_onboarded = write.active_sender(&sender)? == Some(ActiveSender::P1(None));
        if !active_and_onboarded || open_sale_of(id, &lots).is_some() {
            continue;
        }
        let premium = P1Premium::new(p1.base_premium, id, &lots, at, currency);
        let price = |fiat| pricing::price_offer(premium, fiat, base_price);
        let priced = match offered.recorded().fiat_accounts {
            FiatAccounts::PaymentSlots(_) => {
                let slots = offered.free_payment_slots();
                menu::Offered::PaymentSlots(slots.map(|(slot, fiat)| (slot, price(fiat))).collect())
            }
            FiatAccounts::Uncapped(_) | FiatAccounts::Capped(_) => {
                let amount = p1.default_trade_amount.get();
                if offered.fiat_account_for(amount).is_none() {
                    continue;
                }
                menu::Offered::DefaultTradeAmount(price(amount))
            }
        };
        let offer = menu::offer(lot, base_price, priced, screenshot.clone(), currency);
        let send = open_screen(write, &p1.signal_number, &offer)?;
        write.hold_until(send.expect("an offer is a message"), at)?;
        at = Time(at.0 + ONE_P1_AT_A_TIME_MILLIS);
    }
    Ok(())
}

fn open_screen(
    write: &mut Write<'_>,
    to: &SignalNumber,
    answer: &menu::Answer,
) -> Result<Option<SendId>, sqlite::Error> {
    write.screen(to, answer.screen.as_deref())?;
    let Some(body) = &answer.reply else {
        return Ok(None);
    };
    let send = write.queue(to, body, answer.file.as_ref())?;
    write.await_screen(to, send)?;
    Ok(Some(send))
}

/// The external sale, or none when that lot's lot ledger does not take it. It appends only what
/// the lot ledger takes, so the caller's write goes on.
fn record_external_sale(
    write: &mut Write<'_>,
    lot: LotId,
    sale: ExternalSale,
    now: Time,
) -> Result<Option<LotEventId>, sqlite::Error> {
    let held = write.lot(lot)?;
    if !held.is_some_and(|held| held.records_external_sale(&sale)) {
        return Ok(None);
    }
    let place = write.append(lot, now, LotEvent::ExternalSale(sale))?;
    Ok(Some(place))
}

fn enter_acquisition_fee(
    write: &mut Write<'_>,
    lot: LotId,
    sats: Sats,
    now: Time,
) -> Result<Option<LotEventId>, sqlite::Error> {
    let held = write.lot(lot)?;
    if !held.is_some_and(|held| held.takes_acquisition_fee(sats)) {
        return Ok(None);
    }
    let place = write.append(lot, now, LotEvent::AcquisitionFee { sats })?;
    Ok(Some(place))
}

fn add_p1(write: &mut Write<'_>, p1: &P1, now: Time) -> Result<Option<P1Id>, sqlite::Error> {
    if write.p1_id(&p1.signal_number)?.is_some() || nickname_taken(write, &p1.nickname)? {
        return Ok(None);
    }
    if let Some(introduction) = &p1.introduction
        && write.p1_id(&introduction.referring_p1)?.is_none()
    {
        return Ok(None);
    }
    let id = write.add_p1(p1, now)?;
    write.queue(&p1.signal_number, &welcome(p1), None)?;
    Ok(Some(id))
}

fn set_p1(
    write: &mut Write<'_>,
    number: &SignalNumber,
    setting: P1Setting,
) -> Result<Option<P1Id>, sqlite::Error> {
    Ok(match write.p1_id(number)? {
        Some(id) if write.set_p1(id, setting, clock::now())? => Some(id),
        _ => None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deactivation {
    Deactivated,
    HasOpenSale,
}

fn deactivate_p1(
    write: &mut Write<'_>,
    p1: P1Id,
    number: &SignalNumber,
    now: Time,
) -> Result<Deactivation, sqlite::Error> {
    if open_sale_of(p1, &write.lots()?).is_some() {
        return Ok(Deactivation::HasOpenSale);
    }
    write.deactivate(p1, now)?;
    if write.p2()?.as_ref() != Some(number) {
        write.close_screen(number)?;
        write.dequeue_all_but_a_backup(number)?;
        tell_finished_announcements(write)?;
    }
    Ok(Deactivation::Deactivated)
}

/// Every P1 who is not deactivated, in the order P2 added them: who an announcement goes to.
fn recipients(write: &Write<'_>) -> Result<Vec<(P1Id, SignalNumber)>, sqlite::Error> {
    let p1s = write.p1s()?.into_iter();
    let active = p1s.filter(|(_, p1)| !p1.deactivated);
    Ok(active.map(|(id, p1)| (id, p1.signal_number)).collect())
}

/// One P1 at a time, 15 seconds apart. No announcement awaits a screen, so it skips no P1's
/// message.
fn announce(
    write: &mut Write<'_>,
    body: &str,
    file: Option<&File>,
    now: Time,
) -> Result<usize, sqlite::Error> {
    let mut copies = vec![];
    let mut at = now;
    for (p1, to) in recipients(write)? {
        let send = write.queue(&to, body, file)?;
        write.hold_until(send, at)?;
        copies.push((send, p1));
        at = Time(at.0 + ONE_P1_AT_A_TIME_MILLIS);
    }
    write.record_announcement(&copies)?;
    Ok(copies.len())
}

fn tell_finished_announcements(write: &mut Write<'_>) -> Result<(), sqlite::Error> {
    for AnnouncementResult { sent, failed } in write.take_finished_announcements()? {
        let mut lines = vec![format!("Announcement sent to {}.", counted_friends(sent))];
        if !failed.is_empty() {
            lines.push(format!("{} failed:", failed.len()));
            lines.extend(failed);
        }
        if let Some(p2) = write.p2()? {
            write.queue(&p2, &lines.join("\n"), None)?;
        }
    }
    Ok(())
}

fn counted_friends(count: usize) -> String {
    match count {
        1 => "1 friend".to_owned(),
        _ => format!("{count} friends"),
    }
}

/// Whether a recorded P1 has `nickname`, ignoring case.
fn nickname_taken(write: &Write<'_>, nickname: &str) -> Result<bool, sqlite::Error> {
    let nickname = nickname.to_lowercase();
    let p1s = write.p1s()?;
    Ok(p1s
        .iter()
        .any(|(_, p1)| p1.nickname.to_lowercase() == nickname))
}

fn welcome(p1: &P1) -> String {
    let P1 {
        display_name,
        base_premium,
        ..
    } = p1;
    let sats = match p1.custody_mode {
        CustodyMode::Custody => "I hold your sats until you ask for them",
        CustodyMode::SelfCustody => "your sats go to your wallet",
    };
    format!(
        "Hi {display_name},\n\n\
        You can now buy bitcoin from me, right here in Signal.\n\n\
        Your base premium is {}. Your premium drops as you buy more over 30 days.\n\n\
        Reply with the menu numbers, pay in fiat, and {sats}. Anything else you type stays a \
        normal chat with me.\n\n\
        Type 'trade' or 'buy' to begin your bitcoin journey.",
        base_premium.get(),
    )
}
