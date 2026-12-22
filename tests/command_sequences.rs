mod onboarded;
mod per_bitcoin;
mod sends;
mod support;

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::{FixedSpot, FixtureDaemon, SignAnswer};
use bitcoin_buddy::domain::fiat_account::{
    CappedAccount, FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot, Takes,
};
use bitcoin_buddy::domain::lot::{
    CancelledBy, CustodyMode, CustodyReservePayout, ExternalSale, Lot, LotEvent, LotEventId, LotId,
    Offering, OpenedBy, Payout, Recorded, SaleOpened, SaleState, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, Sats};
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{File, NewP1, SignalNumber};
use bitcoin_buddy::ports::ElectrumRpc;
use onboarded::add_onboarded;
use per_bitcoin::per_bitcoin as spot;
use support::Folder;

const FIXED_SEEDS: RangeInclusive<u64> = 0..=29;

const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const RESERVE_ADDRESSES: [&str; 2] = [
    "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
    "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3",
];

const P1S: u64 = 12;

const HOUR: i64 = 60 * 60 * 1000;

type IsALotEvent = fn(Step, &Lot, &LotEvent) -> bool;

const EACH_MUST_BE_RECORDED: [(&str, IsALotEvent); 26] = [
    (
        "sale on a later fiat account of a split lot",
        |_, lot, event| matches!(event, LotEvent::SaleOpened(sale) if sale.fiat_account > FiatAccountId(0) && !is_a_slot_lot(lot)),
    ),
    ("offer acceptance on a split lot", |_, lot, event| {
        opens_by_offer_acceptance(event) && !is_a_slot_lot(lot)
    }),
    ("sale a P1 opens on a payment slot", |_, lot, event| {
        matches!(event, LotEvent::SaleOpened(sale) if sale.opened_by == OpenedBy::P1)
            && is_a_slot_lot(lot)
    }),
    ("offer acceptance on a payment slot", |_, lot, event| {
        opens_by_offer_acceptance(event) && is_a_slot_lot(lot)
    }),
    ("external sale on a payment slot", |_, lot, event| {
        matches!(event, LotEvent::ExternalSale(_)) && is_a_slot_lot(lot)
    }),
    ("fiat confirmation on a payment slot", |_, lot, event| {
        matches!(event, LotEvent::FiatConfirmation { .. }) && is_a_slot_lot(lot)
    }),
    ("acquisition fee", |_, _, event| {
        is_acquisition_fee_above_0(event)
    }),
    ("cancellation by a P1", |_, _, event| {
        is_cancellation_by(CancelledBy::P1, event)
    }),
    ("cancellation by P2", |_, _, event| {
        is_cancellation_by(CancelledBy::P2, event)
    }),
    ("fiat confirmation on a split lot", |_, lot, event| {
        matches!(event, LotEvent::FiatConfirmation { .. }) && !is_a_slot_lot(lot)
    }),
    ("offer expiry", |_, _, event| {
        matches!(event, LotEvent::OfferExpiry)
    }),
    ("sale expiry", |_, _, event| {
        matches!(event, LotEvent::SaleExpiry { .. })
    }),
    ("payout batch from Pay now", |step, _, event| {
        step == Step::PayNow && is_a_returned_payout_batch(event)
    }),
    ("payout batch that fell due", |step, _, event| {
        step == Step::PayoutsDue && is_a_returned_payout_batch(event)
    }),
    ("payout acknowledgement", |_, _, event| {
        matches!(event, LotEvent::PayoutAcknowledgement { .. })
    }),
    ("reserve address", |_, was, event| {
        matches!(event, LotEvent::ReserveAddress { .. })
            && was.custody_reserve_payout() == Some(CustodyReservePayout::NoAddress)
    }),
    ("replaced reserve address", |_, was, event| {
        matches!(
            (was.custody_reserve_payout(), event),
            (Some(CustodyReservePayout::NotMade { address: earlier }), LotEvent::ReserveAddress { address })
                if earlier != address
        )
    }),
    (
        "custody-reserve payout returned as its reserve address is given",
        |step, _, event| {
            step == Step::GiveTheReserveAddress && is_a_returned_custody_reserve_payout(event)
        },
    ),
    (
        "custody-reserve payout returned as a payout batch is acknowledged",
        |step, _, event| {
            step == Step::AcknowledgeAPayout && is_a_returned_custody_reserve_payout(event)
        },
    ),
    (
        "custody-reserve payout acknowledgement",
        |_, was, event| matches!(event, LotEvent::PayoutAcknowledgement { payout, .. } if made_custody_reserve_payout(was) == Some(*payout)),
    ),
    ("payout batch sent by Pay now", |step, _, event| {
        step == Step::PayNow && is_a_sent_payout_batch(event)
    }),
    ("payout batch sent as it fell due", |step, _, event| {
        step == Step::PayoutsDue && is_a_sent_payout_batch(event)
    }),
    (
        "custody-reserve payout sent as its reserve address is given",
        |step, _, event| {
            step == Step::GiveTheReserveAddress && is_a_sent_custody_reserve_payout(event)
        },
    ),
    (
        "custody-reserve payout sent as a payout batch is acknowledged",
        |step, _, event| {
            step == Step::AcknowledgeAPayout && is_a_sent_custody_reserve_payout(event)
        },
    ),
    (
        "acknowledgement of a sent payout batch",
        |_, was, event| matches!(event, LotEvent::PayoutAcknowledgement { payout, onchain_fee: None } if is_a_sent(was, *payout) && made_custody_reserve_payout(was) != Some(*payout)),
    ),
    (
        "acknowledgement of a sent custody-reserve payout",
        |_, was, event| matches!(event, LotEvent::PayoutAcknowledgement { payout, onchain_fee: None } if is_a_sent(was, *payout) && made_custody_reserve_payout(was) == Some(*payout)),
    ),
];

type Lots = Vec<(LotId, Lot, Vec<(LotEventId, Time, LotEvent)>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    RecordALot,
    OpenASale,
    AcceptAnOffer,
    RecordAnExternalSale,
    EnterTheAcquisitionFee,
    MarkPaid,
    CancelOwnSale,
    CancelASale,
    ConfirmFiat,
    OfferExpiryDue,
    SaleExpiryDue,
    PayNow,
    PayoutsDue,
    AcknowledgeAPayout,
    GiveTheReserveAddress,
    StopAndStart,
}

impl Step {
    /// Whether this command can tell the daemon to sign a payout.
    const fn can_sign(self) -> bool {
        matches!(
            self,
            Self::PayNow
                | Self::PayoutsDue
                | Self::AcknowledgeAPayout
                | Self::GiveTheReserveAddress
        )
    }
}

/// Whether the Electrum plugin is on in a sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plugin {
    Off,
    On,
}

impl Plugin {
    /// Whether `event` is a payout made as this setting makes one: returned while the plugin is
    /// off, and sent while it is on. No lot in a sequence is a restored lot.
    const fn makes(self, event: &LotEvent) -> bool {
        match event {
            LotEvent::PayoutBatch { sent, .. } | LotEvent::CustodyReservePayout { sent } => {
                sent.is_some() == matches!(self, Self::On)
            }
            _ => false,
        }
    }
}

#[test]
fn a_command_leaves_each_earlier_lot_its_lot_events_state_and_figures() {
    play(|step, before, after, plugin| match step {
        Step::RecordALot => after.starts_with(before),
        Step::OpenASale => appends_at_most_one(before, after, |_, event| {
            matches!(event, LotEvent::SaleOpened(_))
        }),
        Step::AcceptAnOffer => {
            appends_at_most_one(before, after, |_, event| opens_by_offer_acceptance(event))
        }
        Step::RecordAnExternalSale => appends_at_most_one(before, after, |_, event| {
            matches!(event, LotEvent::ExternalSale(_))
        }),
        Step::EnterTheAcquisitionFee => {
            appends_at_most_one(before, after, |_, event| is_acquisition_fee_above_0(event))
        }
        Step::MarkPaid => appends_at_most_one(before, after, marks_an_unpaid_sale),
        Step::CancelOwnSale => appends_at_most_one(before, after, |was, event| {
            cancels_a_sale_this_party_may_cancel(CancelledBy::P1, was, event)
        }),
        Step::CancelASale => appends_at_most_one(before, after, |was, event| {
            cancels_a_sale_this_party_may_cancel(CancelledBy::P2, was, event)
        }),
        Step::ConfirmFiat => appends_at_most_one(before, after, confirms_an_open_sale),
        Step::OfferExpiryDue => lots_with_one_more(before, after, |was, event| {
            matches!(event, LotEvent::OfferExpiry) && was.offer_expiry_due().is_some()
        })
        .is_some(),
        Step::SaleExpiryDue => lots_with_more(before, after, |was, events| {
            events
                .iter()
                .all(|(_, at, event)| expires_an_unpaid_sale_24_hours_old(was, *at, event))
        })
        .is_some(),
        Step::PayNow => appends_at_most_one(before, after, |_, event| {
            is_a_payout_batch(event) && plugin.makes(event)
        }),
        Step::PayoutsDue => {
            let is = |was: &Lot, event: &LotEvent| {
                let retried = plugin == Plugin::On
                    && is_a_custody_reserve_payout(event)
                    && made_custody_reserve_payout(was).is_none();
                plugin.makes(event) && (is_a_payout_batch(event) || retried)
            };
            lots_with_one_more(before, after, is).is_some()
        }
        Step::AcknowledgeAPayout => appends_at_most_one_and_the_payout_it_makes_due(
            before,
            after,
            plugin,
            acknowledges_a_payout_it_takes,
        ),
        Step::GiveTheReserveAddress => appends_at_most_one_and_the_payout_it_makes_due(
            before,
            after,
            plugin,
            gives_a_reserve_address_before_the_payout_is_made,
        ),
        Step::StopAndStart => true,
    });
}

#[test]
fn a_start_keeps_each_lots_lot_events_from_before_the_stop_first_and_unchanged() {
    play(|step, before, after, _| {
        let kept = |(lot, _, events): &(LotId, Lot, Vec<_>)| {
            let mut after = after.iter();
            after.any(|(same, _, now)| same == lot && now.starts_with(events))
        };
        step != Step::StopAndStart || before.iter().all(kept)
    });
}

#[test]
fn after_each_command_and_start_sale_allocations_stay_within_net_sats_and_recovered_plus_reserved_fiat_within_the_purchase_cost()
 {
    play(|_, _, after, _| {
        let within = |(_, lot, events): &(LotId, Lot, Vec<_>)| {
            let cost: Fiat = lot.recorded().purchase_cost;
            let fiat = lot.recovered_fiat().get() + lot.reserved_fiat().get();
            allocated(lot, events) <= lot.net_sats().get() && fiat <= cost.get()
        };
        after.iter().all(within)
    });
}

#[test]
fn after_each_command_and_start_recovered_plus_reserved_fiat_on_a_fiat_account_stays_within_its_account_cap_or_payment_slot()
 {
    play(|_, _, after, _| {
        let within = |(_, lot, events): &(LotId, Lot, Vec<_>)| {
            let mut accounts = lot.recorded().fiat_accounts.each();
            accounts.all(|account| {
                let on_it = fiat_on(account.id, lot, events);
                match account.takes {
                    Takes::AnyFiat => true,
                    Takes::UpTo(most) | Takes::Exactly(most) => on_it <= most.get(),
                }
            })
        };
        after.iter().all(within)
    });
}

#[test]
fn after_each_command_and_start_each_sale_allocation_is_in_at_most_one_payout_batch() {
    play(|_, _, after, _| {
        let in_one = |(_, _, events): &(LotId, Lot, Vec<_>)| {
            let mut paid = BTreeSet::new();
            let mut batches = events.iter().filter_map(|(_, _, event)| match event {
                LotEvent::PayoutBatch { allocations, .. } => Some(allocations),
                _ => None,
            });
            batches.all(|batch| batch.iter().all(|allocation| paid.insert(*allocation)))
        };
        after.iter().all(in_one)
    });
}

fn appends_at_most_one(before: &Lots, after: &Lots, is: impl Fn(&Lot, &LotEvent) -> bool) -> bool {
    lots_with_one_more(before, after, is).is_some_and(|lots| lots <= 1)
}

fn appends_at_most_one_and_the_payout_it_makes_due(
    before: &Lots,
    after: &Lots,
    plugin: Plugin,
    is: fn(&Lot, &LotEvent) -> bool,
) -> bool {
    let lots = lots_with_more(before, after, |was, events| match events {
        [(_, _, event)] => is(was, event),
        [(_, _, event), (_, _, payout)] => {
            is(was, event)
                && made_custody_reserve_payout(was).is_none()
                && is_a_custody_reserve_payout(payout)
                && plugin.makes(payout)
        }
        _ => false,
    });
    lots.is_some_and(|lots| lots <= 1)
}

/// How many lots gained one lot event, which `is` takes. None when anything else changed.
fn lots_with_one_more(
    before: &Lots,
    after: &Lots,
    is: impl Fn(&Lot, &LotEvent) -> bool,
) -> Option<usize> {
    lots_with_more(
        before,
        after,
        |was, events| matches!(events, [(_, _, event)] if is(was, event)),
    )
}

fn lots_with_more(
    before: &Lots,
    after: &Lots,
    are: impl Fn(&Lot, &[(LotEventId, Time, LotEvent)]) -> bool,
) -> Option<usize> {
    let pairs = before.iter().zip(after);
    let mut gained = 0;
    for ((id, was, events), (same, now, now_events)) in pairs {
        if id != same || !now_events.starts_with(events) {
            return None;
        }
        match &now_events[events.len()..] {
            [] if was == now => {}
            more if are(was, more) => gained += 1,
            _ => return None,
        }
    }
    (before.len() == after.len()).then_some(gained)
}

const fn is_a_returned_payout_batch(event: &LotEvent) -> bool {
    matches!(event, LotEvent::PayoutBatch { sent: None, .. })
}

const fn is_a_sent_payout_batch(event: &LotEvent) -> bool {
    matches!(event, LotEvent::PayoutBatch { sent: Some(_), .. })
}

const fn is_a_payout_batch(event: &LotEvent) -> bool {
    matches!(event, LotEvent::PayoutBatch { .. })
}

const fn is_a_returned_custody_reserve_payout(event: &LotEvent) -> bool {
    matches!(event, LotEvent::CustodyReservePayout { sent: None })
}

const fn is_a_sent_custody_reserve_payout(event: &LotEvent) -> bool {
    matches!(event, LotEvent::CustodyReservePayout { sent: Some(_) })
}

const fn is_a_custody_reserve_payout(event: &LotEvent) -> bool {
    matches!(event, LotEvent::CustodyReservePayout { .. })
}

const fn is_a_payout(event: &LotEvent) -> bool {
    is_a_payout_batch(event) || is_a_custody_reserve_payout(event)
}

fn is_a_sent(lot: &Lot, payout: LotEventId) -> bool {
    lot.payout(payout)
        .is_some_and(|payout| payout.transaction().is_some())
}

fn made_custody_reserve_payout(lot: &Lot) -> Option<LotEventId> {
    match lot.custody_reserve_payout() {
        Some(CustodyReservePayout::Made { id, .. }) => Some(id),
        _ => None,
    }
}

const fn is_a_slot_lot(lot: &Lot) -> bool {
    matches!(lot.recorded().fiat_accounts, FiatAccounts::PaymentSlots(_))
}

const fn opens_by_offer_acceptance(event: &LotEvent) -> bool {
    matches!(
        event,
        LotEvent::SaleOpened(SaleOpened {
            opened_by: OpenedBy::OfferAcceptance,
            ..
        })
    )
}

fn is_acquisition_fee_above_0(event: &LotEvent) -> bool {
    matches!(event, LotEvent::AcquisitionFee { sats } if *sats > Sats::default())
}

fn marks_an_unpaid_sale(was: &Lot, event: &LotEvent) -> bool {
    let LotEvent::IvePaid { sale } = event else {
        return false;
    };
    was.sale_state(*sale) == Some(SaleState::Open { marked_paid: false })
}

fn expires_an_unpaid_sale_24_hours_old(was: &Lot, at: Time, event: &LotEvent) -> bool {
    let LotEvent::SaleExpiry { sale } = event else {
        return false;
    };
    was.sale_state(*sale) == Some(SaleState::Open { marked_paid: false })
        && was.sale_expiry_due(*sale).is_some_and(|due| due <= at)
}

fn is_cancellation_by(party: CancelledBy, event: &LotEvent) -> bool {
    matches!(event, LotEvent::Cancellation { by, .. } if *by == party)
}

fn cancels_a_sale_this_party_may_cancel(party: CancelledBy, was: &Lot, event: &LotEvent) -> bool {
    let LotEvent::Cancellation { sale, by } = event else {
        return false;
    };
    let Some(SaleState::Open { marked_paid }) = was.sale_state(*sale) else {
        return false;
    };
    *by == party && (party == CancelledBy::P2 || !marked_paid)
}

fn confirms_an_open_sale(was: &Lot, event: &LotEvent) -> bool {
    let LotEvent::FiatConfirmation { sale } = event else {
        return false;
    };
    matches!(was.sale_state(*sale), Some(SaleState::Open { .. }))
}

/// A returned payout is acknowledged with a fee, and a sent one with none.
fn acknowledges_a_payout_it_takes(was: &Lot, event: &LotEvent) -> bool {
    let LotEvent::PayoutAcknowledgement {
        payout,
        onchain_fee,
    } = event
    else {
        return false;
    };
    let takes = |payout: &Payout| payout.transaction().is_none() == onchain_fee.is_some();
    let batches = was.unacknowledged_payout_batches().map(|(id, _)| id);
    let mut unacknowledged = batches.chain(made_custody_reserve_payout(was));
    was.payout(*payout).is_some_and(takes) && unacknowledged.any(|id| id == *payout)
}

fn gives_a_reserve_address_before_the_payout_is_made(was: &Lot, event: &LotEvent) -> bool {
    use CustodyReservePayout::{NoAddress, NotMade};
    let owed = was.custody_reserve_payout();
    matches!(event, LotEvent::ReserveAddress { .. })
        && matches!(owed, Some(NoAddress | NotMade { .. }))
}

fn allocated(lot: &Lot, events: &[(LotEventId, Time, LotEvent)]) -> u128 {
    let sats = |(id, _, event): &(LotEventId, Time, LotEvent)| match event {
        LotEvent::SaleOpened(sale) => match lot.sale_state(*id) {
            Some(SaleState::Cancelled | SaleState::Expired) => 0,
            _ => sale.sats.get(),
        },
        LotEvent::ExternalSale(sale) => sale.sats.get(),
        _ => 0,
    };
    events.iter().map(sats).sum()
}

fn fiat_on(account: FiatAccountId, lot: &Lot, events: &[(LotEventId, Time, LotEvent)]) -> u64 {
    let fiat = |(id, _, event): &(LotEventId, Time, LotEvent)| match event {
        LotEvent::SaleOpened(sale) if sale.fiat_account == account => match lot.sale_state(*id) {
            Some(SaleState::Cancelled | SaleState::Expired) => 0,
            _ => sale.fiat.get(),
        },
        LotEvent::ExternalSale(sale) if sale.fiat_account == account => sale.fiat.get(),
        _ => 0,
    };
    events.iter().map(fiat).sum()
}

/// Each fixed seed's sequence, with the Electrum plugin off, then on.
fn play(holds: impl Fn(Step, &Lots, &Lots, Plugin) -> bool) {
    let mut recorded = [0; EACH_MUST_BE_RECORDED.len()];
    for seed in FIXED_SEEDS {
        play_seed(
            seed,
            None,
            |path| Bb::open(path).unwrap(),
            &holds,
            &mut recorded,
        );
        let daemon = FixtureDaemon::new(Some(ADDRESS.parse().unwrap()));
        daemon.signs_each_with(2_000.into());
        let on = |path: &Path| Bb::open(path).unwrap().with_electrum_plugin(daemon.clone());
        play_seed(seed, Some(&daemon), on, &holds, &mut recorded);
    }
    for ((what, _), count) in EACH_MUST_BE_RECORDED.iter().zip(recorded) {
        assert!(count > 0, "no {what} was recorded from the fixed seeds");
    }
}

/// With the plugin on, the daemon gives no answer to some signs and holds its answer to others,
/// and BB then stops inside that command and starts again.
fn play_seed<E: ElectrumRpc>(
    seed: u64,
    daemon: Option<&FixtureDaemon>,
    open: impl Fn(&Path) -> Bb<E>,
    holds: &impl Fn(Step, &Lots, &Lots, Plugin) -> bool,
    recorded: &mut [u32],
) {
    let plugin = if daemon.is_some() {
        Plugin::On
    } else {
        Plugin::Off
    };
    let folder = Folder::fresh();
    let path = folder.path().join("bitcoin-buddy.db");
    let mut bb = open(&path);
    for nth in 0..P1S {
        add_onboarded(&mut bb, p1(nth));
    }
    let mut before = lots(&bb, &path);
    let mut state = seed;
    let mut now = Time(0);
    for nth in 0..90 {
        let bits = split_mix_64(&mut state);
        let step = step(bits % 51);
        if let Some(daemon) = daemon.filter(|_| step.can_sign()) {
            match split_mix_64(&mut state) % 12 {
                0 | 1 => daemon.answers_sign(SignAnswer::NoAnswer),
                2 => daemon.answers_sign(SignAnswer::Holds),
                _ => {}
            }
        }
        let sent = catch_unwind(AssertUnwindSafe(|| {
            sends(step, bits / 51, &mut bb, &path, &open, &before, &mut now);
        }));
        let stopped = sent.is_err();
        if stopped {
            bb = open(&path);
        }
        daemon.inspect(|daemon| daemon.drops_sign_answers());
        let after = lots(&bb, &path);
        assert!(
            holds(step, &before, &after, plugin)
                && (!stopped || holds(Step::StopAndStart, &before, &after, plugin)),
            "seed {seed}, {plugin:?}, step {nth}, {step:?}, stopped {stopped}: {before:?} became {after:?}"
        );
        count_what_it_recorded(step, &before, &after, recorded);
        before = after;
    }
}

/// Sale expiry has half the weight of offer expiry. It ends every unmarked sale that is due, so with
/// more of it few lots settle.
const fn step(bits: u64) -> Step {
    match bits / 2 {
        0 => Step::StopAndStart,
        1..=3 => Step::OpenASale,
        4 => Step::MarkPaid,
        5..=6 => Step::RecordALot,
        7..=8 => Step::RecordAnExternalSale,
        9..=10 => Step::EnterTheAcquisitionFee,
        11 => Step::CancelOwnSale,
        12 => Step::CancelASale,
        13 => Step::ConfirmFiat,
        14..=15 => Step::PayNow,
        16..=17 => Step::PayoutsDue,
        18..=19 => Step::AcknowledgeAPayout,
        20..=22 => Step::GiveTheReserveAddress,
        24 => Step::OfferExpiryDue,
        25 => Step::SaleExpiryDue,
        _ => Step::AcceptAnOffer,
    }
}

/// Sends `step`'s command, as `rest` draws it.
fn sends<E: ElectrumRpc>(
    step: Step,
    rest: u64,
    bb: &mut Bb<E>,
    path: &Path,
    open: impl Fn(&Path) -> Bb<E>,
    before: &Lots,
    now: &mut Time,
) {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    match step {
        Step::StopAndStart => *bb = open(path),
        Step::OpenASale => {
            let (number, mode) = (signal_number(rest % P1S), mode(rest % P1S));
            let destination = (mode == CustodyMode::SelfCustody).then(|| ADDRESS.parse().unwrap());
            let any = (1_000 + rest / P1S % 49_001).into();
            let slot = one_of_the_payment_slots(before, rest / P1S / 2);
            let slot = slot.filter(|_| (rest / P1S).is_multiple_of(2));
            let request = Request::Fiat(slot.unwrap_or(any));
            bb.open_sale(&number, request, destination, *now, &oracle)
                .unwrap();
        }
        Step::MarkPaid => {
            bb.mark_paid(&signal_number(rest % P1S), *now).unwrap();
        }
        Step::RecordALot => {
            bb.record_lot(lot(rest), *now).unwrap();
        }
        Step::RecordAnExternalSale => {
            let lot = one_of_4_lots(rest);
            let recorded = before.iter().find(|(id, ..)| *id == lot);
            let sale = external_sale(rest / 4, recorded.map(|(_, lot, _)| lot));
            bb.record_external_sale(lot, sale, *now).unwrap();
        }
        Step::EnterTheAcquisitionFee => {
            let sats = rest / 4 % 5 * 10_000;
            bb.enter_acquisition_fee(one_of_4_lots(rest), sats.into())
                .unwrap();
        }
        Step::CancelOwnSale => {
            bb.cancel_own_sale(&signal_number(rest % P1S), *now)
                .unwrap();
        }
        Step::CancelASale => {
            if let Some(sale) = one_of_the_opened_sales(before, rest) {
                bb.cancel_sale(sale, *now).unwrap();
            }
        }
        Step::ConfirmFiat => {
            if let Some(sale) = one_of_the_opened_sales(before, rest) {
                bb.confirm_fiat(sale, *now).unwrap();
            }
        }
        Step::OfferExpiryDue => {
            now.0 += i64::try_from(rest % 30).unwrap() * HOUR;
            bb.offer_expiry_due(*now).unwrap();
            bb.offer_expiry_due(*now).unwrap();
        }
        Step::SaleExpiryDue => {
            now.0 += i64::try_from(rest % 30).unwrap() * HOUR;
            bb.sale_expiry_due(*now).unwrap();
            bb.sale_expiry_due(*now).unwrap();
        }
        Step::PayNow => {
            bb.pay_now(one_of_4_lots(rest), *now).unwrap();
        }
        Step::PayoutsDue => {
            now.0 += i64::try_from(rest % 80).unwrap() * HOUR;
            bb.payouts_due(*now).unwrap();
            bb.payouts_due(*now).unwrap();
        }
        Step::AcknowledgeAPayout => acknowledge_a_payout(bb, before, rest, *now),
        Step::GiveTheReserveAddress => give_the_reserve_address(bb, before, rest, *now),
        Step::AcceptAnOffer => {
            let destination = Some(ADDRESS.parse().unwrap());
            let slot = u32::try_from(rest / P1S % 4).unwrap().checked_sub(1);
            let slot = slot.map(FiatAccountId);
            bb.accept_offer(&signal_number(rest % P1S), slot, destination, *now)
                .unwrap();
        }
    }
}

fn count_what_it_recorded(step: Step, before: &Lots, after: &Lots, recorded: &mut [u32]) {
    for (nth, (_, lot, events)) in after.iter().enumerate() {
        let before = before.get(nth);
        let was = before.map_or(lot, |(_, was, _)| was);
        let earlier = before.map_or(0, |(_, _, events)| events.len());
        for (_, _, event) in &events[earlier..] {
            for ((_, is), count) in EACH_MUST_BE_RECORDED.iter().zip(&mut *recorded) {
                *count += u32::from(is(step, was, event));
            }
        }
    }
}

fn one_of_the_opened_sales(lots: &Lots, bits: u64) -> Option<SaleRef> {
    let opened =
        one_of_the_lot_events(lots, bits, |event| matches!(event, LotEvent::SaleOpened(_)));
    opened.map(|(lot, sale)| SaleRef { lot, sale })
}

fn acknowledge_a_payout(bb: &mut Bb<impl ElectrumRpc>, lots: &Lots, bits: u64, now: Time) {
    if let Some((lot, payout)) = one_of_the_lot_events(lots, bits / 4, is_a_payout) {
        let onchain_fee = (bits % 4)
            .checked_sub(1)
            .map(|fee| Sats::from(1 + fee * 1_000));
        bb.acknowledge_payout(lot, payout, onchain_fee, now)
            .unwrap();
    }
}

fn give_the_reserve_address(bb: &mut Bb<impl ElectrumRpc>, lots: &Lots, bits: u64, now: Time) {
    let address = RESERVE_ADDRESSES[usize::from(bits.is_multiple_of(2))];
    let owes = lots.iter();
    let owes = owes.filter(|(_, lot, _)| lot.custody_reserve_payout().is_some());
    let owes: Vec<_> = owes.map(|(lot, ..)| *lot).collect();
    let lot = match (bits / 8).checked_rem(u64::try_from(owes.len()).unwrap()) {
        Some(nth) if !(bits / 2).is_multiple_of(4) => owes[usize::try_from(nth).unwrap()],
        _ => one_of_4_lots(bits / 8),
    };
    bb.give_reserve_address(lot, address.parse().unwrap(), now)
        .unwrap();
}

fn one_of_the_lot_events(
    lots: &Lots,
    bits: u64,
    is: fn(&LotEvent) -> bool,
) -> Option<(LotId, LotEventId)> {
    let those = lots.iter().flat_map(|(lot, _, events)| {
        let those = events.iter().filter(|(_, _, event)| is(event));
        those.map(|(id, ..)| (*lot, *id))
    });
    let those: Vec<_> = those.collect();
    let nth = bits.checked_rem(u64::try_from(those.len()).unwrap())?;
    Some(those[usize::try_from(nth).unwrap()])
}

fn one_of_the_payment_slots(lots: &Lots, bits: u64) -> Option<Fiat> {
    let accounts = lots
        .iter()
        .flat_map(|(_, lot, _)| lot.recorded().fiat_accounts.each());
    let slots = accounts.filter_map(|account| match account.takes {
        Takes::Exactly(fiat) => Some(fiat),
        Takes::AnyFiat | Takes::UpTo(_) => None,
    });
    let slots: Vec<_> = slots.collect();
    let nth = bits.checked_rem(u64::try_from(slots.len()).unwrap())?;
    Some(slots[usize::try_from(nth).unwrap()])
}

fn one_of_4_lots(bits: u64) -> LotId {
    LotId(u32::try_from(1 + bits % 4).unwrap())
}

fn lots(bb: &Bb<impl ElectrumRpc>, path: &Path) -> Lots {
    let file = Database::open(path).unwrap();
    let with_lot_events = |(id, lot)| (id, lot, file.lot_events(id).unwrap());
    bb.lots()
        .unwrap()
        .into_iter()
        .map(with_lot_events)
        .collect()
}

fn lot(bits: u64) -> Recorded {
    let purchase_cost = 1 + bits % 100_000;
    Recorded {
        net_sats: (1 + bits % 1_000_000).into(),
        purchase_cost: purchase_cost.into(),
        acquisition_price: spot(7_500_000),
        base_price: spot(8_000_000),
        fiat_accounts: fiat_accounts(bits / 2_000_000, purchase_cost),
        offering: if (bits / 1_000_000).is_multiple_of(2) {
            Offering::NotOffered
        } else {
            Offering::Offered(screenshot())
        },
        comment: bits.is_multiple_of(2).then(|| "March buy".to_owned()),
    }
}

fn fiat_accounts(bits: u64, purchase_cost: u64) -> FiatAccounts {
    let count = 1 + bits % 3;
    let each = purchase_cost / count;
    let accounts = (0..count).map(|nth| CappedAccount {
        name: format!("p2-upi{nth}@fixture"),
        cap: if nth == 0 {
            (purchase_cost - each * (count - 1)).into()
        } else {
            each.into()
        },
    });
    let accounts = OneOrMore::new(accounts.collect()).unwrap();
    match bits / 3 % 4 {
        0 => FiatAccounts::Uncapped(accounts.map(|account| account.name)),
        1 => FiatAccounts::Capped(accounts),
        _ => FiatAccounts::PaymentSlots(accounts.map(|account| PaymentSlot {
            name: account.name,
            fiat: account.cap,
        })),
    }
}

fn screenshot() -> Screenshot {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Screenshot::try_from(&file).unwrap()
}

fn external_sale(bits: u64, lot: Option<&Lot>) -> ExternalSale {
    let fiat_account = FiatAccountId(u32::try_from(bits / 8_000_000_000 % 4).unwrap());
    let left = |lot: &Lot| match lot.recorded().fiat_accounts.get(fiat_account)?.takes {
        Takes::AnyFiat => Some(lot.purchase_cost_left()),
        Takes::UpTo(_) => lot.cap_left(fiat_account),
        Takes::Exactly(slot) => Some(slot),
    };
    let send = if (bits / 1_000_000_000).is_multiple_of(2) {
        Sending::Later
    } else {
        Sending::Now {
            recipient: ADDRESS.parse().unwrap(),
        }
    };
    let fiat = (bits / 100_000 % 10_000).into();
    let recovers_the_rest = (bits / 4_000_000_000).is_multiple_of(2);
    ExternalSale {
        fiat_account,
        fiat: lot
            .filter(|_| recovers_the_rest)
            .and_then(left)
            .unwrap_or(fiat),
        sats: (bits % 100_000).into(),
        send,
        note: (bits / 2_000_000_000)
            .is_multiple_of(2)
            .then(|| "cash at the meetup".to_owned()),
    }
}

fn signal_number(nth: u64) -> SignalNumber {
    format!("+9100000001{nth:02}").parse().unwrap()
}

fn mode(nth: u64) -> CustodyMode {
    if nth.is_multiple_of(2) {
        CustodyMode::Custody
    } else {
        CustodyMode::SelfCustody
    }
}

fn p1(nth: u64) -> NewP1 {
    NewP1 {
        signal_number: signal_number(nth),
        display_name: format!("P1 {nth}"),
        nickname: format!("Friend {nth}"),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: mode(nth),
    }
}

fn split_mix_64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut bits = *state;
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}
