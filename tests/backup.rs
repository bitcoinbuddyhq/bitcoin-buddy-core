mod sends;
mod support;

use std::fs;

use age::x25519::Identity;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::{Answer, MessageTimer, Reason};
use bitcoin_buddy::application::{BackupHolder, BackupKey, Due, Bb};
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::{Message, Sender};
use rusqlite::Connection;
use support::Folder;

const P2: &str = "+910000000000";
const HOLDER: &str = "+910000000005";
const NEW_HOLDER: &str = "+910000000006";
const WORKED_LOT_RECORDED: &str = "menu 3 1 1066666 7500000 8000000 p2-lot@fixture 2 2 1";
const MAY_BE_DELETED: &str = "Backup sent, but Signal may delete it. Turn off disappearing messages in the backup holder's chat, then back up again in Desk → Backups.";
const SET_THE_HOLDER: &str = "No backup sent. Set the backup holder in Desk → Backups.";
const SET_THE_KEY: &str = "No backup sent. Set the backup key in Desk → Backups.";

/// A send as its recipient, its body, and its file's name.
type Shown = (String, String, Option<String>);

fn backup_to(number: &str) -> Shown {
    let file = Some("bitcoin-buddy-backup.age".to_owned());
    (number.to_owned(), "Backup".to_owned(), file)
}

fn to_p2(body: &str) -> Shown {
    (P2.to_owned(), body.to_owned(), None)
}

/// 1 March at `hour`:`minute`.
fn at(hour: i64, minute: i64) -> Time {
    Time((hour * 60 + minute) * 60_000)
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

/// The files' bytes come beside the sends, in the order sent.
fn answer_sends(bb: &mut Bb, timer: Option<MessageTimer>) -> (Vec<Shown>, Vec<Vec<u8>>) {
    let (mut shown, mut files) = (vec![], vec![]);
    for (to, body, file) in sends::answer_sends_with_files(bb, timer) {
        shown.push((to, body, file.as_ref().map(|file| file.name.clone())));
        files.extend(file.map(|file| file.bytes));
    }
    (shown, files)
}

fn from_p2(bb: &mut Bb, messages: &str) {
    for text in messages.split(' ') {
        let message = Message {
            sender: Sender::P2(P2.parse().unwrap()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        bb.receive(&message, Time(0), &NoSpot).unwrap();
        sends::answer_sends(bb);
    }
}

fn key_pair() -> (Identity, BackupKey) {
    let secret = Identity::generate();
    let key = secret.to_public().to_string().parse().unwrap();
    (secret, key)
}

fn holder(number: &str) -> BackupHolder {
    BackupHolder::new(number.parse().unwrap(), &P2.parse().unwrap()).unwrap()
}

fn bb_p2_wrote_menu() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    from_p2(&mut bb, "menu");
    (folder, bb)
}

/// A backup key whose secret key the case holds, backup holder `+910000000005`, and a backup made
/// at 1 March 14:00 and sent.
fn bb_with_a_backup_sent() -> (Folder, Bb, Identity) {
    let (folder, mut bb) = bb_p2_wrote_menu();
    let (secret, key) = key_pair();
    bb.set_backup_key(&key).unwrap();
    bb.set_backup_holder(&holder(HOLDER)).unwrap();
    bb.backup_due(at(14, 0)).unwrap();
    answer_sends(&mut bb, None);
    (folder, bb, secret)
}

/// Backup holder `+910000000005`, no backup key, and a reminder made at 1 March 14:00 and sent.
fn bb_with_a_reminder_sent() -> (Folder, Bb) {
    let (folder, mut bb) = bb_p2_wrote_menu();
    bb.set_backup_holder(&holder(HOLDER)).unwrap();
    bb.backup_due(at(14, 0)).unwrap();
    answer_sends(&mut bb, None);
    (folder, bb)
}

/// P2 records the worked lot while a second connection holds a read transaction open, so no
/// checkpoint moves it into the main file, then asks for a backup at 15:20.
fn the_1520_backup() -> (Folder, Bb, Identity, Vec<Shown>, Vec<Vec<u8>>) {
    let (folder, mut bb, secret) = bb_with_a_backup_sent();
    let reader = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let count = "SELECT count(*) FROM lot_event";
    reader
        .query_row(count, (), |row| row.get::<_, i64>(0))
        .unwrap();
    from_p2(&mut bb, WORKED_LOT_RECORDED);
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (shown, files) = answer_sends(&mut bb, None);
    (folder, bb, secret, shown, files)
}

fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|window| window == text.as_bytes())
}

fn off_signal() -> Answer {
    Answer::Rejected {
        code: -1,
        message: "Failed to send message".to_owned(),
        reason: Reason::Other,
    }
}

#[test]
fn a_backup_asked_for_is_queued_to_the_backup_holder_with_body_backup_and_its_file() {
    let (_folder, _bb, _secret, shown, _files) = the_1520_backup();
    assert_eq!(shown, [backup_to(HOLDER)]);
}

#[test]
fn the_backup_file_is_age_encrypted_and_holds_no_plaintext_of_the_database() {
    let (_folder, _bb, _secret, _shown, files) = the_1520_backup();
    let first_line = files[0].split(|&byte| byte == b'\n').next().unwrap();
    assert_eq!(
        (
            first_line,
            holds(&files[0], "SQLite format 3"),
            holds(&files[0], "p2-lot@fixture")
        ),
        (b"age-encryption.org/v1".as_slice(), false, false)
    );
}

#[test]
fn the_backup_file_decrypts_to_the_whole_database_with_a_change_wal_still_holds() {
    let (_folder, _bb, secret, _shown, files) = the_1520_backup();
    let database = age::decrypt(&secret, &files[0]).unwrap();
    assert_eq!(
        (
            database.starts_with(b"SQLite format 3"),
            holds(&database, "p2-lot@fixture")
        ),
        (true, true)
    );
}

#[test]
fn making_a_backup_leaves_no_file_in_fss_folder_but_the_database_and_its_wal_and_shm() {
    let (folder, _bb, _secret, _shown, _files) = the_1520_backup();
    let entries = fs::read_dir(folder.path()).unwrap();
    let mut names: Vec<_> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["bitcoin-buddy.db", "bitcoin-buddy.db-shm", "bitcoin-buddy.db-wal"]
    );
}

#[test]
fn once_signal_cli_accepts_a_backup_to_a_chat_with_disappearing_messages_on_p2_gets_the_warning() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (shown, _files) = answer_sends(&mut bb, Some(MessageTimer::On));
    assert_eq!(shown, [backup_to(HOLDER), to_p2(MAY_BE_DELETED)]);
}

#[test]
fn a_backup_to_a_chat_with_disappearing_messages_off_gets_p2_no_warning() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (shown, _files) = answer_sends(&mut bb, Some(MessageTimer::Off));
    assert_eq!(shown, [backup_to(HOLDER)]);
}

#[test]
fn after_signal_cli_rejects_a_backup_the_backup_due_command_queues_nothing() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let Due::Send(backup) = bb.due(at(15, 20)).unwrap() else {
        panic!("the backup is queued");
    };
    bb.answered(backup, &off_signal(), at(15, 20)).unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, Vec::<Shown>::new());
}

#[test]
fn a_backup_signal_cli_had_not_answered_when_bb_stopped_is_queued_once_after_a_restart() {
    let (folder, mut bb, _secret) = bb_with_a_backup_sent();
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    drop(bb);
    let mut bb = open(&folder);
    bb.backup_due(at(15, 30)).unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, [backup_to(HOLDER)]);
}

#[test]
fn a_backup_key_set_after_a_reminder_queues_one_backup_to_the_backup_holder() {
    let (_folder, mut bb) = bb_with_a_reminder_sent();
    bb.set_backup_key(&key_pair().1).unwrap();
    bb.backup_due(at(15, 10)).unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, [backup_to(HOLDER)]);
}

#[test]
fn a_new_backup_key_makes_the_next_backup_open_with_its_secret_key_and_not_the_first() {
    let (_folder, mut bb) = bb_with_a_reminder_sent();
    let (first, first_key) = key_pair();
    bb.set_backup_key(&first_key).unwrap();
    bb.backup_due(at(15, 10)).unwrap();
    answer_sends(&mut bb, None);
    let (new, new_key) = key_pair();
    bb.set_backup_key(&new_key).unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    assert_eq!(
        (
            age::decrypt(&new, &files[0]).is_ok(),
            age::decrypt(&first, &files[0]).is_ok()
        ),
        (true, false)
    );
}

#[test]
fn a_new_backup_holder_gets_the_next_backup() {
    let (_folder, mut bb) = bb_with_a_reminder_sent();
    bb.set_backup_key(&key_pair().1).unwrap();
    bb.backup_due(at(15, 10)).unwrap();
    answer_sends(&mut bb, None);
    bb.set_backup_holder(&holder(NEW_HOLDER)).unwrap();
    bb.backup_due(at(15, 30)).unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, [backup_to(NEW_HOLDER)]);
}

#[test]
fn a_backup_key_set_with_no_backup_holder_queues_the_reminder_that_names_the_holder() {
    let (_folder, mut bb) = bb_p2_wrote_menu();
    bb.set_backup_key(&key_pair().1).unwrap();
    bb.backup_due(at(13, 0)).unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, [to_p2(SET_THE_HOLDER)]);
}

#[test]
fn a_backup_holder_set_with_no_backup_key_queues_the_reminder_that_names_the_key() {
    let (_folder, mut bb) = bb_p2_wrote_menu();
    bb.set_backup_holder(&holder(HOLDER)).unwrap();
    bb.backup_due(at(13, 0)).unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, [to_p2(SET_THE_KEY)]);
}
