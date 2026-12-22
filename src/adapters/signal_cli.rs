//! signal-cli's JSON-RPC over loopback TCP, one JSON object per line.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::{self, Write as _};
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::str::FromStr;
use std::time::Duration;

use base64::prelude::{BASE64_STANDARD, Engine as _};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, timeout_at};

use crate::domain::{File, Message, SendFile, Sender, SignalNumber};

const FILES_WAIT: Duration = Duration::from_secs(5);

/// `tcp://`, a loopback IP, and a port. The default is `tcp://127.0.0.1:7583`.
///
/// signal-cli's JSON-RPC has no authentication, so BB reaches it only on loopback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopbackUrl(SocketAddr);

impl LoopbackUrl {
    pub(crate) async fn listen(self) -> io::Result<(TcpListener, Self)> {
        let listener = TcpListener::bind(self.0).await?;
        let bound = Self(listener.local_addr()?);
        Ok((listener, bound))
    }
}

impl Default for LoopbackUrl {
    fn default() -> Self {
        Self(SocketAddr::from((Ipv4Addr::LOCALHOST, 7583)))
    }
}

impl FromStr for LoopbackUrl {
    type Err = io::Error;

    fn from_str(text: &str) -> io::Result<Self> {
        text.strip_prefix("tcp://")
            .and_then(|addr| addr.parse::<SocketAddr>().ok())
            .filter(|addr| addr.ip().is_loopback())
            .map(Self)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("`{text}` is not tcp://, a loopback IP, and a port"),
                )
            })
    }
}

impl fmt::Display for LoopbackUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tcp://{}", self.0)
    }
}

/// Why a call to signal-cli failed.
#[derive(Debug)]
pub enum Error {
    /// The connection failed, closed, or carried a line that is not JSON.
    Io(io::Error),
    /// signal-cli answered with a JSON-RPC error. The connection stays usable.
    Rejected { code: i64, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "signal-cli connection: {err}"),
            Self::Rejected { code, message } => {
                write!(f, "signal-cli rejected the request ({code}): {message}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Rejected { .. } => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// One connection to signal-cli's JSON-RPC, subscribed to one account's messages.
#[derive(Debug)]
#[must_use]
pub struct SignalCli {
    lines: Lines<BufReader<OwnedReadHalf>>,
    writer: OwnedWriteHalf,
    /// `None` for signal-cli started with `-a`, which takes no `account` in a request.
    account: Option<SignalNumber>,
    last_id: u64,
    awaiting: HashMap<u64, Request>,
    read_during_call: VecDeque<Event>,
    /// The send whose file signal-cli read back, until it is posted.
    ready_send: Option<Map<String, Value>>,
}

#[derive(Debug)]
enum Request {
    Send,
    /// `getAttachment` for a send's file. The send waits here, with its data URI up to the data.
    FileFor {
        send: Map<String, Value>,
        uri: String,
    },
    MessageTimer,
}

/// What signal-cli sent that BB reads.
#[derive(Debug)]
pub enum Event {
    Message(Message),
    /// signal-cli read back the file of the send posted last. Post that send with
    /// [`SignalCli::post_ready_send`].
    SendReady,
    /// signal-cli's answer to the send posted last. For a send whose file signal-cli did not read
    /// back, it is that read's rejection.
    Answered(Answer),
    /// signal-cli's answer to [`SignalCli::post_message_timer`], `None` when signal-cli
    /// rejected the read.
    MessageTimer(Option<MessageTimer>),
}

/// signal-cli's answer to one send.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// A timestamp.
    Accepted,
    /// A JSON-RPC error.
    Rejected {
        code: i64,
        message: String,
        reason: Reason,
    },
}

/// What a rejection says about sending again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// `data.response.results` gives the recipient the type `NETWORK_FAILURE`.
    NetworkFailure,
    /// Any other rejection, including one with no `data`.
    Other,
}

/// A chat's disappearing-messages timer, as signal-cli's `messageExpirationTime` gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageTimer {
    Off,
    On,
}

impl SignalCli {
    /// Connect to signal-cli started with `-a`, as P2's phone runs it, and subscribe to
    /// that account's messages.
    ///
    /// # Errors
    ///
    /// Returns an error when nothing listens at `url` or signal-cli refuses the subscription.
    pub async fn connect(url: LoopbackUrl) -> Result<Self, Error> {
        Self::subscribe(url, None).await
    }

    /// Connect to signal-cli in multi-account mode and subscribe to `account`'s messages.
    ///
    /// # Errors
    ///
    /// Returns an error when nothing listens at `url` or signal-cli refuses the subscription.
    pub async fn connect_as(url: LoopbackUrl, account: SignalNumber) -> Result<Self, Error> {
        Self::subscribe(url, Some(account)).await
    }

    async fn subscribe(url: LoopbackUrl, account: Option<SignalNumber>) -> Result<Self, Error> {
        let stream = TcpStream::connect(url.0).await?;
        stream.set_nodelay(true)?;
        let (reader, writer) = stream.into_split();
        let mut signal = Self {
            lines: BufReader::new(reader).lines(),
            writer,
            account,
            last_id: 0,
            awaiting: HashMap::new(),
            read_during_call: VecDeque::new(),
            ready_send: None,
        };
        signal.call("subscribeReceive", Map::new()).await?;
        Ok(signal)
    }

    /// Write a send of `body`, and of `file` when there is one, to `recipient`, and return
    /// without waiting for the answer. The answer comes from [`SignalCli::next`]. Post the next
    /// request after that answer.
    ///
    /// For a file signal-cli holds, this writes `getAttachment` with its id instead, and
    /// [`SignalCli::next`] gives [`Event::SendReady`] or that read's rejection as the answer.
    ///
    /// # Errors
    ///
    /// Returns an error when the connection fails.
    pub async fn post(
        &mut self,
        recipient: &SignalNumber,
        body: &str,
        file: Option<&SendFile>,
    ) -> Result<(), Error> {
        let mut params = send_params(recipient, body);
        match file {
            None => {}
            Some(SendFile::Made(file)) => {
                let mut uri = data_uri_up_to_data("application/octet-stream", &file.name);
                BASE64_STANDARD.encode_string(&file.bytes, &mut uri);
                params.insert("attachments".to_owned(), json!([uri]));
            }
            Some(SendFile::Held(file)) => {
                let uri = data_uri_up_to_data(&file.content_type, &file.name);
                let mut read = Map::new();
                read.insert("id".to_owned(), Value::from(file.id.as_str()));
                let request = Request::FileFor { send: params, uri };
                return self.write(request, "getAttachment", read).await;
            }
        }
        self.write(Request::Send, "send", params).await
    }

    /// Write the send that [`Event::SendReady`] gave, and return without waiting for the answer.
    ///
    /// # Errors
    ///
    /// Returns an error when the connection fails.
    ///
    /// # Panics
    ///
    /// Panics when no send is ready.
    pub async fn post_ready_send(&mut self) -> Result<(), Error> {
        let send = self.ready_send.take();
        let send = send.expect("a send is posted once, after its SendReady");
        self.write(Request::Send, "send", send).await
    }

    /// Write a read of the disappearing-messages timer of P2's chat with `number`, and return
    /// without waiting for the answer. The answer comes from [`SignalCli::next`]. Post it once
    /// the send posted last has its answer.
    ///
    /// # Errors
    ///
    /// Returns an error when the connection fails.
    pub async fn post_message_timer(&mut self, number: &SignalNumber) -> Result<(), Error> {
        let mut params = Map::new();
        params.insert("recipient".to_owned(), json!([number.as_str()]));
        // Without it, signal-cli lists only P2's contacts, and the holder may not be one.
        params.insert("allRecipients".to_owned(), Value::Bool(true));
        self.write(Request::MessageTimer, "listContacts", params)
            .await
    }

    /// The next message to this connection's account, or the answer to the request posted last.
    ///
    /// Cancel-safe, so a `select!` can wait on it beside another source.
    ///
    /// # Errors
    ///
    /// Returns an error when the connection fails or carries a line that is not JSON.
    pub async fn next(&mut self) -> Result<Event, Error> {
        if let Some(event) = self.read_during_call.pop_front() {
            return Ok(event);
        }
        loop {
            let line = self.read().await?;
            if let Some(event) = self.event(&line) {
                return Ok(event);
            }
        }
    }

    /// Whether an event read during an earlier call waits for [`SignalCli::next`].
    #[must_use]
    pub fn holds_an_event(&self) -> bool {
        !self.read_during_call.is_empty()
    }

    fn event(&mut self, line: &Value) -> Option<Event> {
        if let Some(message) = message(line) {
            return Some(Event::Message(message));
        }
        let request = self.awaiting.remove(&id(line)?)?;
        Some(match request {
            Request::Send => Event::Answered(answer(line)),
            Request::FileFor { mut send, mut uri } => match answer(line) {
                Answer::Accepted => {
                    uri.push_str(line["result"]["data"].as_str().unwrap_or_default());
                    send.insert("attachments".to_owned(), json!([uri]));
                    self.ready_send = Some(send);
                    Event::SendReady
                }
                rejected @ Answer::Rejected { .. } => Event::Answered(rejected),
            },
            Request::MessageTimer => Event::MessageTimer(message_timer(line)),
        })
    }

    /// Those of a message's `files` that signal-cli holds, in their order.
    ///
    /// It waits at most 5 seconds for them all, and a file with no answer by then is one
    /// signal-cli does not hold. [`SignalCli::next`] then gives what else was read meanwhile.
    ///
    /// Not cancel-safe. Dropped during a write, it can leave part of a line on the connection.
    ///
    /// # Errors
    ///
    /// Returns an error when the connection fails or carries a line that is not JSON.
    pub async fn held_files(&mut self, files: Vec<File>) -> Result<Vec<File>, Error> {
        let deadline = Instant::now() + FILES_WAIT;
        let mut asked = Vec::with_capacity(files.len());
        for file in files {
            let read = Map::from_iter([("id".to_owned(), Value::from(file.id.as_str()))]);
            asked.push((self.write_request("getAttachment", read).await?, file));
        }
        let mut unanswered: HashSet<_> = asked.iter().map(|(id, _)| *id).collect();
        let mut held = HashSet::new();
        let answers = async {
            while !unanswered.is_empty() {
                let line = self.read().await?;
                match id(&line).filter(|id| unanswered.remove(id)) {
                    Some(id) if answer(&line) == Answer::Accepted => {
                        held.insert(id);
                    }
                    Some(_) => {}
                    None => {
                        let event = self.event(&line);
                        self.read_during_call.extend(event);
                    }
                }
            }
            Ok::<_, Error>(())
        };
        if let Ok(read) = timeout_at(deadline, answers).await {
            read?;
        }
        asked.retain(|(id, _)| held.contains(id));
        Ok(asked.into_iter().map(|(_, file)| file).collect())
    }

    /// Send `body` to `recipient`, and return once signal-cli has answered.
    ///
    /// Not cancel-safe. Dropped during the write, it can leave part of a line on the connection.
    ///
    /// # Errors
    ///
    /// Returns an error when signal-cli rejects the send or the connection fails.
    pub async fn send(&mut self, recipient: &SignalNumber, body: &str) -> Result<(), Error> {
        self.call("send", send_params(recipient, body)).await?;
        Ok(())
    }

    /// The next message to this connection's account: a data message from another number, or one
    /// P2 wrote in Note to Self.
    ///
    /// Cancel-safe, so a `select!` can wait on it beside another source.
    ///
    /// # Errors
    ///
    /// Returns an error when the connection fails or carries a line that is not JSON.
    pub async fn receive(&mut self) -> Result<Message, Error> {
        loop {
            if let Event::Message(message) = self.next().await? {
                return Ok(message);
            }
        }
    }

    /// The answer's `result`.
    async fn call(&mut self, method: &str, params: Map<String, Value>) -> Result<Value, Error> {
        let id = self.write_request(method, params).await?;
        self.result_of(id).await
    }

    async fn result_of(&mut self, call_id: u64) -> Result<Value, Error> {
        loop {
            let mut line = self.read().await?;
            if id(&line) == Some(call_id) {
                return match answer(&line) {
                    Answer::Accepted => Ok(line["result"].take()),
                    Answer::Rejected { code, message, .. } => {
                        Err(Error::Rejected { code, message })
                    }
                };
            }
            if let Some(event) = self.event(&line) {
                self.read_during_call.push_back(event);
            }
        }
    }

    async fn write(
        &mut self,
        request: Request,
        method: &str,
        params: Map<String, Value>,
    ) -> Result<(), Error> {
        let id = self.write_request(method, params).await?;
        self.awaiting.insert(id, request);
        Ok(())
    }

    async fn write_request(
        &mut self,
        method: &str,
        mut params: Map<String, Value>,
    ) -> Result<u64, Error> {
        if let Some(account) = &self.account {
            params.insert("account".to_owned(), Value::from(account.as_str()));
        }
        self.last_id += 1;
        let id = self.last_id;
        let mut line = json!({"jsonrpc": "2.0", "method": method, "id": id});
        if !params.is_empty() {
            line["params"] = Value::Object(params);
        }
        self.writer
            .write_all(format!("{line}\n").as_bytes())
            .await?;
        Ok(id)
    }

    async fn read(&mut self) -> Result<Value, Error> {
        let line = self.lines.next_line().await?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "signal-cli closed the connection",
            )
        })?;
        serde_json::from_str(&line)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err).into())
    }
}

fn send_params(recipient: &SignalNumber, body: &str) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("recipient".to_owned(), json!([recipient.as_str()]));
    params.insert("message".to_owned(), Value::from(body));
    params
}

/// signal-cli URL-decodes a data URI's file name, and its first `,` starts the data, so each byte
/// of the name outside RFC 3986's unreserved characters is percent-encoded.
fn data_uri_up_to_data(content_type: &str, name: &str) -> String {
    let mut uri = format!("data:{content_type};filename=");
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            write!(uri, "%{byte:02X}").expect("a String takes every write");
        }
    }
    uri.push_str(";base64,");
    uri
}

fn id(line: &Value) -> Option<u64> {
    line.get("id")?.as_u64()
}

fn answer(line: &Value) -> Answer {
    let Some(error) = line.get("error") else {
        return Answer::Accepted;
    };
    let results = error
        .pointer("/data/response/results")
        .and_then(Value::as_array);
    let network_failure = results
        .into_iter()
        .flatten()
        .any(|result| result["type"] == "NETWORK_FAILURE");
    Answer::Rejected {
        code: error["code"].as_i64().unwrap_or_default(),
        message: error["message"].as_str().unwrap_or_default().to_owned(),
        reason: if network_failure {
            Reason::NetworkFailure
        } else {
            Reason::Other
        },
    }
}

fn message_timer(line: &Value) -> Option<MessageTimer> {
    match answer(line) {
        Answer::Accepted => Some(match line["result"][0]["messageExpirationTime"].as_u64() {
            Some(1..) => MessageTimer::On,
            Some(0) | None => MessageTimer::Off,
        }),
        Answer::Rejected { .. } => None,
    }
}

fn message(line: &Value) -> Option<Message> {
    if line.get("method")? != "receive" {
        return None;
    }
    let result = line.pointer("/params/result")?;
    let envelope = result.get("envelope")?;
    let source: SignalNumber = envelope.get("sourceNumber")?.as_str()?.parse().ok()?;
    if let Some(data_message) = envelope.get("dataMessage") {
        // Another linked device of the account can send a data message from its own number.
        let from_own_number =
            result.get("account").and_then(Value::as_str) == Some(source.as_str());
        if from_own_number || data_message.get("groupInfo").is_some() {
            return None;
        }
        let (text, files) = content(data_message)?;
        return Some(Message {
            sender: Sender::Other(source),
            text,
            files,
        });
    }
    let sent_message = envelope.pointer("/syncMessage/sentMessage")?;
    if sent_message.get("destinationNumber")?.as_str()? != source.as_str() {
        return None;
    }
    let (text, files) = content(sent_message)?;
    Some(Message {
        sender: Sender::P2(source),
        text,
        files,
    })
}

fn content(message: &Value) -> Option<(Option<String>, Vec<File>)> {
    let text = match message.get("message") {
        None | Some(Value::Null) => None,
        Some(text) => Some(text.as_str()?.to_owned()),
    };
    let attachments = message.get("attachments").and_then(Value::as_array);
    let files: Vec<_> = attachments.into_iter().flatten().filter_map(file).collect();
    (text.is_some() || !files.is_empty()).then_some((text, files))
}

fn file(attachment: &Value) -> Option<File> {
    let id = attachment.get("id")?.as_str()?.to_owned();
    let name = match attachment.get("filename") {
        None | Some(Value::Null) => id.clone(),
        Some(name) => name.as_str()?.to_owned(),
    };
    let content_type = attachment.get("contentType")?.as_str()?.to_owned();
    Some(File {
        id,
        name,
        content_type,
    })
}
