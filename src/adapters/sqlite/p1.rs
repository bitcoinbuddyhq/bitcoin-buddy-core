use rusqlite::{Connection, OptionalExtension, Row};

use super::lot_event::{custody_mode, decode_custody_mode};
use super::{Database, Error, Write};
use crate::domain::money::{Fiat, Percent};
use crate::domain::{Introduction, P1, P1Id, SignalNumber};

impl Database {
    pub(crate) fn p1s(&self) -> Result<Vec<(P1Id, P1)>, Error> {
        p1s(&self.connection)
    }
}

impl Write<'_> {
    pub(crate) fn p1s(&self) -> Result<Vec<(P1Id, P1)>, Error> {
        p1s(&self.transaction)
    }

    pub(crate) fn p1_id(&self, number: &SignalNumber) -> Result<Option<P1Id>, Error> {
        let id = self.transaction.query_row(
            "SELECT id FROM p1 WHERE signal_number = ?1",
            (number.as_str(),),
            |row| row.get(0).map(P1Id),
        );
        Ok(id.optional()?)
    }

    pub(crate) fn add_p1(&mut self, p1: &P1) -> Result<P1Id, Error> {
        let introduction = p1.introduction.as_ref();
        self.transaction.execute(
            "INSERT INTO p1 (signal_number, display_name, nickname, base_premium, referring_p1,
                referral_share, default_trade_amount, custody_mode)
            VALUES (?1, ?2, ?3, ?4, (SELECT id FROM p1 WHERE signal_number = ?5), ?6, ?7, ?8)",
            (
                p1.signal_number.as_str(),
                &p1.display_name,
                &p1.nickname,
                p1.base_premium.get().to_string(),
                introduction.map(|introduction| introduction.referring_p1.as_str()),
                introduction.map(|introduction| introduction.referral_share.get().to_string()),
                p1.default_trade_amount.get().get().cast_signed(),
                custody_mode(p1.custody_mode),
            ),
        )?;
        let id = u32::try_from(self.transaction.last_insert_rowid());
        Ok(P1Id(id.expect("P1 ids count up from 1")))
    }
}

fn p1s(connection: &Connection) -> Result<Vec<(P1Id, P1)>, Error> {
    let mut p1s = connection.prepare_cached(
        "SELECT p1.id, p1.signal_number, p1.display_name, p1.nickname, p1.base_premium,
            p1.default_trade_amount, p1.custody_mode, referring.signal_number,
            p1.referral_share
        FROM p1 LEFT JOIN p1 AS referring ON referring.id = p1.referring_p1
        ORDER BY p1.id",
    )?;
    let rows = p1s.query_map((), decode)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn decode(row: &Row<'_>) -> rusqlite::Result<(P1Id, P1)> {
    let (id, signal_number, display_name, nickname, base_premium, amount, mode) =
        <(u32, String, String, String, String, i64, String)>::try_from(row)?;
    let (referring_p1, share): (Option<String>, Option<String>) = (row.get(7)?, row.get(8)?);
    let wrote = "BB reads only the P1s it wrote";
    let introduction = referring_p1.zip(share).map(|(number, share)| Introduction {
        referring_p1: number.parse().expect(wrote),
        referral_share: share
            .parse::<Percent>()
            .expect(wrote)
            .try_into()
            .expect(wrote),
    });
    let p1 = P1 {
        signal_number: signal_number.parse().expect(wrote),
        display_name,
        nickname,
        base_premium: base_premium
            .parse::<Percent>()
            .expect(wrote)
            .try_into()
            .expect(wrote),
        introduction,
        default_trade_amount: Fiat::from(amount.cast_unsigned()).try_into().expect(wrote),
        custody_mode: decode_custody_mode(&mode).expect(wrote),
    };
    Ok((P1Id(id), p1))
}
