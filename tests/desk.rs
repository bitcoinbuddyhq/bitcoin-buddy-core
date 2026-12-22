mod rupee_desk;
mod sends;
mod support;

use age::secrecy::ExposeSecret;
use age::x25519::Identity;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::{Message, Sender};
use rupee_desk::open;
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const HOLDER: &str = "+910000000005";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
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

const TO_DESK: &str = "menu 6";
const TO_BACKUPS: &str = "menu 6 5";
const TO_THE_KEY_PROMPT: &str = "menu 6 5 1";

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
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
    format!("Backup key: {key}\nBackup holder: {holder}\n\n{rows}")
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
fn desk_wallet_and_phone_answer_to_be_implemented() {
    let (_folder, mut bb) = bb_at(TO_DESK);
    let to_be_implemented = format!("To be implemented.\n\n{DESK}");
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
            ("+91 00000 00000", &own_number),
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
fn the_holder_prompt_ignores_spaces_hyphens_and_parentheses_and_backups_shows_none() {
    let (_folder, mut bb) = bb_at(&format!("{TO_BACKUPS} 2"));
    let set = above(HOLDER_SET, &backups("not set", HOLDER));
    walk(&mut bb, &[("+91 (00000) 00-005", &set)]);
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
