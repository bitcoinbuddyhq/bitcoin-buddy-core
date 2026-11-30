use rusqlite::OptionalExtension;
use serde_json::{Value, json};

use super::{Database, Error, InboxId, Queued, SendId, Write, lot_event};
use crate::domain::lot::Time;
use crate::domain::{Message, Sender, SignalNumber};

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
        let mut queued = self
            .connection
            .prepare_cached("SELECT id, recipient, body, not_before FROM outbound ORDER BY id")?;
        let rows = queued.query_and_then((), |row| {
            let (id, recipient, body, not_before) = <(i64, String, String, i64)>::try_from(row)?;
            let recipient = recipient
                .parse()
                .expect("BB reads only the recipients it wrote");
            Ok(Queued {
                id: SendId(id),
                to: recipient,
                body,
                not_before: Time(not_before),
            })
        })?;
        rows.collect()
    }
}

impl Write<'_> {
    pub(crate) fn queue(&mut self, to: &SignalNumber, body: &str) -> Result<SendId, Error> {
        self.transaction.execute(
            "INSERT INTO outbound (recipient, body) VALUES (?1, ?2)",
            (to.as_str(), body),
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

    pub(crate) fn dequeue(&mut self, send: SendId) -> Result<(), Error> {
        self.transaction
            .execute("DELETE FROM outbound WHERE id = ?1", (send.0,))?;
        Ok(())
    }

    /// A database a BB before the outbound queue wrote keeps its one reply signal-cli had not
    /// answered in `unanswered_reply`, with the screen that reply shows already written.
    pub(crate) fn queue_the_earlier_unanswered_reply(&mut self) -> Result<(), Error> {
        let earlier = self.transaction.query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'unanswered_reply'",
            (),
            |_| Ok(()),
        );
        if earlier.optional()?.is_none() {
            return Ok(());
        }
        let reply =
            self.transaction
                .query_row("SELECT recipient, body FROM unanswered_reply", (), |row| {
                    <(String, String)>::try_from(row)
                });
        if let Some((recipient, body)) = reply.optional()? {
            let to = recipient
                .parse()
                .expect("BB reads only the replies it wrote");
            let send = self.queue(&to, &body)?;
            self.await_screen(&to, send)?;
        }
        self.transaction
            .execute_batch("DROP TABLE unanswered_reply")?;
        Ok(())
    }

    pub(crate) fn kept_until(&mut self, send: SendId, time: Time) -> Result<(), Error> {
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
