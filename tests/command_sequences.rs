mod support;

use std::ops::RangeInclusive;
use std::path::Path;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::{Lot, LotEvent, LotEventId, LotId, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use support::Folder;

const FIXED_SEEDS: RangeInclusive<u64> = 0..=15;

type Lots = Vec<(LotId, Lot, Vec<(LotEventId, Time, LotEvent)>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    RecordALot,
    StopAndStart,
}

#[test]
fn a_command_leaves_each_earlier_lot_its_lot_events_state_and_figures() {
    play(|step, before, after| step == Step::StopAndStart || after.starts_with(before));
}

#[test]
fn a_start_keeps_each_lots_lot_events_from_before_the_stop_first_and_unchanged() {
    play(|step, before, after| {
        let kept = |(lot, _, events): &(LotId, Lot, Vec<_>)| {
            let mut after = after.iter();
            after.any(|(same, _, now)| same == lot && now.starts_with(events))
        };
        step == Step::RecordALot || before.iter().all(kept)
    });
}

fn play(holds: impl Fn(Step, &Lots, &Lots) -> bool) {
    for seed in FIXED_SEEDS {
        let folder = Folder::fresh();
        let path = folder.path().join("bitcoin-buddy.db");
        let mut bb = Bb::open(&path).unwrap();
        let mut before = lots(&bb, &path);
        let mut state = seed;
        for nth in 0..30 {
            let bits = split_mix_64(&mut state);
            let step = if bits.is_multiple_of(4) {
                drop(bb);
                bb = Bb::open(&path).unwrap();
                Step::StopAndStart
            } else {
                bb.record_lot(lot(bits / 4)).unwrap();
                Step::RecordALot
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
        acquisition_price: FiatPerBitcoin::per_bitcoin(7_500_000.into()).unwrap(),
        base_price: FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap(),
        fiat_account: "p2-lot@fixture".to_owned(),
        offering: Offering::NotOffered,
        comment: bits.is_multiple_of(2).then(|| "March buy".to_owned()),
    }
}

fn split_mix_64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut bits = *state;
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}
