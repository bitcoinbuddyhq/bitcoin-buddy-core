//! Plays random sequences of lot events on one lot's lot ledger. Each test holds one rule.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs, process, thread};

use bitcoin_buddy::adapters::sqlite::{Database, Error};
use bitcoin_buddy::domain::fiat_account::{
    CappedAccount, FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot, Takes,
};
use bitcoin_buddy::domain::lot::{
    CancelledBy, ExternalSale, Lot, LotEvent, LotEventId, LotId, LotState, Offering, OpenedBy,
    PayoutTransaction, Recorded, SaleCustody, SaleOpened, SaleState, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::{File, MainnetAddress, P1Id};

const LOT: LotId = LotId(0);
const HOUR: i64 = 3_600_000;
const PURCHASE_COST: u64 = 80_000;
const FIXED_SEEDS: RangeInclusive<u64> = 0..=127;

type Held = Result<(), Box<dyn std::error::Error>>;
type Rule = fn(&Ledger) -> Held;

#[test]
fn opening_the_database_file_again_changes_no_lot_event_state_or_figure() {
    hold(opening_again_changes_nothing, FIXED_SEEDS);
}

#[test]
fn lot_events_of_every_lot_are_in_one_append_order() {
    hold(one_append_order, FIXED_SEEDS);
}

#[test]
fn a_refused_lot_event_changes_no_lot_event_state_or_figure() {
    hold(a_refusal_changes_nothing, FIXED_SEEDS);
}

#[test]
fn sale_allocations_are_never_more_than_net_sats() {
    hold(sale_allocations_within_net_sats, FIXED_SEEDS);
}

#[test]
fn recovered_fiat_plus_reserved_fiat_is_never_more_than_the_purchase_cost() {
    hold(fiat_within_the_purchase_cost, FIXED_SEEDS);
}

#[test]
fn recovered_fiat_plus_reserved_fiat_on_a_fiat_account_is_never_more_than_its_account_cap_or_payment_slot()
 {
    hold(fiat_within_each_fiat_account, FIXED_SEEDS);
}

#[test]
fn a_sale_allocation_is_in_at_most_one_payout_batch() {
    hold(sale_allocation_in_one_payout_batch, FIXED_SEEDS);
}

#[test]
fn a_lot_restored_makes_the_lot_a_restored_lot_and_changes_no_state_or_figure() {
    hold(a_lot_restored_changes_no_state_or_figure, FIXED_SEEDS);
}

#[test]
#[ignore = "stress test: 1,000 new seeds, or the seed in LOT_LEDGER_SEED"]
fn every_rule_holds_from_new_seeds() {
    let seeds = if let Ok(seed) = env::var("LOT_LEDGER_SEED") {
        let seed = seed.parse().unwrap();
        seed..=seed
    } else {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let first = u64::try_from(now.as_nanos()).unwrap();
        first..=first + 999
    };
    hold(every_rule, seeds);
}

fn every_rule(ledger: &Ledger) -> Held {
    opening_again_changes_nothing(ledger)?;
    one_append_order(ledger)?;
    a_refusal_changes_nothing(ledger)?;
    sale_allocations_within_net_sats(ledger)?;
    fiat_within_the_purchase_cost(ledger)?;
    fiat_within_each_fiat_account(ledger)?;
    sale_allocation_in_one_payout_batch(ledger)?;
    a_lot_restored_changes_no_state_or_figure(ledger)
}

fn opening_again_changes_nothing(ledger: &Ledger) -> Held {
    if !ledger.opened_again {
        return Ok(());
    }
    let mut same = ledger.db.lot_events(LOT)? == ledger.appended;
    for ((place, ..), shown) in ledger.appended.iter().zip(&ledger.shown) {
        same &= ledger.db.lot_at(LOT, *place)?.as_ref() == Some(shown);
    }
    broken_unless(same, "opening the database file again changed the lot")
}

fn one_append_order(ledger: &Ledger) -> Held {
    let mut read = vec![];
    for lot in (0..=ledger.others).map(LotId) {
        let events = ledger.db.lot_events(lot)?.into_iter();
        read.extend(events.map(|(place, at, event)| (place, lot, at, event)));
    }
    read.sort_by_key(|(place, ..)| *place);
    broken_unless(
        read == ledger.order,
        "the lots' lot events are not in append order",
    )
}

fn a_refusal_changes_nothing(ledger: &Ledger) -> Held {
    let same = ledger.db.lot_events(LOT)? == ledger.appended
        && ledger.db.lot(LOT)?.as_ref() == ledger.shown.last();
    broken_unless(same, "a refused lot event changed the lot")
}

fn sale_allocations_within_net_sats(ledger: &Ledger) -> Held {
    let Some(lot) = ledger.db.lot(LOT)? else {
        return Ok(());
    };
    let allocations = ledger.appended.iter();
    let allocations = allocations.filter_map(|(place, _, event)| match event {
        LotEvent::SaleOpened(opened) => match lot.sale_state(*place)? {
            SaleState::Open { .. } | SaleState::CompletedPurchase { .. } => Some(opened.sats.get()),
            SaleState::Cancelled | SaleState::Expired => None,
        },
        LotEvent::ExternalSale(sale) => Some(sale.sats.get()),
        _ => None,
    });
    let within = allocations.sum::<u128>() <= lot.net_sats().get();
    broken_unless(within, "the sale allocations are more than the net sats")
}

fn fiat_within_the_purchase_cost(ledger: &Ledger) -> Held {
    let Some(lot) = ledger.db.lot(LOT)? else {
        return Ok(());
    };
    let within = lot.recovered_fiat().get() + lot.reserved_fiat().get() <= PURCHASE_COST;
    broken_unless(
        within,
        "recovered and reserved fiat are more than the purchase cost",
    )
}

fn fiat_within_each_fiat_account(ledger: &Ledger) -> Held {
    let Some(lot) = ledger.db.lot(LOT)? else {
        return Ok(());
    };
    let on_accounts = ledger.appended.iter();
    let on_accounts = on_accounts.filter_map(|(place, _, event)| match event {
        LotEvent::SaleOpened(opened) => match lot.sale_state(*place)? {
            SaleState::Open { .. } | SaleState::CompletedPurchase { .. } => {
                Some((opened.fiat_account, opened.fiat.get()))
            }
            SaleState::Cancelled | SaleState::Expired => None,
        },
        LotEvent::ExternalSale(sale) => Some((sale.fiat_account, sale.fiat.get())),
        _ => None,
    });
    let on_accounts: Vec<_> = on_accounts.collect();
    let within = lot.recorded().fiat_accounts.each().all(|account| {
        let on_it = on_accounts.iter().filter(|(on, _)| *on == account.id);
        let on_it: u64 = on_it.map(|(_, fiat)| fiat).sum();
        match account.takes {
            Takes::AnyFiat => true,
            Takes::UpTo(most) | Takes::Exactly(most) => on_it <= most.get(),
        }
    });
    broken_unless(
        within,
        "recovered and reserved fiat on a fiat account are more than its account cap or payment slot",
    )
}

fn sale_allocation_in_one_payout_batch(ledger: &Ledger) -> Held {
    let batches = ledger
        .appended
        .iter()
        .filter_map(|(.., event)| match event {
            LotEvent::PayoutBatch { allocations, .. } => Some(allocations),
            _ => None,
        });
    let mut paid = BTreeSet::new();
    let one = batches.flatten().all(|allocation| paid.insert(allocation));
    broken_unless(one, "a sale allocation is in two payout batches")
}

fn a_lot_restored_changes_no_state_or_figure(ledger: &Ledger) -> Held {
    let later = ledger.appended.iter().skip(1);
    let later = later.zip(ledger.shown.windows(2));
    let mut restored = later.filter(|((.., event), _)| *event == LotEvent::Restored);
    let holds = restored.all(|(_, shown)| {
        shown[1].is_restored() && state_and_figures(&shown[1]) == state_and_figures(&shown[0])
    });
    broken_unless(
        holds,
        "a lot restored changed the state or a figure, or made no restored lot",
    )?;
    let is_lot_restored = |(.., event): &(_, _, LotEvent)| *event == LotEvent::Restored;
    let first = ledger.appended.iter().position(is_lot_restored);
    let before = &ledger.shown[..first.unwrap_or(ledger.shown.len())];
    broken_unless(
        before.iter().all(|lot| !lot.is_restored()),
        "a lot is a restored lot before its lot restored",
    )
}

fn state_and_figures(lot: &Lot) -> impl PartialEq {
    (
        lot.state(),
        lot.net_sats(),
        lot.saleable_sats(),
        lot.purchase_cost_left(),
        lot.recovered_fiat(),
        lot.reserved_fiat(),
        lot.free_payment_slots().collect::<Vec<_>>(),
        lot.custodial_sats(),
        lot.acquisition_fee(),
        lot.custody_reserve_payout_sats(),
        lot.gross_profit_sats(),
    )
}

fn broken_unless(holds: bool, broken: &str) -> Held {
    if holds { Ok(()) } else { Err(broken.into()) }
}

fn hold(rule: Rule, seeds: RangeInclusive<u64>) {
    let dir = new_dir();
    let outcome = |steps: &[u64]| {
        let played = AssertUnwindSafe(|| play(&dir, steps, rule, false));
        let played = catch_unwind(played).unwrap_or_else(|_| Err("BB panicked".into()));
        played.map_err(|broken| broken.to_string())
    };
    for seed in seeds {
        let steps = steps(seed);
        let first = outcome(&steps);
        if first.is_err() {
            let steps = shortest(steps, |steps| outcome(steps) == first);
            println!("Seed {seed} fails. To play it again:");
            println!("LOT_LEDGER_SEED={seed} cargo test --test lot_ledger_sequences -- --ignored");
            println!("Its shortest failing sequence:");
            let played = play(&dir, &steps, rule, true);
            panic!("seed {seed}: {played:?}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

fn new_dir() -> PathBuf {
    let thread = thread::current().id();
    let name = format!("lot ledger sequences {} {thread:?}", process::id());
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// Random bits from `SplitMix64`. A step is read against the lot ledger it meets, so a sequence with
/// steps left out is still a sequence.
fn steps(seed: u64) -> Vec<u64> {
    let mut state = seed;
    let step = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = state;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^ (bits >> 31)
    };
    std::iter::repeat_with(step).take(60).collect()
}

fn shortest(mut steps: Vec<u64>, fails: impl Fn(&[u64]) -> bool) -> Vec<u64> {
    let mut size = steps.len() / 2;
    while size > 0 {
        let before = steps.len();
        let mut at = 0;
        while at < steps.len() {
            let mut fewer = steps.clone();
            fewer.drain(at..steps.len().min(at + size));
            if fails(&fewer) {
                steps = fewer;
            } else {
                at += size;
            }
        }
        if steps.len() == before {
            size /= 2;
        }
    }
    steps
}

fn play(dir: &Path, steps: &[u64], rule: Rule, print: bool) -> Held {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir(dir)?;
    let path = dir.join("bitcoin-buddy.db");
    let mut ledger = Ledger {
        db: Database::open(&path)?,
        now: 1_793_545_200_000,
        appended: vec![],
        order: vec![],
        others: 0,
        shown: vec![],
        opened_again: false,
    };
    for step in steps {
        let mut draw = Draw(*step);
        let step = draw.below(12);
        ledger.opened_again = step < 2;
        if ledger.opened_again {
            if print {
                println!("BB opens the database file again");
            }
            ledger.db = Database::open(&path)?;
        } else if step == 2 {
            ledger.others += 1;
            let another = LotId(ledger.others);
            ledger.append(another, recorded(&mut draw), print)?;
        } else {
            ledger.now += HOUR
                * match draw.below(24) {
                    0 => -1,
                    1 => 23,
                    2 => 24,
                    _ => 1,
                };
            let event = ledger.lot_event(&mut draw);
            ledger.append(LOT, event, print)?;
        }
        rule(&ledger)?;
    }
    Ok(())
}

struct Ledger {
    db: Database,
    now: i64,
    appended: Vec<(LotEventId, Time, LotEvent)>,
    /// The lot events of every lot, as they were appended.
    order: Vec<(LotEventId, LotId, Time, LotEvent)>,
    others: u32,
    shown: Vec<Lot>,
    opened_again: bool,
}

impl Ledger {
    fn append(&mut self, lot: LotId, event: LotEvent, print: bool) -> Held {
        let at = Time(self.now);
        if print {
            println!("{lot:?} {at:?} {event:?}");
        }
        let answer = self.db.append(lot, at, event.clone());
        if print {
            println!("    {answer:?}");
        }
        match answer {
            Ok(place) => {
                self.order.push((place, lot, at, event.clone()));
                if lot == LOT {
                    self.appended.push((place, at, event));
                    self.shown.extend(self.db.lot(LOT)?);
                }
                Ok(())
            }
            Err(Error::Refused)
                if lot == LOT && event == LotEvent::Restored && !self.shown.is_empty() =>
            {
                Err("the lot ledger refused a lot restored".into())
            }
            Err(Error::Refused) => Ok(()),
            Err(err) => Err(err.into()),
        }
    }

    fn lot_event(&self, draw: &mut Draw) -> LotEvent {
        let Some(lot) = self.shown.last() else {
            let recorded = recorded(draw);
            let before = [
                recorded.clone(),
                recorded,
                LotEvent::OfferExpiry,
                LotEvent::Restored,
            ];
            return draw.pick(&before);
        };
        let sats_left = u64::try_from(lot.saleable_sats().get()).unwrap();
        match draw.below(27) {
            0 => recorded(draw),
            1..=6 => {
                let (right, wrong) = match lot.state() {
                    LotState::Offered => (OpenedBy::OfferAcceptance, OpenedBy::P1),
                    _ => (OpenedBy::P1, OpenedBy::OfferAcceptance),
                };
                let (fiat_account, fiat) = part_of_a_fiat_account(draw, lot);
                LotEvent::SaleOpened(SaleOpened {
                    opened_by: draw.pick(&[right, right, right, wrong]),
                    p1: P1Id(1),
                    custody: draw.pick(&[
                        SaleCustody::Custody,
                        SaleCustody::SelfCustody {
                            destination: address("bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"),
                        },
                    ]),
                    fiat_account,
                    fiat,
                    sats: draw.part(sats_left).into(),
                    price: per_bitcoin(8_300_000),
                })
            }
            7..=8 => {
                let (fiat_account, fiat) = part_of_a_fiat_account(draw, lot);
                LotEvent::ExternalSale(ExternalSale {
                    fiat_account,
                    fiat,
                    sats: draw.part(sats_left).into(),
                    send: draw.pick(&[
                        Sending::Later,
                        Sending::Now {
                            recipient: address("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
                        },
                    ]),
                    note: None,
                })
            }
            9..=10 => LotEvent::IvePaid {
                sale: self.place(draw, is_open_sale),
            },
            11 => LotEvent::Cancellation {
                sale: self.place(draw, is_open_sale),
                by: draw.pick(&[CancelledBy::P1, CancelledBy::P2]),
            },
            12 => LotEvent::SaleExpiry {
                sale: self.place(draw, is_open_sale),
            },
            13..=15 => {
                let is = draw.pick(&[is_open_sale, is_open_sale, is_sale]);
                LotEvent::FiatConfirmation {
                    sale: self.place(draw, is),
                }
            }
            16 => LotEvent::OfferExpiry,
            17 => LotEvent::AcquisitionFee {
                sats: draw.fee().into(),
            },
            18 => LotEvent::ReserveAddress {
                address: address(draw.pick(&[
                    "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
                    "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3",
                ])),
            },
            19..=21 => LotEvent::PayoutBatch {
                allocations: (0..=draw.below(3))
                    .map(|_| self.place(draw, takes_sats_for_good))
                    .collect(),
                sent: sent(draw),
            },
            22 => LotEvent::CustodyReservePayout { sent: sent(draw) },
            23..=25 => LotEvent::PayoutAcknowledgement {
                payout: self.place(draw, is_payout),
                onchain_fee: draw.one_in(2).then(|| draw.fee().into()),
            },
            _ => LotEvent::Restored,
        }
    }

    fn place(&self, draw: &mut Draw, is: fn(&Lot, LotEventId, &LotEvent) -> bool) -> LotEventId {
        let lot = self.shown.last().unwrap();
        let right = self.appended.iter();
        let right = right.filter(|(place, _, event)| is(lot, *place, event));
        let mut places: Vec<_> = right.map(|(place, ..)| *place).collect();
        if places.is_empty() || draw.one_in(8) {
            let any = 0..=u32::try_from(self.order.len()).unwrap();
            places = any.map(LotEventId).collect();
        }
        draw.pick(&places)
    }
}

fn is_sale(lot: &Lot, place: LotEventId, _: &LotEvent) -> bool {
    lot.sale_state(place).is_some()
}

fn is_open_sale(lot: &Lot, place: LotEventId, _: &LotEvent) -> bool {
    matches!(lot.sale_state(place), Some(SaleState::Open { .. }))
}

fn takes_sats_for_good(lot: &Lot, place: LotEventId, event: &LotEvent) -> bool {
    matches!(event, LotEvent::ExternalSale(_))
        || matches!(
            lot.sale_state(place),
            Some(SaleState::CompletedPurchase { .. })
        )
}

fn is_payout(lot: &Lot, place: LotEventId, _: &LotEvent) -> bool {
    lot.payout(place).is_some()
}

fn recorded(draw: &mut Draw) -> LotEvent {
    LotEvent::Recorded(Recorded {
        net_sats: 1_066_666.into(),
        purchase_cost: PURCHASE_COST.into(),
        acquisition_price: per_bitcoin(7_500_000),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: fiat_accounts(draw),
        offering: if draw.one_in(3) {
            Offering::NotOffered
        } else {
            Offering::Offered(rate_png())
        },
        comment: None,
    })
}

fn fiat_accounts(draw: &mut Draw) -> FiatAccounts {
    if draw.one_in(2) {
        let slots: &[u64] = draw.pick(&[
            &[46_480, 33_520][..],
            &[40_000, 40_000],
            &[10_000, 50_000, 20_000],
        ]);
        let slots = slots.iter().zip(1..).map(|(fiat, nth)| PaymentSlot {
            name: format!("p2-upi{nth}@fixture"),
            fiat: (*fiat).into(),
        });
        return FiatAccounts::PaymentSlots(OneOrMore::new(slots.collect()).unwrap());
    }
    let caps: &[u64] = draw.pick(&[&[80_000][..], &[20_000, 60_000], &[40_000, 10_000, 30_000]]);
    let accounts = caps.iter().zip(1..).map(|(cap, nth)| CappedAccount {
        name: format!("p2-upi{nth}@fixture"),
        cap: (*cap).into(),
    });
    let accounts = OneOrMore::new(accounts.collect()).unwrap();
    if draw.one_in(3) {
        let names = accounts.into_vec().into_iter().map(|account| account.name);
        FiatAccounts::Uncapped(OneOrMore::new(names.collect()).unwrap())
    } else {
        FiatAccounts::Capped(accounts)
    }
}

fn part_of_a_fiat_account(draw: &mut Draw, lot: &Lot) -> (FiatAccountId, Fiat) {
    let account = FiatAccountId(draw.pick(&[0, 0, 0, 1, 1, 2, 3]));
    let recorded = lot.recorded().fiat_accounts.get(account);
    if let Some(Takes::Exactly(slot)) = recorded.map(|account| account.takes) {
        let fiat = slot.get();
        let fiat = draw.pick(&[fiat, fiat, fiat, fiat + 1, fiat / 4]);
        return (account, fiat.into());
    }
    let left = lot.cap_left(account);
    let left = left.unwrap_or_else(|| lot.purchase_cost_left());
    (account, draw.part(left.get()).into())
}

fn rate_png() -> Screenshot {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Screenshot::try_from(&file).unwrap()
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::new(fiat.into(), 100_000_000.into()).unwrap()
}

fn address(text: &str) -> MainnetAddress {
    text.parse().unwrap()
}

fn sent(draw: &mut Draw) -> Option<PayoutTransaction> {
    draw.one_in(2).then(|| PayoutTransaction {
        signed: "02000000".to_owned(),
        txid: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
        onchain_fee: draw.fee().into(),
    })
}

struct Draw(u64);

impl Draw {
    fn below(&mut self, bound: u64) -> u64 {
        let drawn = self.0 % bound;
        self.0 /= bound;
        drawn
    }

    fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    fn pick<T: Clone>(&mut self, from: &[T]) -> T {
        let bound = u64::try_from(from.len()).unwrap();
        from[usize::try_from(self.below(bound)).unwrap()].clone()
    }

    fn part(&mut self, whole: u64) -> u64 {
        self.pick(&[whole + 1, whole, whole / 4, whole / 4, whole / 8, whole / 8])
    }

    fn fee(&mut self) -> u64 {
        self.pick(&[0, 1_000, 30_000, u64::MAX])
    }
}
