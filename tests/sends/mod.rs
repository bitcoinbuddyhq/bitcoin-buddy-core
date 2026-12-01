use bitcoin_buddy::adapters::signal_cli::{Answer, MessageTimer};
use bitcoin_buddy::application::{Due, Bb};
use bitcoin_buddy::domain::Attachment;
use bitcoin_buddy::domain::lot::Time;

pub fn answer_sends(bb: &mut Bb) -> Vec<String> {
    let sent = answer_sends_with_recipients(bb).into_iter();
    sent.map(|(_, body)| body).collect()
}

/// Each send as its recipient and its body.
pub fn answer_sends_with_recipients(bb: &mut Bb) -> Vec<(String, String)> {
    let sent = answer_sends_with_files(bb, None).into_iter();
    sent.map(|(to, body, _)| (to, body)).collect()
}

/// Each send as its recipient, its body, and its file. `timer` is the one the bot would read for
/// the chat a send names.
pub fn answer_sends_with_files(
    bb: &mut Bb,
    timer: Option<MessageTimer>,
) -> Vec<(String, String, Option<Attachment>)> {
    let mut sent = vec![];
    while let Due::Send(send) = bb.due(Time(0)).unwrap() {
        let file = send.attachment().cloned();
        sent.push((send.to().to_string(), send.body().to_owned(), file));
        let timer = send.message_timer_to_read().and(timer);
        bb.answered(send, &Answer::Accepted, Time(0)).unwrap();
        if let Some(timer) = timer {
            bb.backup_holder_chat_timer(timer).unwrap();
        }
    }
    sent
}
