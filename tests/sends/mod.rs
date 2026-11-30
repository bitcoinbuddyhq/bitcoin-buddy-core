use bitcoin_buddy::adapters::signal_cli::Answer;
use bitcoin_buddy::application::{Due, Bb};
use bitcoin_buddy::domain::lot::Time;

pub fn answer_sends(bb: &mut Bb) -> Vec<String> {
    let sent = answer_sends_with_recipients(bb).into_iter();
    sent.map(|(_, body)| body).collect()
}

/// Each send as its recipient and its body.
pub fn answer_sends_with_recipients(bb: &mut Bb) -> Vec<(String, String)> {
    let mut sent = vec![];
    while let Due::Send(send) = bb.due(Time(0)).unwrap() {
        sent.push((send.to().to_string(), send.body().to_owned()));
        bb.answered(send, &Answer::Accepted, Time(0)).unwrap();
    }
    sent
}
