mod onboarded;
mod sends;
mod support;

use std::path::{Path, PathBuf};

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{File, Message, NewP1, Sender};
use onboarded::add_onboarded;
use rusqlite::Connection;
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const BEA: &str = "+910000000002";
const WREN: &str = "+910000000005";
const NEITHER_P2_NOR_A_P1: &str = "+910000000007";
const CHAT: &str = "hello from a friend";

const TO_BE_IMPLEMENTED_ON_MORE: &str = "\
To be implemented.
1. Refer a friend
0. Go back";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

const PAY_46480: &str = "\
Pay Rs. 46,480 to p2-lot@fixture.
1. I've paid
2. Cancel";

const THIRD_STEP: &str = "\
3/5 Bitcoin, not crypto. Other coins are gambling. Retiring early is a long-term hope, not a promise.
Reply: Bitcoin only";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const TO_BE_IMPLEMENTED_ON_P2_MAIN: &str = "\
To be implemented.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const NO_OPEN_SALE_ON_P2_MAIN: &str = "\
There is no open sale.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const LOT_1_RECORDED: &str = "\
Lot 1 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const LOT_2_SCREEN: &str = "\
Lot 2: open
Lot Opening: 266,666 sats, Rs. 20,000 purchased
Current: 266,666 sats left, Rs. 20,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const ACQUISITION_FEE_PROMPT: &str = "\
Enter the acquisition fee in sats.
0. Go back";

const CONFIRM_30000_SATS_ON_LOT_2: &str = "\
Confirm this acquisition fee on lot 2.
Sats: 30,000
1. Confirm
0. Go back";

const FEE_RECORDED_ON_LOT_2: &str = "\
Acquisition fee of 30,000 sats recorded.
Lot 2: settlement pending
Lot Opening: 266,666 sats, Rs. 20,000 purchased
Current: 166,666 sats left, Rs. 0 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const DEFAULT_MINIMUM_BUY_SET: &str = "\
Default minimum buy set.
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
0. Go back";

const TO_THE_DEFAULT_MINIMUM_BUY_PROMPT: &str = "menu 6 2";
const TO_THE_ACQUISITION_PRICE_PROMPT: &str = "menu 3 1 1066666";
const TO_THE_SCREENSHOT_PROMPT: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 1";
const TO_THE_CONFIRM: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2";
const A_SECOND_LOT_THEN_OPEN_A_LOT: &str = "1 1 266666 7500000 8000000 1 p2-lot@fixture 2 2 1 2";

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn restart(bb: Bb, folder: &Folder) -> Bb {
    drop(bb);
    open(folder)
}

fn message(sender: &Sender, text: &str) -> Message {
    Message {
        sender: sender.clone(),
        text: Some(text.to_owned()),
        files: vec![],
    }
}

fn send(bb: &mut Bb, sender: &Sender, text: &str) -> Option<String> {
    receive(bb, &message(sender, text))
}

fn receive(bb: &mut Bb, message: &Message) -> Option<String> {
    bb.receive(message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop()
}

fn lots(bb: &Bb) -> Vec<(LotId, Fiat, Sats)> {
    let lots = bb.lots().unwrap();
    let figures = lots
        .iter()
        .map(|(id, lot)| (*id, lot.recorded().purchase_cost, lot.net_sats()));
    figures.collect()
}

fn offered_lots(bb: &Bb) -> Vec<(LotId, LotState, Sats, Option<File>)> {
    let figures = |(id, lot): &(LotId, Lot)| {
        let screenshot = match &lot.recorded().offering {
            Offering::Offered(screenshot) => Some(screenshot.file().clone()),
            Offering::NotOffered => None,
        };
        (*id, lot.state(), lot.net_sats(), screenshot)
    };
    bb.lots().unwrap().iter().map(figures).collect()
}

fn rate_png() -> File {
    File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn worked_lot() -> (LotId, Fiat, Sats) {
    (LotId(1), 80_000.into(), 1_066_666.into())
}

fn ada() -> NewP1 {
    NewP1 {
        signal_number: P1.parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn bea() -> NewP1 {
    NewP1 {
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
        ..ada()
    }
}

fn wren_on_her_offer(folder: &Folder) -> Bb {
    let wren = NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
        ..ada()
    };
    let rate = |fiat: u64| FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap();
    let offered_lot = Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: rate(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: rate(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::Offered(Screenshot::try_from(&rate_png()).unwrap()),
        comment: None,
    };
    let mut bb = open(folder);
    add_onboarded(&mut bb, wren);
    bb.record_lot(offered_lot, Time(0)).unwrap();
    answer_sends(&mut bb);
    bb
}

fn files_holding(folder: &Path, text: &str) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).unwrap();
    let holds = |path: &PathBuf| {
        let bytes = std::fs::read(path).unwrap();
        bytes
            .windows(text.len())
            .any(|bytes| bytes == text.as_bytes())
    };
    files
        .map(|file| file.unwrap().path())
        .filter(holds)
        .collect()
}

fn store_screen(folder: &Folder, sender: &str, screen: &str) {
    let file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    file.execute(
        "INSERT INTO screen (sender, screen) VALUES (?1, ?2)",
        (sender, screen),
    )
    .unwrap();
}

#[test]
fn a_p1_on_more_gets_to_be_implemented_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let mut bb = open(&folder);
    add_onboarded(&mut bb, ada());
    send(&mut bb, &p1, "trade");
    send(&mut bb, &p1, "5");

    let mut bb = restart(bb, &folder);

    assert_eq!(
        send(&mut bb, &p1, "1").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn ada_on_the_second_onboarding_step_sees_the_third_for_4_years_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let mut bb = open(&folder);
    bb.add_p1(ada()).unwrap().unwrap();
    answer_sends(&mut bb);
    send(&mut bb, &p1, "start");
    send(&mut bb, &p1, "sip");

    let mut bb = restart(bb, &folder);

    assert_eq!(send(&mut bb, &p1, "4 years").as_deref(), Some(THIRD_STEP));
}

#[test]
fn the_worked_p1_on_their_offer_is_prompted_for_the_address_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let bb = wren_on_her_offer(&folder);

    let mut bb = restart(bb, &folder);

    let wren = Sender::Other(WREN.parse().unwrap());
    assert_eq!(send(&mut bb, &wren, "1").as_deref(), Some(ADDRESS_PROMPT));
}

#[test]
fn a_bitcoin_address_at_an_offer_s_address_prompt_gets_the_pay_screen_after_a_restart() {
    let folder = Folder::fresh();
    let wren = Sender::Other(WREN.parse().unwrap());
    let mut bb = wren_on_her_offer(&folder);
    send(&mut bb, &wren, "1");

    let mut bb = restart(bb, &folder);

    let address = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
    assert_eq!(send(&mut bb, &wren, address).as_deref(), Some(PAY_46480));
}

#[test]
fn a_p1_with_no_screen_gets_no_reply_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let mut bb = open(&folder);
    add_onboarded(&mut bb, ada());
    send(&mut bb, &p1, "trade");
    send(&mut bb, &p1, "0");

    let mut bb = restart(bb, &folder);

    assert_eq!(send(&mut bb, &p1, "1"), None);
}

#[test]
fn p2_with_no_screen_gets_the_p2_main_menu_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let bb = open(&folder);

    let mut bb = restart(bb, &folder);

    assert_eq!(send(&mut bb, &p2, "1").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn a_p1_with_a_stored_screen_bb_does_not_know_gets_no_reply_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let mut bb = open(&folder);
    add_onboarded(&mut bb, ada());
    drop(bb);
    store_screen(&folder, P1, "not a screen");

    let mut bb = open(&folder);

    assert_eq!(send(&mut bb, &p1, "1"), None);
}

#[test]
fn p2_with_a_stored_screen_bb_does_not_know_gets_the_p2_main_menu_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    drop(open(&folder));
    store_screen(&folder, P2, "not a screen");

    let mut bb = open(&folder);

    assert_eq!(send(&mut bb, &p2, "1").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn p2_with_a_stored_step_of_record_a_lot_bb_does_not_know_gets_the_p2_main_menu_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    drop(open(&folder));
    store_screen(&folder, P2, r#"{"screen":"Record a lot: not a step"}"#);

    let mut bb = open(&folder);

    assert_eq!(send(&mut bb, &p2, "1").as_deref(), Some(P2_MAIN_MENU));
}

#[test]
fn each_sender_is_on_its_own_screen_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    let back_in_chat = Sender::Other(BEA.parse().unwrap());
    add_onboarded(&mut bb, ada());
    add_onboarded(&mut bb, bea());
    send(&mut bb, &p1, "trade");
    send(&mut bb, &p1, "5");
    send(&mut bb, &p2, "menu");
    send(&mut bb, &back_in_chat, "trade");
    send(&mut bb, &back_in_chat, "0");

    let mut bb = restart(bb, &folder);

    assert_eq!(
        (
            send(&mut bb, &p1, "1").as_deref(),
            send(&mut bb, &p2, "1").as_deref(),
            send(&mut bb, &back_in_chat, "1").as_deref()
        ),
        (
            Some(TO_BE_IMPLEMENTED_ON_MORE),
            Some(NO_OPEN_SALE_ON_P2_MAIN),
            None
        )
    );
}

#[test]
fn p2_on_the_main_menu_gets_to_be_implemented_for_5_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    send(&mut bb, &p2, "menu");

    let mut bb = restart(bb, &folder);

    assert_eq!(
        send(&mut bb, &p2, "5").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_P2_MAIN)
    );
}

#[test]
fn p2_at_the_acquisition_price_prompt_records_the_worked_lot_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    for text in TO_THE_ACQUISITION_PRICE_PROMPT.split(' ') {
        send(&mut bb, &p2, text);
    }

    let mut bb = restart(bb, &folder);

    let before = lots(&bb);
    let base_price_prompt = send(&mut bb, &p2, "7500000");
    for text in "8000000 1 p2-lot@fixture 2 2 1".split(' ') {
        send(&mut bb, &p2, text);
    }
    assert_eq!(
        (before, base_price_prompt.as_deref(), lots(&bb)),
        (
            vec![],
            Some("3/7 Enter the base price per bitcoin, like 95,00,000.\n0. Go back"),
            vec![worked_lot()]
        )
    );
}

#[test]
fn a_stop_right_after_the_write_that_records_a_lot_records_no_second_lot() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    for text in TO_THE_CONFIRM.split(' ') {
        send(&mut bb, &p2, text);
    }
    send(&mut bb, &p2, "1");

    let mut bb = restart(bb, &folder);

    send(&mut bb, &p2, "1");
    assert_eq!(lots(&bb), [worked_lot()]);
}

#[test]
fn a_fault_before_the_write_completes_records_no_lot_and_leaves_p2_at_the_confirm() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    for text in TO_THE_CONFIRM.split(' ') {
        send(&mut bb, &p2, text);
    }
    let file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let fault = "CREATE TRIGGER fault BEFORE INSERT ON screen
        BEGIN SELECT RAISE(FAIL, 'fault'); END";
    file.execute_batch(fault).unwrap();

    let stopped = bb
        .receive(&message(&p2, "1"), &FakeClock::new(Time(0)), &NoSpot)
        .is_err();

    let after_the_fault = lots(&bb);
    file.execute_batch("DROP TRIGGER fault").unwrap();
    let reply = send(&mut bb, &p2, "1");
    assert_eq!(
        (stopped, after_the_fault, reply.as_deref(), lots(&bb)),
        (true, vec![], Some(LOT_1_RECORDED), vec![worked_lot()])
    );
}

#[test]
fn p2_at_the_lot_number_prompt_opens_the_second_lot_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    let to_the_lot_number_prompt = [TO_THE_CONFIRM, A_SECOND_LOT_THEN_OPEN_A_LOT];
    for text in to_the_lot_number_prompt
        .iter()
        .flat_map(|part| part.split(' '))
    {
        send(&mut bb, &p2, text);
    }

    let mut bb = restart(bb, &folder);

    assert_eq!(send(&mut bb, &p2, "2").as_deref(), Some(LOT_2_SCREEN));
}

#[test]
fn p2_on_the_second_lots_screen_stays_on_it_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    let to_the_second_lots_screen = [TO_THE_CONFIRM, A_SECOND_LOT_THEN_OPEN_A_LOT, "2"];
    for text in to_the_second_lots_screen
        .iter()
        .flat_map(|part| part.split(' '))
    {
        send(&mut bb, &p2, text);
    }

    let mut bb = restart(bb, &folder);

    assert_eq!(send(&mut bb, &p2, "9").as_deref(), Some(LOT_2_SCREEN));
}

#[test]
fn a_restart_on_lot_2s_screen_at_its_acquisition_fee_prompt_and_on_its_confirm_changes_no_reply_and_records_30000_sats_on_lot_2_only()
 {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    let to_the_lot_number_prompt = [TO_THE_CONFIRM, A_SECOND_LOT_THEN_OPEN_A_LOT];
    for text in to_the_lot_number_prompt
        .iter()
        .flat_map(|part| part.split(' '))
    {
        send(&mut bb, &p2, text);
    }
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 20_000.into(),
        sats: 100_000.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(2), sale, Time(0))
        .unwrap()
        .unwrap();
    send(&mut bb, &p2, "2");

    let mut replies = vec![];
    for text in ["6", "30000", "1"] {
        bb = restart(bb, &folder);
        replies.extend(send(&mut bb, &p2, text));
    }

    let lots = bb.lots().unwrap();
    let fees: Vec<_> = lots.iter().map(|(_, lot)| lot.acquisition_fee()).collect();
    let expected = [
        ACQUISITION_FEE_PROMPT,
        CONFIRM_30000_SATS_ON_LOT_2,
        FEE_RECORDED_ON_LOT_2,
    ];
    assert_eq!(
        (replies, fees),
        (
            expected.map(str::to_owned).to_vec(),
            vec![None, Some(30_000.into())]
        )
    );
}

#[test]
fn p2_at_the_confirm_of_an_offered_lot_records_it_with_its_screenshot_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    for text in TO_THE_SCREENSHOT_PROMPT.split(' ') {
        send(&mut bb, &p2, text);
    }
    let image = Message {
        sender: p2.clone(),
        text: None,
        files: vec![rate_png()],
    };
    receive(&mut bb, &image);
    send(&mut bb, &p2, "2");

    let mut bb = restart(bb, &folder);

    send(&mut bb, &p2, "1");
    let offered = (
        LotId(1),
        LotState::Offered,
        1_066_666.into(),
        Some(rate_png()),
    );
    assert_eq!(offered_lots(&bb), [offered]);
}

#[test]
fn p2_at_the_default_minimum_buy_prompt_sets_2500_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    for text in TO_THE_DEFAULT_MINIMUM_BUY_PROMPT.split(' ') {
        send(&mut bb, &p2, text);
    }

    let mut bb = restart(bb, &folder);

    assert_eq!(
        send(&mut bb, &p2, "2500").as_deref(),
        Some(DEFAULT_MINIMUM_BUY_SET)
    );
}

#[test]
fn the_default_minimum_buy_p2_set_is_2500_after_a_restart() {
    let folder = Folder::fresh();
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    for text in TO_THE_DEFAULT_MINIMUM_BUY_PROMPT.split(' ') {
        send(&mut bb, &p2, text);
    }
    send(&mut bb, &p2, "2500");

    let bb = restart(bb, &folder);

    assert_eq!(bb.default_minimum_buy().unwrap().get(), 2_500.into());
}

#[test]
fn once_bb_closes_the_database_no_file_in_its_folder_holds_a_message_it_answered() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.add_p1(ada()).unwrap().unwrap();
    answer_sends(&mut bb);
    let reply = send(&mut bb, &Sender::Other(P1.parse().unwrap()), CHAT);
    drop(bb);
    assert_eq!((reply, files_holding(folder.path(), CHAT)), (None, vec![]));
}

#[test]
fn while_bb_has_the_database_open_no_file_holds_a_message_from_a_number_that_is_no_p1s() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    let sender = Sender::Other(NEITHER_P2_NOR_A_P1.parse().unwrap());
    let reply = send(&mut bb, &sender, CHAT);
    assert_eq!((reply, files_holding(folder.path(), CHAT)), (None, vec![]));
}

#[test]
fn while_bb_has_the_database_open_no_file_holds_a_message_from_a_deactivated_p1() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.add_p1(bea()).unwrap().unwrap();
    let deactivated = BEA.parse().unwrap();
    bb.deactivate_p1(&deactivated).unwrap().unwrap();
    answer_sends(&mut bb);
    let reply = send(&mut bb, &Sender::Other(deactivated), CHAT);
    assert_eq!((reply, files_holding(folder.path(), CHAT)), (None, vec![]));
}
