#[expect(dead_code, reason = "these cases read no figures and play no P1")]
mod case_desk;
mod electrum_on;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::{FakeClock, FixtureDaemon};
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEvent, LotEventId, LotId, LotState, Offering, Recorded,
    Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, Sender};
use bitcoin_buddy::ports::ElectrumRpc;
use case_desk::{Desk, P2};
use electrum_on::electrum_on;
use rusqlite::Connection;
use sends::answer_sends;

const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
const OTHER_RESERVE_ADDRESS: &str =
    "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const LIGHTNING_INVOICE: &str =
    "lnbc2500u1pvjluezpp5qqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqypq";

const PAYOUTS: &str = "\
1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back";

const THE_LIST: &str = "\
Choose the custody-reserve payout to open.

1. Lot 1 — 320,000 sats
0. Go back";

const ADDRESS_PROMPT: &str = "\
Enter lot 1's reserve address, a new address outside the inventory wallet.

0. Go back";

const CONFIRM_ADDRESS: &str = "\
Confirm this reserve address for lot 1.
bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none

1. Confirm
0. Go back";

const CONFIRM_RETURNS_THE_PAYOUT: &str = "\
Confirm this reserve address for lot 1.
bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Confirm returns this payout. Its address and the acquisition fee cannot change after that.

1. Confirm
0. Go back";

const NOT_RETURNED_YET: &str = "\
Lot 1 — custody-reserve payout of 320,000 sats
No payout is returned yet. Acknowledge each payout batch of this lot first.
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Change the reserve address
0. Go back";

const RETURNED: &str = "\
Lot 1 — custody-reserve payout of 320,000 sats
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

const RETURNED_WITH_A_FEE: &str = "\
Lot 1 — custody-reserve payout of 350,000 sats
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: 30,000 sats
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

const RETURNED_ON_A_RESTORED_LOT: &str = "\
Lot 1 — custody-reserve payout of 320,000 sats
This lot was restored. Check the inventory wallet before you pay.
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

const RETURNED_OF_1000000_SENT_LATER: &str = "\
Lot 1 — custody-reserve payout of 1,000,000 sats
Custodial sats: 0
Send-later sats: 1,000,000
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

const FEE_PROMPT: &str = "\
Enter the on-chain fee in sats.

0. Go back";

const CONFIRM_FEE: &str = "\
Acknowledge this custody-reserve payout of lot 1.
Custody-reserve payout: 320,000 sats
On-chain fee: 1,000 sats

2. Confirm
0. Go back";

const THE_LIST_OF_TWO_LOTS: &str = "\
Choose the custody-reserve payout to open.

1. Lot 1 — 320,000 sats
2. Lot 2 — 1,000,000 sats
0. Go back";

const THE_LIST_OF_LOT_2: &str = "\
Choose the custody-reserve payout to open.

1. Lot 2 — 1,000,000 sats
0. Go back";

const WREN_S_BATCH: &str = "\
Lot 1 — payout batch of 560,000 sats
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh — 560,000 sats

1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back";

const CONFIRM_WREN_S_FEE: &str = "\
Acknowledge this payout batch of lot 1.
Payout batch: 560,000 sats
On-chain fee: 2,000 sats

2. Confirm
0. Go back";

fn settlement_pending() -> Desk {
    after(
        Desk::at("both_sales_open"),
        &["confirm_p1", "confirm_p1c", "p1_payout_batch"],
    )
}

fn after(mut desk: Desk, acts: &[&str]) -> Desk {
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

fn with_the_address() -> Desk {
    after(settlement_pending(), &["give_reserve_address"])
}

fn with_the_payout_returned() -> Desk {
    after(with_the_address(), &["acknowledge_p1_payout_batch"])
}

fn with_wren_s_batch_acknowledged() -> Desk {
    after(settlement_pending(), &["acknowledge_p1_payout_batch"])
}

fn sends(bb: &mut Bb<impl ElectrumRpc>, text: &str) -> String {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop().unwrap()
}

fn replies<const N: usize>(desk: &mut Desk, texts: [&str; N]) -> [String; N] {
    texts.map(|text| sends(&mut desk.bb, text))
}

fn shown(desk: &mut Desk, texts: &str) -> String {
    let replies = texts.split(' ').map(|text| sends(&mut desk.bb, text));
    replies.last().unwrap()
}

fn not_accepted(screen: &str) -> String {
    format!("That was not accepted.\n{screen}")
}

fn no_payout() -> String {
    format!("There is no custody-reserve payout.\n\n{PAYOUTS}")
}

fn address_recorded(desk: &Desk) -> Option<String> {
    use CustodyReservePayout::{Made, NotMade};
    match desk.lot().custody_reserve_payout() {
        Some(NotMade { address } | Made { address, .. }) => Some(address.to_string()),
        _ => None,
    }
}

fn the_returned_payout(desk: &Desk) -> Option<LotEventId> {
    match desk.lot().custody_reserve_payout() {
        Some(CustodyReservePayout::Made { id, .. }) => Some(id),
        _ => None,
    }
}

fn how_many_returned(desk: &Desk) -> usize {
    let events = desk.lot_events().into_iter();
    let returned =
        events.filter(|(.., event)| matches!(event, LotEvent::CustodyReservePayout { .. }));
    returned.count()
}

fn acknowledges_with_3000_sats(desk: &mut Desk, payout: LotEventId) {
    let fee = Some(3_000.into());
    let acknowledged = desk
        .bb
        .acknowledge_payout(LotId(1), payout, fee, desk.now)
        .unwrap();
    assert!(acknowledged.is_some(), "the acknowledgement records");
}

fn sells_for_80000_fiat(desk: &mut Desk, lot: u32, send: Sending) {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 80_000.into(),
        sats: 1_000_000.into(),
        send,
        note: None,
    };
    let recorded = desk.bb.record_external_sale(LotId(lot), sale, desk.now);
    assert!(recorded.unwrap().is_some(), "the external sale records");
}

fn sells_lot_2_whole_to_send_later(desk: &mut Desk) {
    let per_bitcoin = |fiat: u64| FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap();
    let lot = Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    };
    desk.bb.record_lot(lot, desk.now).unwrap().unwrap();
    sells_for_80000_fiat(desk, 2, Sending::Later);
}

#[test]
fn the_p2_main_menu_counts_wren_s_batch_and_the_custody_reserve_payout_with_no_reserve_address() {
    let menu = shown(&mut settlement_pending(), "menu");
    assert_eq!(menu.lines().nth(1), Some("2. Payouts (2)"));
}

#[test]
fn payouts_2_lists_the_lot_and_repeats_on_2_and_hello() {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2");
    assert_eq!(replies(&mut desk, ["2", "2", "hello"]), [THE_LIST; 3]);
}

#[test]
fn zero_on_custody_reserve_payouts_shows_payouts() {
    assert_eq!(shown(&mut settlement_pending(), "menu 2 2 0"), PAYOUTS);
}

#[test]
fn opening_a_payout_with_no_reserve_address_prompts_for_it_and_0_shows_custody_reserve_payouts() {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2 2");
    assert_eq!(replies(&mut desk, ["1", "0"]), [ADDRESS_PROMPT, THE_LIST]);
}

#[test]
fn the_reserve_address_prompt_repeats_on_a_digit_text_and_a_lightning_invoice() {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2 2 1");
    let replies = replies(&mut desk, ["1", "hello", LIGHTNING_INVOICE]);
    assert_eq!(
        (replies, address_recorded(&desk)),
        ([(); 3].map(|()| not_accepted(ADDRESS_PROMPT)), None)
    );
}

#[test]
fn a_reserve_address_shows_the_confirm_which_9_repeats_and_records_none() {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2 2 1");
    let replies = replies(&mut desk, [RESERVE_ADDRESS, "9"]);
    assert_eq!(
        (
            replies.each_ref().map(String::as_str),
            address_recorded(&desk)
        ),
        ([CONFIRM_ADDRESS; 2], None)
    );
}

#[test]
fn zero_on_the_confirm_shows_the_reserve_address_prompt() {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2 2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    assert_eq!(shown(&mut desk, "0"), ADDRESS_PROMPT);
}

#[test]
fn confirm_records_the_reserve_address_and_shows_the_payout_not_returned_yet() {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2 2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    let reply = shown(&mut desk, "1");
    assert_eq!(
        (
            reply,
            address_recorded(&desk).as_deref(),
            how_many_returned(&desk)
        ),
        (
            format!("Reserve address recorded.\n{NOT_RETURNED_YET}"),
            Some(RESERVE_ADDRESS),
            0
        )
    );
}

#[test]
fn a_payout_not_returned_yet_repeats_on_9_and_0_shows_the_list_which_opens_it_again() {
    let mut desk = with_the_address();
    shown(&mut desk, "menu 2 2 1");
    assert_eq!(
        replies(&mut desk, ["9", "0", "1"]),
        [NOT_RETURNED_YET, THE_LIST, NOT_RETURNED_YET]
    );
}

#[test]
fn change_the_reserve_address_prompts_for_it_and_0_shows_that_payout() {
    let mut desk = with_the_address();
    shown(&mut desk, "menu 2 2 1");
    assert_eq!(
        replies(&mut desk, ["1", "0"]),
        [ADDRESS_PROMPT, NOT_RETURNED_YET]
    );
}

#[test]
fn a_changed_reserve_address_is_on_that_payout() {
    let mut desk = with_the_address();
    shown(&mut desk, "menu 2 2 1 1");
    shown(&mut desk, OTHER_RESERVE_ADDRESS);
    let changed = NOT_RETURNED_YET.replace(RESERVE_ADDRESS, OTHER_RESERVE_ADDRESS);
    assert_eq!(
        replies(&mut desk, ["1", "9"]),
        [
            format!("Reserve address recorded.\n{changed}"),
            changed.clone()
        ]
    );
}

#[test]
fn acknowledging_wren_s_batch_says_the_custody_reserve_payout_is_returned() {
    let mut desk = with_the_address();
    let reply = shown(&mut desk, "menu 2 1 1 1 2000 2");
    let expected = format!(
        "Payout batch of 560,000 sats acknowledged.\n\
         Custody-reserve payout of 320,000 sats returned. It is in Payouts.\n\
         \n\
         {PAYOUTS}"
    );
    assert_eq!((reply, how_many_returned(&desk)), (expected, 1));
}

#[test]
fn once_the_payout_is_returned_the_p2_main_menu_counts_1_payout_and_the_lots_screen_has_no_acquisition_fee_row()
 {
    let mut desk = with_the_address();
    let has_row = |screen: &str| screen.contains("\n6. Acquisition fee\n");
    let before = shown(&mut desk, "menu 3 2");
    shown(&mut desk, "menu 2 1 1 1 2000 2");
    let menu = shown(&mut desk, "menu");
    let now = shown(&mut desk, "3 2");
    assert_eq!(
        (has_row(&before), menu.lines().nth(1), has_row(&now)),
        (true, Some("2. Payouts (1)"), false)
    );
}

#[test]
fn custody_reserve_payouts_1_shows_the_returned_payout_and_9_repeats_it() {
    let mut desk = with_the_payout_returned();
    shown(&mut desk, "menu 2 2");
    assert_eq!(replies(&mut desk, ["1", "9"]), [RETURNED; 2]);
}

#[test]
fn acknowledge_on_the_payout_prompts_for_the_on_chain_fee_and_1000_shows_the_confirm_which_1_repeats()
 {
    let mut desk = with_the_payout_returned();
    shown(&mut desk, "menu 2 2 1");
    let replies = replies(&mut desk, ["1", "1000", "1"]);
    let payout = the_returned_payout(&desk).unwrap();
    assert_eq!(
        (
            replies.each_ref().map(String::as_str),
            desk.lot().payout(payout).unwrap().onchain_fee()
        ),
        ([FEE_PROMPT, CONFIRM_FEE, CONFIRM_FEE], None)
    );
}

#[test]
fn the_on_chain_fee_prompt_of_the_payout_repeats_on_a_value_that_is_not_a_whole_number_above_0() {
    let mut desk = with_the_payout_returned();
    shown(&mut desk, "menu 2 2 1 1");
    let replies = replies(&mut desk, ["-1", "abc", "1.5", "00"]);
    assert_eq!(replies, [(); 4].map(|()| not_accepted(FEE_PROMPT)));
}

#[test]
fn zero_on_the_fee_confirm_shows_the_prompt_and_0_there_shows_the_payout() {
    let mut desk = with_the_payout_returned();
    shown(&mut desk, "menu 2 2 1 1 1000");
    assert_eq!(replies(&mut desk, ["0", "0"]), [FEE_PROMPT, RETURNED]);
}

#[test]
fn confirm_acknowledges_the_payout_with_1000_sats_locks_the_lot_and_none_is_counted_or_listed_after_it()
 {
    let mut desk = with_the_payout_returned();
    let payout = the_returned_payout(&desk).unwrap();
    let reply = shown(&mut desk, "menu 2 2 1 1 1000 2");
    let menu = shown(&mut desk, "menu");
    let lot = desk.lot();
    assert_eq!(
        (
            reply,
            lot.payout(payout).unwrap().onchain_fee(),
            lot.state(),
            menu.lines().nth(1),
            shown(&mut desk, "2 2")
        ),
        (
            format!("Custody-reserve payout of 320,000 sats acknowledged.\n\n{PAYOUTS}"),
            Some(1_000.into()),
            LotState::Locked,
            Some("2. Payouts (0)"),
            no_payout()
        )
    );
}

#[test]
fn with_wren_s_batch_acknowledged_the_confirm_says_it_returns_the_payout_and_1_returns_it() {
    let mut desk = with_wren_s_batch_acknowledged();
    shown(&mut desk, "menu 2 2 1");
    let replies = replies(&mut desk, [RESERVE_ADDRESS, "1", "9"]);
    let returned = format!("Custody-reserve payout of 320,000 sats returned.\n{RETURNED}");
    assert_eq!(
        (replies, how_many_returned(&desk)),
        (
            [
                CONFIRM_RETURNS_THE_PAYOUT.to_owned(),
                returned,
                RETURNED.to_owned()
            ],
            1
        )
    );
}

#[test]
fn with_an_acquisition_fee_of_30000_sats_the_returned_payout_is_350000_sats_with_that_fee() {
    let acts = ["enter_acquisition_fee", "give_reserve_address"];
    let mut desk = after(with_wren_s_batch_acknowledged(), &acts);
    assert_eq!(shown(&mut desk, "menu 2 2 1"), RETURNED_WITH_A_FEE);
}

#[test]
fn the_offered_lots_external_sale_sent_later_is_a_payout_of_1000000_send_later_sats() {
    let mut desk = Desk::at("offered");
    sells_for_80000_fiat(&mut desk, 1, Sending::Later);
    shown(&mut desk, "menu 2 2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    let returned = format!(
        "Custody-reserve payout of 1,000,000 sats returned.\n{RETURNED_OF_1000000_SENT_LATER}"
    );
    assert_eq!(shown(&mut desk, "1"), returned);
}

#[test]
fn a_lot_sold_whole_by_a_send_now_external_sale_an_open_lot_and_a_closing_lot_are_not_listed() {
    let mut sent_now = Desk::at("offered");
    let recipient = RECIPIENT.parse().unwrap();
    sells_for_80000_fiat(&mut sent_now, 1, Sending::Now { recipient });
    let desks = [
        sent_now,
        Desk::at("recorded"),
        Desk::at("both_open_with_fee"),
    ];
    let listed = desks.map(|mut desk| shown(&mut desk, "menu 2 2"));
    assert_eq!(listed, [(); 3].map(|()| no_payout()));
}

#[test]
fn a_restored_lots_returned_payout_says_to_check_the_inventory_wallet_before_paying() {
    let mut desk = with_the_payout_returned();
    let mut database = Database::open(&desk.path()).unwrap();
    database
        .append(LotId(1), desk.now, LotEvent::Restored)
        .unwrap();
    assert_eq!(shown(&mut desk, "menu 2 2 1"), RETURNED_ON_A_RESTORED_LOT);
}

#[test]
fn when_the_payout_is_returned_under_its_row_that_changes_the_address_1_shows_it_as_it_is_now() {
    let mut desk = with_the_address();
    shown(&mut desk, "menu 2 2 1");
    let mut desk = after(desk, &["acknowledge_p1_payout_batch"]);
    assert_eq!(replies(&mut desk, ["1", "1"]), [RETURNED, FEE_PROMPT]);
}

#[test]
fn when_the_payout_is_returned_under_the_confirm_for_another_address_1_is_not_accepted_and_records_nothing()
 {
    let mut desk = with_the_address();
    shown(&mut desk, "menu 2 2 1 1");
    shown(&mut desk, OTHER_RESERVE_ADDRESS);
    let mut desk = after(desk, &["acknowledge_p1_payout_batch"]);
    let reply = shown(&mut desk, "1");
    assert_eq!(
        (reply, address_recorded(&desk).as_deref()),
        (not_accepted(RETURNED), Some(RESERVE_ADDRESS))
    );
}

#[test]
fn when_the_payout_is_acknowledged_with_3000_sats_under_the_fee_confirm_2_is_not_accepted_and_the_fee_stays_3000()
 {
    let mut desk = with_the_payout_returned();
    let payout = the_returned_payout(&desk).unwrap();
    shown(&mut desk, "menu 2 2 1 1 1000");
    acknowledges_with_3000_sats(&mut desk, payout);
    let reply = shown(&mut desk, "2");
    assert_eq!(
        (reply, desk.lot().payout(payout).unwrap().onchain_fee()),
        (
            format!("That was not accepted.\n\n{PAYOUTS}"),
            Some(3_000.into())
        )
    );
}

#[test]
fn acknowledging_lot_1_s_payout_lists_lot_2_s() {
    let mut desk = with_the_payout_returned();
    sells_lot_2_whole_to_send_later(&mut desk);
    shown(&mut desk, "menu 2");
    let listed = shown(&mut desk, "2");
    let reply = shown(&mut desk, "1 1 1000 2");
    let acknowledged =
        format!("Custody-reserve payout of 320,000 sats acknowledged.\n{THE_LIST_OF_LOT_2}");
    assert_eq!(
        (listed.as_str(), reply),
        (THE_LIST_OF_TWO_LOTS, acknowledged)
    );
}

#[test]
fn when_lot_1_s_payout_is_acknowledged_under_the_list_1_shows_the_list_as_it_is_now() {
    let mut desk = with_the_payout_returned();
    sells_lot_2_whole_to_send_later(&mut desk);
    shown(&mut desk, "menu 2 2");
    let payout = the_returned_payout(&desk).unwrap();
    acknowledges_with_3000_sats(&mut desk, payout);
    let lot_2_s_prompt = ADDRESS_PROMPT.replace("lot 1", "lot 2");
    assert_eq!(
        replies(&mut desk, ["1", "1"]),
        [THE_LIST_OF_LOT_2, &lot_2_s_prompt]
    );
}

#[test]
fn with_the_electrum_plugin_on_confirm_does_not_say_it_returns_the_payout_and_returns_none() {
    let desk = with_wren_s_batch_acknowledged();
    let bb = Bb::open(&desk.path()).unwrap();
    let mut bb = electrum_on(bb, FixtureDaemon::new(None));
    let replies = ["menu", "2", "2", "1", RESERVE_ADDRESS, "1"].map(|text| sends(&mut bb, text));
    assert_eq!(
        (
            replies[4].as_str(),
            replies[5].lines().next(),
            how_many_returned(&desk)
        ),
        (CONFIRM_ADDRESS, Some("Reserve address recorded."), 0)
    );
}

#[test]
fn when_the_electrum_plugin_goes_off_under_the_confirm_1_first_says_that_it_returns_the_payout() {
    let desk = with_wren_s_batch_acknowledged();
    let bb = Bb::open(&desk.path()).unwrap();
    let mut bb = electrum_on(bb, FixtureDaemon::new(None));
    for text in ["menu", "2", "2", "1", RESERVE_ADDRESS] {
        sends(&mut bb, text);
    }
    bb.turn_off_electrum().unwrap();
    drop(bb);
    let mut desk = desk.restart();
    let first = shown(&mut desk, "1");
    let after_the_first = address_recorded(&desk);
    shown(&mut desk, "1");
    assert_eq!(
        (first.as_str(), after_the_first, how_many_returned(&desk)),
        (CONFIRM_RETURNS_THE_PAYOUT, None, 1)
    );
}

#[test]
fn a_stored_custody_reserve_screen_bb_cannot_read_shows_the_p2_main_menu() {
    let stored = [
        r#"{"screen":"Custody-reserve payouts"}"#,
        r#"{"screen":"Reserve address"}"#,
        r#"{"screen":"Reserve address confirm","lot":1,"address":"hello","returns payout":false}"#,
        r#"{"screen":"Custody-reserve payout acknowledgement","lot":1}"#,
    ];
    let shown = stored.map(|screen| {
        let mut desk = settlement_pending();
        let file = Connection::open(desk.path()).unwrap();
        file.execute(
            "INSERT INTO screen (sender, screen) VALUES (?1, ?2)",
            (P2, screen),
        )
        .unwrap();
        shown(&mut desk, "1").lines().next().map(str::to_owned)
    });
    assert_eq!(
        shown,
        [(); 4].map(|()| Some("1. Open sales (0)".to_owned()))
    );
}

#[test]
fn a_restart_before_every_message_from_payouts_to_the_acknowledgement_of_the_custody_reserve_payout_changes_no_reply()
 {
    let mut desk = settlement_pending();
    shown(&mut desk, "menu 2");
    let returned = format!(
        "Payout batch of 560,000 sats acknowledged.\n\
         Custody-reserve payout of 320,000 sats returned. It is in Payouts.\n\
         \n\
         {PAYOUTS}"
    );
    let recorded = format!("Reserve address recorded.\n{NOT_RETURNED_YET}");
    let batches = "Choose the payout batch to open.\n\n1. Lot 1 — 560,000 sats\n0. Go back";
    let acknowledged = format!("Custody-reserve payout of 320,000 sats acknowledged.\n\n{PAYOUTS}");
    let messages = [
        ("2", THE_LIST),
        ("1", ADDRESS_PROMPT),
        (RESERVE_ADDRESS, CONFIRM_ADDRESS),
        ("1", &recorded),
        ("0", THE_LIST),
        ("0", PAYOUTS),
        ("1", batches),
        ("1", WREN_S_BATCH),
        ("1", FEE_PROMPT),
        ("2000", CONFIRM_WREN_S_FEE),
        ("2", &returned),
        ("2", THE_LIST),
        ("1", RETURNED),
        ("1", FEE_PROMPT),
        ("1000", CONFIRM_FEE),
        ("2", &acknowledged),
    ];
    let mut replies = vec![];
    for (text, _) in messages {
        desk = desk.restart();
        replies.push(shown(&mut desk, text));
    }
    let expected = messages.map(|(_, reply)| reply.to_owned()).to_vec();
    assert_eq!((replies, how_many_returned(&desk)), (expected, 1));
}
