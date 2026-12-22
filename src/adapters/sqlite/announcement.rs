use std::collections::BTreeMap;

use super::{Error, SendId, Write};
use crate::domain::P1Id;

/// A copy a deactivation removed is neither sent nor failed.
#[derive(Debug, Default)]
pub(crate) struct AnnouncementResult {
    pub(crate) sent: usize,
    pub(crate) failed: Vec<String>,
}

impl Write<'_> {
    pub(crate) fn record_announcement(&mut self, copies: &[(SendId, P1Id)]) -> Result<(), Error> {
        let Some((announcement, _)) = copies.first() else {
            return Ok(());
        };
        for (send, p1) in copies {
            self.transaction.execute(
                "INSERT INTO announcement_copy (send, announcement, p1) VALUES (?1, ?2, ?3)",
                (send.0, announcement.0, p1.0),
            )?;
        }
        Ok(())
    }

    /// Removes each announcement with no copy left on the outbound queue, and returns its result.
    pub(crate) fn take_finished_announcements(&mut self) -> Result<Vec<AnnouncementResult>, Error> {
        let copies = {
            let mut copies = self.transaction.prepare_cached(
                "SELECT copy.announcement, copy.accepted, p1.nickname
                FROM announcement_copy AS copy JOIN p1 ON p1.id = copy.p1
                WHERE copy.announcement NOT IN (
                    SELECT announcement FROM announcement_copy
                    WHERE send IN (SELECT id FROM outbound)
                )
                ORDER BY copy.announcement, copy.p1",
            )?;
            let copies =
                copies.query_map((), |row| <(i64, Option<bool>, String)>::try_from(row))?;
            copies.collect::<Result<Vec<_>, _>>()?
        };
        let mut finished = BTreeMap::<i64, AnnouncementResult>::new();
        for (announcement, accepted, nickname) in copies {
            let result = finished.entry(announcement).or_default();
            match accepted {
                Some(true) => result.sent += 1,
                Some(false) => result.failed.push(nickname),
                None => {}
            }
        }
        for announcement in finished.keys() {
            self.transaction.execute(
                "DELETE FROM announcement_copy WHERE announcement = ?1",
                (announcement,),
            )?;
        }
        Ok(finished.into_values().collect())
    }
}
