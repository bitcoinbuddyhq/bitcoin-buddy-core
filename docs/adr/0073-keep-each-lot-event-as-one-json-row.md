# Keep each lot event as one JSON row

A lot event's row is never rewritten ([ADR-0059](0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)), and later Code items add lot events and fields. BB keeps a lot event as one row: its place in the order BB appended the lot events of every lot, its lot, the time it was appended, its kind, and its other fields as JSON, so a later field is a new key that older rows leave out. A sale, an external sale, or a payout is named by the place of the lot event that made it, so BB generates no id that a later lot event could repeat.

## Considered options

- A column for each field that not every lot event has. Most are empty in any one row, each later field alters a guarded table, and a payout batch's sale allocations need a second table with its own guard.
- A place in each lot's own lot ledger. Two lots' lot events then have no order but their clock readings, and the [referral payout](../future.md#5-referral-payout) needs the append order.
- Generated ids. They need a source and a rule against repeats.
