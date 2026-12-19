//! A lot event as the kind and fields its row keeps.

use serde_json::{Map, Value, json};

use crate::domain::fiat_account::{
    CappedAccount, FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot, Takes,
};
use crate::domain::lot::{
    CancelledBy, CustodyMode, ExternalSale, LotEvent, LotEventId, Offering, OpenedBy,
    PayoutTransaction, Recorded, SaleCustody, SaleOpened, Screenshot, Sending,
};
use crate::domain::money::{Fiat, FiatPerBitcoin, Sats};
use crate::domain::{File, MainnetAddress, P1Id};

pub(super) fn encode(event: &LotEvent) -> (&'static str, String) {
    let (kind, fields) = match event {
        LotEvent::Recorded(lot) => {
            let mut fields = json!({
                "net_sats": lot.net_sats.get(),
                "purchase_cost": lot.purchase_cost.get(),
                "acquisition_price": rate(lot.acquisition_price),
                "base_price": rate(lot.base_price),
                "fiat_accounts": encode_fiat_accounts(&lot.fiat_accounts),
                "offered": lot.offering != Offering::NotOffered,
            });
            if let Offering::Offered(screenshot) = &lot.offering {
                fields["screenshot"] = encode_file(screenshot.file());
            }
            if let Some(comment) = &lot.comment {
                fields["comment"] = json!(comment);
            }
            ("lot recorded", fields)
        }
        LotEvent::Restored => ("lot restored", json!({})),
        LotEvent::SaleOpened(sale) => {
            let mut fields = json!({
                "by": match sale.opened_by {
                    OpenedBy::P1 => "P1",
                    OpenedBy::OfferAcceptance => "offer acceptance",
                },
                "p1": sale.p1.0,
                "custody_mode": custody_mode(sale.custody.mode()),
                "fiat_account": sale.fiat_account.0,
                "fiat": sale.fiat.get(),
                "sats": sale.sats.get(),
                "price": rate(sale.price),
            });
            if let Some(destination) = sale.custody.destination() {
                fields["destination"] = json!(destination.as_str());
            }
            ("sale opened", fields)
        }
        LotEvent::IvePaid { sale } => ("I've paid", json!({ "sale": sale.0 })),
        LotEvent::Cancellation { sale, by } => {
            let by = match by {
                CancelledBy::P1 => "P1",
                CancelledBy::P2 => "P2",
            };
            ("cancellation", json!({ "sale": sale.0, "by": by }))
        }
        LotEvent::SaleExpiry { sale } => ("sale expiry", json!({ "sale": sale.0 })),
        LotEvent::FiatConfirmation { sale } => ("fiat confirmation", json!({ "sale": sale.0 })),
        LotEvent::ExternalSale(sale) => {
            let mut fields = json!({
                "fiat_account": sale.fiat_account.0,
                "fiat": sale.fiat.get(),
                "sats": sale.sats.get(),
                "send": match &sale.send {
                    Sending::Now { recipient } => json!({ "now": recipient.as_str() }),
                    Sending::Later => json!("later"),
                },
            });
            if let Some(note) = &sale.note {
                fields["note"] = json!(note);
            }
            ("external sale", fields)
        }
        LotEvent::OfferExpiry => ("offer expiry", json!({})),
        LotEvent::AcquisitionFee { sats } => ("acquisition fee", json!({ "sats": sats.get() })),
        LotEvent::ReserveAddress { address } => {
            ("reserve address", json!({ "address": address.as_str() }))
        }
        LotEvent::PayoutBatch { allocations, sent } => {
            let allocations: Vec<_> = allocations.iter().map(|id| id.0).collect();
            let sent = sent.as_ref().map(transaction);
            (
                "payout batch",
                json!({ "allocations": allocations, "sent": sent }),
            )
        }
        LotEvent::CustodyReservePayout { sent } => {
            let sent = sent.as_ref().map(transaction);
            ("custody-reserve payout", json!({ "sent": sent }))
        }
        LotEvent::PayoutAcknowledgement {
            payout,
            onchain_fee,
        } => {
            let fields = json!({ "payout": payout.0, "onchain_fee": onchain_fee.map(Sats::get) });
            ("payout acknowledgement", fields)
        }
    };
    (kind, fields.to_string())
}

fn rate(rate: FiatPerBitcoin) -> Value {
    let (fiat, sats) = rate.ratio();
    json!([fiat.get(), sats.get()])
}

fn transaction(transaction: &PayoutTransaction) -> Value {
    json!({
        "signed": transaction.signed,
        "txid": transaction.txid,
        "onchain_fee": transaction.onchain_fee.get(),
    })
}

pub(super) fn decode(kind: &str, fields: &str) -> Option<LotEvent> {
    let row: Map<String, Value> = serde_json::from_str(fields).ok()?;
    let number = |key| row.get(key)?.as_u64();
    let text = |key| Some(row.get(key)?.as_str()?.to_owned());
    let sats = |key| number(key).map(Sats::from);
    let fiat = |key| number(key).map(Fiat::from);
    let rate = |key| {
        let (fiat, sats) = serde_json::from_value::<(u64, u64)>(row.get(key)?.clone()).ok()?;
        FiatPerBitcoin::new(fiat.into(), sats.into()).ok()
    };
    let address = |key| row.get(key)?.as_str()?.parse::<MainnetAddress>().ok();
    let small = |key| u32::try_from(number(key)?).ok();
    let id = |key| small(key).map(LotEventId);
    let transaction = || match row.get("sent")? {
        Value::Null => Some(None),
        sent => signed(sent).map(Some),
    };
    Some(match kind {
        "lot recorded" => LotEvent::Recorded(Recorded {
            net_sats: sats("net_sats")?,
            purchase_cost: fiat("purchase_cost")?,
            acquisition_price: rate("acquisition_price")?,
            base_price: rate("base_price")?,
            fiat_accounts: decode_fiat_accounts(row.get("fiat_accounts")?)?,
            offering: if row.get("offered")?.as_bool()? {
                Offering::Offered(screenshot(row.get("screenshot")?)?)
            } else {
                Offering::NotOffered
            },
            comment: text("comment"),
        }),
        "lot restored" => LotEvent::Restored,
        "sale opened" => LotEvent::SaleOpened(SaleOpened {
            opened_by: match row.get("by")?.as_str()? {
                "P1" => OpenedBy::P1,
                "offer acceptance" => OpenedBy::OfferAcceptance,
                _ => return None,
            },
            p1: P1Id(small("p1")?),
            custody: match decode_custody_mode(row.get("custody_mode")?.as_str()?)? {
                CustodyMode::Custody if row.contains_key("destination") => return None,
                CustodyMode::Custody => SaleCustody::Custody,
                CustodyMode::SelfCustody => SaleCustody::SelfCustody {
                    destination: address("destination")?,
                },
            },
            fiat_account: FiatAccountId(small("fiat_account")?),
            fiat: fiat("fiat")?,
            sats: sats("sats")?,
            price: rate("price")?,
        }),
        "I've paid" => LotEvent::IvePaid { sale: id("sale")? },
        "cancellation" => LotEvent::Cancellation {
            sale: id("sale")?,
            by: match row.get("by")?.as_str()? {
                "P1" => CancelledBy::P1,
                "P2" => CancelledBy::P2,
                _ => return None,
            },
        },
        "sale expiry" => LotEvent::SaleExpiry { sale: id("sale")? },
        "fiat confirmation" => LotEvent::FiatConfirmation { sale: id("sale")? },
        "external sale" => LotEvent::ExternalSale(ExternalSale {
            fiat_account: FiatAccountId(small("fiat_account")?),
            fiat: fiat("fiat")?,
            sats: sats("sats")?,
            send: match row.get("send")? {
                Value::String(send) if send == "later" => Sending::Later,
                send => Sending::Now {
                    recipient: send.get("now")?.as_str()?.parse().ok()?,
                },
            },
            note: text("note"),
        }),
        "offer expiry" => LotEvent::OfferExpiry,
        "acquisition fee" => LotEvent::AcquisitionFee {
            sats: sats("sats")?,
        },
        "reserve address" => LotEvent::ReserveAddress {
            address: address("address")?,
        },
        "payout batch" => LotEvent::PayoutBatch {
            allocations: serde_json::from_value::<Vec<u32>>(row.get("allocations")?.clone())
                .ok()?
                .into_iter()
                .map(LotEventId)
                .collect(),
            sent: transaction()?,
        },
        "custody-reserve payout" => LotEvent::CustodyReservePayout {
            sent: transaction()?,
        },
        "payout acknowledgement" => LotEvent::PayoutAcknowledgement {
            payout: id("payout")?,
            onchain_fee: match row.get("onchain_fee")? {
                Value::Null => None,
                _ => Some(sats("onchain_fee")?),
            },
        },
        _ => return None,
    })
}

fn encode_fiat_accounts(accounts: &FiatAccounts) -> Value {
    let rows = accounts.each().map(|account| {
        let mut row = json!({ "name": account.name });
        match account.takes {
            Takes::AnyFiat => {}
            Takes::UpTo(cap) => row["cap"] = json!(cap.get()),
            Takes::Exactly(fiat) => row["slot"] = json!(fiat.get()),
        }
        row
    });
    rows.collect()
}

fn decode_fiat_accounts(rows: &Value) -> Option<FiatAccounts> {
    let rows = rows.as_array()?;
    let name = |row: &Value| Some(row.get("name")?.as_str()?.to_owned());
    let fiat = |row: &Value, key| Some(Fiat::from(row.get(key)?.as_u64()?));
    let any_has = |key| rows.iter().any(|row| row.get(key).is_some());
    match (any_has("cap"), any_has("slot")) {
        (false, false) => {
            let names = rows.iter().map(name).collect::<Option<_>>()?;
            OneOrMore::new(names).map(FiatAccounts::Uncapped)
        }
        (true, false) => {
            let capped = |row| {
                Some(CappedAccount {
                    name: name(row)?,
                    cap: fiat(row, "cap")?,
                })
            };
            let accounts = rows.iter().map(capped).collect::<Option<_>>()?;
            OneOrMore::new(accounts).map(FiatAccounts::Capped)
        }
        (false, true) => {
            let slot = |row| {
                Some(PaymentSlot {
                    name: name(row)?,
                    fiat: fiat(row, "slot")?,
                })
            };
            let slots = rows.iter().map(slot).collect::<Option<_>>()?;
            OneOrMore::new(slots).map(FiatAccounts::PaymentSlots)
        }
        (true, true) => None,
    }
}

fn screenshot(fields: &Value) -> Option<Screenshot> {
    Screenshot::try_from(&decode_file(fields)?).ok()
}

pub(crate) fn encode_file(file: &File) -> Value {
    json!({
        "id": file.id,
        "file_name": file.name,
        "content_type": file.content_type,
    })
}

pub(crate) fn decode_file(fields: &Value) -> Option<File> {
    let text = |key| Some(fields.get(key)?.as_str()?.to_owned());
    Some(File {
        id: text("id")?,
        name: text("file_name")?,
        content_type: text("content_type")?,
    })
}

fn signed(sent: &Value) -> Option<PayoutTransaction> {
    Some(PayoutTransaction {
        signed: sent.get("signed")?.as_str()?.to_owned(),
        txid: sent.get("txid")?.as_str()?.to_owned(),
        onchain_fee: sent.get("onchain_fee")?.as_u64()?.into(),
    })
}

/// The word a custody mode is stored as, apart from any screen's words, so a change of copy leaves
/// every stored row readable.
pub(super) const fn custody_mode(mode: CustodyMode) -> &'static str {
    match mode {
        CustodyMode::Custody => "custody",
        CustodyMode::SelfCustody => "self-custody",
    }
}

pub(super) fn decode_custody_mode(word: &str) -> Option<CustodyMode> {
    match word {
        "custody" => Some(CustodyMode::Custody),
        "self-custody" => Some(CustodyMode::SelfCustody),
        _ => None,
    }
}
