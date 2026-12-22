use rusqlite::OptionalExtension;
use serde_json::{Value, json};

use super::{Database, Error, InboxId, Queued, SendId, Write, lot_event};
use crate::domain::lot::Time;
use crate::domain::{File, Message, Sender, SignalNumber};

impl Database {
    pub(crate) fn store_unanswered(&mut self, message: &Message) -> Result<(), Error> {
        self.connection.execute(
            "INSERT INTO inbox (message) VALUES (?1)",
            (encode(message),),
        )?;
        Ok(())
    }

    pub(crate) fn oldest_unanswered(&self) -> Result<Option<(InboxId, Message)>, Error> {
        let oldest = self.connection.query_row(
            "SELECT id, message FROM inbox ORDER BY id LIMIT 1",
            (),
            |row| <(i64, String)>::try_from(row),
        );
        Ok(oldest
            .optional()?
            .map(|(id, message)| (InboxId(id), decode(&message))))
    }

    pub(crate) fn awaiting_screen(&self, sender: &SignalNumber) -> Result<bool, Error> {
        let awaiting = self.connection.query_row(
            "SELECT 1 FROM awaiting_screen WHERE sender = ?1",
            (sender.as_str(),),
            |_| Ok(()),
        );
        Ok(awaiting.optional()?.is_some())
    }

    pub(crate) fn outbound(&self) -> Result<Vec<Queued>, Error> {
        let mut queued = self.connection.prepare_cached(
            "SELECT id, recipient, body, file, not_before FROM outbound ORDER BY id",
        )?;
        let rows = queued.query_and_then((), |row| {
            let (id, recipient, body, file, not_before) =
                <(i64, String, String, Option<String>, i64)>::try_from(row)?;
            let recipient = recipient
                .parse()
                .expect("BB reads only the recipients it wrote");
            let wrote = "BB reads only the files it wrote";
            let file = file.map(|file| {
                let file = serde_json::from_str(&file).expect(wrote);
                lot_event::decode_file(&file).expect(wrote)
            });
            Ok(Queued {
                id: SendId(id),
                to: recipient,
                body,
                file,
                not_before: Time(not_before),
            })
        })?;
        rows.collect()
    }
}

impl Write<'_> {
    pub(crate) fn queue(
        &mut self,
        to: &SignalNumber,
        body: &str,
        file: Option<&File>,
    ) -> Result<SendId, Error> {
        let file = file.map(|file| lot_event::encode_file(file).to_string());
        self.transaction.execute(
            "INSERT INTO outbound (recipient, body, file) VALUES (?1, ?2, ?3)",
            (to.as_str(), body, file),
        )?;
        Ok(SendId(self.transaction.last_insert_rowid()))
    }

    pub(crate) fn await_screen(
        &mut self,
        sender: &SignalNumber,
        send: SendId,
    ) -> Result<(), Error> {
        self.transaction.execute(
            "INSERT INTO awaiting_screen (sender, send) VALUES (?1, ?2)
            ON CONFLICT (sender) DO UPDATE SET send = excluded.send",
            (sender.as_str(), send.0),
        )?;
        Ok(())
    }

    pub(crate) fn close_screen(&mut self, sender: &SignalNumber) -> Result<(), Error> {
        self.transaction.execute(
            "DELETE FROM outbound WHERE id = (SELECT send FROM awaiting_screen WHERE sender = ?1)",
            (sender.as_str(),),
        )?;
        self.transaction.execute(
            "DELETE FROM awaiting_screen WHERE sender = ?1",
            (sender.as_str(),),
        )?;
        self.screen(sender, None)
    }

    pub(crate) fn awaits(&self, send: SendId) -> Result<bool, Error> {
        let awaits = self.transaction.query_row(
            "SELECT 1 FROM awaiting_screen WHERE send = ?1",
            (send.0,),
            |_| Ok(()),
        );
        Ok(awaits.optional()?.is_some())
    }

    pub(crate) fn stop_awaiting(&mut self, send: SendId) -> Result<(), Error> {
        self.transaction
            .execute("DELETE FROM awaiting_screen WHERE send = ?1", (send.0,))?;
        Ok(())
    }

    pub(crate) fn answered_message(&mut self, message: InboxId) -> Result<(), Error> {
        self.transaction
            .execute("DELETE FROM inbox WHERE id = ?1", (message.0,))?;
        Ok(())
    }

    /// A send that already left the queue has no answer to record.
    pub(crate) fn dequeue_answered(&mut self, send: SendId, accepted: bool) -> Result<(), Error> {
        let dequeued = self
            .transaction
            .execute("DELETE FROM outbound WHERE id = ?1", (send.0,))?;
        if dequeued == 1 {
            self.transaction.execute(
                "UPDATE announcement_copy SET accepted = ?2 WHERE send = ?1",
                (send.0, accepted),
            )?;
        }
        Ok(())
    }

    pub(crate) fn dequeue_each_but_an_announcement(
        &mut self,
        recipient: &SignalNumber,
        body: &str,
    ) -> Result<(), Error> {
        self.transaction.execute(
            "DELETE FROM outbound
            WHERE recipient = ?1 AND body = ?2
                AND id NOT IN (SELECT send FROM announcement_copy)",
            (recipient.as_str(), body),
        )?;
        Ok(())
    }

    pub(crate) fn dequeue_all_but_a_backup(
        &mut self,
        recipient: &SignalNumber,
    ) -> Result<(), Error> {
        self.transaction.execute(
            "DELETE FROM outbound
            WHERE recipient = ?1 AND id NOT IN (SELECT send FROM backup WHERE send IS NOT NULL)",
            (recipient.as_str(),),
        )?;
        Ok(())
    }

    /// The queue does not release `send` before `time`.
    pub(crate) fn hold_until(&mut self, send: SendId, time: Time) -> Result<(), Error> {
        self.transaction.execute(
            "UPDATE outbound SET not_before = ?2 WHERE id = ?1",
            (send.0, time.0),
        )?;
        Ok(())
    }
}

fn encode(message: &Message) -> String {
    let files: Vec<_> = message.files.iter().map(lot_event::encode_file).collect();
    json!({
        "p2": matches!(message.sender, Sender::P2(_)),
        "from": message.sender.number().as_str(),
        "text": message.text,
        "files": files,
    })
    .to_string()
}

fn decode(stored: &str) -> Message {
    let wrote = "BB reads only the messages it wrote";
    let message: Value = serde_json::from_str(stored).expect(wrote);
    let number = message["from"].as_str().and_then(|from| from.parse().ok());
    let number = number.expect(wrote);
    Message {
        sender: if message["p2"] == true {
            Sender::P2(number)
        } else {
            Sender::Other(number)
        },
        text: message["text"].as_str().map(str::to_owned),
        files: message["files"]
            .as_array()
            .expect(wrote)
            .iter()
            .map(|file| lot_event::decode_file(file).expect(wrote))
            .collect(),
    }
}
