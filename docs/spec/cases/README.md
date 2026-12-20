# Seam cases

`<spec>.toml` holds the seam cases of `docs/spec/<spec>.md`. `worked-lot.toml` holds the worked lot they share.

- A root is a desk with no lot. One with `rows` is a desk whose file already holds those lot events of one lot, each as BB stores it.
- An act is one command, lot event, or act on the database file, with its inputs.
- `at` is a time after an earlier act. Without it, an act runs at the time of the act before it.
- A sale's `price` and `sats` are its lot event's inputs, and what its command returns at `spot`. Sale expiry appends one lot event per sale, and its command names none. Adding a P1 and releasing a queued send append none.
- A payout with `signed` is sent, and that is the daemon's answer. One without is returned. A custody-reserve payout's amount is its given's `custody_reserve_payout`.
- A given is the acts after a root or an earlier given, and what the read queries give there. A read it leaves out is not expected. A fee of `"none"` is not recorded, which is not zero. `reserve_address` names one of the addresses in `worked-lot.toml`.
- A block headed "Command: append a lot event" appends lot events. Every other block sends commands.
- `reach = "G"` expects G's last act to record, and G's reads. A custody-reserve payout has no command, so a block that sends commands runs the one before it.
- `refuse = "A"` with `given = "G"` expects A refused at G, and G's reads unchanged.
- `leave = "A"` with `given = "G"` expects G's reads unchanged after A.
- `unreadable = 1` with `given = "G"` expects a read query at G to fail. Its error names the lot and place 1, and holds none of that row's fields.
- `returns = "nothing"` expects no payout and no destination from the case's act.
- `electrum` expects the case's act not to call the adapter, or not to tell the daemon to send.
- `ledger_holds_only_the_givens = true` expects the case's act to append no lot event.
- A block for random sequences starts with no case. A sequence that broke one of its rules is kept there as a case.
- `item` names a later Code item than the acts need. A read whose item is later than the case's is not expected.
