use std::fs::File;
use std::net::SocketAddr;
use std::sync::mpsc;
use std::time::Duration;

use bitcoin_buddy::dev::hub::Hub;

const DROP_TIMEOUT: Duration = Duration::from_secs(5);

#[test]
#[ignore = "fills the process file table; run with --ignored"]
fn hub_drops_while_the_process_has_no_free_descriptor() {
    let hub = Hub::bind(SocketAddr::from(([127, 0, 0, 1], 0))).expect("bind");

    // Let the accept thread reach its accept call before the table fills.
    std::thread::sleep(Duration::from_millis(200));

    let mut held = Vec::new();
    while let Ok(file) = File::open("/dev/null") {
        held.push(file);
    }
    assert!(!held.is_empty(), "the file table did not fill");

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        drop(hub);
        let _ = tx.send(());
    });

    assert!(
        rx.recv_timeout(DROP_TIMEOUT).is_ok(),
        "dropping the hub blocked: shutdown needs a free descriptor"
    );

    drop(held);
}
