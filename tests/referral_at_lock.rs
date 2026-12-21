//! Runs the referral seam of Code item `referral-at-lock`, and the lot cases that name it.

#[expect(dead_code, reason = "these cases send no message")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::CustodyMode;
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, LotEvent, LotEventId, LotId, Offering, OpenedBy, Recorded, SaleCustody,
    SaleOpened,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats, SignedSats};
use bitcoin_buddy::domain::{NewIntroduction, NewP1, P1Id, SignalNumber};
use case_desk::{Desk, WREN};

const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";

fn number(number: &str) -> SignalNumber {
    number.parse().unwrap()
}

fn p2_profit_sats(desk: &Desk) -> Option<i128> {
    let p2_profit_sats = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    p2_profit_sats.map(SignedSats::get)
}

/// Each P1C sale's referral commission sats, in the order the sales opened.
fn referral_commission_sats(desk: &Desk) -> Option<Vec<u128>> {
    let sales = desk.bb.referral_commission_sats(LotId(1)).unwrap();
    sales.map(|sales| sales.into_values().map(Sats::get).collect())
}

fn acknowledge_the_custody_reserve_payout(desk: &mut Desk) {
    let Some(CustodyReservePayout::Made { id, .. }) = desk.lot().custody_reserve_payout() else {
        panic!("the custody-reserve payout is returned");
    };
    let acknowledged = desk
        .bb
        .acknowledge_payout(LotId(1), id, Some(1_000.into()), desk.now);
    assert!(
        acknowledged.unwrap().is_some(),
        "the acknowledgement records"
    );
}

#[test]
fn locking_the_worked_lot_while_the_referring_p1_is_active_allocates_referral_commission_sats_of_49500()
 {
    let mut desk = Desk::at("custody_reserve_payout_returned");
    let before = desk.lot_events().len();
    let recorded = desk.records("acknowledge_custody_reserve_payout");
    let (reads, expected) = desk.reads("locked");
    assert_eq!(
        (recorded, reads, desk.lot_events().len()),
        (true, expected, before + 1)
    );
}

#[test]
fn a_later_lot_leaves_the_locked_worked_lot_s_p2_profit_sats_of_104166() {
    let mut desk = Desk::at("locked");
    let recorded = desk.records("record_later_lot");
    let (reads, expected) = desk.reads("later_lot_recorded");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn the_low_remainder_lot_locks_with_referral_commission_sats_of_0() {
    let desk = Desk::at("low_remainder_locked");
    let (reads, expected) = desk.reads("low_remainder_locked");
    assert_eq!(reads, expected);
}

#[test]
fn locking_the_worked_lot_after_the_referring_p1_is_deactivated_leaves_p2_profit_sats_of_153666() {
    let mut desk = Desk::at("custody_reserve_payout_returned");
    assert!(desk.bb.deactivate_p1(&number(WREN)).unwrap().is_some());
    assert!(desk.records("acknowledge_custody_reserve_payout"));
    assert_eq!(
        (referral_commission_sats(&desk), p2_profit_sats(&desk)),
        (Some(vec![0]), Some(153_666))
    );
}

#[test]
fn deactivating_the_referring_p1_after_the_lock_leaves_referral_commission_sats_of_49500() {
    let mut desk = Desk::at("locked");
    assert!(desk.bb.deactivate_p1(&number(WREN)).unwrap().is_some());
    assert_eq!(
        (referral_commission_sats(&desk), p2_profit_sats(&desk)),
        (Some(vec![49_500]), Some(104_166))
    );
}

#[test]
fn an_acquisition_fee_of_140000_cuts_the_worked_lot_s_referral_commission_sats_to_its_gross_profit_sats_of_43666()
 {
    let mut desk = Desk::at("both_sales_open");
    let acts = [
        "enter_other_acquisition_fee",
        "confirm_p1",
        "confirm_p1c",
        "p1_payout_batch",
        "give_reserve_address",
        "acknowledge_p1_payout_batch",
        "custody_reserve_payout",
        "acknowledge_custody_reserve_payout",
    ];
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    assert_eq!(
        (
            desk.lot().gross_profit_sats().get(),
            referral_commission_sats(&desk),
            p2_profit_sats(&desk)
        ),
        (43_666, Some(vec![43_666]), Some(0))
    );
}

/// One P1C sale's fiat, sats, and referral share.
type P1cSale = (u64, u64, &'static str);

/// Two P1C sales with referral share 50%: one has premium sats 60,000, and the other 40,000.
const TWO_P1C_SALES: [P1cSale; 2] = [(44_800, 500_000, "50%"), (35_200, 400_000, "50%")];

/// P1C sales that stand alone on one lot, at a base price of 8,000,000 per bitcoin, each P1C in
/// custody mode with a referring P1 of its own in custody mode. The lot locks when P2 acknowledges
/// its custody-reserve payout with an on-chain fee of 1,000 sats, which leaves `gross_profit_sats`.
struct P1cSales {
    desk: Desk,
    referring_p1s: Vec<SignalNumber>,
}

impl P1cSales {
    fn with_gross_profit_sats(sales: &[P1cSale], gross_profit_sats: u64) -> Self {
        let mut desk = Desk::at("desk");
        let referring = [
            ("+910000000001", "Ada", "North"),
            ("+910000000002", "Bea", "East"),
        ];
        let p1cs = [
            ("+910000000003", "Cid", "West"),
            ("+910000000004", "Dee", "South"),
        ];
        let parties = referring.into_iter().zip(p1cs).zip(sales);
        let opened: Vec<(P1Id, P1cSale)> = parties
            .map(|((referring_p1, p1c), &sale)| {
                add_p1(&mut desk, referring_p1, None);
                let introduction = NewIntroduction {
                    referring_p1: number(referring_p1.0),
                    referral_share: Some(sale.2.parse().unwrap()),
                };
                (add_p1(&mut desk, p1c, Some(introduction)), sale)
            })
            .collect();
        let purchase_cost: u64 = sales.iter().map(|(fiat, ..)| fiat).sum();
        let allocated: u64 = sales.iter().map(|(_, sats, _)| sats).sum();
        let net_sats = allocated + 1_000 + gross_profit_sats;
        let lot = Recorded {
            net_sats: net_sats.into(),
            acquisition_price: rate(purchase_cost, net_sats),
            purchase_cost: purchase_cost.into(),
            base_price: FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap(),
            fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
            offering: Offering::NotOffered,
            comment: None,
        };
        desk.bb.record_lot(lot, desk.now).unwrap().unwrap();
        let mut file = Database::open(&desk.path()).unwrap();
        let opened: Vec<LotEventId> = opened
            .into_iter()
            .map(|(p1, (fiat, sats, _))| {
                let sale = SaleOpened {
                    opened_by: OpenedBy::P1,
                    p1,
                    custody: SaleCustody::Custody,
                    fiat_account: FiatAccountId(0),
                    fiat: fiat.into(),
                    sats: sats.into(),
                    price: rate(fiat, sats),
                };
                file.append(LotId(1), desk.now, LotEvent::SaleOpened(sale))
                    .unwrap()
            })
            .collect();
        for sale in opened {
            let confirmation = LotEvent::FiatConfirmation { sale };
            file.append(LotId(1), desk.now, confirmation).unwrap();
        }
        let address = RESERVE_ADDRESS.parse().unwrap();
        let given = desk.bb.give_reserve_address(LotId(1), address, desk.now);
        assert!(given.unwrap().is_some(), "the reserve address records");
        Self {
            desk,
            referring_p1s: referring
                .map(|(signal_number, ..)| number(signal_number))
                .into(),
        }
    }

    fn locked(mut self) -> Desk {
        acknowledge_the_custody_reserve_payout(&mut self.desk);
        self.desk
    }
}

fn add_p1(
    desk: &mut Desk,
    (signal_number, display_name, nickname): (&str, &str, &str),
    introduction: Option<NewIntroduction>,
) -> P1Id {
    let p1 = NewP1 {
        signal_number: number(signal_number),
        display_name: display_name.to_owned(),
        nickname: nickname.to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    };
    desk.bb.add_p1(p1).unwrap().unwrap()
}

fn rate(fiat: u64, sats: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::new(Fiat::from(fiat), Sats::from(sats)).unwrap()
}

#[test]
fn referral_commission_sats_of_30000_and_20000_are_cut_to_24000_and_16000_by_gross_profit_sats_of_40000()
 {
    let desk = P1cSales::with_gross_profit_sats(&TWO_P1C_SALES, 40_000).locked();
    assert_eq!(
        (referral_commission_sats(&desk), p2_profit_sats(&desk)),
        (Some(vec![24_000, 16_000]), Some(0))
    );
}

#[test]
fn gross_profit_sats_of_40001_leave_referral_commission_sats_of_24000_and_16000_and_p2_profit_sats_of_1()
 {
    let desk = P1cSales::with_gross_profit_sats(&TWO_P1C_SALES, 40_001).locked();
    assert_eq!(
        (referral_commission_sats(&desk), p2_profit_sats(&desk)),
        (Some(vec![24_000, 16_000]), Some(1))
    );
}

#[test]
fn a_sale_whose_referring_p1_is_deactivated_before_the_lock_allocates_0_and_the_other_20000() {
    let mut two = P1cSales::with_gross_profit_sats(&TWO_P1C_SALES, 40_000);
    let deactivated = two.desk.bb.deactivate_p1(&two.referring_p1s[0]);
    assert!(deactivated.unwrap().is_some());
    let desk = two.locked();
    assert_eq!(
        (referral_commission_sats(&desk), p2_profit_sats(&desk)),
        (Some(vec![0, 20_000]), Some(20_000))
    );
}

#[test]
fn a_p1c_sale_of_10001_for_119059_sats_has_premium_sats_of_5953_and_allocates_4464_at_referral_share_75()
 {
    let sale = [(10_001, 119_059, "75%")];
    let desk = P1cSales::with_gross_profit_sats(&sale, 40_000).locked();
    assert_eq!(
        (referral_commission_sats(&desk), p2_profit_sats(&desk)),
        (Some(vec![4_464]), Some(35_536))
    );
}
