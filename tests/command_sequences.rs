mod onboarded;
mod sends;
mod support;

use std::ops::RangeInclusive;
use std::path::Path;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::fiat_account::{
    CappedAccount, FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot, Takes,
};
use bitcoin_buddy::domain::lot::{
    CancelledBy, CustodyMode, ExternalSale, Lot, LotEvent, LotEventId, LotId, Offering, OpenedBy,
    Recorded, SaleOpened, SaleState, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{File, NewP1, SignalNumber};
use onboarded::add_onboarded;
use support::Folder;

const FIXED_SEEDS: RangeInclusive<u64> = 0..=15;

const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const P1S: u64 = 12;

type IsALotEvent = fn(&Lot, &LotEvent) -> bool;

const EACH_MUST_BE_RECORDED: [(&str, IsALotEvent); 10] = [
    (
        "sale on a later fiat account of a split lot",
        |lot, event| matches!(event, LotEvent::SaleOpened(sale) if sale.fiat_account > FiatAccountId(0) && !is_a_slot_lot(lot)),
    ),
    ("offer acceptance on a split lot", |lot, event| {
        opens_by_offer_acceptance(event) && !is_a_slot_lot(lot)
    }),
    ("sale a P1 opens on a payment slot", |lot, event| {
        matches!(event, LotEvent::SaleOpened(sale) if sale.opened_by == OpenedBy::P1)
            && is_a_slot_lot(lot)
    }),
    ("offer acceptance on a payment slot", |lot, event| {
        opens_by_offer_acceptance(event) && is_a_slot_lot(lot)
    }),
    ("external sale on a payment slot", |lot, event| {
        matches!(event, LotEvent::ExternalSale(_)) && is_a_slot_lot(lot)
    }),
    ("fiat confirmation on a payment slot", |lot, event| {
        matches!(event, LotEvent::FiatConfirmation { .. }) && is_a_slot_lot(lot)
    }),
    ("acquisition fee", |_, event| {
        is_acquisition_fee_above_0(event)
    }),
    ("cancellation by a P1", |_, event| {
        is_cancellation_by(CancelledBy::P1, event)
    }),
    ("cancellation by P2", |_, event| {
        is_cancellation_by(CancelledBy::P2, event)
    }),
    ("fiat confirmation on a split lot", |lot, event| {
        matches!(event, LotEvent::FiatConfirmation { .. }) && !is_a_slot_lot(lot)
    }),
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
    StopAndStart,
}

#[test]
fn a_command_leaves_each_earlier_lot_its_lot_events_state_and_figures() {
    play(|step, before, after| match step {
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
        Step::StopAndStart => true,
    });
}

#[test]
fn a_start_keeps_each_lots_lot_events_from_before_the_stop_first_and_unchanged() {
    play(|step, before, after| {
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
    play(|_, _, after| {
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
    play(|_, _, after| {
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

fn appends_at_most_one(before: &Lots, after: &Lots, is: fn(&Lot, &LotEvent) -> bool) -> bool {
    let pairs = before.iter().zip(after);
    let mut gained = vec![];
    for ((id, was, events), (same, now, now_events)) in pairs {
        if id != same || !now_events.starts_with(events) {
            return false;
        }
        match &now_events[events.len()..] {
            [] if was == now => {}
            [(_, _, event)] if is(was, event) => gained.push(id),
            _ => return false,
        }
    }
    before.len() == after.len() && gained.len() <= 1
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

fn play(holds: impl Fn(Step, &Lots, &Lots) -> bool) {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut recorded = [0; EACH_MUST_BE_RECORDED.len()];
    for seed in FIXED_SEEDS {
        let folder = Folder::fresh();
        let path = folder.path().join("bitcoin-buddy.db");
        let mut bb = Bb::open(&path).unwrap();
        for nth in 0..P1S {
            add_onboarded(&mut bb, p1(nth));
        }
        let mut before = lots(&bb, &path);
        let mut state = seed;
        for nth in 0..60 {
            let bits = split_mix_64(&mut state);
            let rest = bits / 16;
            let step = match bits % 16 {
                0 => {
                    drop(bb);
                    bb = Bb::open(&path).unwrap();
                    Step::StopAndStart
                }
                1..=3 => {
                    let (number, mode) = (signal_number(rest % P1S), mode(rest % P1S));
                    let destination =
                        (mode == CustodyMode::SelfCustody).then(|| ADDRESS.parse().unwrap());
                    let any = (1_000 + rest / P1S % 49_001).into();
                    let slot = one_of_the_payment_slots(&before, rest / P1S / 2);
                    let slot = slot.filter(|_| (rest / P1S).is_multiple_of(2));
                    let request = Request::Fiat(slot.unwrap_or(any));
                    bb.open_sale(&number, request, destination, Time(0), &oracle)
                        .unwrap();
                    Step::OpenASale
                }
                4 => {
                    bb.mark_paid(&signal_number(rest % P1S), Time(0)).unwrap();
                    Step::MarkPaid
                }
                5..=6 => {
                    bb.record_lot(lot(rest), Time(0)).unwrap();
                    Step::RecordALot
                }
                7..=8 => {
                    let lot = one_of_4_lots(rest);
                    let recorded = before.iter().find(|(id, ..)| *id == lot);
                    let sale = external_sale(rest / 4, recorded.map(|(_, lot, _)| lot));
                    bb.record_external_sale(lot, sale, Time(0)).unwrap();
                    Step::RecordAnExternalSale
                }
                9..=10 => {
                    let sats = rest / 4 % 5 * 10_000;
                    let lot = one_of_4_lots(rest);
                    bb.enter_acquisition_fee(lot, sats.into()).unwrap();
                    Step::EnterTheAcquisitionFee
                }
                11 => {
                    bb.cancel_own_sale(&signal_number(rest % P1S), Time(0))
                        .unwrap();
                    Step::CancelOwnSale
                }
                12 => {
                    if let Some(sale) = one_of_the_opened_sales(&before, rest) {
                        bb.cancel_sale(sale, Time(0)).unwrap();
                    }
                    Step::CancelASale
                }
                13 => {
                    if let Some(sale) = one_of_the_opened_sales(&before, rest) {
                        bb.confirm_fiat(sale, Time(0)).unwrap();
                    }
                    Step::ConfirmFiat
                }
                _ => {
                    let destination = Some(ADDRESS.parse().unwrap());
                    let slot = u32::try_from(rest / P1S % 4).unwrap().checked_sub(1);
                    let slot = slot.map(FiatAccountId);
                    bb.accept_offer(&signal_number(rest % P1S), slot, destination, Time(0))
                        .unwrap();
                    Step::AcceptAnOffer
                }
            };
            let after = lots(&bb, &path);
            assert!(
                holds(step, &before, &after),
                "seed {seed}, step {nth}, {step:?}: {before:?} became {after:?}"
            );
            before = after;
        }
        let events = before.iter();
        let events =
            events.flat_map(|(_, lot, events)| events.iter().map(move |event| (lot, event)));
        for (lot, (_, _, event)) in events {
            for ((_, is), count) in EACH_MUST_BE_RECORDED.iter().zip(&mut recorded) {
                *count += u32::from(is(lot, event));
            }
        }
    }
    for ((what, _), count) in EACH_MUST_BE_RECORDED.iter().zip(recorded) {
        assert!(count > 0, "no {what} was recorded from the fixed seeds");
    }
}

fn one_of_the_opened_sales(lots: &Lots, bits: u64) -> Option<SaleRef> {
    let sales = lots.iter().flat_map(|(lot, _, events)| {
        let opened = events
            .iter()
            .filter(|(_, _, event)| matches!(event, LotEvent::SaleOpened(_)));
        opened.map(|(sale, ..)| SaleRef {
            lot: *lot,
            sale: *sale,
        })
    });
    let sales: Vec<_> = sales.collect();
    let nth = bits.checked_rem(u64::try_from(sales.len()).unwrap())?;
    Some(sales[usize::try_from(nth).unwrap()])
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

fn lots(bb: &Bb, path: &Path) -> Lots {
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

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn split_mix_64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut bits = *state;
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}
