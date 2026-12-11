mod onboarded;
mod sends;
mod support;

use age::secrecy::ExposeSecret;
use age::x25519::Identity;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{File, Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const HOLDER: &str = "+910000000005";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
0. Go back";

const BACKUPS_WITH_NOTHING_SET: &str = "\
Backup key: not set
Backup holder: not set
1. Backup key
2. Backup holder
3. Back up now
4. How to make a backup key
0. Go back";

const HOW_TO_MAKE_A_BACKUP_KEY: &str = "\
Make the backup key on a computer, not this phone. Install age 1.3 or later from age-encryption.org, then run:
age-keygen -pq=false -o backup-key.txt
It prints the public key, which starts with age1. Enter that at Backups 1. Keep backup-key.txt off this phone. It holds the secret key that opens each backup.
0. Go back";

const KEY_PROMPT: &str = "\
Enter the backup key, the age public key that starts with age1.
0. Go back";

const HOLDER_PROMPT: &str = "\
Enter the backup holder's Signal number, with the country code.
0. Go back";

const KEY_SET: &str = "Backup key set. Keep its secret key off this phone, and check it by opening a backup with age on another device.";
const HOLDER_SET: &str = "Backup holder set. Turn off disappearing messages in that chat.";
const NO_KEY_AND_NO_HOLDER: &str =
    "No backup sent. Set the backup key and the backup holder in Desk → Backups.";

const MINIMUM_PROMPT: &str = "\
Default minimum buy: Rs. 1,000
Enter the default minimum buy, like 2,500.
0. Go back";

const AT_LEAST_1000: &str = "The default minimum buy is at least Rs. 1,000.";
const ABOVE_THE_MAXIMUM_BUY: &str = "That is above the maximum buy of Rs. 50,000.";
const AN_OPEN_SALE: &str = "There is an open sale.";
const AN_OFFER: &str = "An offer has not been accepted and has not expired.";
const A_LOT_OFFERED: &str = "A lot is offered.";
const A_LOT_OPEN: &str = "A lot is open.";
const MINIMUM_SET: &str = "Default minimum buy set.";

const TO_DESK: &str = "menu 6";
const TO_BACKUPS: &str = "menu 6 5";
const TO_THE_KEY_PROMPT: &str = "menu 6 5 1";
const TO_THE_MINIMUM_PROMPT: &str = "menu 6 2";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &NoSpot).unwrap();
    answer_sends(bb).pop()
}

fn bb_at(messages: &str) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    for message in messages.split(' ') {
        send(&mut bb, message);
    }
    (folder, bb)
}

fn walk(bb: &mut Bb, steps: &[(&str, &str)]) {
    for (nth, (message, reply)) in steps.iter().enumerate() {
        let got = send(bb, message);
        assert_eq!(got.as_deref(), Some(*reply), "step {nth}, `{message}`");
    }
}

fn above(line: &str, screen: &str) -> String {
    format!("{line}\n{screen}")
}

fn backups(key: &str, holder: &str) -> String {
    let rows =
        "1. Backup key\n2. Backup holder\n3. Back up now\n4. How to make a backup key\n0. Go back";
    format!("Backup key: {key}\nBackup holder: {holder}\n{rows}")
}

fn a_public_key() -> String {
    Identity::generate().to_public().to_string()
}

#[test]
fn p2_main_6_shows_desk() {
    let (_folder, mut bb) = bb_at("menu");
    assert_eq!(send(&mut bb, "6").as_deref(), Some(DESK));
}

#[test]
fn a_digit_or_text_not_on_desk_repeats_it() {
    let (_folder, mut bb) = bb_at(TO_DESK);
    walk(&mut bb, &[("9", DESK), ("hello", DESK)]);
}

#[test]
fn zero_or_menu_on_desk_shows_the_p2_main_menu() {
    let (_folder, mut bb) = bb_at("menu");
    walk(
        &mut bb,
        &[
            ("6", DESK),
            ("0", P2_MAIN_MENU),
            ("6", DESK),
            ("menu", P2_MAIN_MENU),
        ],
    );
}

#[test]
fn desk_2_shows_the_default_minimum_buy_prompt_and_0_there_shows_desk() {
    let (_folder, mut bb) = bb_at(TO_DESK);
    walk(&mut bb, &[("2", MINIMUM_PROMPT), ("0", DESK)]);
}

#[test]
fn desk_wallet_and_phone_answer_to_be_implemented() {
    let (_folder, mut bb) = bb_at(TO_DESK);
    let to_be_implemented = above("To be implemented.", DESK);
    walk(
        &mut bb,
        &[("3", &to_be_implemented), ("4", &to_be_implemented)],
    );
}

#[test]
fn desk_5_with_nothing_set_shows_backups_and_0_there_shows_desk() {
    let (_folder, mut bb) = bb_at(TO_DESK);
    walk(&mut bb, &[("5", BACKUPS_WITH_NOTHING_SET), ("0", DESK)]);
}

#[test]
fn backups_4_shows_how_to_make_a_backup_key_and_0_there_shows_backups() {
    let (_folder, mut bb) = bb_at(TO_BACKUPS);
    walk(
        &mut bb,
        &[
            ("4", HOW_TO_MAKE_A_BACKUP_KEY),
            ("0", BACKUPS_WITH_NOTHING_SET),
        ],
    );
}

#[test]
fn a_digit_on_how_to_make_a_backup_key_repeats_it() {
    let (_folder, mut bb) = bb_at("menu 6 5 4");
    walk(&mut bb, &[("9", HOW_TO_MAKE_A_BACKUP_KEY)]);
}

#[test]
fn backups_1_prompts_for_the_backup_key_and_0_there_shows_backups() {
    let (_folder, mut bb) = bb_at(TO_BACKUPS);
    walk(
        &mut bb,
        &[("1", KEY_PROMPT), ("0", BACKUPS_WITH_NOTHING_SET)],
    );
}

#[test]
fn a_value_that_is_not_an_age_public_key_repeats_the_key_prompt_and_records_no_key() {
    let (_folder, mut bb) = bb_at(TO_THE_KEY_PROMPT);
    let not_accepted = above("That was not accepted.", KEY_PROMPT);
    walk(
        &mut bb,
        &[
            ("age1notakey", &not_accepted),
            ("0", BACKUPS_WITH_NOTHING_SET),
        ],
    );
}

#[test]
fn an_age_key_file_repeats_the_key_prompt_as_a_secret_key_and_records_no_key() {
    let (_folder, mut bb) = bb_at(TO_THE_KEY_PROMPT);
    let secret = Identity::generate();
    let key_file = format!(
        "# created: 2026-12-01T00:00:00Z\n# public key: {}\n{}",
        secret.to_public(),
        secret.to_string().expose_secret()
    );
    let secret_key = "That is a secret key. Delete that message, and make a new key pair.";
    walk(
        &mut bb,
        &[
            (&key_file, &above(secret_key, KEY_PROMPT)),
            ("0", BACKUPS_WITH_NOTHING_SET),
        ],
    );
}

#[test]
fn a_public_key_sets_the_backup_key_and_shows_backups_with_it() {
    let (_folder, mut bb) = bb_at(TO_THE_KEY_PROMPT);
    let key = a_public_key();
    let set = above(KEY_SET, &backups(&key, "not set"));
    walk(&mut bb, &[(&key, &set)]);
}

#[test]
fn backups_2_prompts_for_the_holder_and_p2s_own_number_repeats_it_and_records_no_holder() {
    let (_folder, mut bb) = bb_at(TO_BACKUPS);
    let own_number = above("The backup holder must be another number.", HOLDER_PROMPT);
    walk(
        &mut bb,
        &[
            ("2", HOLDER_PROMPT),
            (P2, &own_number),
            ("0", BACKUPS_WITH_NOTHING_SET),
        ],
    );
}

#[test]
fn another_number_sets_the_backup_holder_and_backups_shows_the_key_and_the_holder() {
    let key = a_public_key();
    let (_folder, mut bb) = bb_at(&format!("{TO_THE_KEY_PROMPT} {key} 2"));
    let set = above(HOLDER_SET, &backups(&key, HOLDER));
    walk(&mut bb, &[(HOLDER, &set)]);
}

#[test]
fn an_age_public_key_bb_cannot_encrypt_to_repeats_the_key_prompt_and_no_backup_falls_due() {
    let (_folder, mut bb) = bb_at(&format!("{TO_BACKUPS} 2 {HOLDER} 1"));
    bb.backup_due(Time(0)).unwrap();
    answer_sends(&mut bb);

    let reply = send(
        &mut bb,
        "age1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq5cu47z",
    );
    bb.backup_due(Time(0)).unwrap();
    let due = answer_sends(&mut bb);
    let backups_after = send(&mut bb, "0");
    assert_eq!(
        (reply, due, backups_after),
        (
            Some(above("That was not accepted.", KEY_PROMPT)),
            vec![],
            Some(backups("not set", HOLDER))
        )
    );
}

#[test]
fn backups_3_replies_backing_up_now_and_a_backup_falls_due() {
    let key = a_public_key();
    let (_folder, mut bb) = bb_at(&format!("{TO_THE_KEY_PROMPT} {key} 2 {HOLDER}"));
    bb.backup_due(Time(0)).unwrap();
    answer_sends(&mut bb);

    let reply = send(&mut bb, "3");
    bb.backup_due(Time(0)).unwrap();
    let backup = answer_sends_with_recipients(&mut bb);
    assert_eq!(
        (reply, backup),
        (
            Some(above("Backing up now.", &backups(&key, HOLDER))),
            vec![(HOLDER.to_owned(), "Backup".to_owned())]
        )
    );
}

#[test]
fn backups_3_with_nothing_set_replies_the_reminder_and_no_backup_falls_due() {
    let (_folder, mut bb) = bb_at(TO_BACKUPS);
    let reply = send(&mut bb, "3");
    bb.backup_due(Time(0)).unwrap();
    assert_eq!(
        (reply, answer_sends(&mut bb)),
        (
            Some(above(NO_KEY_AND_NO_HOLDER, BACKUPS_WITH_NOTHING_SET)),
            vec![]
        )
    );
}

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_account: "p2-lot@fixture".to_owned(),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered_lot() -> Recorded {
    let rate_png = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png).unwrap()),
        ..worked_lot()
    }
}

/// The worked self-custody P1 of sale.md.
fn wren() -> NewP1 {
    NewP1 {
        signal_number: "+910000000005".parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

/// An open sale on a closing lot, so no lot is open: the worked lot with a send-later external
/// sale of 975,000 sats for 78,000 fiat, then Wren's sale of the 2,000 fiat left.
fn an_open_sale_and_no_open_lot(bb: &mut Bb) {
    bb.add_p1(wren()).unwrap().unwrap();
    answer_sends(bb);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let external_sale = ExternalSale {
        fiat: 78_000.into(),
        sats: 975_000.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), external_sale)
        .unwrap()
        .unwrap();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let wren = "+910000000005".parse().unwrap();
    let destination = Some(
        "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"
            .parse()
            .unwrap(),
    );
    let request = Request::Fiat(2_000.into());
    bb.open_sale(&wren, request, destination, Time(0), &oracle)
        .unwrap()
        .unwrap();
}

/// An offered lot and the offer it sent the worked P1, which was not accepted and has not
/// expired, and no open sale.
fn an_offered_lot_and_an_offer(bb: &mut Bb) {
    add_onboarded(bb, wren());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends(bb);
}

/// `given` on a new database, then P2 at the default minimum buy prompt.
fn at_the_minimum_prompt(given: impl FnOnce(&mut Bb)) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    given(&mut bb);
    for message in TO_THE_MINIMUM_PROMPT.split(' ') {
        send(&mut bb, message);
    }
    (folder, bb)
}

/// P2 confirms `minimum`: the reply, and the default minimum buy after it.
fn confirms(bb: &mut Bb, minimum: &str) -> (Option<String>, u64) {
    let reply = send(bb, minimum);
    (reply, bb.default_minimum_buy().unwrap().get().get())
}

fn the_prompt_with(lines: &[&str]) -> String {
    format!("{}\n{MINIMUM_PROMPT}", lines.join("\n"))
}

#[test]
fn confirming_999_repeats_the_minimum_prompt_says_it_is_at_least_1000_and_leaves_1000() {
    let (_folder, mut bb) = at_the_minimum_prompt(|_| {});
    assert_eq!(
        confirms(&mut bb, "999"),
        (Some(the_prompt_with(&[AT_LEAST_1000])), 1_000)
    );
}

#[test]
fn confirming_50001_repeats_the_minimum_prompt_says_it_is_above_the_maximum_buy_and_leaves_1000() {
    let (_folder, mut bb) = at_the_minimum_prompt(|_| {});
    assert_eq!(
        confirms(&mut bb, "50001"),
        (Some(the_prompt_with(&[ABOVE_THE_MAXIMUM_BUY])), 1_000)
    );
}

#[test]
fn given_an_open_sale_confirming_999_repeats_the_minimum_prompt_says_it_is_at_least_1000() {
    let (_folder, mut bb) = at_the_minimum_prompt(an_open_sale_and_no_open_lot);
    assert_eq!(
        confirms(&mut bb, "999"),
        (Some(the_prompt_with(&[AT_LEAST_1000])), 1_000)
    );
}

#[test]
fn given_an_open_sale_confirming_50001_repeats_the_minimum_prompt_says_it_is_above_the_maximum_buy()
{
    let (_folder, mut bb) = at_the_minimum_prompt(an_open_sale_and_no_open_lot);
    assert_eq!(
        confirms(&mut bb, "50001"),
        (Some(the_prompt_with(&[ABOVE_THE_MAXIMUM_BUY])), 1_000)
    );
}

#[test]
fn given_an_open_sale_and_no_open_lot_confirming_2500_says_there_is_an_open_sale_and_leaves_1000() {
    let (_folder, mut bb) = at_the_minimum_prompt(an_open_sale_and_no_open_lot);
    assert_eq!(
        confirms(&mut bb, "2500"),
        (Some(the_prompt_with(&[AN_OPEN_SALE])), 1_000)
    );
}

#[test]
fn given_an_offered_lot_and_an_offer_confirming_2500_says_an_offer_is_out_and_a_lot_is_offered() {
    let (_folder, mut bb) = at_the_minimum_prompt(an_offered_lot_and_an_offer);
    assert_eq!(
        confirms(&mut bb, "2500"),
        (Some(the_prompt_with(&[AN_OFFER, A_LOT_OFFERED])), 1_000)
    );
}

#[test]
fn given_an_open_lot_confirming_2500_says_a_lot_is_open_and_leaves_1000() {
    let (_folder, mut bb) = at_the_minimum_prompt(|bb| {
        bb.record_lot(worked_lot(), Time(0)).unwrap();
    });
    assert_eq!(
        confirms(&mut bb, "2500"),
        (Some(the_prompt_with(&[A_LOT_OPEN])), 1_000)
    );
}

#[test]
fn given_an_offered_lot_and_no_offer_confirming_2500_says_a_lot_is_offered_and_leaves_1000() {
    let (_folder, mut bb) = at_the_minimum_prompt(|bb| {
        bb.record_lot(offered_lot(), Time(0)).unwrap();
    });
    assert_eq!(
        confirms(&mut bb, "2500"),
        (Some(the_prompt_with(&[A_LOT_OFFERED])), 1_000)
    );
}

#[test]
fn with_nothing_for_sale_confirming_2500_replies_default_minimum_buy_set_then_desk_and_sets_2500() {
    let (_folder, mut bb) = at_the_minimum_prompt(|_| {});
    assert_eq!(
        confirms(&mut bb, "2500"),
        (Some(above(MINIMUM_SET, DESK)), 2_500)
    );
}

#[test]
fn after_2500_is_set_desk_2_shows_it_on_the_first_line_of_the_minimum_prompt() {
    let (_folder, mut bb) = at_the_minimum_prompt(|_| {});
    send(&mut bb, "2500");
    let at_2500 = "\
Default minimum buy: Rs. 2,500
Enter the default minimum buy, like 2,500.
0. Go back";
    assert_eq!(send(&mut bb, "2").as_deref(), Some(at_2500));
}
