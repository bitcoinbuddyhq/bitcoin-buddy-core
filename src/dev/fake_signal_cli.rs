//! signal-cli's JSON-RPC daemon as P2's phone runs it, plus multi-account requests for
//! any other number. It reads the wire on its own and shares no wire code with the adapter.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use base64::prelude::{BASE64_STANDARD, Engine as _};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{self, UnboundedSender};
use tokio::task::{JoinHandle, JoinSet};

use crate::adapters::signal_cli::LoopbackUrl;
use crate::domain::{Attachment, SignalNumber};

const ACCEPT_PAUSE: Duration = Duration::from_millis(50);
const INVALID_REQUEST: (i64, &str) = (-32600, "Invalid request");
const METHOD_NOT_FOUND: (i64, &str) = (-32601, "Method not found");
/// signal-cli's answer to a send whose recipients are all not on Signal.
const FAILED_TO_SEND: (i64, &str) = (-1, "Failed to send message");
const NO_ATTACHMENT: (i64, &str) = (-1, "Could not find attachment");
const GROUP_ID: &str = "R3JvdXA=";

/// A running fake signal-cli. Dropping it stops the fake and closes every connection.
#[derive(Debug)]
#[must_use]
pub struct FakeSignalCli {
    url: LoopbackUrl,
    exchange: Arc<Mutex<Exchange>>,
    accept: JoinHandle<()>,
}

/// One recipient of one `send` the fake read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub from: SignalNumber,
    pub to: SignalNumber,
    pub body: String,
    pub files: Vec<Attachment>,
}

impl FakeSignalCli {
    /// Listen at `url` for P2's account `p2`. Port `0` asks the OS for a free port.
    ///
    /// # Errors
    ///
    /// Returns an error when `url` is already in use.
    pub async fn bind(url: LoopbackUrl, p2: SignalNumber) -> io::Result<Self> {
        let (listener, url) = url.listen().await?;
        let exchange = Arc::new(Mutex::new(Exchange {
            p2,
            subscriptions: Vec::new(),
            sent: Vec::new(),
            timestamp: 0,
            connections: 0,
            held: None,
            left_signal: Vec::new(),
            sent_off_signal: Vec::new(),
            network_failure: None,
            message_timers: HashMap::new(),
            list_contacts: ListContacts::Answer,
            attachments: HashMap::new(),
            unanswered_attachments: None,
        }));
        let accept = tokio::spawn(accept_loop(listener, Arc::clone(&exchange)));
        Ok(Self {
            url,
            exchange,
            accept,
        })
    }

    /// The URL the fake listens at, with the port the OS chose for port `0`.
    #[must_use]
    pub const fn url(&self) -> LoopbackUrl {
        self.url
    }

    /// Connections accepted so far, closed ones included.
    #[must_use]
    pub fn connections(&self) -> usize {
        lock(&self.exchange).connections
    }

    /// Whether a connection has subscribed to P2's messages. A message sent to P2 before that
    /// reaches no one.
    #[must_use]
    pub fn p2_is_subscribed(&self) -> bool {
        let exchange = lock(&self.exchange);
        let mut subscriptions = exchange.subscriptions.iter();
        subscriptions.any(|subscription| subscription.account == exchange.p2)
    }

    /// Every `send` the fake has read, one entry per recipient, in the order read.
    #[must_use]
    pub fn sent(&self) -> Vec<Sent> {
        lock(&self.exchange).sent.clone()
    }

    /// Every send to a number off Signal, one entry per recipient, in the order read.
    #[must_use]
    pub fn sent_off_signal(&self) -> Vec<Sent> {
        lock(&self.exchange).sent_off_signal.clone()
    }

    /// Deliver `body` from `from` to P2 as a message posted in a Signal group chat.
    pub fn post_in_signal_group_chat(&self, from: &SignalNumber, body: &str) {
        let mut exchange = lock(&self.exchange);
        exchange.timestamp += 1;
        let data_message = json!({
            "timestamp": exchange.timestamp,
            "message": body,
            "groupInfo": {"groupId": GROUP_ID, "type": "DELIVER"},
        });
        let p2 = exchange.p2.clone();
        exchange.deliver(from, &p2, "dataMessage", &data_message, None);
    }

    /// Deliver `body`, which P2 sent `to` from P2's phone, to P2's connections. It is not a
    /// send the fake read, so the fake records none.
    pub fn send_from_p2s_phone(&self, to: &SignalNumber, body: &str) {
        let mut exchange = lock(&self.exchange);
        exchange.timestamp += 1;
        let sync_message = exchange.sent_message(to, Some(body));
        let p2 = exchange.p2.clone();
        exchange.deliver(&p2, &p2, "syncMessage", &sync_message, None);
    }

    pub fn send_file_in_note_to_self_from_p2s_phone(
        &self,
        id: &str,
        filename: Option<&str>,
        content_type: &str,
    ) {
        self.send_files_in_note_to_self_from_p2s_phone(&[(id, filename, content_type)]);
    }

    /// Deliver one message with no text and each of `files`, given as its `id`, `filename`, and
    /// `contentType`.
    pub fn send_files_in_note_to_self_from_p2s_phone(&self, files: &[(&str, Option<&str>, &str)]) {
        let mut exchange = lock(&self.exchange);
        exchange.timestamp += 1;
        let p2 = exchange.p2.clone();
        let mut sync_message = exchange.sent_message(&p2, None);
        sync_message["sentMessage"]["attachments"] =
            files.iter().copied().map(received_file).collect();
        exchange.deliver(&p2, &p2, "syncMessage", &sync_message, None);
    }

    /// Deliver a file from `from` to P2 as a data message with no text.
    pub fn send_file_to_p2(
        &self,
        from: &SignalNumber,
        id: &str,
        filename: &str,
        content_type: &str,
    ) {
        let mut exchange = lock(&self.exchange);
        exchange.timestamp += 1;
        let data_message = json!({
            "timestamp": exchange.timestamp,
            "message": null,
            "attachments": [received_file((id, Some(filename), content_type))],
        });
        let p2 = exchange.p2.clone();
        exchange.deliver(from, &p2, "dataMessage", &data_message, None);
    }

    /// Keep `bytes` under `id`, as signal-cli keeps each file it receives.
    pub fn hold_attachment(&self, id: &str, bytes: &[u8]) {
        let mut exchange = lock(&self.exchange);
        exchange.attachments.insert(id.to_owned(), bytes.to_vec());
    }

    pub fn remove_attachment(&self, id: &str) {
        lock(&self.exchange).attachments.remove(id);
    }

    pub fn leave_get_attachment_unanswered(&self) {
        lock(&self.exchange)
            .unanswered_attachments
            .get_or_insert_default();
    }

    /// Answer each `getAttachment` for `id`, those left unanswered so far included.
    pub fn answer_get_attachment(&self, id: &str) {
        let mut exchange = lock(&self.exchange);
        let Some(unanswered) = &mut exchange.unanswered_attachments else {
            return;
        };
        unanswered.except.push(id.to_owned());
        for (_, outbox, answer) in unanswered.answers.extract_if(.., |(of, ..)| of == id) {
            let _ = outbox.send(answer);
        }
    }

    /// Deliver `body` to P2's connections as a data message from P2's own number. It is not
    /// a send the fake read, so the fake records none.
    pub fn deliver_data_message_from_p2s_own_number(&self, body: &str) {
        let mut exchange = lock(&self.exchange);
        exchange.timestamp += 1;
        let data_message = json!({"timestamp": exchange.timestamp, "message": body});
        let p2 = exchange.p2.clone();
        exchange.deliver(&p2, &p2, "dataMessage", &data_message, None);
    }

    /// Hold the answer to each send P2 makes, as a send on P2's phone waits on the network.
    /// The fake still records the send and delivers its message.
    pub fn hold_answers_to_p2_sends(&self) {
        lock(&self.exchange).held.get_or_insert_default().only_to = None;
    }

    /// Hold only the answers to P2's sends to `number`.
    pub fn hold_answers_to_p2_sends_to(&self, number: &SignalNumber) {
        lock(&self.exchange).held.get_or_insert_default().only_to = Some(number.clone());
    }

    /// Write every held answer, oldest first, and stop holding.
    pub fn answer_held_sends(&self) {
        let held = lock(&self.exchange).held.take().unwrap_or_default();
        for (outbox, answer) in held.answers {
            let _ = outbox.send(answer);
        }
    }

    /// Take `number` off Signal. A send to it then reaches no one, and is recorded apart
    /// from the other sends.
    pub fn leave_signal(&self, number: &SignalNumber) {
        lock(&self.exchange).left_signal.push(number.clone());
    }

    pub fn put_back_on_signal(&self, number: &SignalNumber) {
        lock(&self.exchange)
            .left_signal
            .retain(|left| left != number);
    }

    /// Fail each send P2 makes to `number` on the network, until told to stop. The fake records
    /// the send and delivers nothing.
    pub fn fail_p2_sends_on_the_network(&self, number: &SignalNumber) {
        lock(&self.exchange).network_failure = Some(number.clone());
    }

    pub fn stop_failing_p2_sends(&self) {
        lock(&self.exchange).network_failure = None;
    }

    /// Set the disappearing-messages timer of P2's chat with `number`. It is 0 until set.
    pub fn set_message_timer(&self, number: &SignalNumber, seconds: u64) {
        lock(&self.exchange)
            .message_timers
            .insert(number.clone(), seconds);
    }

    /// Reject each `listContacts` from now on.
    pub fn reject_list_contacts(&self) {
        lock(&self.exchange).list_contacts = ListContacts::Reject;
    }

    /// Leave each `listContacts` unanswered from now on.
    pub fn hold_list_contacts(&self) {
        lock(&self.exchange).list_contacts = ListContacts::Hold { held: false };
    }

    /// A `listContacts` waits unanswered.
    #[must_use]
    pub fn holds_list_contacts(&self) -> bool {
        matches!(
            lock(&self.exchange).list_contacts,
            ListContacts::Hold { held: true }
        )
    }
}

impl Drop for FakeSignalCli {
    fn drop(&mut self) {
        self.accept.abort();
    }
}

#[derive(Debug)]
struct Exchange {
    /// The account a request with no `account` acts as, as signal-cli started with `-a`.
    p2: SignalNumber,
    subscriptions: Vec<Subscription>,
    sent: Vec<Sent>,
    timestamp: u64,
    connections: usize,
    /// None while the fake answers each of P2's sends.
    held: Option<Held>,
    left_signal: Vec<SignalNumber>,
    sent_off_signal: Vec<Sent>,
    network_failure: Option<SignalNumber>,
    message_timers: HashMap<SignalNumber, u64>,
    list_contacts: ListContacts,
    /// Each file's bytes by its id, as signal-cli keeps them.
    attachments: HashMap<String, Vec<u8>>,
    /// None while the fake answers each `getAttachment`.
    unanswered_attachments: Option<UnansweredAttachments>,
}

#[derive(Debug, Default)]
struct UnansweredAttachments {
    /// The ids whose `getAttachment` the fake does answer.
    except: Vec<String>,
    /// Each answer not written, with the id it is for.
    answers: Vec<(String, UnboundedSender<String>, String)>,
}

#[derive(Debug, Default)]
struct Held {
    /// None holds the answers to P2's sends to every number.
    only_to: Option<SignalNumber>,
    answers: Vec<(UnboundedSender<String>, String)>,
}

#[derive(Debug)]
enum ListContacts {
    Answer,
    Reject,
    Hold { held: bool },
}

#[derive(Debug)]
struct Subscription {
    account: SignalNumber,
    id: u64,
    outbox: UnboundedSender<String>,
}

fn lock(exchange: &Mutex<Exchange>) -> MutexGuard<'_, Exchange> {
    exchange
        .lock()
        .expect("no fake signal-cli task panics while holding the exchange")
}

async fn accept_loop(listener: TcpListener, exchange: Arc<Mutex<Exchange>>) {
    let mut connections = JoinSet::new();
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                lock(&exchange).connections += 1;
                connections.spawn(connection(stream, Arc::clone(&exchange)));
            }
            Err(_) => tokio::time::sleep(ACCEPT_PAUSE).await,
        }
        while connections.try_join_next().is_some() {}
    }
}

async fn connection(stream: TcpStream, exchange: Arc<Mutex<Exchange>>) -> io::Result<()> {
    stream.set_nodelay(true)?;
    let (reader, mut writer) = stream.into_split();
    let (outbox, mut queued) = mpsc::unbounded_channel::<String>();
    let write = async move {
        while let Some(line) = queued.recv().await {
            writer.write_all(line.as_bytes()).await?;
        }
        io::Result::Ok(())
    };
    let read = async {
        let mut reader = BufReader::new(reader);
        let mut line = Vec::new();
        let mut subscriptions = 0;
        while reader.read_until(b'\n', &mut line).await? > 0 {
            lock(&exchange).answer(&line, &outbox, &mut subscriptions);
            line.clear();
        }
        io::Result::Ok(())
    };
    tokio::select! {
        result = read => result,
        result = write => result,
    }
}

type Answer = Result<Value, Rejected>;

#[derive(Debug)]
struct Rejected {
    code: i64,
    message: &'static str,
    data: Option<Value>,
}

impl From<(i64, &'static str)> for Rejected {
    fn from((code, message): (i64, &'static str)) -> Self {
        Self {
            code,
            message,
            data: None,
        }
    }
}

impl Exchange {
    fn answer(&mut self, line: &[u8], outbox: &UnboundedSender<String>, subscriptions: &mut u64) {
        let request: Value = serde_json::from_slice(line).unwrap_or_default();
        if let ("listContacts", ListContacts::Hold { held }) = (
            request["method"].as_str().unwrap_or_default(),
            &mut self.list_contacts,
        ) {
            *held = true;
            return;
        }
        let params = &request["params"];
        let answer = match request["method"].as_str() {
            Some("subscribeReceive") => self.subscribe(params, outbox, subscriptions),
            Some("send") => self.send(params, outbox),
            Some("listContacts") => self.list_contacts(params),
            Some("getAttachment") => self.attachment(params),
            Some(_) => Err(METHOD_NOT_FOUND.into()),
            None => Err(INVALID_REQUEST.into()),
        };
        let id = &request["id"];
        let reply = match answer {
            Ok(result) => json!({"jsonrpc": "2.0", "result": result, "id": id}),
            Err(Rejected {
                code,
                message,
                data,
            }) => {
                let mut error = json!({"code": code, "message": message});
                if let Some(data) = data {
                    error["data"] = data;
                }
                json!({"jsonrpc": "2.0", "error": error, "id": id})
            }
        };
        let reply = format!("{reply}\n");
        if request["method"] == "getAttachment"
            && let Some(unanswered) = &mut self.unanswered_attachments
            && let Some(id) = params["id"].as_str()
            && !unanswered.except.iter().any(|except| except == id)
        {
            let unwritten = (id.to_owned(), outbox.clone(), reply);
            unanswered.answers.push(unwritten);
            return;
        }
        let from_p2 = self.account(params).as_ref() == Some(&self.p2);
        match &mut self.held {
            Some(Held { only_to, answers })
                if from_p2
                    && request["method"] == "send"
                    && only_to.as_ref().is_none_or(|to| {
                        recipients(params).is_some_and(|recipients| recipients.contains(to))
                    }) =>
            {
                answers.push((outbox.clone(), reply));
            }
            _ => {
                let _ = outbox.send(reply);
            }
        }
    }

    fn subscribe(
        &mut self,
        params: &Value,
        outbox: &UnboundedSender<String>,
        subscriptions: &mut u64,
    ) -> Answer {
        let account = self.account(params).ok_or(INVALID_REQUEST)?;
        let id = *subscriptions;
        *subscriptions += 1;
        self.subscriptions.push(Subscription {
            account,
            id,
            outbox: outbox.clone(),
        });
        Ok(json!(id))
    }

    fn send(&mut self, params: &Value, outbox: &UnboundedSender<String>) -> Answer {
        let from = self.account(params).ok_or(INVALID_REQUEST)?;
        let recipients = recipients(params).ok_or(INVALID_REQUEST)?;
        let body = params["message"].as_str().ok_or(INVALID_REQUEST)?;
        let attachments = params["attachments"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        let files: Option<Vec<_>> = attachments.iter().map(data_uri).collect();
        let files = files.ok_or(INVALID_REQUEST)?;
        let (left_signal, recipients): (Vec<_>, Vec<_>) = recipients
            .into_iter()
            .partition(|to| self.left_signal.contains(to));
        let sent = |to: &SignalNumber| Sent {
            from: from.clone(),
            to: to.clone(),
            body: body.to_owned(),
            files: files.clone(),
        };
        self.sent_off_signal.extend(left_signal.iter().map(sent));
        if recipients.is_empty() && !left_signal.is_empty() {
            return Err(FAILED_TO_SEND.into());
        }
        self.sent.extend(recipients.iter().map(sent));
        if from == self.p2
            && let Some(failing) = &self.network_failure
            && recipients.contains(failing)
        {
            let result = json!({
                "recipientAddress": {"number": failing.as_str()},
                "type": "NETWORK_FAILURE",
            });
            return Err(Rejected {
                data: Some(json!({"response": {"results": [result]}})),
                ..FAILED_TO_SEND.into()
            });
        }
        self.timestamp += 1;
        for to in recipients {
            if to == from {
                let sync_message = self.sent_message(&to, Some(body));
                self.deliver(&from, &to, "syncMessage", &sync_message, Some(outbox));
            } else {
                let data_message = json!({"timestamp": self.timestamp, "message": body});
                self.deliver(&from, &to, "dataMessage", &data_message, None);
            }
        }
        Ok(json!({"timestamp": self.timestamp}))
    }

    /// Each number in `recipient`, with its timer as `messageExpirationTime`.
    fn list_contacts(&self, params: &Value) -> Answer {
        if matches!(self.list_contacts, ListContacts::Reject) {
            return Err(INVALID_REQUEST.into());
        }
        let numbers = params["recipient"].as_array().ok_or(INVALID_REQUEST)?;
        let numbers: Option<Vec<_>> = numbers.iter().map(number).collect();
        let contacts: Vec<_> = numbers
            .ok_or(INVALID_REQUEST)?
            .iter()
            .map(|number| {
                let timer = self.message_timers.get(number).copied().unwrap_or(0);
                json!({"number": number.as_str(), "messageExpirationTime": timer})
            })
            .collect();
        Ok(json!(contacts))
    }

    fn attachment(&self, params: &Value) -> Answer {
        let id = params["id"].as_str().ok_or(INVALID_REQUEST)?;
        let bytes = self.attachments.get(id).ok_or(NO_ATTACHMENT)?;
        Ok(json!({"data": BASE64_STANDARD.encode(bytes)}))
    }

    /// `"message"` is null for `None`, as signal-cli gives a message with no text.
    fn sent_message(&self, to: &SignalNumber, body: Option<&str>) -> Value {
        json!({
            "sentMessage": {
                "destination": to.as_str(),
                "destinationNumber": to.as_str(),
                "timestamp": self.timestamp,
                "message": body,
            },
        })
    }

    fn deliver(
        &mut self,
        from: &SignalNumber,
        to: &SignalNumber,
        kind: &str,
        message: &Value,
        skip: Option<&UnboundedSender<String>>,
    ) {
        let envelope = json!({
            "source": from.as_str(),
            "sourceNumber": from.as_str(),
            "sourceDevice": 1,
            "timestamp": self.timestamp,
            kind: message,
        });
        self.subscriptions.retain(|subscription| {
            subscription.account != *to
                || skip.is_some_and(|skip| subscription.outbox.same_channel(skip))
                || subscription
                    .outbox
                    .send(receive(subscription.id, to, &envelope))
                    .is_ok()
        });
    }

    fn account(&self, params: &Value) -> Option<SignalNumber> {
        match &params["account"] {
            Value::Null => Some(self.p2.clone()),
            account => number(account),
        }
    }
}

fn received_file((id, filename, content_type): (&str, Option<&str>, &str)) -> Value {
    json!({"id": id, "filename": filename, "contentType": content_type})
}

fn recipients(params: &Value) -> Option<Vec<SignalNumber>> {
    match &params["recipient"] {
        Value::Array(recipients) => recipients.iter().map(number).collect(),
        recipient => number(recipient).map(|recipient| vec![recipient]),
    }
}

fn number(value: &Value) -> Option<SignalNumber> {
    value.as_str()?.parse().ok()
}

/// `data:<content type>;filename=<name>;base64,<data>`, one of the forms signal-cli reads. As in
/// signal-cli, the first `,` starts the data, and the name is URL-decoded.
fn data_uri(attachment: &Value) -> Option<Attachment> {
    let uri = attachment.as_str()?.strip_prefix("data:")?;
    let (header, data) = uri.split_once(',')?;
    let name = header
        .strip_suffix(";base64")?
        .split(';')
        .find_map(|part| part.strip_prefix("filename="))?;
    let bytes = BASE64_STANDARD.decode(data).ok()?;
    let name = url_decoded(name)?;
    Some(Attachment { name, bytes })
}

/// As Java's `URLDecoder`, `+` is a space. `None` for a `%` without two hex digits after it, where
/// `URLDecoder` throws.
fn url_decoded(text: &str) -> Option<String> {
    let mut bytes = vec![];
    let mut rest = text.as_bytes();
    while let Some((&byte, after)) = rest.split_first() {
        rest = after;
        if byte == b'%' {
            let (hex, after) = rest.split_at_checked(2)?;
            bytes.push(u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?);
            rest = after;
        } else if byte == b'+' {
            bytes.push(b' ');
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

fn receive(subscription: u64, to: &SignalNumber, envelope: &Value) -> String {
    let notification = json!({
        "jsonrpc": "2.0",
        "method": "receive",
        "params": {
            "subscription": subscription,
            "result": {"envelope": envelope, "account": to.as_str()},
        },
    });
    format!("{notification}\n")
}
