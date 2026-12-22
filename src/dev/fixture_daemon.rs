use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::domain::MainnetAddress;
use crate::domain::lot::{PayoutOutput, PayoutTransaction};
use crate::domain::money::Sats;
use crate::ports::{Confirmations, ElectrumRpc};

/// An Electrum daemon whose clones share its answers and what BB told it, so a BB that stops and
/// starts again sees them. A held answer panics in BB's call, which is BB stopping there.
#[derive(Clone, Debug)]
pub struct FixtureDaemon(Arc<Mutex<Fixture>>);

/// What BB told the daemon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// Sign a transaction that pays each address its sats.
    Sign(Vec<(MainnetAddress, Sats)>),
    /// Add the transaction with this txid to the inventory wallet's history.
    Add(String),
    /// Broadcast the transaction with this txid.
    Broadcast(String),
}

/// The daemon's answer to one sign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignAnswer {
    Signs { txid: String, onchain_fee: Sats },
    Holds,
    NoAnswer,
}

/// The daemon's answer to one add.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddAnswer {
    Adds,
    Holds,
    NoAnswer,
    Error(String),
}

/// The daemon's answer to one broadcast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BroadcastAnswer {
    Accepts,
    Holds,
    Error(String),
}

#[derive(Debug)]
struct Fixture {
    deposit_address: Option<MainnetAddress>,
    asks: u32,
    signs: VecDeque<SignAnswer>,
    signing_fee: Option<Sats>,
    signed: u32,
    adds: VecDeque<AddAnswer>,
    broadcasts: VecDeque<BroadcastAnswer>,
    confirmations: BTreeMap<String, u32>,
    told: Vec<Told>,
}

impl FixtureDaemon {
    /// A daemon that gives no answer to a sign until one is set.
    #[must_use]
    pub fn new(deposit_address: Option<MainnetAddress>) -> Self {
        Self(Arc::new(Mutex::new(Fixture {
            deposit_address,
            asks: 0,
            signs: VecDeque::new(),
            signing_fee: None,
            signed: 0,
            adds: VecDeque::new(),
            broadcasts: VecDeque::new(),
            confirmations: BTreeMap::new(),
            told: vec![],
        })))
    }

    /// What each ask from now on gives. None is no answer.
    pub fn set(&self, deposit_address: Option<MainnetAddress>) {
        self.fixture().deposit_address = deposit_address;
    }

    /// How many times BB has asked for a deposit address.
    #[must_use]
    pub fn asks(&self) -> u32 {
        self.fixture().asks
    }

    /// Each sign with no answer set from now on signs as the next txid, `000…001` first, with
    /// `onchain_fee`.
    pub fn signs_each_with(&self, onchain_fee: Sats) {
        self.fixture().signing_fee = Some(onchain_fee);
    }

    /// The answer to the next sign that has none set.
    pub fn answers_sign(&self, answer: SignAnswer) {
        self.fixture().signs.push_back(answer);
    }

    /// Drops each sign answer set that no sign has taken.
    pub fn drops_sign_answers(&self) {
        self.fixture().signs.clear();
    }

    /// The answer to the next add that has none set. An add with none set succeeds.
    pub fn answers_add(&self, answer: AddAnswer) {
        self.fixture().adds.push_back(answer);
    }

    /// The answer to the next broadcast that has none set. A broadcast with none set is accepted.
    pub fn answers_broadcast(&self, answer: BroadcastAnswer) {
        self.fixture().broadcasts.push_back(answer);
    }

    /// The confirmations the daemon reports for `txid` from now on. Before this, it reports 0.
    pub fn confirms(&self, txid: &str, confirmations: u32) {
        let mut fixture = self.fixture();
        fixture.confirmations.insert(txid.to_owned(), confirmations);
    }

    /// Each sign, add, and broadcast BB told the daemon, in order.
    #[must_use]
    pub fn told(&self) -> Vec<Told> {
        self.fixture().told.clone()
    }

    fn fixture(&self) -> MutexGuard<'_, Fixture> {
        self.0
            .lock()
            .expect("nothing panics while holding the fixture daemon")
    }
}

impl Fixture {
    fn next_sign(&mut self) -> SignAnswer {
        if let Some(answer) = self.signs.pop_front() {
            return answer;
        }
        let Some(onchain_fee) = self.signing_fee else {
            return SignAnswer::NoAnswer;
        };
        self.signed += 1;
        let txid = format!("{:064x}", self.signed);
        SignAnswer::Signs { txid, onchain_fee }
    }
}

/// A whole transaction in hex that no wallet made. It spends from one other transaction, and holds
/// `txid` where a signature goes, so each one differs. Its own txid is not `txid`.
fn signed(txid: &str) -> String {
    let spent = "11".repeat(32);
    let input = format!("{spent}000000002120{txid}ffffffff");
    let output = "000000000000000000";
    format!("0200000001{input}01{output}00000000")
}

impl ElectrumRpc for FixtureDaemon {
    fn answers(&self) -> bool {
        true
    }

    fn is_synchronized(&self) -> bool {
        true
    }

    fn deposit_address(&self) -> Option<MainnetAddress> {
        let mut fixture = self.fixture();
        fixture.asks += 1;
        fixture.deposit_address.clone()
    }

    fn sign(&self, outputs: &[PayoutOutput<'_>]) -> Option<PayoutTransaction> {
        let outputs = outputs.iter();
        let outputs = outputs.map(|output| (output.address.clone(), output.sats));
        let answer = {
            let mut fixture = self.fixture();
            fixture.told.push(Told::Sign(outputs.collect()));
            fixture.next_sign()
        };
        match answer {
            SignAnswer::Signs { txid, onchain_fee } => Some(PayoutTransaction {
                signed: signed(&txid),
                txid,
                onchain_fee,
            }),
            SignAnswer::Holds => panic!("the fixture daemon holds its answer to a sign"),
            SignAnswer::NoAnswer => None,
        }
    }

    fn add_transaction(&self, transaction: &PayoutTransaction) -> Option<()> {
        let answer = {
            let mut fixture = self.fixture();
            fixture.told.push(Told::Add(transaction.txid.clone()));
            fixture.adds.pop_front().unwrap_or(AddAnswer::Adds)
        };
        match answer {
            AddAnswer::Adds => Some(()),
            AddAnswer::Holds => panic!("the fixture daemon holds its answer to an add"),
            AddAnswer::NoAnswer | AddAnswer::Error(_) => None,
        }
    }

    fn broadcast(&self, transaction: &PayoutTransaction) {
        let answer = {
            let mut fixture = self.fixture();
            fixture.told.push(Told::Broadcast(transaction.txid.clone()));
            fixture.broadcasts.pop_front()
        };
        let holds = answer == Some(BroadcastAnswer::Holds);
        assert!(!holds, "the fixture daemon holds its answer to a broadcast");
    }

    fn confirmations(&self, txid: &str) -> Confirmations {
        let fixture = self.fixture();
        Confirmations::InWallet(fixture.confirmations.get(txid).copied().unwrap_or(0))
    }
}
