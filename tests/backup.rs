mod onboarded;
mod rupee_desk;
mod sends;
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use age::secrecy::ExposeSecret;
use age::x25519::Identity;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::{Answer, MessageTimer, Reason, SignalCli};
use bitcoin_buddy::application::{BackupHolder, BackupKey, Bb, Due};
use bitcoin_buddy::dev::{FakeClock, FakeSignalCli};
use bitcoin_buddy::domain::lot::{CustodyMode, LotId, LotState, Time};
use bitcoin_buddy::domain::money::{Fiat, Sats};
use bitcoin_buddy::domain::{Attachment, Message, NewP1, SendFile, Sender, SignalNumber};
use onboarded::add_onboarded;
use rupee_desk::open;
use rusqlite::Connection;
use support::Folder;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const BEA: &str = "+910000000002";
const CID: &str = "+910000000003";
const HOLDER: &str = "+910000000005";
const NEW_HOLDER: &str = "+910000000006";
const WORKED_LOT_RECORDED: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2 1";
const SECOND_LOT_RECORDED: &str = "menu 3 1 266666 7500000 8000000 1 p2-lot@fixture 2 2 1";
const ADA_ADDED_FROM_FRIENDS: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1 1";
/// From Friends, once Ada is added.
const ADA_S_DEFAULT_TRADE_AMOUNT_SET_TO_25000: &str = "2 1 1 25000";
/// From Friends, once Ada is added.
const ADA_S_BASE_PREMIUM_SET_TO_4: &str = "2 1 4 4";
/// From Friends, once Ada is added.
const ADA_DEACTIVATED: &str = "2 1 2 1";
const DEFAULT_MINIMUM_BUY_SET_TO_2500: &str = "menu 6 2 2500";
const BASE_PREMIUM_RANGE_SET_TO_2_TO_8: &str = "menu 6 6 2-8";
const ELECTRUM_TURNED_ON: &str = "menu 6 4 4 1";
const TO_ELECTRUM_ON_OR_OFF: &str = "menu 6 4 4";
const WAIT: Duration = Duration::from_secs(4);
const MAY_BE_DELETED: &str = "Backup sent, but Signal may delete it. Turn off disappearing messages in the backup holder's chat, then back up again in Desk → Backups.";
const NOT_REACHED: &str = "The backup did not reach the backup holder. BB tries again in an hour.";
const SET_THE_KEY_AND_THE_HOLDER: &str =
    "No backup sent. Set the backup key and the backup holder in Desk → Backups.";
const SET_THE_HOLDER: &str = "No backup sent. Set the backup holder in Desk → Backups.";
const SET_THE_KEY: &str = "No backup sent. Set the backup key in Desk → Backups.";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const WELCOME: &str = "\
Hi Ada,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 3%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and I hold your sats until you ask for them. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const ELECTRUM_ON: &str = "\
Electrum: on

1. Turn on
2. Turn off
0. Go back";

const TO_BE_IMPLEMENTED_ON_MORE: &str = "\
To be implemented.

1. Refer a friend
0. Go back";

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

/// `day` March at `hour`:`minute`.
fn march(day: i64, hour: i64, minute: i64) -> Time {
    at((day - 1) * 24 + hour, minute)
}

/// The files' bytes come beside the sends, in the order sent.
fn answer_sends(bb: &mut Bb, timer: Option<MessageTimer>) -> (Vec<Shown>, Vec<Vec<u8>>) {
    let (mut shown, mut files) = (vec![], vec![]);
    for (to, body, file) in sends::answer_sends_with_files(bb, timer) {
        let file = file.map(made);
        shown.push((to, body, file.as_ref().map(|file| file.name.clone())));
        files.extend(file.map(|file| file.bytes));
    }
    (shown, files)
}

fn made(file: SendFile) -> Attachment {
    let SendFile::Made(file) = file else {
        panic!("a backup's file is one BB made");
    };
    file
}

fn message(sender: &Sender, text: &str) -> Message {
    Message {
        sender: sender.clone(),
        text: Some(text.to_owned()),
        files: vec![],
    }
}

fn reply(bb: &mut Bb, sender: &Sender, text: &str) -> Option<String> {
    reply_at(bb, sender, text, Time(0))
}

fn reply_at(bb: &mut Bb, sender: &Sender, text: &str, now: Time) -> Option<String> {
    bb.receive(&message(sender, text), &FakeClock::new(now), &NoSpot)
        .unwrap();
    sends::answer_sends(bb).pop()
}

fn p2() -> Sender {
    Sender::P2(P2.parse().unwrap())
}

/// The reply to the last of `messages`.
fn from_p2(bb: &mut Bb, messages: &str) -> Option<String> {
    from_p2_at(bb, Time(0), messages)
}

/// The reply to the last of `messages`, each received at `now`.
fn from_p2_at(bb: &mut Bb, now: Time, messages: &str) -> Option<String> {
    let mut last = None;
    for text in messages.split(' ') {
        last = reply_at(bb, &p2(), text, now);
    }
    last
}

/// What the backup-due command at `time` queues, each send accepted.
fn queued_at(bb: &mut Bb, time: Time) -> Vec<Shown> {
    bb.backup_due(time).unwrap();
    answer_sends(bb, None).0
}

/// signal-cli gives `answer` to the send due at `now`, when one is. Its file's bytes, for a backup.
fn answer_the_send_due(bb: &mut Bb, now: Time, answer: &Answer) -> Option<Vec<u8>> {
    let Due::Send(send) = bb.due(now).unwrap() else {
        return None;
    };
    let file = send.file().cloned().map(|file| made(file).bytes);
    bb.answered(send, answer, now).unwrap();
    file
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

/// Ada added from Friends at 1 March 13:00, a backup key, backup holder `+910000000005`, and a
/// backup made at 1 March 14:00 and sent.
fn bb_with_ada_added_at_1300_and_a_backup_sent() -> (Folder, Bb) {
    let (folder, mut bb) = bb_p2_wrote_menu();
    from_p2_at(&mut bb, at(13, 0), ADA_ADDED_FROM_FRIENDS);
    bb.set_backup_key(&key_pair().1).unwrap();
    bb.set_backup_holder(&holder(HOLDER)).unwrap();
    bb.backup_due(at(14, 0)).unwrap();
    answer_sends(&mut bb, None);
    (folder, bb)
}

/// Backup holder `+910000000005`, no backup key, and a reminder made at 1 March 14:00 and sent.
fn bb_with_a_reminder_sent() -> (Folder, Bb) {
    let (folder, mut bb) = bb_p2_wrote_menu();
    bb.set_backup_holder(&holder(HOLDER)).unwrap();
    bb.backup_due(at(14, 0)).unwrap();
    answer_sends(&mut bb, None);
    (folder, bb)
}

/// That backup key and backup holder, a backup made at 1 March 14:00 and sent, and the worked lot
/// recorded at 1 March 15:00.
fn bb_with_the_worked_lot_recorded_at_1500() -> (Folder, Bb, Identity) {
    let (folder, mut bb, secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    (folder, bb, secret)
}

/// The 16:00 backup, which signal-cli rejects because `+910000000005` is off Signal, and what is
/// sent after that rejection.
fn the_1600_backup_rejected() -> (Folder, Bb, Identity, Vec<Shown>) {
    let (folder, mut bb, secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.backup_due(at(16, 0)).unwrap();
    answer_the_send_due(&mut bb, at(16, 0), &off_signal());
    let after_the_rejection = answer_sends(&mut bb, None).0;
    (folder, bb, secret, after_the_rejection)
}

/// A new database, with no backup key and no backup holder, and the worked lot recorded at 1 March
/// 15:00. signal-cli rejects the 16:00 reminder. Returns what is sent after that rejection.
fn the_1600_reminder_rejected() -> (Folder, Bb, Vec<Shown>) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    bb.backup_due(at(16, 0)).unwrap();
    answer_the_send_due(&mut bb, at(16, 0), &off_signal());
    let after_the_rejection = answer_sends(&mut bb, None).0;
    (folder, bb, after_the_rejection)
}

/// The 16:00 backup waits on the outbound queue, kept there by a network failure, while P2 records
/// the second lot at 16:01. signal-cli accepts it at 16:02. Returns that backup's file.
fn the_1600_backup_accepted_after_the_second_lot_at_1601() -> (Folder, Bb, Identity, Option<Vec<u8>>)
{
    let (folder, mut bb, secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.backup_due(at(16, 0)).unwrap();
    answer_the_send_due(&mut bb, at(16, 0), &network_failure());
    from_p2_at(&mut bb, at(16, 1), SECOND_LOT_RECORDED);
    let file = answer_the_send_due(&mut bb, at(16, 2), &Answer::Accepted);
    (folder, bb, secret, file)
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

fn the_1520_backup_file() -> (Vec<u8>, Identity) {
    let (_folder, _bb, secret, _shown, mut files) = the_1520_backup();
    (files.remove(0), secret)
}

fn file_names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).unwrap();
    let mut names: Vec<_> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// `bitcoin-buddy restore` as P2 runs it, before P2 gives it the secret key: its home folder, which
/// holds the backup file, and the restore.
fn start_restore(data: &Path, backup: &[u8]) -> (Folder, Child) {
    let home = Folder::fresh();
    let file = home.path().join("bitcoin-buddy-backup.age");
    fs::write(&file, backup).unwrap();
    let mut restore = Command::new(env!("CARGO_BIN_EXE_bitcoin-buddy"));
    restore.arg("restore").arg(file).arg("--data").arg(data);
    restore.env("HOME", home.path()).kill_on_drop(true);
    restore.stdin(Stdio::piped()).stdout(Stdio::null());
    let restore = restore.stderr(Stdio::piped()).spawn().unwrap();
    (home, restore)
}

/// Gives a started restore the key file `age-keygen` writes for `secret` on stdin: its exit
/// status, and what it wrote on stderr.
async fn give_the_secret_key(mut restore: Child, secret: &Identity) -> (Option<i32>, String) {
    let key_file = format!(
        "# created: 2026-03-01T14:00:00+05:30\n# public key: {}\n{}\n",
        secret.to_public(),
        secret.to_string().expose_secret()
    );
    // A restore that refuses the folder exits before it reads the secret key.
    let _ = restore
        .stdin
        .take()
        .unwrap()
        .write_all(key_file.as_bytes())
        .await;
    let out = timeout(WAIT, restore.wait_with_output()).await;
    let out = out.unwrap().unwrap();
    (out.status.code(), String::from_utf8(out.stderr).unwrap())
}

/// `bitcoin-buddy restore` as P2 runs it, with the key file `age-keygen` writes for `secret` on stdin:
/// its exit status, and what it wrote on stderr.
async fn restore(data: &Path, backup: &[u8], secret: &Identity) -> (Option<i32>, String) {
    let (_home, restore) = start_restore(data, backup);
    give_the_secret_key(restore, secret).await
}

/// A restore of the 15:20 backup into an empty folder, waiting for the secret key: the folder,
/// the backup, its secret key, and the restore with its home folder.
async fn a_restore_waiting_for_the_secret_key() -> (Folder, Vec<u8>, Identity, Folder, Child) {
    let (backup, secret) = the_1520_backup_file();
    let data = Folder::fresh();
    let (home, restore) = start_restore(data.path(), &backup);
    let holds_the_lock = async {
        while !data.path().join("bitcoin-buddy.lock").exists() {
            sleep(Duration::from_millis(20)).await;
        }
    };
    // A restore that takes no lock fails the case's own assertion, so this wait may run out.
    let _ = timeout(WAIT, holds_the_lock).await;
    (data, backup, secret, home, restore)
}

/// `bitcoin-buddy` started with `--data` naming `data`, up to where the bot reads Signal: it opens the
/// database and answers each message it had read and not answered.
fn started_next(data: &Path) -> Bb {
    let mut bb = Bb::open(&data.join("bitcoin-buddy.db")).unwrap();
    bb.answer_read(Time(0), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    bb
}

/// `bitcoin-buddy` started next on an empty folder the 15:20 backup was restored into.
async fn started_next_on_the_restored_1520_backup() -> (Folder, Bb, Identity) {
    let (backup, secret) = the_1520_backup_file();
    let data = Folder::fresh();
    restore(data.path(), &backup, &secret).await;
    let bb = started_next(data.path());
    (data, bb, secret)
}

/// Each backup file restored into an empty folder: the lots `bitcoin-buddy` started next has.
async fn figures_once_restored(files: &[Vec<u8>], secret: &Identity) -> Vec<Vec<Figures>> {
    let mut restored = vec![];
    for file in files {
        let data = Folder::fresh();
        restore(data.path(), file, secret).await;
        restored.push(figures(&started_next(data.path())));
    }
    restored
}

/// A lot as its state, its net sats, and its purchase cost left.
type Figures = (LotId, LotState, Sats, Fiat);

fn figures(bb: &Bb) -> Vec<Figures> {
    let lots = bb.lots().unwrap();
    let figures = lots
        .iter()
        .map(|(id, lot)| (*id, lot.state(), lot.net_sats(), lot.purchase_cost_left()));
    figures.collect()
}

fn the_worked_lot_open() -> Figures {
    (LotId(1), LotState::Open, 1_066_666.into(), 80_000.into())
}

fn the_second_lot_alone_open() -> Figures {
    (LotId(1), LotState::Open, 266_666.into(), 20_000.into())
}

fn the_second_lot_open() -> Figures {
    (LotId(2), LotState::Open, 266_666.into(), 20_000.into())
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

fn from_ada() -> Sender {
    Sender::Other(P1.parse().unwrap())
}

/// P2 adds Ada while P2's main menu still waits for signal-cli's answer, so her welcome waits on
/// the outbound queue behind it when the 15:20 backup is made.
fn a_backup_made_while_adas_welcome_waits_behind_another_send() -> (Vec<u8>, Identity) {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    bb.receive(&message(&p2(), "menu"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    bb.add_p1(ada()).unwrap().unwrap();
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (shown, mut files) = answer_sends(&mut bb, None);
    let welcome = (P1.to_owned(), WELCOME.to_owned(), None);
    assert_eq!(
        shown,
        [to_p2(P2_MAIN_MENU), welcome, backup_to(HOLDER)],
        "the welcome waited behind another send when the backup was made"
    );
    (files.remove(0), secret)
}

fn a_backup_made_while_the_last_copy_of_desk_note_waits() -> (Vec<u8>, Identity) {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    let cid = NewP1 {
        signal_number: CID.parse().unwrap(),
        display_name: "Cid".to_owned(),
        nickname: "West".to_owned(),
        ..ada()
    };
    for p1 in [ada(), cid] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    answer_sends(&mut bb, None);
    bb.announce("Desk note", None, Time(0)).unwrap();
    let (copies, _files) = answer_sends(&mut bb, None);
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (shown, mut files) = answer_sends(&mut bb, None);
    let ada_s = (P1.to_owned(), "Desk note".to_owned(), None);
    assert_eq!(
        (copies, shown),
        (vec![ada_s], vec![backup_to(HOLDER)]),
        "Cid's copy waited when the backup was made"
    );
    (files.remove(0), secret)
}

fn a_backup_made_while_a_menu_from_p2_is_read_and_not_answered() -> (Vec<u8>, Identity) {
    a_backup_made_while_a_message_from_p2_is_read_and_not_answered("menu")
}

/// A fault stops the write that answers P2's `text`, so BB has read it and not answered it when
/// the 15:20 backup is made.
fn a_backup_made_while_a_message_from_p2_is_read_and_not_answered(
    text: &str,
) -> (Vec<u8>, Identity) {
    let (folder, mut bb, secret) = bb_with_a_backup_sent();
    let file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
    let fault = "CREATE TRIGGER fault BEFORE INSERT ON screen
        BEGIN SELECT RAISE(FAIL, 'fault'); END";
    file.execute_batch(fault).unwrap();
    let stopped = bb.receive(&message(&p2(), text), &FakeClock::new(Time(0)), &NoSpot);
    file.execute_batch("DROP TRIGGER fault").unwrap();
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    bb.answer_read(Time(0), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let (shown, mut files) = answer_sends(&mut bb, None);
    assert_eq!(
        (stopped.is_err(), shown),
        (true, vec![backup_to(HOLDER), to_p2(P2_MAIN_MENU)]),
        "BB had read the message and not answered it when the backup was made"
    );
    (files.remove(0), secret)
}

fn a_backup_made_while_ada_is_on_more() -> (Vec<u8>, Identity) {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    add_onboarded(&mut bb, ada());
    reply(&mut bb, &from_ada(), "trade");
    reply(&mut bb, &from_ada(), "5");
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (_shown, mut files) = answer_sends(&mut bb, None);
    assert_eq!(
        reply(&mut bb, &from_ada(), "1").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE),
        "Ada was on More when the backup was made"
    );
    (files.remove(0), secret)
}

/// An SQLite database with one table of its own and none of BB's.
fn an_sqlite_database_that_is_not_bbs() -> Vec<u8> {
    let folder = Folder::fresh();
    let path = folder.path().join("other.db");
    let other = Connection::open(&path).unwrap();
    other
        .execute_batch("CREATE TABLE note (text TEXT)")
        .unwrap();
    drop(other);
    fs::read(path).unwrap()
}

/// A desk with no lot but the second lot, where BB was killed right after P2 recorded it. The bot
/// runs as the binary with `--data` naming the desk, and a killed process moves nothing from
/// `bitcoin-buddy.db-wal` into `bitcoin-buddy.db`. Returns the home folder that holds the desk, and the
/// desk.
async fn a_desk_where_bb_was_killed_right_after_p2_recorded_the_second_lot() -> (Folder, PathBuf) {
    let home = Folder::fresh();
    let desk = home.path().join("desk");
    let p2: SignalNumber = P2.parse().unwrap();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse().unwrap(), p2.clone());
    let fake = fake.await.unwrap();
    let mut bot = Command::new(env!("CARGO_BIN_EXE_bitcoin-buddy"));
    bot.arg("--data").arg(&desk);
    bot.args(["--signal-cli", &fake.url().to_string()]);
    bot.env("HOME", home.path()).kill_on_drop(true);
    let mut bot = bot
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let subscribed = async {
        while !fake.p2_is_subscribed() {
            sleep(Duration::from_millis(20)).await;
        }
    };
    timeout(WAIT, subscribed).await.unwrap();
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await.unwrap();
    let mut last = None;
    let rupees_picked = ["menu", "2"].into_iter();
    for text in rupees_picked.chain(SECOND_LOT_RECORDED.split(' ')) {
        note_to_self.send(&p2, text).await.unwrap();
        let reply = timeout(WAIT, note_to_self.receive()).await;
        last = reply.unwrap().unwrap().text;
    }
    bot.kill().await.unwrap();
    let holds_the_lot = |name| holds(&fs::read(desk.join(name)).unwrap(), "p2-lot@fixture");
    assert_eq!(
        (
            last.is_some_and(|reply| reply.starts_with("Lot 1 recorded.")),
            holds_the_lot("bitcoin-buddy.db-wal"),
            holds_the_lot("bitcoin-buddy.db")
        ),
        (true, true, false),
        "BB recorded the second lot, and only `bitcoin-buddy.db-wal` holds it"
    );
    (home, desk)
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

fn network_failure() -> Answer {
    Answer::Rejected {
        code: -1,
        message: "Failed to send message".to_owned(),
        reason: Reason::NetworkFailure,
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
    assert_eq!(
        file_names(folder.path()),
        [
            "bitcoin-buddy.db",
            "bitcoin-buddy.db-shm",
            "bitcoin-buddy.db-wal"
        ]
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
    answer_sends(&mut bb, None);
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

#[test]
fn a_backup_falls_due_one_hour_after_the_first_change_since_bb_made_the_latest_one() {
    let (_folder, mut bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[tokio::test]
async fn the_backup_an_hour_after_a_change_gives_the_worked_lot_open_when_restored() {
    let (_folder, mut bb, secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.backup_due(at(16, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    assert_eq!(
        figures_once_restored(&files, &secret).await,
        [[the_worked_lot_open()]]
    );
}

#[test]
fn with_no_change_a_backup_falls_due_seven_days_after_bb_made_the_latest_sent_one() {
    let (_folder, mut bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    queued_at(&mut bb, at(16, 0));
    let at_1700 = queued_at(&mut bb, at(17, 0));
    let at_8_march_1559 = queued_at(&mut bb, march(8, 15, 59));
    let at_8_march_1600 = queued_at(&mut bb, march(8, 16, 0));
    assert_eq!(
        (at_1700, at_8_march_1559, at_8_march_1600),
        (vec![], vec![], vec![backup_to(HOLDER)])
    );
}

#[test]
fn a_second_change_before_the_backup_falls_due_makes_one_backup_not_two() {
    let (_folder, mut bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    from_p2_at(&mut bb, at(15, 30), SECOND_LOT_RECORDED);
    assert_eq!(queued_at(&mut bb, at(16, 0)), [backup_to(HOLDER)]);
}

#[tokio::test]
async fn the_one_backup_after_two_changes_gives_both_lots_open_when_restored() {
    let (_folder, mut bb, secret) = bb_with_the_worked_lot_recorded_at_1500();
    from_p2_at(&mut bb, at(15, 30), SECOND_LOT_RECORDED);
    bb.backup_due(at(16, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    assert_eq!(
        figures_once_restored(&files, &secret).await,
        [[the_worked_lot_open(), the_second_lot_open()]]
    );
}

#[tokio::test]
async fn a_backup_that_waits_on_the_outbound_queue_gives_no_lot_recorded_after_bb_made_it_when_restored()
 {
    let (_folder, _bb, secret, file) = the_1600_backup_accepted_after_the_second_lot_at_1601();
    assert_eq!(
        figures_once_restored(file.as_slice(), &secret).await,
        [[the_worked_lot_open()]]
    );
}

#[test]
fn a_change_while_a_backup_waits_makes_the_next_fall_due_one_hour_after_that_change() {
    let (_folder, mut bb, _secret, _file) = the_1600_backup_accepted_after_the_second_lot_at_1601();
    let at_1700 = queued_at(&mut bb, at(17, 0));
    let at_1701 = queued_at(&mut bb, at(17, 1));
    assert_eq!((at_1700, at_1701), (vec![], vec![backup_to(HOLDER)]));
}

#[tokio::test]
async fn the_backup_an_hour_after_a_change_made_while_one_waited_gives_both_lots_when_restored() {
    let (_folder, mut bb, secret, _file) = the_1600_backup_accepted_after_the_second_lot_at_1601();
    bb.backup_due(at(17, 1)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    assert_eq!(
        figures_once_restored(&files, &secret).await,
        [[the_worked_lot_open(), the_second_lot_open()]]
    );
}

#[test]
fn a_rejected_backup_gets_p2_the_note_that_bb_tries_again_in_an_hour() {
    let (_folder, _bb, _secret, after_the_rejection) = the_1600_backup_rejected();
    assert_eq!(after_the_rejection, [to_p2(NOT_REACHED)]);
}

#[test]
fn a_rejected_backup_falls_due_again_one_hour_after_bb_made_it() {
    let (_folder, mut bb, _secret, _) = the_1600_backup_rejected();
    from_p2_at(&mut bb, at(16, 30), SECOND_LOT_RECORDED);
    let at_1659 = queued_at(&mut bb, at(16, 59));
    let at_1700 = queued_at(&mut bb, at(17, 0));
    assert_eq!((at_1659, at_1700), (vec![], vec![backup_to(HOLDER)]));
}

#[tokio::test]
async fn the_backup_that_goes_again_after_a_rejection_gives_both_lots_when_restored() {
    let (_folder, mut bb, secret, _) = the_1600_backup_rejected();
    from_p2_at(&mut bb, at(16, 30), SECOND_LOT_RECORDED);
    bb.backup_due(at(17, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    assert_eq!(
        figures_once_restored(&files, &secret).await,
        [[the_worked_lot_open(), the_second_lot_open()]]
    );
}

#[test]
fn asking_for_a_backup_while_bb_waits_to_try_again_makes_one_fall_due_at_once() {
    let (_folder, mut bb, _secret, _) = the_1600_backup_rejected();
    bb.back_up_now().unwrap();
    assert_eq!(queued_at(&mut bb, at(16, 20)), [backup_to(HOLDER)]);
}

#[test]
fn a_backup_made_after_a_change_leaves_none_due_an_hour_after_that_change() {
    let (_folder, mut bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.back_up_now().unwrap();
    let at_1520 = queued_at(&mut bb, at(15, 20));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1520, at_1600), (vec![backup_to(HOLDER)], vec![]));
}

#[test]
fn a_p1_p2_adds_from_friends_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), ADA_ADDED_FROM_FRIENDS);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[test]
fn setting_a_p1s_default_trade_amount_from_friends_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb) = bb_with_ada_added_at_1300_and_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), ADA_S_DEFAULT_TRADE_AMOUNT_SET_TO_25000);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[test]
fn setting_a_p1s_base_premium_from_friends_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb) = bb_with_ada_added_at_1300_and_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), ADA_S_BASE_PREMIUM_SET_TO_4);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[test]
fn deactivating_a_p1_from_friends_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb) = bb_with_ada_added_at_1300_and_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), ADA_DEACTIVATED);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[test]
fn setting_the_default_minimum_buy_from_desk_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), DEFAULT_MINIMUM_BUY_SET_TO_2500);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[tokio::test]
async fn the_backup_an_hour_after_p2_set_the_default_minimum_buy_gives_2500_when_restored() {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), DEFAULT_MINIMUM_BUY_SET_TO_2500);
    bb.backup_due(at(16, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    let data = Folder::fresh();
    restore(data.path(), &files[0], &secret).await;
    let minimum = started_next(data.path()).default_minimum_buy().unwrap();
    assert_eq!(minimum.get(), 2_500.into());
}

#[test]
fn setting_the_base_premium_range_from_desk_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), BASE_PREMIUM_RANGE_SET_TO_2_TO_8);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[tokio::test]
async fn the_backup_an_hour_after_p2_set_the_base_premium_range_gives_2_to_8_when_restored() {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), BASE_PREMIUM_RANGE_SET_TO_2_TO_8);
    bb.backup_due(at(16, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    let data = Folder::fresh();
    restore(data.path(), &files[0], &secret).await;
    let range = started_next(data.path()).base_premium_range().unwrap();
    let (lowest, highest) = (range.lowest().to_string(), range.highest().to_string());
    assert_eq!((lowest.as_str(), highest.as_str()), ("2%", "8%"));
}

#[test]
fn turning_electrum_on_from_desk_makes_no_backup_fall_due() {
    let (_folder, mut bb, _secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), ELECTRUM_TURNED_ON);
    let queued = queued_at(&mut bb, at(16, 0));
    let on = from_p2(&mut bb, TO_ELECTRUM_ON_OR_OFF);
    assert_eq!((queued, on.as_deref()), (vec![], Some(ELECTRUM_ON)));
}

#[tokio::test]
async fn a_backup_made_with_electrum_on_gives_it_on_when_restored() {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    from_p2_at(&mut bb, at(15, 0), ELECTRUM_TURNED_ON);
    from_p2_at(&mut bb, at(16, 0), "menu 6 5 3");
    bb.backup_due(at(16, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    let data = Folder::fresh();
    restore(data.path(), &files[0], &secret).await;
    let on = from_p2(&mut started_next(data.path()), TO_ELECTRUM_ON_OR_OFF);
    assert_eq!(on.as_deref(), Some(ELECTRUM_ON));
}

#[test]
fn deactivating_910000000002_the_backup_holder_removes_the_welcome_queued_to_them_and_the_backup_is_sent()
 {
    let (_folder, mut bb) = bb_p2_wrote_menu();
    let bea = NewP1 {
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        ..ada()
    };
    bb.set_backup_key(&key_pair().1).unwrap();
    bb.set_backup_holder(&holder(BEA)).unwrap();
    bb.add_p1(bea).unwrap().unwrap();
    bb.backup_due(at(14, 0)).unwrap();
    bb.deactivate_p1(&BEA.parse().unwrap()).unwrap().unwrap();
    assert_eq!(answer_sends(&mut bb, None).0, [backup_to(BEA)]);
}

#[test]
fn a_p1_who_finishes_onboarding_makes_a_backup_fall_due_one_hour_later() {
    let (_folder, mut bb) = bb_with_ada_added_at_1300_and_a_backup_sent();
    for text in [
        "trade",
        "sip",
        "4 years",
        "Bitcoin only",
        "Signal only",
        "You hold it",
    ] {
        reply_at(&mut bb, &from_ada(), text, at(15, 0));
    }
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!((at_1559, at_1600), (vec![], vec![backup_to(HOLDER)]));
}

#[test]
fn a_backup_asked_for_while_one_waits_for_signal_clis_answer_is_queued_once_signal_cli_rejects_that_one()
 {
    let (_folder, mut bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.backup_due(at(16, 0)).unwrap();
    bb.back_up_now().unwrap();
    bb.backup_due(at(16, 0)).unwrap();
    answer_the_send_due(&mut bb, at(16, 0), &off_signal());
    let (mut second_at_1600, _files) = answer_sends(&mut bb, None);
    second_at_1600.retain(|(to, ..)| to == HOLDER);
    let at_1601 = queued_at(&mut bb, at(16, 1));
    assert_eq!((second_at_1600, at_1601), (vec![], vec![backup_to(HOLDER)]));
}

#[test]
fn a_scheduled_backup_signal_cli_had_not_answered_when_bb_stopped_is_queued_after_a_restart() {
    let (folder, mut bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.backup_due(at(16, 0)).unwrap();
    drop(bb);
    let mut bb = open(&folder);
    assert_eq!(queued_at(&mut bb, at(16, 30)), [backup_to(HOLDER)]);
}

#[test]
fn a_backup_that_fell_due_while_bb_was_stopped_is_queued_once_when_bb_starts() {
    let (folder, bb, _secret) = bb_with_the_worked_lot_recorded_at_1500();
    drop(bb);
    let mut bb = open(&folder);
    let at_1800 = queued_at(&mut bb, at(18, 0));
    drop(bb);
    let mut bb = open(&folder);
    let at_1830 = queued_at(&mut bb, at(18, 30));
    assert_eq!((at_1800, at_1830), (vec![backup_to(HOLDER)], vec![]));
}

#[test]
fn with_no_backup_key_or_holder_a_reminder_falls_due_one_hour_after_the_first_change() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    let at_1400 = queued_at(&mut bb, at(14, 0));
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    let at_1559 = queued_at(&mut bb, at(15, 59));
    let at_1600 = queued_at(&mut bb, at(16, 0));
    assert_eq!(
        (at_1400, at_1559, at_1600),
        (vec![], vec![], vec![to_p2(SET_THE_KEY_AND_THE_HOLDER)])
    );
}

#[test]
fn once_that_reminder_is_sent_none_falls_due_an_hour_later() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    let at_1600 = queued_at(&mut bb, at(16, 0));
    let at_1700 = queued_at(&mut bb, at(17, 0));
    assert_eq!(
        (at_1600, at_1700),
        (vec![to_p2(SET_THE_KEY_AND_THE_HOLDER)], vec![])
    );
}

#[test]
fn with_no_change_that_reminder_falls_due_again_seven_days_after_bb_made_the_sent_one() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    queued_at(&mut bb, at(16, 0));
    let at_8_march_1559 = queued_at(&mut bb, march(8, 15, 59));
    let at_8_march_1600 = queued_at(&mut bb, march(8, 16, 0));
    assert_eq!(
        (at_8_march_1559, at_8_march_1600),
        (vec![], vec![to_p2(SET_THE_KEY_AND_THE_HOLDER)])
    );
}

#[test]
fn a_rejected_reminder_gets_p2_no_note() {
    let (_folder, _bb, after_the_rejection) = the_1600_reminder_rejected();
    assert_eq!(after_the_rejection, []);
}

#[test]
fn a_rejected_reminder_falls_due_again_one_hour_after_bb_made_it() {
    let (_folder, mut bb, _) = the_1600_reminder_rejected();
    let at_1659 = queued_at(&mut bb, at(16, 59));
    let at_1700 = queued_at(&mut bb, at(17, 0));
    assert_eq!(
        (at_1659, at_1700),
        (vec![], vec![to_p2(SET_THE_KEY_AND_THE_HOLDER)])
    );
}

#[test]
fn the_reminder_an_hour_after_a_change_names_the_holder_when_only_the_key_is_set() {
    let (_folder, mut bb) = bb_p2_wrote_menu();
    bb.set_backup_key(&key_pair().1).unwrap();
    queued_at(&mut bb, at(13, 0));
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    assert_eq!(queued_at(&mut bb, at(16, 0)), [to_p2(SET_THE_HOLDER)]);
}

#[test]
fn the_reminder_an_hour_after_a_change_names_the_key_when_only_the_holder_is_set() {
    let (_folder, mut bb) = bb_p2_wrote_menu();
    bb.set_backup_holder(&holder(HOLDER)).unwrap();
    queued_at(&mut bb, at(13, 0));
    from_p2_at(&mut bb, at(15, 0), WORKED_LOT_RECORDED);
    assert_eq!(queued_at(&mut bb, at(16, 0)), [to_p2(SET_THE_KEY)]);
}

#[tokio::test]
async fn restore_into_an_empty_folder_exits_with_status_0_and_leaves_only_bitcoin_buddy_db_and_its_lock()
 {
    let (backup, secret) = the_1520_backup_file();
    let data = Folder::fresh();
    let (status, _stderr) = restore(data.path(), &backup, &secret).await;
    assert_eq!(
        (status, file_names(data.path())),
        (
            Some(0),
            vec![
                "bitcoin-buddy.db".to_owned(),
                "bitcoin-buddy.lock".to_owned()
            ]
        )
    );
}

#[tokio::test]
async fn bitcoin_buddy_started_next_on_a_restored_folder_has_the_worked_lot_open_with_its_figures()
{
    let (_data, bb, _secret) = started_next_on_the_restored_1520_backup().await;
    assert_eq!(figures(&bb), [the_worked_lot_open()]);
}

#[tokio::test]
async fn the_worked_lot_is_a_restored_lot_after_a_restore() {
    let (_data, bb, _secret) = started_next_on_the_restored_1520_backup().await;
    let lots = bb.lots().unwrap();
    let restored: Vec<_> = lots.iter().map(|(_, lot)| lot.is_restored()).collect();
    assert_eq!(restored, [true]);
}

#[tokio::test]
async fn the_worked_lot_and_the_second_lot_are_restored_lots_after_a_restore() {
    let (_folder, mut bb, secret) = bb_with_a_backup_sent();
    from_p2(&mut bb, WORKED_LOT_RECORDED);
    from_p2(&mut bb, SECOND_LOT_RECORDED);
    bb.back_up_now().unwrap();
    bb.backup_due(at(15, 20)).unwrap();
    let (_shown, mut files) = answer_sends(&mut bb, None);
    let data = Folder::fresh();
    restore(data.path(), &files.remove(0), &secret).await;
    let bb = started_next(data.path());
    let lots = bb.lots().unwrap();
    let restored: Vec<_> = lots
        .iter()
        .map(|(id, lot)| (*id, lot.is_restored()))
        .collect();
    assert_eq!(restored, [(LotId(1), true), (LotId(2), true)]);
}

#[tokio::test]
async fn desk_backups_shows_the_backup_key_and_the_backup_holder_of_the_backup_after_a_restore() {
    let (_data, mut bb, secret) = started_next_on_the_restored_1520_backup().await;
    let backups = from_p2(&mut bb, "menu 6 5").unwrap();
    let key_and_holder: Vec<_> = backups.lines().take(2).collect();
    assert_eq!(
        key_and_holder,
        [
            format!("Backup key: {}", secret.to_public()).as_str(),
            "Backup holder: +910000000005"
        ]
    );
}

#[tokio::test]
async fn after_a_restore_a_backup_that_was_due_falls_due_at_once() {
    let (_data, mut bb, _secret) = started_next_on_the_restored_1520_backup().await;
    assert_eq!(queued_at(&mut bb, march(2, 10, 0)), [backup_to(HOLDER)]);
}

#[tokio::test]
async fn after_a_restore_once_that_backup_is_sent_none_falls_due_an_hour_later() {
    let (_data, mut bb, _secret) = started_next_on_the_restored_1520_backup().await;
    let at_2_march_1000 = queued_at(&mut bb, march(2, 10, 0));
    let at_2_march_1100 = queued_at(&mut bb, march(2, 11, 0));
    assert_eq!(
        (at_2_march_1000, at_2_march_1100),
        (vec![backup_to(HOLDER)], vec![])
    );
}

#[tokio::test]
async fn after_a_restore_on_a_clock_behind_the_one_that_made_the_backup_a_backup_falls_due_at_once()
{
    let (_folder, mut bb, secret) = bb_with_the_worked_lot_recorded_at_1500();
    bb.backup_due(at(16, 0)).unwrap();
    let (_shown, files) = answer_sends(&mut bb, None);
    let data = Folder::fresh();
    restore(data.path(), &files[0], &secret).await;
    let mut bb = started_next(data.path());
    assert_eq!(queued_at(&mut bb, at(15, 0)), [backup_to(HOLDER)]);
}

#[tokio::test]
async fn a_welcome_that_waited_on_the_outbound_queue_when_the_backup_was_made_is_not_sent_after_a_restore()
 {
    let (backup, secret) = a_backup_made_while_adas_welcome_waits_behind_another_send();
    let data = Folder::fresh();
    restore(data.path(), &backup, &secret).await;
    let mut bb = started_next(data.path());
    let p1s = bb.p1s().unwrap();
    let p1s: Vec<_> = p1s
        .iter()
        .map(|(_, p1)| p1.signal_number.to_string())
        .collect();
    assert_eq!(
        (p1s, sends::answer_sends_with_recipients(&mut bb)),
        (vec![P1.to_owned()], vec![])
    );
}

#[tokio::test]
async fn an_announcement_whose_last_copy_waited_when_the_backup_was_made_sends_neither_that_copy_nor_a_result_after_a_restore()
 {
    let (backup, secret) = a_backup_made_while_the_last_copy_of_desk_note_waits();
    let data = Folder::fresh();
    restore(data.path(), &backup, &secret).await;
    let mut bb = started_next(data.path());
    bb.receive(&message(&p2(), "menu"), &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let sent = sends::answer_sends_until(&mut bb, None, Time(15_000)).into_iter();
    let with_ada_and_cid = P2_MAIN_MENU.replace("Friends (0)", "Friends (2)");
    assert_eq!(
        sent.map(|(_, to, body, _)| (to, body)).collect::<Vec<_>>(),
        [(P2.to_owned(), with_ada_and_cid)]
    );
}

#[tokio::test]
async fn a_menu_bb_had_read_and_not_answered_when_the_backup_was_made_gets_no_reply_after_a_restore()
 {
    let (backup, secret) = a_backup_made_while_a_menu_from_p2_is_read_and_not_answered();
    let data = Folder::fresh();
    let (status, _stderr) = restore(data.path(), &backup, &secret).await;
    let mut bb = started_next(data.path());
    assert_eq!(
        (status, sends::answer_sends(&mut bb)),
        (Some(0), Vec::<String>::new())
    );
}

#[tokio::test]
async fn a_message_from_p2_whose_reply_waited_when_the_backup_was_made_shows_the_p2_main_menu_after_a_restore()
 {
    let (backup, secret) = a_backup_made_while_adas_welcome_waits_behind_another_send();
    let data = Folder::fresh();
    restore(data.path(), &backup, &secret).await;
    let mut bb = started_next(data.path());
    let with_ada = P2_MAIN_MENU.replace("Friends (0)", "Friends (1)");
    assert_eq!(reply(&mut bb, &p2(), "hello"), Some(with_ada));
}

#[tokio::test]
async fn restore_with_a_secret_key_from_another_key_pair_exits_with_status_1_and_installs_no_lot() {
    let (backup, _secret) = the_1520_backup_file();
    let data = Folder::fresh();
    let (status, stderr) = restore(data.path(), &backup, &Identity::generate()).await;
    assert_eq!(
        (
            status,
            stderr.is_empty(),
            figures(&started_next(data.path()))
        ),
        (Some(1), false, vec![])
    );
}

#[tokio::test]
async fn restore_of_a_damaged_backup_exits_with_status_1_says_the_file_is_damaged_and_installs_nothing()
 {
    let (mut backup, secret) = the_1520_backup_file();
    backup.truncate(backup.len() - 100);
    let data = Folder::fresh();
    let (status, stderr) = restore(data.path(), &backup, &secret).await;
    assert_eq!(
        (
            status,
            stderr.as_str(),
            data.path().join("bitcoin-buddy.db").exists()
        ),
        (
            Some(1),
            "This backup file is damaged. Get it again from the backup holder.\n",
            false
        )
    );
}

#[tokio::test]
async fn the_restored_database_holds_no_text_of_a_welcome_restore_drops() {
    let (backup, secret) = a_backup_made_while_adas_welcome_waits_behind_another_send();
    let data = Folder::fresh();
    restore(data.path(), &backup, &secret).await;
    let installed = fs::read(data.path().join("bitcoin-buddy.db")).unwrap();
    let welcome = "Type 'trade' or 'buy' to begin your bitcoin journey.";
    assert_eq!(
        (
            holds(&age::decrypt(&secret, &backup).unwrap(), welcome),
            holds(&installed, welcome)
        ),
        (true, false)
    );
}

#[tokio::test]
async fn the_restored_database_holds_no_text_of_a_message_restore_drops() {
    let body = "zqxjSECRETzqxj";
    let (backup, secret) = a_backup_made_while_a_message_from_p2_is_read_and_not_answered(body);
    let data = Folder::fresh();
    restore(data.path(), &backup, &secret).await;
    let installed = fs::read(data.path().join("bitcoin-buddy.db")).unwrap();
    assert_eq!(
        (
            holds(&age::decrypt(&secret, &backup).unwrap(), body),
            holds(&installed, body)
        ),
        (true, false)
    );
}

#[tokio::test]
async fn restore_of_a_file_that_is_not_an_bb_database_exits_with_status_1_and_installs_no_lot() {
    let secret = Identity::generate();
    let not_bbs = an_sqlite_database_that_is_not_bbs();
    let backup = age::encrypt(&secret.to_public(), &not_bbs).unwrap();
    let data = Folder::fresh();
    let (status, stderr) = restore(data.path(), &backup, &secret).await;
    assert_eq!(
        (
            status,
            stderr.is_empty(),
            figures(&started_next(data.path()))
        ),
        (Some(1), false, vec![])
    );
}

#[tokio::test]
async fn restore_into_a_folder_that_holds_a_database_exits_with_status_1_and_changes_neither_file()
{
    let (_home, desk) = a_desk_where_bb_was_killed_right_after_p2_recorded_the_second_lot().await;
    let (backup, secret) = the_1520_backup_file();
    let files = || {
        let read = |name| fs::read(desk.join(name)).unwrap();
        (read("bitcoin-buddy.db"), read("bitcoin-buddy.db-wal"))
    };
    let before = files();
    let (status, stderr) = restore(&desk, &backup, &secret).await;
    assert_eq!(
        (
            status,
            stderr.contains("move the folder aside, and restore again"),
            files() == before
        ),
        (Some(1), true, true)
    );
}

#[tokio::test]
async fn restore_into_a_folder_that_holds_only_bitcoin_buddy_db_wal_exits_with_status_1_and_installs_nothing()
 {
    let (home, desk) = a_desk_where_bb_was_killed_right_after_p2_recorded_the_second_lot().await;
    fs::rename(
        desk.join("bitcoin-buddy.db"),
        home.path().join("bitcoin-buddy.db"),
    )
    .unwrap();
    let (backup, secret) = the_1520_backup_file();
    let (status, _stderr) = restore(&desk, &backup, &secret).await;
    assert_eq!(
        (status, desk.join("bitcoin-buddy.db").exists()),
        (Some(1), false)
    );
}

#[tokio::test]
async fn restore_once_the_folder_is_moved_aside_gives_the_worked_lot_and_the_moved_folder_keeps_the_second_lot()
 {
    let (home, desk) = a_desk_where_bb_was_killed_right_after_p2_recorded_the_second_lot().await;
    let (backup, secret) = the_1520_backup_file();
    restore(&desk, &backup, &secret).await;
    let moved = home.path().join("desk moved aside");
    fs::rename(&desk, &moved).unwrap();
    let (status, _stderr) = restore(&desk, &backup, &secret).await;
    assert_eq!(
        (
            status,
            figures(&started_next(&desk)),
            figures(&started_next(&moved))
        ),
        (
            Some(0),
            vec![the_worked_lot_open()],
            vec![the_second_lot_alone_open()]
        )
    );
}

#[tokio::test]
async fn a_p1_on_more_when_the_backup_was_made_gets_no_reply_for_1_and_the_p1_menu_for_trade_after_a_restore()
 {
    let (backup, secret) = a_backup_made_while_ada_is_on_more();
    let data = Folder::fresh();
    let (status, _stderr) = restore(data.path(), &backup, &secret).await;
    let mut bb = started_next(data.path());
    assert_eq!(
        (
            status,
            reply(&mut bb, &from_ada(), "1"),
            reply(&mut bb, &from_ada(), "trade").as_deref()
        ),
        (Some(0), None, Some(P1_MENU))
    );
}

#[tokio::test]
async fn bitcoin_buddy_started_while_restore_waits_for_the_secret_key_exits_already_running_and_leaves_no_bitcoin_buddy_db()
 {
    let (data, _backup, _secret, home, _waiting) = a_restore_waiting_for_the_secret_key().await;
    let mut bot = Command::new(env!("CARGO_BIN_EXE_bitcoin-buddy"));
    bot.arg("--data").arg(data.path());
    bot.args(["--signal-cli", "tcp://127.0.0.1:9"]);
    bot.env("HOME", home.path()).kill_on_drop(true);
    let out = timeout(WAIT, bot.stdin(Stdio::null()).output()).await;
    let out = out.unwrap().unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(
        (
            out.status.code(),
            stderr.as_str(),
            data.path().join("bitcoin-buddy.db").exists()
        ),
        (
            Some(1),
            "BB is already running for this data directory.\n",
            false
        )
    );
}

#[tokio::test]
async fn a_second_restore_while_restore_waits_for_the_secret_key_exits_with_status_1_and_leaves_no_bitcoin_buddy_db()
 {
    let (data, backup, secret, _home, _waiting) = a_restore_waiting_for_the_secret_key().await;
    let (status, stderr) = restore(data.path(), &backup, &secret).await;
    assert_eq!(
        (
            status,
            stderr.contains("move the folder aside, and restore again"),
            data.path().join("bitcoin-buddy.db").exists()
        ),
        (Some(1), true, false)
    );
}

#[tokio::test]
async fn restore_whose_folder_is_moved_aside_while_it_waits_gives_the_moved_folder_the_worked_lot_and_the_first_data_no_inventory_lot()
 {
    let (data, _backup, secret, home, waiting) = a_restore_waiting_for_the_secret_key().await;
    let moved = home.path().join("desk moved aside");
    fs::rename(data.path(), &moved).unwrap();
    fs::create_dir(data.path()).unwrap();
    drop(started_next(data.path()));
    let (status, _stderr) = give_the_secret_key(waiting, &secret).await;
    assert_eq!(
        (
            status,
            figures(&started_next(&moved)),
            figures(&started_next(data.path()))
        ),
        (Some(0), vec![the_worked_lot_open()], vec![])
    );
}

#[tokio::test]
async fn restore_exits_with_status_1_and_leaves_a_bitcoin_buddy_db_put_in_its_folder_while_it_waited_for_the_secret_key()
 {
    let (data, _backup, secret, _home, waiting) = a_restore_waiting_for_the_secret_key().await;
    let put_there = data.path().join("bitcoin-buddy.db");
    fs::write(&put_there, "a database P2 put here").unwrap();
    let before = fs::read(&put_there).unwrap();
    let (status, stderr) = give_the_secret_key(waiting, &secret).await;
    assert_eq!(
        (
            status,
            stderr.contains("move the folder aside, and restore again"),
            fs::read(&put_there).unwrap() == before
        ),
        (Some(1), true, true)
    );
}
