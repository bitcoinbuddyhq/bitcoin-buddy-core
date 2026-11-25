# Store each inventory lot as an append-only lot ledger

A stored lot figure can drift from what happened, and an update erases the value it replaces, so a wrong figure for the custodial sats P2 owes P1s would leave nothing to check it against. BB stores each inventory lot as an append-only lot ledger in the one SQLite file ([ADR-0003](0003-phone-stack.md)) and reads the lot's state and figures by replaying its lot events, with no figure stored. Replay ties every figure to the lot events that produce it, and a restart reads the same lot events.

## Considered options

- Lot rows with updated state and figure columns. An update overwrites history, and a crash between two updates leaves them disagreeing.
- Rows plus an audit log. The two records can disagree, and the figures are not read from the log.
- Replay plus a stored copy of the figures. The copy can drift, and a lot has few lot events, so replay is cheap.
- One desk-wide ledger for all lots. A lot's replay would depend on other lots, while the rules that need another lot already stay outside the lot.

## Consequences

SQLite triggers on the lot event table refuse an update or delete, so a statement run on a database file BB created cannot change a lot event. They also refuse an insert anywhere but after the last lot event, because `REPLACE` removes a row and fires no delete trigger. A statement that drops those triggers is outside that guarantee.
