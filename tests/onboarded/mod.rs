use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use bitcoin_buddy::ports::ElectrumRpc;

use crate::sends::answer_sends;

pub fn add_onboarded(bb: &mut Bb<impl ElectrumRpc>, p1: NewP1) {
    let sender = Sender::Other(p1.signal_number.clone());
    let fifth = match p1.custody_mode {
        CustodyMode::Custody => "You hold it",
        CustodyMode::SelfCustody => "I hold it",
    };
    bb.add_p1(p1).unwrap().unwrap();
    answer_sends(bb);
    for text in [
        "start",
        "sip",
        "4 years",
        "Bitcoin only",
        "Signal only",
        fifth,
    ] {
        let message = Message {
            sender: sender.clone(),
            text: Some(text.to_owned()),
            files: vec![],
        };
        bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
            .unwrap();
        answer_sends(bb);
    }
}
