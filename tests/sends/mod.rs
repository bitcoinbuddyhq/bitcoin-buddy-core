use bitcoin_buddy::adapters::signal_cli::{Answer, MessageTimer};
use bitcoin_buddy::application::{Bb, Due};
use bitcoin_buddy::domain::SendFile;
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::ports::ElectrumRpc;

pub fn answer_sends(bb: &mut Bb<impl ElectrumRpc>) -> Vec<String> {
    let sent = answer_sends_with_recipients(bb).into_iter();
    sent.map(|(_, body)| body).collect()
}

/// Each send as its recipient and its body.
pub fn answer_sends_with_recipients(bb: &mut Bb<impl ElectrumRpc>) -> Vec<(String, String)> {
    let sent = answer_sends_with_files(bb, None).into_iter();
    sent.map(|(to, body, _)| (to, body)).collect()
}

/// Each send as its recipient, its body, and its file. `timer` is the one the bot would read for
/// the chat a send names.
pub fn answer_sends_with_files(
    bb: &mut Bb<impl ElectrumRpc>,
    timer: Option<MessageTimer>,
) -> Vec<(String, String, Option<SendFile>)> {
    let sent = answer_sends_until(bb, timer, Time(0)).into_iter();
    sent.map(|(_, to, body, file)| (to, body, file)).collect()
}

/// Each send as the time it left, its recipient, its body, and its file, from time 0, with the
/// clock moved to each later send's time up to `until`.
pub fn answer_sends_until(
    bb: &mut Bb<impl ElectrumRpc>,
    timer: Option<MessageTimer>,
    until: Time,
) -> Vec<(Time, String, String, Option<SendFile>)> {
    let mut answered = vec![];
    let mut now = Time(0);
    loop {
        match bb.due(now).unwrap() {
            Due::Send(send) => {
                let file = send.file().cloned();
                answered.push((now, send.to().to_string(), send.body().to_owned(), file));
                let timer = send.message_timer_to_read().and(timer);
                bb.answered(send, &Answer::Accepted, now).unwrap();
                if let Some(timer) = timer {
                    bb.backup_holder_chat_timer(timer).unwrap();
                }
            }
            Due::At(at) if at <= until => now = at,
            Due::At(_) | Due::Nothing => return answered,
        }
    }
}
