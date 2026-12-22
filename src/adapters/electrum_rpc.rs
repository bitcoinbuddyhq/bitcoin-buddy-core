use std::fs;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use base64::prelude::{BASE64_STANDARD, Engine as _};
use serde_json::{Value, json};
use socket2::{Domain, SockAddr, Socket, Type};

use crate::domain::lot::{PayoutOutput, PayoutTransaction};
use crate::domain::money::Sats;
use crate::domain::{MainnetAddress, Transaction};
use crate::ports::{Confirmations, ElectrumRpc};

/// For one call, from the connect to the end of the answer.
const TIMEOUT: Duration = Duration::from_secs(5);
/// An unsigned transaction carries each whole transaction it spends from.
const LONGEST_ANSWER: u64 = 16 * 1024 * 1024;
const NOT_IN_WALLET: &str = "Transaction not in wallet.";

/// The local Electrum 4.8.1 daemon, over JSON-RPC on the Unix socket in its data directory.
///
/// It reads the daemon's login from there for each call and keeps no copy.
#[derive(Clone, Debug)]
pub struct ElectrumDaemon {
    folder: PathBuf,
}

/// Why a call has no result.
enum NoResult {
    NoAnswer,
    /// The message of the daemon's error.
    Error(String),
}

impl ElectrumDaemon {
    /// The daemon whose data directory is `folder`, which is `~/.electrum` by default.
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    fn call(&self, method: &str, params: &Value) -> Result<Value, NoResult> {
        let mut answer = self.post(method, params).ok_or(NoResult::NoAnswer)?;
        if let Some(error) = answer.get("error") {
            let message = error.get("message").and_then(Value::as_str);
            let message = message.ok_or(NoResult::NoAnswer)?;
            return Err(NoResult::Error(message.to_owned()));
        }
        let result = answer.get_mut("result").map(Value::take);
        result.ok_or(NoResult::NoAnswer)
    }

    /// The daemon's whole answer. None when it is not JSON, or has not all come in time.
    fn post(&self, method: &str, params: &Value) -> Option<Value> {
        let login = self.login()?;
        // Electrum answers status 500 to a request with no id.
        let request = json!({ "jsonrpc": "2.0", "id": 0, "method": method, "params": params });
        let request = request.to_string();
        let head = format!(
            "POST / HTTP/1.1\r\n\
             Host: localhost\r\n\
             Authorization: Basic {login}\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\r\n",
            request.len()
        );
        let mut connection = Connection::open(&self.folder.join("daemon_rpc_socket")).ok()?;
        connection.write_all(head.as_bytes()).ok()?;
        connection.write_all(request.as_bytes()).ok()?;
        let mut answer = vec![];
        let mut whole = connection.take(LONGEST_ANSWER);
        whole.read_to_end(&mut answer).ok()?;
        if !answer.starts_with(b"HTTP/1.1 200 ") {
            return None;
        }
        let head_end = b"\r\n\r\n";
        let head_len = answer
            .windows(head_end.len())
            .position(|bytes| bytes == head_end)?;
        serde_json::from_slice(&answer[head_len + head_end.len()..]).ok()
    }

    /// The login the daemon keeps for its callers, as HTTP Basic authentication sends it.
    fn login(&self) -> Option<String> {
        let config = fs::read(self.folder.join("config")).ok()?;
        let config: Value = serde_json::from_slice(&config).ok()?;
        let user = config.get("rpcuser")?.as_str()?;
        let password = config.get("rpcpassword")?.as_str()?;
        Some(BASE64_STANDARD.encode(format!("{user}:{password}")))
    }
}

impl ElectrumRpc for ElectrumDaemon {
    fn answers(&self) -> bool {
        self.call("version", &json!({})).is_ok()
    }

    fn is_synchronized(&self) -> bool {
        let synchronized = self.call("is_synchronized", &json!({}));
        synchronized.is_ok_and(|synchronized| synchronized == Value::Bool(true))
    }

    fn deposit_address(&self) -> Option<MainnetAddress> {
        if !self.is_synchronized() {
            return None;
        }
        let address = self.call("getunusedaddress", &json!({})).ok()?;
        address.as_str()?.parse().ok()
    }

    fn sign(&self, outputs: &[PayoutOutput<'_>]) -> Option<PayoutTransaction> {
        let outputs = outputs.iter();
        let outputs =
            outputs.map(|output| json!([output.address.as_str(), output.sats.in_bitcoin()]));
        let outputs: Value = outputs.collect();
        let pay = json!({ "outputs": outputs, "unsigned": true });
        let unsigned = self.call("paytomany", &pay).ok()?;
        let unsigned = json!({ "tx": unsigned });
        let onchain_fee = onchain_fee(&self.call("deserialize", &unsigned).ok()?)?;
        let signed = self.call("signtransaction", &unsigned).ok()?;
        let signed = signed.as_str()?;
        // A wallet that cannot sign answers with the unsigned transaction.
        let transaction: Transaction = signed.parse().ok()?;
        Some(PayoutTransaction {
            signed: signed.to_owned(),
            txid: transaction.txid().to_owned(),
            onchain_fee,
        })
    }

    fn add_transaction(&self, transaction: &PayoutTransaction) -> Option<()> {
        // `false` is added too. The wallet then holds another transaction that spends those coins.
        let added = self.call("addtransaction", &json!({ "tx": transaction.signed }));
        added.is_ok().then_some(())
    }

    fn broadcast(&self, transaction: &PayoutTransaction) {
        let _ = self.call("broadcast", &json!({ "tx": transaction.signed }));
    }

    fn confirmations(&self, txid: &str) -> Confirmations {
        match self.call("get_tx_status", &json!({ "txid": txid })) {
            Ok(status) => {
                let confirmations = status.get("confirmations").and_then(Value::as_u64);
                let confirmations = confirmations.and_then(|count| u32::try_from(count).ok());
                confirmations.map_or(Confirmations::NoAnswer, Confirmations::InWallet)
            }
            Err(NoResult::Error(message)) if message == NOT_IN_WALLET => Confirmations::NotInWallet,
            Err(NoResult::Error(_) | NoResult::NoAnswer) => Confirmations::NoAnswer,
        }
    }
}

/// The sats of a transaction's inputs less those of its outputs, from the daemon's `deserialize`.
fn onchain_fee(transaction: &Value) -> Option<Sats> {
    let sats = |side: &str| {
        let each = transaction.get(side)?.as_array()?.iter();
        let each = each.map(|one| Some(Sats::from(one.get("value_sats")?.as_u64()?)));
        each.sum::<Option<Sats>>()
    };
    let (inputs, outputs) = (sats("inputs")?, sats("outputs")?);
    (outputs <= inputs).then(|| inputs - outputs)
}

/// One connection to the daemon, which ends at its deadline, also while the daemon still sends.
struct Connection {
    stream: UnixStream,
    deadline: Instant,
}

impl Connection {
    /// [`UnixStream::connect`] takes no timeout, and waits for good on a daemon Android has frozen
    /// once enough other connections wait there.
    fn open(socket: &Path) -> io::Result<Self> {
        let deadline = Instant::now() + TIMEOUT;
        let connecting = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        connecting.connect_timeout(&SockAddr::unix(socket)?, TIMEOUT)?;
        Ok(Self {
            stream: OwnedFd::from(connecting).into(),
            deadline,
        })
    }

    fn left(&self) -> io::Result<Duration> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }
}

impl Read for Connection {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // macOS refuses this once the daemon has closed the connection. A read then never waits.
        let _ = self.stream.set_read_timeout(Some(self.left()?));
        self.stream.read(buf)
    }
}

impl Write for Connection {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.set_write_timeout(Some(self.left()?))?;
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// No daemon. It gives no answer to anything.
#[derive(Clone, Copy, Debug)]
pub struct NoDaemon;

impl ElectrumRpc for NoDaemon {
    fn answers(&self) -> bool {
        false
    }

    fn is_synchronized(&self) -> bool {
        false
    }

    fn deposit_address(&self) -> Option<MainnetAddress> {
        None
    }

    fn sign(&self, _: &[PayoutOutput<'_>]) -> Option<PayoutTransaction> {
        None
    }

    fn add_transaction(&self, _: &PayoutTransaction) -> Option<()> {
        None
    }

    fn broadcast(&self, _: &PayoutTransaction) {}

    fn confirmations(&self, _: &str) -> Confirmations {
        Confirmations::NoAnswer
    }
}
