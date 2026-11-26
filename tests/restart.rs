mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::Sender;
use rusqlite::Connection;
use support::Folder;

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const P1_BACK_IN_CHAT: &str = "+910000000002";

const TO_BE_IMPLEMENTED_ON_MORE: &str = "\
To be implemented.
1. Sell
2. Refer a friend
0. Go back";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. P1s
5. Reports
6. Desk";

const TO_BE_IMPLEMENTED_ON_P2_MAIN: &str = "\
To be implemented.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. P1s
5. Reports
6. Desk";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn restart(bb: Bb, folder: &Folder) -> Bb {
    drop(bb);
    open(folder)
}

fn send(bb: &mut Bb, sender: &Sender, text: &str) -> Option<String> {
    let reply = bb.receive(sender, text).unwrap();
    reply.map(|reply| reply.body().to_owned())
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
    send(&mut bb, &p1, "trade");
    send(&mut bb, &p1, "5");

    let mut bb = restart(bb, &folder);

    assert_eq!(
        send(&mut bb, &p1, "1").as_deref(),
        Some(TO_BE_IMPLEMENTED_ON_MORE)
    );
}

#[test]
fn a_p1_with_no_screen_gets_no_reply_for_1_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let mut bb = open(&folder);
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
    drop(open(&folder));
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
fn each_sender_is_on_its_own_screen_after_a_restart() {
    let folder = Folder::fresh();
    let p1 = Sender::Other(P1.parse().unwrap());
    let p2 = Sender::P2(P2.parse().unwrap());
    let mut bb = open(&folder);
    let back_in_chat = Sender::Other(P1_BACK_IN_CHAT.parse().unwrap());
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
            Some(TO_BE_IMPLEMENTED_ON_P2_MAIN),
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
