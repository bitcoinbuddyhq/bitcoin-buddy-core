use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::{Message, NewP1, Sender, SignalNumber};
use bitcoin_buddy::ports::ElectrumRpc;

use crate::sends::answer_sends;

pub fn add_onboarded(bb: &mut Bb<impl ElectrumRpc>, p1: NewP1) {
    let number = p1.signal_number.clone();
    let custody_mode = p1.custody_mode;
    bb.add_p1(p1).unwrap().unwrap();
    answer_sends(bb);
    finish_onboarding(bb, &number, custody_mode);
}

pub fn finish_onboarding(
    bb: &mut Bb<impl ElectrumRpc>,
    number: &SignalNumber,
    custody_mode: CustodyMode,
) {
    let fifth = match custody_mode {
        CustodyMode::Custody => "You hold it",
        CustodyMode::SelfCustody => "I hold it",
    };
    for text in [
        "trade",
        "sip",
        "4 years",
        "Bitcoin only",
        "Signal only",
        fifth,
    ] {
        let message = Message {
            sender: Sender::Other(number.clone()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
            .unwrap();
        answer_sends(bb);
    }
}
