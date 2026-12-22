use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use bitcoin_buddy::adapters::electrum_rpc::NoDaemon;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{AcceptanceOutcome, Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot, FixtureDaemon, SignAnswer};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, Lot, LotEvent, LotEventId, LotId, LotState, Offering,
    Recorded, SaleState, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{FiatPerBitcoin, Sats, SignedSats};
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{
    File, MainnetAddress, Message, NewIntroduction, NewP1, Sender, SignalNumber,
};
use bitcoin_buddy::ports::ElectrumRpc;
use toml::{Table, Value};

use crate::onboarded::add_onboarded;
use crate::sends::{answer_sends_until, answer_sends_with_recipients};
use crate::support::Folder;

pub const P2: &str = "+910000000000";
pub const WREN: &str = "+910000000011";

pub struct Desk<E = NoDaemon> {
    pub cases: Table,
    pub bb: Bb<E>,
    pub now: Time,
    daemon: Option<FixtureDaemon>,
    ran: BTreeMap<String, Time>,
    sales: BTreeMap<String, SaleRef>,
    payouts: BTreeMap<String, LotEventId>,
    lots: BTreeMap<String, LotId>,
    folder: Folder,
}

impl Desk {
    pub fn at(given: &str) -> Self {
        let folder = Folder::fresh();
        let bb = Bb::open(&database_file(&folder)).unwrap();
        let mut desk = Self::new(bb, None, folder);
        desk.reach(given);
        desk
    }

    pub fn restart(self) -> Self {
        drop(self.bb);
        Self {
            bb: Bb::open(&database_file(&self.folder)).unwrap(),
            ..self
        }
    }

    /// The same desk with the Electrum plugin on, asking `daemon`.
    pub fn with_electrum_on<D: ElectrumRpc>(self, daemon: D) -> Desk<D> {
        let mut bb = self.bb.with_electrum(daemon);
        bb.turn_on_electrum().unwrap();
        Desk {
            cases: self.cases,
            bb,
            now: self.now,
            daemon: None,
            ran: self.ran,
            sales: self.sales,
            payouts: self.payouts,
            lots: self.lots,
            folder: self.folder,
        }
    }

    pub fn with_wren_on_the_pay_screen_of(given: &str) -> Self {
        let mut desk = Self::at(given);
        desk.p2("menu");
        desk.wren("buy");
        desk
    }

    pub fn with_p2_on_wren_s_sale_of(given: &str) -> Self {
        let mut desk = Self::with_wren_on_the_pay_screen_of(given);
        desk.p2("1");
        desk.p2("1");
        desk
    }
}

impl Desk<FixtureDaemon> {
    /// The Electrum plugin on, with a fixture daemon that gives the root's deposit address and
    /// answers each sign of a payout BB sends as its act's `signed`.
    pub fn on(given: &str) -> Self {
        let folder = Folder::fresh();
        let cases = cases();
        let root = &cases["root"]["desk_plugin_on"];
        let deposit_address = text(&cases["address"][text(&root["deposit_address"])]);
        let daemon = FixtureDaemon::new(Some(deposit_address.parse().unwrap()));
        let bb = Bb::open(&database_file(&folder)).unwrap();
        let mut bb = bb.with_electrum(daemon.clone());
        bb.turn_on_electrum().unwrap();
        let mut desk = Self::new(bb, Some(daemon), folder);
        desk.reach(given);
        desk
    }

    pub fn daemon(&self) -> &FixtureDaemon {
        self.daemon.as_ref().unwrap()
    }

    /// BB starts again on the same database file with the same fixture daemon.
    pub fn restart(self) -> Self {
        let daemon = self.daemon().clone();
        drop(self.bb);
        let bb = Bb::open(&database_file(&self.folder)).unwrap();
        Self {
            bb: bb.with_electrum(daemon),
            ..self
        }
    }
}

impl<E: ElectrumRpc> Desk<E> {
    fn new(mut bb: Bb<E>, daemon: Option<FixtureDaemon>, folder: Folder) -> Self {
        bb.set_desk_currency(Currency::Rupees).unwrap();
        Self {
            cases: cases(),
            bb,
            now: Time(0),
            daemon,
            ran: BTreeMap::new(),
            sales: BTreeMap::new(),
            payouts: BTreeMap::new(),
            lots: BTreeMap::new(),
            folder,
        }
    }

    fn reach(&mut self, given: &str) {
        let Some(given) = self.cases["given"].get(given).cloned() else {
            let root = self.cases["root"]
                .get(given)
                .and_then(|root| root.get("electrum_plugin"));
            let on = root.map(|plugin| text(plugin) == "on");
            assert!(on.is_none_or(|on| on == self.daemon.is_some()), "{given}");
            return;
        };
        self.reach(text(&given["from"]));
        let acts: Vec<_> = given["acts"].as_array().unwrap().iter().map(text).collect();
        self.runs(&acts);
    }

    /// Records each of `acts` in order, with the daemon set to sign as each `signed` among them
    /// says.
    pub fn runs(&mut self, acts: &[&str]) {
        self.signs_as(acts);
        for act in acts {
            assert!(self.records(act), "{act} did not record");
        }
    }

    /// Sets the daemon to answer the next signs as each of `acts` that has `signed` says, in
    /// order. The send happens in that act, or, for a custody-reserve payout, in the act that made
    /// it due.
    pub fn signs_as(&self, acts: &[&str]) {
        let signed = acts
            .iter()
            .filter_map(|act| self.cases["act"][act].get("signed"));
        for signed in signed {
            let daemon = self
                .daemon
                .as_ref()
                .expect("a signed act runs with the plugin on");
            daemon.answers_sign(SignAnswer::Signs {
                txid: text(&signed["txid"]).to_owned(),
                onchain_fee: number(&signed["onchain_fee"]).into(),
            });
        }
    }

    pub fn records(&mut self, name: &str) -> bool {
        let act = self.cases["act"][name].clone();
        if let Some(at) = act.get("at") {
            let (after, earlier) = text(at).split_once(" after ").unwrap();
            self.now = Time(self.ran[earlier].0 + millis(after));
        }
        self.ran.insert(name.to_owned(), self.now);
        let opened = match text(&act["kind"]) {
            "record an inventory lot" => return self.records_lot(name, &act),
            "add a P1" => {
                self.add_after_the_referring_p1(text(&act["party"]));
                return true;
            }
            "release the next queued send" => {
                return !answer_sends_until(&mut self.bb, None, self.now).is_empty();
            }
            "enter the acquisition fee" => {
                let sats = number(&act["sats"]).into();
                let entered = self.bb.enter_acquisition_fee(LotId(1), sats);
                return entered.unwrap().is_some();
            }
            "record an external sale" => {
                let sale = ExternalSale {
                    fiat_account: FiatAccountId(0),
                    fiat: number(&act["fiat"]).into(),
                    sats: number(&act["sats"]).into(),
                    send: match act["send"].get("now") {
                        Some(recipient) => Sending::Now {
                            recipient: self.address(recipient),
                        },
                        None => Sending::Later,
                    },
                    note: None,
                };
                let recorded = self.bb.record_external_sale(LotId(1), sale, self.now);
                return recorded.unwrap().is_some();
            }
            "I've paid" => {
                let p1 = self.p1_of(text(&act["sale"]));
                return self.bb.mark_paid(&p1, self.now).unwrap().is_some();
            }
            "give the reserve address" => {
                let address = self.address(&act["address"]);
                let given = self.bb.give_reserve_address(LotId(1), address, self.now);
                return given.unwrap().is_some();
            }
            "offer expiry" => {
                let before = self.lot_events().len();
                self.bb.offer_expiry_due(self.now).unwrap();
                let appended = self.lot_events().split_off(before);
                return matches!(appended[..], [(.., LotEvent::OfferExpiry)]);
            }
            "sale expiry" => return self.expires_sales(&act),
            "payout batch due" => return self.returns_batch(name, &act),
            "custody-reserve payout" => {
                let lot = self.lot();
                let returned = match lot.custody_reserve_payout() {
                    Some(CustodyReservePayout::Made { id, .. }) => Some(id),
                    _ => None,
                };
                return self.keeps_payout(name, returned);
            }
            "acknowledge a payout" => {
                let payout = self.payouts[text(&act["payout"])];
                let fee = act.get("onchain_fee").map(|fee| number(fee).into());
                let acknowledged = self.bb.acknowledge_payout(LotId(1), payout, fee, self.now);
                return acknowledged.unwrap().is_some();
            }
            "cancel a sale" => return self.cancels(&act),
            "confirm fiat" => return self.confirms(text(&act["sale"])).is_some(),
            "open a sale" => {
                let (p1, destination) = self.buyer(&act);
                let request = Request::Fiat(number(&act["fiat"]).into());
                let oracle = FixedSpot::new(Some(per_bitcoin(&act["spot"])));
                let outcome = self
                    .bb
                    .open_sale(&p1, request, destination, self.now, &oracle);
                match outcome.unwrap() {
                    Some(SaleOutcome::Opened { sale, .. }) => sale,
                    _ => return false,
                }
            }
            "accept an offer" => {
                let (p1, destination) = self.buyer(&act);
                let outcome = self.bb.accept_offer(&p1, None, destination, self.now);
                match outcome.unwrap() {
                    Some(AcceptanceOutcome::Opened(sale)) => sale,
                    _ => return false,
                }
            }
            kind => panic!("{kind}"),
        };
        self.sales.insert(name.to_owned(), opened);
        true
    }

    fn expires_sales(&mut self, act: &Value) -> bool {
        let before = self.lot_events().len();
        self.bb.sale_expiry_due(self.now).unwrap();
        let appended = self.lot_events().split_off(before).into_iter();
        let named = act["sales"].as_array().unwrap().iter();
        let named = named.map(|sale| self.sale(text(sale)).sale);
        appended
            .map(|(.., event)| event)
            .eq(named.map(|sale| LotEvent::SaleExpiry { sale }))
    }

    fn records_lot(&mut self, name: &str, act: &Value) -> bool {
        let lot = self.lot_terms(act);
        let recorded = self.bb.record_lot(lot, self.now).unwrap();
        let lot = recorded.map(|recorded| recorded.lot);
        self.lots.extend(lot.map(|lot| (name.to_owned(), lot)));
        lot.is_some()
    }

    /// Before the clock makes the batch due, P2 asks for it with Pay now.
    fn returns_batch(&mut self, name: &str, act: &Value) -> bool {
        if act.get("at").is_some() {
            self.bb.payouts_due(self.now).unwrap();
        } else {
            self.bb.pay_now(LotId(1), self.now).unwrap();
        }
        let lot = self.lot();
        let returned = lot.unacknowledged_payout_batches().last();
        self.keeps_payout(name, returned.map(|(batch, _)| batch))
    }

    fn keeps_payout(&mut self, name: &str, returned: Option<LotEventId>) -> bool {
        self.payouts
            .extend(returned.map(|payout| (name.to_owned(), payout)));
        returned.is_some()
    }

    fn cancels(&mut self, act: &Value) -> bool {
        let sale = text(&act["sale"]);
        let cancelled = match text(&act["by"]) {
            "P1" => {
                let p1 = self.p1_of(sale);
                self.bb.cancel_own_sale(&p1, self.now)
            }
            "P2" => self.bb.cancel_sale(self.sale(sale), self.now),
            by => panic!("{by}"),
        };
        cancelled.unwrap().is_some()
    }

    pub fn confirms(&mut self, sale: &str) -> Option<SaleRef> {
        let sale = self.sale(sale);
        self.bb.confirm_fiat(sale, self.now).unwrap()
    }

    pub fn sale(&self, act: &str) -> SaleRef {
        self.sales[act]
    }

    fn p1_of(&self, sale: &str) -> SignalNumber {
        let p1 = text(&self.cases["act"][sale]["p1"]);
        signal_number(&self.cases["party"][p1])
    }

    fn buyer(&self, act: &Value) -> (SignalNumber, Option<MainnetAddress>) {
        let party = &self.cases["party"][text(&act["p1"])];
        let address = party.get("payout_address");
        let destination = address.map(|name| self.address(name));
        (signal_number(party), destination)
    }

    fn address(&self, name: &Value) -> MainnetAddress {
        text(&self.cases["address"][text(name)]).parse().unwrap()
    }

    fn add_after_the_referring_p1(&mut self, name: &str) {
        let party = self.cases["party"][name].clone();
        let signal_number = signal_number(&party);
        let p1s = self.bb.p1s().unwrap();
        if p1s.iter().any(|(_, p1)| p1.signal_number == signal_number) {
            return;
        }
        let introduced_by = party.get("introduced_by").map(text);
        if let Some(referring) = introduced_by {
            self.add_after_the_referring_p1(referring);
        }
        let nickname = match name {
            "p1" => "Wren",
            "p1c" => "Cid",
            _ => panic!("{name}"),
        };
        let p1 = NewP1 {
            signal_number,
            display_name: nickname.to_owned(),
            nickname: nickname.to_owned(),
            base_premium: text(&party["base_premium"]).parse().unwrap(),
            introduction: introduced_by.map(|referring| NewIntroduction {
                referring_p1: self::signal_number(&self.cases["party"][referring]),
                referral_share: Some(text(&party["referral_share"]).parse().unwrap()),
            }),
            default_trade_amount: number(&party["default_trade_amount"]).into(),
            custody_mode: text(&party["custody_mode"]).parse().unwrap(),
        };
        add_onboarded(&mut self.bb, p1);
    }

    fn lot_terms(&self, act: &Value) -> Recorded {
        let terms = &self.cases["terms"][text(&act["terms"])];
        let offered = act.get("offered").is_some();
        Recorded {
            net_sats: number(&terms["net_sats"]).into(),
            acquisition_price: per_bitcoin(&terms["acquisition_price"]),
            purchase_cost: number(&terms["purchase_cost"]).into(),
            base_price: per_bitcoin(&terms["base_price"]),
            fiat_accounts: FiatAccounts::one(text(&terms["fiat_account"])),
            offering: if offered {
                Offering::Offered(screenshot())
            } else {
                Offering::NotOffered
            },
            comment: None,
        }
    }

    pub fn lot(&self) -> Lot {
        self.bb.lots().unwrap().swap_remove(0).1
    }

    pub fn path(&self) -> PathBuf {
        database_file(&self.folder)
    }

    pub fn lot_events(&self) -> Vec<(LotEventId, Time, LotEvent)> {
        let file = Database::open(&self.path()).unwrap();
        file.lot_events(LotId(1)).unwrap()
    }

    pub fn state_of(&self, sale: &str) -> SaleState {
        self.lot().sale_state(self.sale(sale).sale).unwrap()
    }

    pub fn reads(&self, given: &str) -> (Table, Table) {
        self.reads_but(given, &[])
    }

    /// The reads of `given` other than `later`, which a later Code item gives, with what the case
    /// file expects of them. The reads of another lot are under `read_lot`.
    pub fn reads_but(&self, given: &str, later: &[&str]) -> (Table, Table) {
        let given = &self.cases["given"][given];
        let mut expected = given["read"].as_table().unwrap().clone();
        expected.retain(|read, _| !later.contains(&read));
        let lot = self.lot();
        let read = |(read, value): (&String, &Value)| {
            let now = match (read.as_str(), value.as_table()) {
                ("p2_profit_sats", _) => {
                    let p2_profit_sats = self.bb.p2_profit_sats(LotId(1)).unwrap();
                    p2_profit_sats.map_or_else(|| "none".into(), signed)
                }
                ("referral_commission_sats", _) => {
                    let sales = self.bb.referral_commission_sats(LotId(1)).unwrap();
                    let of_the_lot = |sales: BTreeMap<_, Sats>| sales.into_values().sum::<Sats>();
                    sales.map_or_else(|| "none".into(), |sales| sats(of_the_lot(sales)))
                }
                ("transactions" | "onchain_fees", Some(payouts)) => {
                    let of_payout = |act: &String| {
                        let payout = lot.payout(self.payouts[act]).unwrap();
                        let read = match read.as_str() {
                            "transactions" => payout.transaction().unwrap().txid.as_str().into(),
                            _ => payout.onchain_fee().map_or_else(|| "none".into(), sats),
                        };
                        (act.clone(), read)
                    };
                    Value::Table(payouts.keys().map(of_payout).collect())
                }
                (_, Some(sales)) => {
                    let state = |sale: &String| (sale.clone(), sale_state(self.state_of(sale)));
                    Value::Table(sales.keys().map(state).collect())
                }
                (_, None) => figure(&lot, read),
            };
            (read.clone(), now)
        };
        let mut reads: Table = expected.iter().map(read).collect();
        if let Some(other_lots) = given.get("read_lot").and_then(Value::as_table) {
            let lots = self.bb.lots().unwrap();
            let of_lot = |(act, expected): (&String, &Value)| {
                let (_, lot) = lots.iter().find(|(id, _)| *id == self.lots[act]).unwrap();
                let figures = expected.as_table().unwrap().keys();
                let figures = figures.map(|read| (read.clone(), figure(lot, read)));
                (act.clone(), Value::Table(figures.collect()))
            };
            let now = other_lots.iter().map(of_lot).collect();
            reads.insert("read_lot".to_owned(), Value::Table(now));
            expected.insert("read_lot".to_owned(), Value::Table(other_lots.clone()));
        }
        (reads, expected)
    }

    pub fn receive(&mut self, from: &str, text: &str) {
        let number = from.parse().unwrap();
        let message = Message {
            sender: if from == P2 {
                Sender::P2(number)
            } else {
                Sender::Other(number)
            },
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb
            .receive(&message, &FakeClock::new(self.now), &NoSpot)
            .unwrap();
    }

    pub fn sends(&mut self, from: &str, text: &str) -> Vec<(String, String)> {
        self.receive(from, text);
        answer_sends_with_recipients(&mut self.bb)
    }

    pub fn wren(&mut self, text: &str) -> Option<String> {
        last_to(WREN, self.sends(WREN, text))
    }

    pub fn p2(&mut self, text: &str) -> Option<String> {
        last_to(P2, self.sends(P2, text))
    }
}

fn cases() -> Table {
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/cases");
    let read = |name| fs::read_to_string(cases.join(name)).unwrap();
    (read("worked-lot.toml") + &read("lot.toml"))
        .parse()
        .unwrap()
}

fn database_file(folder: &Folder) -> PathBuf {
    folder.path().join("bitcoin-buddy.db")
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn number(value: &Value) -> u64 {
    value.as_integer().unwrap().try_into().unwrap()
}

fn per_bitcoin(value: &Value) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(number(value).into()).unwrap()
}

fn signal_number(party: &Value) -> SignalNumber {
    text(&party["signal_number"]).parse().unwrap()
}

fn millis(after: &str) -> i64 {
    let unit = after.trim_start_matches(|c: char| c.is_ascii_digit());
    let count = after.strip_suffix(unit).unwrap();
    let seconds = match unit {
        "s" => 1,
        "h" => 60 * 60,
        " days" => 24 * 60 * 60,
        _ => panic!("{after}"),
    };
    count.parse::<i64>().unwrap() * seconds * 1_000
}

fn screenshot() -> Screenshot {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Screenshot::try_from(&file).unwrap()
}

fn figure(lot: &Lot, read: &str) -> Value {
    let figure = match read {
        "lot" => {
            return match lot.state() {
                LotState::Offered => "offered".into(),
                LotState::Open => "open".into(),
                LotState::Closing => "closing".into(),
                LotState::SettlementPending => "settlement pending".into(),
                LotState::Locked => "locked".into(),
                LotState::ClosedAtLoss => "closed at a loss".into(),
            };
        }
        "acquisition_fee" => lot.acquisition_fee().unwrap().get(),
        "net_sats" => lot.net_sats().get(),
        "saleable_sats" => lot.saleable_sats().get(),
        "custodial_sats" => lot.custodial_sats().get(),
        "custody_reserve_payout" => lot.custody_reserve_payout_sats().get(),
        "purchase_cost_left" => lot.purchase_cost_left().get().into(),
        "reserved_fiat" => lot.reserved_fiat().get().into(),
        "recovered_fiat" => lot.recovered_fiat().get().into(),
        "gross_profit_sats" => return signed(lot.gross_profit_sats()),
        _ => panic!("{read}"),
    };
    i64::try_from(figure).unwrap().into()
}

fn sats(sats: Sats) -> Value {
    i64::try_from(sats.get()).unwrap().into()
}

fn signed(sats: SignedSats) -> Value {
    i64::try_from(sats.get()).unwrap().into()
}

fn sale_state(state: SaleState) -> Value {
    let state = match state {
        SaleState::Open { .. } => "open",
        SaleState::CompletedPurchase { .. } => "completed purchase",
        SaleState::Cancelled => "cancelled",
        SaleState::Expired => "expired",
    };
    state.into()
}

pub fn last_to(recipient: &str, sends: Vec<(String, String)>) -> Option<String> {
    let mut sends = sends.into_iter().rev();
    sends.find_map(|(to, body)| (to == recipient).then_some(body))
}

pub fn sent(to: &str, body: &str) -> (String, String) {
    (to.to_owned(), body.to_owned())
}
