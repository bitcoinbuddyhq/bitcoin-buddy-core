#[expect(dead_code, reason = "these cases read no figures")]
mod case_desk;
mod onboarded;
mod per_bitcoin;
mod rupee_desk;
mod sends;
mod support;
mod worked_lot;
mod wren;

use std::panic::{AssertUnwindSafe, catch_unwind};

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{AddAnswer, FixedSpot, FixtureDaemon, SignAnswer, Told};
use bitcoin_buddy::domain::NewP1;
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotEvent, LotEventId, LotId, Sending, Time,
};
use bitcoin_buddy::domain::money::Sats;
use bitcoin_buddy::ports::ElectrumRpc;
use case_desk::{Desk, P2, WREN as THE_P1, sent};
use onboarded::add_onboarded;
use per_bitcoin::per_bitcoin;
use rupee_desk::open;
use sends::answer_sends_with_recipients;
use support::Folder;
use worked_lot::worked_lot;
use wren::{WREN, wren};

const LOT_1: LotId = LotId(1);
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const AAAA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

const HOUR: i64 = 60 * 60 * 1000;
const A_WEEK_LATER: Time = Time(168 * HOUR);
const THIRTY_DAYS_LATER: Time = Time(720 * HOUR);

const SAYINGS: [&str; 6] = [
    "“The more bitcoin we buy, the less politicians matter.”",
    "“It’s inevitable that all governments will print their own fiat currency to shreds to buy Bitcoin.”",
    "“The only way to know that the #Bitcoin you bought really exists is to withdraw from the exchange or service to your own wallet.”",
    "“Do you realize how stupid we are going to look to future generations when they find out most of us believed the only way for money to work is to have a banking cartel that can create it out of thin air?”",
    "“Bitcoin is not a scam. The real scam is going to a 9-5 for 40 years.”",
    "“Separation of money and state is a moral imperative.”",
];

const SENT_560000_SATS: &str = "\
✅ Purchase complete.

560,000 sats sent to:
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

30-day volume: Rs. 46,480
Rs. 3,521 more in the next 30 days drops your premium to 3.5%.

“The more bitcoin we buy, the less politicians matter.”";

const SENT_29205_SATS: &str = "\
✅ Purchase complete.

29,205 sats sent to:
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

30-day volume: Rs. 12,500
Rs. 12,500 more in the next 30 days drops your premium to 3.75%.

“The more bitcoin we buy, the less politicians matter.”";

const SENT_120192_SATS: &str = "\
✅ Purchase complete.

120,192 sats sent to:
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

30-day volume: Rs. 12,500
Rs. 12,500 more in the next 30 days drops your premium to 3.75%.

“It’s inevitable that all governments will print their own fiat currency to shreds to buy Bitcoin.”";

const FAQ_1: &str = "1. Premium";

fn in_custody(base_premium: &str) -> NewP1 {
    NewP1 {
        base_premium: base_premium.parse().unwrap(),
        custody_mode: CustodyMode::Custody,
        ..wren()
    }
}

fn with_the_worked_lot_and(p1: NewP1, folder: &Folder) -> Bb {
    let mut bb = open(folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap().unwrap();
    add_onboarded(&mut bb, p1);
    bb
}

/// Wren opens a sale of `fiat` at spot 8,000,000 per bitcoin, and P2 confirms its fiat. What BB
/// then sends Wren.
fn purchases(bb: &mut Bb, fiat: u64, at: Time) -> String {
    let wren = WREN.parse().unwrap();
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let destination = DESTINATION.parse().ok();
    let opened = bb.open_sale(&wren, Request::Fiat(fiat.into()), destination, at, &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("Wren's sale of {fiat} opens");
    };
    bb.confirm_fiat(sale, at).unwrap().unwrap();
    let mut told = to_wren(bb);
    assert_eq!(told.len(), 1, "{told:?}");
    told.remove(0)
}

fn to_wren(bb: &mut Bb<impl ElectrumRpc>) -> Vec<String> {
    let sends = answer_sends_with_recipients(bb).into_iter();
    let to_wren = sends.filter(|(to, _)| to == WREN);
    to_wren.map(|(_, body)| body).collect()
}

fn volume_lines(message: &str) -> Vec<&str> {
    let lines = message.lines();
    let from_the_volume = lines.skip_while(|line| !line.starts_with("30-day volume"));
    from_the_volume
        .take_while(|line| !line.is_empty())
        .collect()
}

fn saying(message: &str) -> &str {
    message.lines().last().unwrap()
}

/// The lines of the last message to a P1 in custody mode who purchases each of `fiat` in turn.
fn shown_after(base_premium: &str, fiat: &[u64]) -> String {
    let folder = Folder::fresh();
    let mut bb = with_the_worked_lot_and(in_custody(base_premium), &folder);
    let messages = fiat.iter().map(|fiat| purchases(&mut bb, *fiat, Time(0)));
    volume_lines(&messages.last().unwrap()).join("\n")
}

#[test]
fn a_purchase_complete_message_shows_the_30_day_volume_and_the_least_fiat_to_a_lower_premium() {
    let shown = [
        shown_after("5%", &[2_500]),
        shown_after("5%", &[10_000]),
        shown_after("5%", &[50_000]),
        shown_after("1%", &[5_000]),
    ];
    assert_eq!(
        shown,
        [
            "30-day volume: Rs. 2,500\nRs. 2,500 more in the next 30 days drops your premium to 6%.",
            "30-day volume: Rs. 10,000\nRs. 15,000 more in the next 30 days drops your premium to 4.75%.",
            "30-day volume: Rs. 50,000\nRs. 1 more in the next 30 days drops your premium to 4.5%.",
            "30-day volume: Rs. 5,000\nRs. 5,000 more in the next 30 days drops your premium to 1%.",
        ]
    );
}

#[test]
fn with_no_volume_tier_of_a_lower_premium_nothing_follows_the_30_day_volume() {
    let shown = [
        shown_after("5%", &[40_000, 10_001]),
        shown_after("1%", &[10_000]),
    ];
    assert_eq!(
        shown,
        ["30-day volume: Rs. 50,001", "30-day volume: Rs. 10,000"]
    );
}

#[test]
fn a_p1_s_purchases_end_with_the_six_sayings_in_turn_and_the_seventh_with_the_first_again() {
    let folder = Folder::fresh();
    let mut bb = with_the_worked_lot_and(in_custody("5%"), &folder);
    let messages = [2_500; 7].map(|fiat| purchases(&mut bb, fiat, Time(0)));
    let shown = messages.each_ref().map(|message| saying(message));
    let [first, second, third, fourth, fifth, sixth] = SAYINGS;
    assert_eq!(shown, [first, second, third, fourth, fifth, sixth, first]);
}

#[test]
fn a_purchase_confirmed_30_days_before_is_outside_the_30_day_volume_and_keeps_its_place_among_the_sayings()
 {
    let folder = Folder::fresh();
    let mut bb = with_the_worked_lot_and(in_custody("5%"), &folder);
    purchases(&mut bb, 33_520, Time(0));
    let message = purchases(&mut bb, 2_500, THIRTY_DAYS_LATER);
    assert_eq!(
        (volume_lines(&message), saying(&message)),
        (
            vec![
                "30-day volume: Rs. 2,500",
                "Rs. 2,500 more in the next 30 days drops your premium to 6%."
            ],
            SAYINGS[1]
        )
    );
}

/// The worked self-custody P1's purchase of 560,000 sats in a payout batch BB returned, with every
/// earlier send answered.
fn with_the_batch_returned() -> Desk {
    let mut desk = Desk::at("p1_sale_confirmed");
    answer_sends_with_recipients(&mut desk.bb);
    desk.runs(&["p1_payout_batch"]);
    desk
}

#[test]
fn a_returned_batch_tells_the_p1_nothing_until_p2_acknowledges_it_and_then_that_the_sats_are_sent()
{
    let mut desk = with_the_batch_returned();
    let returned = answer_sends_with_recipients(&mut desk.bb);
    desk.runs(&["acknowledge_p1_payout_batch"]);
    let acknowledged = answer_sends_with_recipients(&mut desk.bb);
    assert_eq!(
        (returned, acknowledged),
        (vec![], vec![sent(THE_P1, SENT_560000_SATS)])
    );
}

#[test]
fn an_acknowledgement_that_acknowledges_nothing_sends_the_p1_nothing() {
    let mut desk = with_the_batch_returned();
    let lot = desk.lot();
    let (batch, _) = lot.unacknowledged_payout_batches().next().unwrap();
    let with_no_fee = desk.bb.acknowledge_payout(LOT_1, batch, None, desk.now);
    let told = answer_sends_with_recipients(&mut desk.bb);
    desk.runs(&["acknowledge_p1_payout_batch"]);
    answer_sends_with_recipients(&mut desk.bb);
    let again = desk.records("acknowledge_p1_payout_batch");
    assert_eq!(
        (
            with_no_fee.unwrap(),
            told,
            again,
            answer_sends_with_recipients(&mut desk.bb)
        ),
        (None, vec![], false, vec![])
    );
}

#[test]
fn when_bb_stops_right_after_the_acknowledgement_the_p1_is_told_once_after_the_restart() {
    let mut desk = with_the_batch_returned();
    desk.runs(&["acknowledge_p1_payout_batch"]);
    let mut desk = desk.restart();
    assert_eq!(
        answer_sends_with_recipients(&mut desk.bb),
        [sent(THE_P1, SENT_560000_SATS)]
    );
}

#[test]
fn before_signal_cli_answers_that_message_the_p1_s_4_on_the_p1_main_menu_shows_faq() {
    let mut desk = with_the_batch_returned();
    desk.wren("trade");
    desk.runs(&["acknowledge_p1_payout_batch"]);
    let faq = desk.wren("4").unwrap();
    assert_eq!(faq.lines().next(), Some(FAQ_1));
}

#[test]
fn a_send_now_external_sale_in_the_batch_sends_no_message_of_its_own() {
    let mut desk = Desk::at("p1_sale_confirmed");
    answer_sends_with_recipients(&mut desk.bb);
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        note: None,
    };
    let recorded = desk.bb.record_external_sale(LOT_1, sale, desk.now);
    recorded.unwrap().unwrap();
    desk.runs(&["p1_payout_batch", "acknowledge_p1_payout_batch"]);
    assert_eq!(
        answer_sends_with_recipients(&mut desk.bb),
        [sent(THE_P1, SENT_560000_SATS)]
    );
}

#[test]
fn a_p1_deactivated_before_the_acknowledgement_is_told_nothing() {
    let mut desk = with_the_batch_returned();
    desk.bb.deactivate_p1(&THE_P1.parse().unwrap()).unwrap();
    desk.runs(&["acknowledge_p1_payout_batch"]);
    assert_eq!(answer_sends_with_recipients(&mut desk.bb), []);
}

#[test]
fn acknowledging_the_custody_reserve_payout_tells_no_p1_anything() {
    let mut desk = Desk::at("custody_reserve_payout_returned");
    answer_sends_with_recipients(&mut desk.bb);
    desk.runs(&["acknowledge_custody_reserve_payout"]);
    assert_eq!(answer_sends_with_recipients(&mut desk.bb), []);
}

fn acknowledges(bb: &mut Bb, batch: LotEventId) {
    let acknowledged = bb.acknowledge_payout(LOT_1, batch, Some(Sats::from(2_000)), Time(0));
    acknowledged.unwrap().unwrap();
}

#[test]
fn two_purchases_of_one_p1_in_one_batch_get_two_messages_each_with_its_own_saying() {
    let folder = Folder::fresh();
    let mut bb = with_the_worked_lot_and(wren(), &folder);
    purchases(&mut bb, 2_500, Time(0));
    purchases(&mut bb, 10_000, Time(0));
    let batch = bb.pay_now(LOT_1, Time(0)).unwrap().unwrap();
    acknowledges(&mut bb, batch);
    assert_eq!(to_wren(&mut bb), [SENT_29205_SATS, SENT_120192_SATS]);
}

#[test]
fn the_second_purchase_s_batch_acknowledged_first_leaves_each_purchase_its_own_saying() {
    let folder = Folder::fresh();
    let mut bb = with_the_worked_lot_and(wren(), &folder);
    let batches = [2_500, 10_000].map(|fiat| {
        purchases(&mut bb, fiat, Time(0));
        bb.pay_now(LOT_1, Time(0)).unwrap().unwrap()
    });
    let [first, second] = batches;
    let told = [second, first].map(|batch| {
        acknowledges(&mut bb, batch);
        to_wren(&mut bb)
    });
    assert_eq!(told, [[SENT_120192_SATS], [SENT_29205_SATS]]);
}

type OnDesk = Desk<FixtureDaemon>;

/// The worked self-custody P1's purchase of 560,000 sats unpaid with the Electrum plugin on, and
/// every earlier send answered.
fn with_the_plugin_on() -> OnDesk {
    let mut desk = Desk::on("on_settlement_pending");
    answer_sends_with_recipients(&mut desk.bb);
    desk
}

fn signs_as_aaaa() -> SignAnswer {
    SignAnswer::Signs {
        txid: AAAA.to_owned(),
        onchain_fee: 2_000.into(),
    }
}

#[test]
fn a_batch_the_daemon_signs_tells_the_p1_that_the_sats_are_sent_and_its_acknowledgement_tells_nothing()
 {
    let mut desk = with_the_plugin_on();
    desk.runs(&["p1_payout_batch_sent"]);
    let on_the_send = answer_sends_with_recipients(&mut desk.bb);
    desk.runs(&["acknowledge_sent_p1_payout_batch"]);
    assert_eq!(
        (on_the_send, answer_sends_with_recipients(&mut desk.bb)),
        (vec![sent(THE_P1, SENT_560000_SATS)], vec![])
    );
}

#[test]
fn a_batch_the_daemon_signs_an_hour_late_tells_the_p1_nothing_before_and_once_after() {
    let mut desk = with_the_plugin_on();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let unsigned = answer_sends_with_recipients(&mut desk.bb);
    desk.daemon().answers_sign(signs_as_aaaa());
    desk.bb.payouts_due(Time(A_WEEK_LATER.0 + HOUR)).unwrap();
    assert_eq!(
        (unsigned, answer_sends_with_recipients(&mut desk.bb)),
        (vec![], vec![sent(THE_P1, SENT_560000_SATS)])
    );
}

#[test]
fn when_bb_stops_right_after_the_write_of_the_sent_batch_the_p1_is_told_once_after_the_restart() {
    let mut desk = with_the_plugin_on();
    desk.daemon().answers_sign(signs_as_aaaa());
    desk.daemon().answers_add(AddAnswer::Holds);
    let stopped = catch_unwind(AssertUnwindSafe(|| {
        desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    }));
    stopped.expect_err("BB stops");
    let mut desk = desk.restart();
    desk.bb.broadcast_again(A_WEEK_LATER).unwrap();
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(
        (
            desk.daemon().told().pop(),
            answer_sends_with_recipients(&mut desk.bb)
        ),
        (
            Some(Told::Broadcast(AAAA.to_owned())),
            vec![sent(THE_P1, SENT_560000_SATS)]
        )
    );
}

#[test]
fn with_the_plugin_on_a_restored_lot_s_returned_batch_tells_the_p1_at_the_acknowledgement() {
    let mut desk = with_the_plugin_on();
    let mut file = Database::open(&desk.path()).unwrap();
    file.append(LOT_1, desk.now, LotEvent::Restored).unwrap();
    desk.runs(&["p1_payout_batch"]);
    let returned = answer_sends_with_recipients(&mut desk.bb);
    desk.runs(&["acknowledge_p1_payout_batch"]);
    let mut acknowledged = answer_sends_with_recipients(&mut desk.bb);
    acknowledged.retain(|(to, _)| to != P2);
    assert_eq!(
        (returned, acknowledged),
        (vec![], vec![sent(THE_P1, SENT_560000_SATS)])
    );
}
