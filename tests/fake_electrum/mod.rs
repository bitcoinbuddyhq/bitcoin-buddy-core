//! A fake Electrum 4.8.1 daemon at the wire, on a Unix socket in a seeded home folder.

use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use std::{fs, process};

use bitcoin_buddy::adapters::electrum_rpc::ElectrumDaemon;
use bitcoin_buddy::domain::Transaction;
use serde_json::{Value, json};

/// The first payout transaction, and the deposit that it spends from.
pub const FIRST: &str = "0200000000010111111111111111111111111111111111111111111111111111111111111111110000000000fdffffff0280bb000000000000160014751e76e8199196d454941c45d1b3a323f1433bd650c3000000000000160014311564348890e005880a9bc834aaa5884f1b593201010100000000";
pub const FIRST_TXID: &str = "50c3a3f0ae043385c5b0e9514d4dbab67cdd01305fb489f7d48a4c28316144e4";
pub const DEPOSIT_TXID: &str = "1111111111111111111111111111111111111111111111111111111111111111";

pub const UNSIGNED: &str = "cHNidP8fixture";
pub const NOT_IN_WALLET: &str = "Transaction not in wallet.";
pub const NOT_LOADED: &str = "wallet not loaded";

/// More than the 5 seconds that BB waits for a whole answer.
const LATE: Duration = Duration::from_secs(6);

/// `user` and `fixture`, as HTTP Basic authentication.
const LOGIN: &str = "Basic dXNlcjpmaXh0dXJl";

/// What Electrum keeps in its `config`.
pub fn login() -> Value {
    json!({ "rpcuser": "user", "rpcpassword": "fixture" })
}

/// A method and its params, as BB sent them.
pub type Call = (String, Value);

pub fn call(method: &str, params: Value) -> Call {
    (method.to_owned(), params)
}

#[derive(Clone, Debug)]
pub enum Answer {
    Result(Value),
    /// The message of a JSON-RPC error.
    Error(&'static str),
    HtmlPage,
    /// The connection closes with no byte.
    Closes,
    /// A result, 6 seconds late.
    Late(Value),
    /// A result that starts at once and is whole after more than 6 seconds.
    Slow(Value),
}

/// A home folder with `.electrum/config` in it, removed when the test ends. A Unix socket's path is
/// at most 104 bytes on macOS, so it is not in the target folder.
#[derive(Debug)]
pub struct Home(PathBuf);

impl Home {
    pub fn fresh() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("bb{}-{count}", process::id());
        let home = Self(std::env::temp_dir().join(name));
        fs::create_dir_all(home.electrum()).unwrap();
        home.configures(&login());
        home
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    fn electrum(&self) -> PathBuf {
        self.0.join(".electrum")
    }

    fn socket(&self) -> PathBuf {
        self.electrum().join("daemon_rpc_socket")
    }

    pub fn config(&self) -> PathBuf {
        self.electrum().join("config")
    }

    pub fn configures(&self, config: &Value) {
        fs::write(self.config(), config.to_string()).unwrap();
    }

    /// What BB asks through.
    pub fn daemon(&self) -> ElectrumDaemon {
        ElectrumDaemon::new(self.electrum())
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug, Default)]
struct State {
    answers: HashMap<String, Answer>,
    statuses: HashMap<String, Answer>,
    calls: Vec<Call>,
    is_stopping: bool,
}

/// It takes only its login, records each call it takes, and answers each as the spec's seam says
/// until a case sets another answer. It reports 0 confirmations for a transaction once it adds it.
#[derive(Debug)]
pub struct FakeElectrum {
    pub home: Home,
    state: Arc<Mutex<State>>,
    listens: Option<JoinHandle<()>>,
}

impl FakeElectrum {
    pub fn start() -> Self {
        let mut fake = Self {
            home: Home::fresh(),
            state: Arc::default(),
            listens: None,
        };
        fake.reports(DEPOSIT_TXID, 1);
        fake.starts_again();
        fake
    }

    /// Nothing listens on the socket from now on. Its file stays, as when Electrum is killed.
    pub fn stops(&mut self) {
        if let Some(listens) = self.listens.take() {
            self.state().is_stopping = true;
            let _ = UnixStream::connect(self.home.socket());
            listens.join().unwrap();
        }
    }

    pub fn starts_again(&mut self) {
        let _ = fs::remove_file(self.home.socket());
        self.state().is_stopping = false;
        let listener = UnixListener::bind(self.home.socket()).unwrap();
        let state = Arc::clone(&self.state);
        self.listens = Some(thread::spawn(move || {
            for stream in listener.incoming() {
                if state.lock().unwrap().is_stopping {
                    return;
                }
                let _ = serve(&stream.unwrap(), &state);
            }
        }));
    }

    pub fn daemon(&self) -> ElectrumDaemon {
        self.home.daemon()
    }

    /// The answer to each call of `method` from now on.
    pub fn answers(&self, method: &str, answer: Answer) {
        self.state().answers.insert(method.to_owned(), answer);
    }

    /// Each method that a case gave an answer has its first one again.
    pub fn answers_as_at_first(&self) {
        self.state().answers.clear();
    }

    /// The answer to each `get_tx_status` of `txid` from now on.
    pub fn answers_status(&self, txid: &str, answer: Answer) {
        self.state().statuses.insert(txid.to_owned(), answer);
    }

    pub fn reports(&self, txid: &str, confirmations: u32) {
        self.state().reports(txid, confirmations);
    }

    /// Each call it has taken, in order.
    pub fn asked(&self) -> Vec<Call> {
        self.state().calls.clone()
    }

    /// What BB asks while `act` runs.
    pub fn asked_during(&self, act: impl FnOnce()) -> Vec<Call> {
        let before = self.asked().len();
        act();
        self.asked().split_off(before)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }
}

impl Drop for FakeElectrum {
    fn drop(&mut self) {
        self.stops();
    }
}

impl State {
    fn reports(&mut self, txid: &str, confirmations: u32) {
        let status = json!({ "confirmations": confirmations });
        self.statuses
            .insert(txid.to_owned(), Answer::Result(status));
    }

    fn answer(&mut self, method: &str, params: &Value) -> Answer {
        let txid = params.get("txid").and_then(Value::as_str);
        if let Some(status) = txid.and_then(|txid| self.statuses.get(txid)) {
            return status.clone();
        }
        if let Some(answer) = self.answers.get(method) {
            return answer.clone();
        }
        Answer::Result(match method {
            "version" => json!("4.8.1"),
            "is_synchronized" => json!(true),
            "getunusedaddress" => json!("bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"),
            "paytomany" => json!(UNSIGNED),
            "deserialize" => json!({
                "inputs": [{ "value_sats": 100_000 }],
                "outputs": [{ "value_sats": 48_000 }, { "value_sats": 50_000 }],
            }),
            "signtransaction" => json!(FIRST),
            "addtransaction" | "broadcast" => {
                let Some(txid) = txid_of(params) else {
                    return Answer::Error("cannot recognize transaction");
                };
                if method == "addtransaction" {
                    self.reports(&txid, 0);
                }
                json!(txid)
            }
            _ => return Answer::Error(NOT_IN_WALLET),
        })
    }
}

fn txid_of(params: &Value) -> Option<String> {
    let transaction: Transaction = params["tx"].as_str()?.parse().ok()?;
    Some(transaction.txid().to_owned())
}

fn serve(stream: &UnixStream, state: &Mutex<State>) -> io::Result<()> {
    let mut request = BufReader::new(stream);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        if request.read_line(&mut head)? == 0 {
            return Ok(());
        }
    }
    let header = |name: &str| {
        let mut lines = head.lines().filter_map(|line| line.split_once(": "));
        lines.find_map(|(of, value)| of.eq_ignore_ascii_case(name).then_some(value))
    };
    let length = header("Content-Length").and_then(|length| length.parse().ok());
    let mut body = vec![0; length.unwrap_or(0)];
    request.read_exact(&mut body)?;
    if !head.starts_with("POST / HTTP/1.1\r\n") {
        return respond(stream, "405 Method Not Allowed", "405: Method Not Allowed");
    }
    match header("Authorization") {
        Some(LOGIN) => {}
        Some(_) => return respond(stream, "403 Forbidden", "Forbidden"),
        None => return respond(stream, "401 Unauthorized", "Unauthorized"),
    }
    let request: Value = serde_json::from_slice(&body)?;
    let (Some(id), Some(method)) = (request.get("id"), request["method"].as_str()) else {
        return respond(stream, "500 Internal Server Error", "Invalid Request");
    };
    let answer = {
        let mut state = state.lock().unwrap();
        let params = request["params"].clone();
        let answer = state.answer(method, &params);
        state.calls.push((method.to_owned(), params));
        answer
    };
    let result = |result: &Value| json!({ "id": id, "jsonrpc": "2.0", "result": result });
    match answer {
        Answer::Result(value) => respond(stream, "200 OK", &result(&value).to_string()),
        Answer::Error(message) => {
            let error = json!({ "code": 1, "message": message });
            let error = json!({ "id": id, "jsonrpc": "2.0", "error": error });
            respond(stream, "200 OK", &error.to_string())
        }
        Answer::HtmlPage => respond(stream, "200 OK", "<html><body>Sign in</body></html>"),
        Answer::Closes => Ok(()),
        Answer::Late(value) => {
            thread::sleep(LATE);
            respond(stream, "200 OK", &result(&value).to_string())
        }
        Answer::Slow(value) => {
            let answer = response("200 OK", &result(&value).to_string());
            for tenth in answer.as_bytes().chunks(answer.len().div_ceil(10)) {
                (&mut &*stream).write_all(tenth)?;
                thread::sleep(LATE / 8);
            }
            Ok(())
        }
    }
}

fn response(status: &str, body: &str) -> String {
    let length = body.len();
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\n\
         Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    )
}

fn respond(mut stream: &UnixStream, status: &str, body: &str) -> io::Result<()> {
    stream.write_all(response(status, body).as_bytes())
}
