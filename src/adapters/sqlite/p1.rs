use rusqlite::{Connection, OptionalExtension, Row};

use super::currency::desk_currency;
use super::lot_event::{custody_mode, decode_custody_mode};
use super::{ActiveSender, Database, Error, Onboarding, Write};
use crate::domain::currency::Currency;
use crate::domain::lot::Time;
use crate::domain::minimum_buy::DefaultMinimumBuy;
use crate::domain::money::{Fiat, Percent};
use crate::domain::{
    BasePremium, BasePremiumRange, DefaultTradeAmount, Introduction, OnboardingStep, P1, P1Id,
    P1Setting, Sender, SignalNumber,
};

/// The columns [`decode`] reads.
const SELECT_P1: &str = "SELECT p1.id, p1.signal_number, p1.display_name, p1.nickname,
        p1.base_premium, p1.default_trade_amount, p1.custody_mode, referring.signal_number,
        p1.referral_share, p1.deactivated
    FROM p1 LEFT JOIN p1 AS referring ON referring.id = p1.referring_p1";

impl Database {
    pub(crate) fn p1s(&self) -> Result<Vec<(P1Id, P1)>, Error> {
        p1s(&self.connection)
    }

    pub(crate) fn active_sender(&self, sender: &Sender) -> Result<Option<ActiveSender>, Error> {
        active_sender(&self.connection, sender)
    }
}

impl Write<'_> {
    pub(crate) fn p1s(&self) -> Result<Vec<(P1Id, P1)>, Error> {
        p1s(&self.transaction)
    }

    /// The P1 with `number`, or none for a number that is no P1's.
    pub(crate) fn p1(&self, number: &SignalNumber) -> Result<Option<P1>, Error> {
        let currency = desk_currency(&self.transaction)?;
        let p1 = self.transaction.query_row(
            &format!("{SELECT_P1} WHERE p1.signal_number = ?1"),
            (number.as_str(),),
            |row| decode(row, currency),
        );
        Ok(p1.optional()?.map(|(_, p1)| p1))
    }

    pub(crate) fn p1_id(&self, number: &SignalNumber) -> Result<Option<P1Id>, Error> {
        let id = self.transaction.query_row(
            "SELECT id FROM p1 WHERE signal_number = ?1",
            (number.as_str(),),
            |row| row.get(0).map(P1Id),
        );
        Ok(id.optional()?)
    }

    pub(crate) fn add_p1(&mut self, p1: &P1, at: Time) -> Result<P1Id, Error> {
        let introduction = p1.introduction.as_ref();
        self.transaction.execute(
            "INSERT INTO p1 (signal_number, display_name, nickname, base_premium, referring_p1,
                referral_share, default_trade_amount, custody_mode, deactivated)
            VALUES (?1, ?2, ?3, ?4, (SELECT id FROM p1 WHERE signal_number = ?5), ?6, ?7, ?8, ?9)",
            (
                p1.signal_number.as_str(),
                &p1.display_name,
                &p1.nickname,
                p1.base_premium.get().to_hundredths(),
                introduction.map(|introduction| introduction.referring_p1.as_str()),
                introduction.map(|introduction| introduction.referral_share.get().to_hundredths()),
                p1.default_trade_amount.get().get().cast_signed(),
                custody_mode(p1.custody_mode),
                p1.deactivated,
            ),
        )?;
        let id = u32::try_from(self.transaction.last_insert_rowid());
        self.changed(at)?;
        Ok(P1Id(id.expect("P1 ids count up from 1")))
    }

    pub(crate) fn deactivate(&mut self, p1: P1Id, at: Time) -> Result<(), Error> {
        self.transaction
            .execute("UPDATE p1 SET deactivated = 1 WHERE id = ?1", (p1.0,))?;
        self.changed(at)
    }

    /// Records `setting` for `p1` as a change at `at`. False, with nothing changed, for a P1 that
    /// is deactivated or not recorded, because a deactivated P1's values do not change.
    pub(crate) fn set_p1(&mut self, p1: P1Id, setting: P1Setting, at: Time) -> Result<bool, Error> {
        let rows = match setting {
            P1Setting::DefaultTradeAmount(amount) => self.transaction.execute(
                "UPDATE p1 SET default_trade_amount = ?2 WHERE id = ?1 AND deactivated = 0",
                (p1.0, amount.get().get().cast_signed()),
            )?,
            P1Setting::BasePremium(premium) => self.transaction.execute(
                "UPDATE p1 SET base_premium = ?2 WHERE id = ?1 AND deactivated = 0",
                (p1.0, premium.get().to_hundredths()),
            )?,
        };
        let set = rows == 1;
        if set {
            self.changed(at)?;
        }
        Ok(set)
    }

    pub(crate) fn active_sender(&self, sender: &Sender) -> Result<Option<ActiveSender>, Error> {
        active_sender(&self.transaction, sender)
    }

    pub(crate) fn answered_step(
        &mut self,
        p1: P1Id,
        step: OnboardingStep,
        at: Time,
    ) -> Result<(), Error> {
        self.transaction.execute(
            "INSERT INTO onboarding (p1, answered) VALUES (?1, ?2)
            ON CONFLICT (p1) DO UPDATE SET answered = excluded.answered",
            (p1.0, step.number()),
        )?;
        self.changed(at)
    }
}

fn active_sender(connection: &Connection, sender: &Sender) -> Result<Option<ActiveSender>, Error> {
    let number = match sender {
        Sender::P2(_) => return Ok(Some(ActiveSender::P2)),
        Sender::Other(number) => number,
    };
    let row = connection.query_row(
        "SELECT p1.id, p1.display_name, p1.custody_mode, onboarding.answered
        FROM p1 LEFT JOIN onboarding ON onboarding.p1 = p1.id
        WHERE p1.signal_number = ?1 AND p1.deactivated = 0",
        (number.as_str(),),
        |row| <(u32, String, String, Option<u8>)>::try_from(row),
    );
    let Some((id, display_name, mode, answered)) = row.optional()? else {
        return Ok(None);
    };
    let wrote = "BB reads only the P1s it wrote";
    let step = match answered {
        None => Some(OnboardingStep::First),
        Some(answered) => OnboardingStep::try_from(answered).expect(wrote).next(),
    };
    Ok(Some(ActiveSender::P1(step.map(|step| Onboarding {
        p1: P1Id(id),
        display_name,
        custody_mode: decode_custody_mode(&mode).expect(wrote),
        step,
    }))))
}

fn p1s(connection: &Connection) -> Result<Vec<(P1Id, P1)>, Error> {
    let currency = desk_currency(connection)?;
    let mut p1s = connection.prepare_cached(&format!("{SELECT_P1} ORDER BY p1.id"))?;
    let rows = p1s.query_map((), |row| decode(row, currency))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// A P1 recorded on a desk whose currency is `currency`.
fn decode(row: &Row<'_>, currency: Currency) -> rusqlite::Result<(P1Id, P1)> {
    let (id, signal_number, display_name, nickname, base_premium, amount, mode) =
        <(u32, String, String, String, u32, i64, String)>::try_from(row)?;
    let (referring_p1, share): (Option<String>, Option<u32>) = (row.get(7)?, row.get(8)?);
    let wrote = "BB reads only the P1s it wrote";
    let introduction = referring_p1.zip(share).map(|(number, share)| Introduction {
        referring_p1: number.parse().expect(wrote),
        referral_share: Percent::hundredths(share).try_into().expect(wrote),
    });
    let amount = Fiat::from(amount.cast_unsigned());
    let p1 = P1 {
        signal_number: signal_number.parse().expect(wrote),
        display_name,
        nickname,
        base_premium: BasePremium::new(
            Percent::hundredths(base_premium),
            BasePremiumRange::widest(),
        )
        .expect(wrote),
        introduction,
        default_trade_amount: DefaultTradeAmount::new(amount, DefaultMinimumBuy::lowest(currency))
            .expect(wrote),
        custody_mode: decode_custody_mode(&mode).expect(wrote),
        deactivated: row.get(9)?,
    };
    Ok((P1Id(id), p1))
}
