use bitcoin_buddy::adapters::signal_cli::Answer;
use bitcoin_buddy::application::{Due, Bb};
use bitcoin_buddy::domain::lot::Time;

pub fn answer_sends(bb: &mut Bb) -> Vec<String> {
    let mut sent = vec![];
    while let Due::Send(send) = bb.due(Time(0)).unwrap() {
        sent.push(send.body().to_owned());
        bb.answered(send, &Answer::Accepted, Time(0)).unwrap();
    }
    sent
}
