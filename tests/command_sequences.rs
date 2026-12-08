mod support;

use std::ops::RangeInclusive;
use std::path::Path;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    CustodyMode, Lot, LotEvent, LotEventId, LotId, Offering, Recorded, SaleState, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::{NewP1, SignalNumber};
use support::Folder;

const FIXED_SEEDS: RangeInclusive<u64> = 0..=15;

const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const P1S: u64 = 12;

type Lots = Vec<(LotId, Lot, Vec<(LotEventId, Time, LotEvent)>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    RecordALot,
    OpenASale,
    StopAndStart,
}

#[test]
fn a_command_leaves_each_earlier_lot_its_lot_events_state_and_figures() {
    play(|step, before, after| match step {
        Step::RecordALot => after.starts_with(before),
        Step::OpenASale => opens_at_most_one_sale(before, after),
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

fn opens_at_most_one_sale(before: &Lots, after: &Lots) -> bool {
    let pairs = before.iter().zip(after);
    let mut gained = vec![];
    for ((id, was, events), (same, now, now_events)) in pairs {
        if id != same || !now_events.starts_with(events) {
            return false;
        }
        match &now_events[events.len()..] {
            [] if was == now => {}
            [(_, _, LotEvent::SaleOpened(_))] => gained.push(id),
            _ => return false,
        }
    }
    before.len() == after.len() && gained.len() <= 1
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

fn play(holds: impl Fn(Step, &Lots, &Lots) -> bool) {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    for seed in FIXED_SEEDS {
        let folder = Folder::fresh();
        let path = folder.path().join("bitcoin-buddy.db");
        let mut bb = Bb::open(&path).unwrap();
        for nth in 0..P1S {
            bb.add_p1(p1(nth)).unwrap().unwrap();
        }
        let mut before = lots(&bb, &path);
        let mut state = seed;
        for nth in 0..40 {
            let bits = split_mix_64(&mut state);
            let step = match bits % 6 {
                0 => {
                    drop(bb);
                    bb = Bb::open(&path).unwrap();
                    Step::StopAndStart
                }
                1..=3 => {
                    let (number, mode) = (signal_number(bits / 6 % P1S), mode(bits / 6 % P1S));
                    let destination =
                        (mode == CustodyMode::SelfCustody).then(|| ADDRESS.parse().unwrap());
                    let request = Request::Fiat((1_000 + bits / 72 % 49_001).into());
                    bb.open_sale(&number, request, destination, Time(0), &oracle)
                        .unwrap();
                    Step::OpenASale
                }
                _ => {
                    bb.record_lot(lot(bits / 6)).unwrap();
                    Step::RecordALot
                }
            };
            let after = lots(&bb, &path);
            assert!(
                holds(step, &before, &after),
                "seed {seed}, step {nth}, {step:?}: {before:?} became {after:?}"
            );
            before = after;
        }
    }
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
    Recorded {
        net_sats: (1 + bits % 1_000_000).into(),
        purchase_cost: (1 + bits % 100_000).into(),
        acquisition_price: spot(7_500_000),
        base_price: spot(8_000_000),
        fiat_account: "p2-lot@fixture".to_owned(),
        offering: Offering::NotOffered,
        comment: bits.is_multiple_of(2).then(|| "March buy".to_owned()),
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
