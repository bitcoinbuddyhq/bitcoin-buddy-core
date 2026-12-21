# Architecture decisions

ADRs stay flat and sequential because decisions can cross capability boundaries. The filename carries the number; the title states the decision. Keep a superseded ADR that passes the tests in [`decisions.mdc`](../../.cursor/rules/decisions.mdc) for history, and mark its status.

## Cross-cutting

- [ADR-0001 — Keep custody with P2 outside BB](0001-keep-custody-with-p2.md)
- [ADR-0003 — Run BB on one phone](0003-phone-stack.md)
- [ADR-0072 — The bot runs as P2's own Signal account](0072-the-bot-runs-as-p2s-own-signal-account.md)
- [ADR-0079 — Publish one Termux binary that anyone can rebuild](0079-publish-a-termux-binary-anyone-can-rebuild.md)
- [ADR-0004 — Settle on-chain, not Lightning](0004-settle-on-chain.md)
- [ADR-0038 — Numbered Signal menus](0038-numbered-signal-menus.md)
- [ADR-0039 — An external wallet builds and signs every transaction](0039-an-external-wallet-builds-and-signs-every-transaction.md)
- [ADR-0057 — A slice follows the slices that create its givens](0057-a-slice-follows-the-slices-that-create-its-givens.md) — amended by [ADR-0060](0060-the-lot-ledger-seams-take-lot-events-as-input.md) and [ADR-0063](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0058 — A slice lands the screens that call it](0058-a-slice-lands-the-screens-that-call-it.md) — amended by [ADR-0060](0060-the-lot-ledger-seams-take-lot-events-as-input.md) and [ADR-0063](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0060 — The lot ledger's seams take lot events as input and land no screen](0060-the-lot-ledger-seams-take-lot-events-as-input.md) — amended by [ADR-0064](0064-seams-name-a-message-or-a-command.md)
- [ADR-0062 — Give sats, fiat, fiat-per-bitcoin rates, and percents their own types](0062-give-sats-fiat-rates-and-percents-their-own-types.md)
- [ADR-0063 — Development runs the bot against a fake signal-cli](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0064 — Seams name a message or a command](0064-seams-name-a-message-or-a-command.md) — amended by [ADR-0065](0065-send-backups-to-a-backup-holder.md)
- [ADR-0065 — Send each backup to a backup holder, encrypted to an age public key](0065-send-backups-to-a-backup-holder.md)
- [ADR-0068 — Worked figures live once, in seam case data](0068-worked-figures-live-once-in-seam-case-data.md)
- [ADR-0069 — A screen survives a restart](0069-a-screen-survives-a-restart.md)
- [ADR-0070 — One clock driver reads what is due from the records](0070-one-clock-driver-reads-what-is-due-from-the-records.md)
- [ADR-0075 — A message's screen, reply, and lot events share one write](0075-a-messages-screen-reply-and-lot-events-share-one-write.md)
- [ADR-0080 — Fetch spot inside the message's write](0080-fetch-spot-inside-the-messages-write.md)
- [ADR-0083 — One currency per desk](0083-one-currency-per-desk.md)

## Inventory and settlement

- [ADR-0002 — Lock lots at exact cost recovery](0002-lock-lots-at-exact-cost-recovery.md)
- [ADR-0011 — Batch one lot's self-custody payouts](0011-one-lot-per-payout-batch.md)
- [ADR-0066 — Record the signed payout transaction before it is broadcast](0066-record-the-signed-payout-transaction-before-it-is-broadcast.md)
- [ADR-0067 — A restored lot pays by hand](0067-a-restored-lot-pays-by-hand.md)
- [ADR-0059 — Store each inventory lot as an append-only lot ledger](0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)
- [ADR-0073 — Keep each lot event as one JSON row](0073-keep-each-lot-event-as-one-json-row.md)
- [ADR-0074 — Name a P1 in a lot event by BB's own id](0074-name-a-p1-in-a-lot-event-by-fss-own-id.md)
- [ADR-0076 — A lot keeps the net sats P2 entered](0076-a-lot-keeps-the-net-sats-p2-entered.md)
- [ADR-0077 — An offered lot keeps signal-cli's id for its screenshot](0077-an-offered-lot-keeps-signal-clis-id-for-its-screenshot.md)
- [ADR-0078 — A sale names the fiat account it pays](0078-a-sale-names-the-fiat-account-it-pays.md)
- [ADR-0081 — Check a mainnet address in the domain crate, with bech32 and sha2](0081-check-a-mainnet-address-in-the-domain-crate.md)
- [ADR-0082 — Replace a reserve address until its payout is made](0082-replace-a-reserve-address-until-its-payout-is-made.md)

## Superseded

- [ADR-0006 — Use Rust now; build payout transactions later](0006-build-payout-transactions-in-rust.md) — superseded by [ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md).

## Removed

An ADR that fails a test in `decisions.mdc` is removed. Its live rule and reason move to the file that owns the topic, its file is deleted, and no link to it stays. Git history keeps the file. Its number stays used, so a new ADR takes a number above every ADR here and every number below.

0009, 0010, 0014, 0016, 0017, 0018, 0019, 0020, 0021, 0022, 0023, 0024, 0025, 0026, 0027, 0028, 0029, 0030, 0031, 0032, 0033, 0034, 0035, 0036, 0037, 0040, 0041, 0042, 0043, 0044, 0045, 0046, 0047, 0048, 0049, 0050, 0051, 0052, 0053, 0054, 0055, 0056, 0061, 0071.
