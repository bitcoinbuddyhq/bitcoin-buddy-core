mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, DeskCurrencyOutcome};
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::{Message, Sender};
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";

const DOLLAR_MINIMUM_BUY_PROMPT: &str = "\
Enter the default minimum buy, like 50.
0. Go back";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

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

fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let bb = open(&folder);
    (folder, bb)
}

#[test]
fn given_us_dollars_picked_the_command_for_rupees_records_nothing_and_it_stays_us_dollars() {
    let (_folder, mut bb) = fresh();
    bb.set_desk_currency(Currency::Dollars).unwrap();
    let outcome = bb.set_desk_currency(Currency::Rupees).unwrap();
    for text in ["menu", "6"] {
        send(&mut bb, text);
    }
    let prompt = send(&mut bb, "2");
    assert_eq!(
        (outcome, prompt.as_deref()),
        (
            DeskCurrencyOutcome::AlreadyPicked,
            Some(DOLLAR_MINIMUM_BUY_PROMPT)
        )
    );
}
