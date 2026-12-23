# Clock

This file owns when BB sends each clock command. What a clock command does, and when it falls due, is in the file the table names.

## Clock driver

One clock driver sends every clock command, one at a time ([ADR-0070](../adr/0070-one-clock-driver-reads-what-is-due-from-the-records.md)). It sends the ones that are due when BB starts, and after that each one when it falls due. It reads the time from the clock port, and what is due from BB's records. Every time in the specs that names no other zone is India Standard Time (UTC+05:30), which has no daylight saving. When more than one is due, it sends them in this order:

| | Clock command | File |
|---|---|---|
| 1 | Offer expiry | [offer](offer.md) |
| 2 | Sale expiry | [lot](lot.md) |
| 3 | Broadcast-again, at start and every hour | [electrum plugin](electrum-plugin.md#restart) |
| 4 | A payout batch falling due | [payouts](payouts.md) |
| 5 | Retry-due-payouts, at start and every hour | [payouts](payouts.md#restart) |
| 6 | A backup falling due | [backup](backup.md) |
| 7 | The outbound queue releasing its next send | [messaging](messaging.md) |

Retry-due-payouts, not row 4, takes a payout batch that fell due while BB was stopped.

At start, BB first answers each message the bot had read and BB had not answered when BB stopped ([messaging](messaging.md)). Then the due clock commands go before BB answers a new message. Sale expiry is the exception. The driver sends none until one minute after signal-cli's latest answer to `subscribeReceive`. So BB first answers an I've paid, a cancel, or P2's Confirm fiat that waited at Signal. An I've paid sent after the 24 hours and answered by then also holds the sale, and P2 can cancel it. After the start, a due offer expiry, broadcast-again, or payout goes before BB answers the message it has read. A sale expiry, a backup, and the outbound queue's next send go after that answer. After that minute, the bot looks for a waiting message each time before the driver starts the order, and those three go only when it found none. So an I've paid that reached BB before that look holds the sale, unless BB skips that message ([menu](menu.md)). BB answers a message that arrives after that look once the order ends.

The driver reads the time before rows 1 to 5, again before a backup, and again before the outbound queue's next send. When another clock command fell due meanwhile, it starts the order again. So, after that minute, a backup holds each sale expiry that was due before it.

A clock command records what it did to one lot in one write. When BB stops before that write, the command is still due when BB starts. When BB stops after it, the command is not due. So each is recorded once across a restart, however many times it is sent. A message, a backup, or a broadcast that had no answer when BB stopped goes again ([messaging](messaging.md), [backup](backup.md), [electrum plugin](electrum-plugin.md#restart)).

## Seams

### Command: due clock commands

BB starts or the clock port's time moves, and the clock driver sends each clock command that is due. The case sends none of them.

The clock driver lands with Code item `outbound-queue`, whose network-failure cases in [messaging](messaging.md) need it to release the outbound queue. Each case below names its Code item ([roadmap](../roadmap.md#code)).

With Code item `backup-schedule`, given the backup key, the backup holder `+910000000005`, the backup made at 1 March 14:00 and sent, and the worked lot recorded at 1 March 15:00 ([backup](backup.md)), BB stops at 1 March 15:30 and starts at 1 March 18:00. One backup is queued to `+910000000005`. Once signal-cli accepts it, BB stops and starts again at 1 March 18:30, and no backup is queued. Standing alone, BB does not stop, no message arrives, and the clock moves from 1 March 15:59 to 16:00. One backup goes to `+910000000005`. Standing alone, P2 has added `+910000000001`, and the fake fails P2's sends to that P1 on the network. That P1 sends `trade` at 1 March 15:59:30, and BB keeps its reply ([messaging](messaging.md)). The clock moves 30 seconds, and one backup goes to `+910000000005`.

With Code item `payout-batch`, given the Electrum plugin is off, a lot that was recorded on 1 March at 15:00, and one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` whose fiat P2 confirmed on 7 March at 10:00, BB stops at 8 March 14:00 and starts at 16 March 10:00. One manual payout batch of those 50,000 sats is returned. BB stops and starts again at 16 March 11:00, and no batch is returned. Standing alone, P2 confirmed that fiat on 9 March at 10:00. BB stops and starts again at 9 March 12:00, and no batch is returned. A clock at 15 March 15:00 returns that batch.

With Code item `electrum-send`, given the plugin is on, P2 records lot 1 on 1 March at 14:00 and lot 2 at 15:00. On 2 March P2 records a send-now sale of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` on lot 1 and one of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` on lot 2. BB stops before 8 March at 14:00 and starts at 15:00. The daemon is told to sign lot 2's batch first and lot 1's batch second. Payouts lists `1. Lot 2 — 50,000 sats` and `2. Lot 1 — 50,000 sats` in that order.

With Code item `expire-offer`, given the offered lot in [offer](offer.md) and no acceptance, BB stops 23 hours after the lot was offered and starts 30 hours after it. Before BB answers a message, both offers are expired, reserved fiat is 0, recovered fiat is 0, and the lot is open. The P1's `1` on that offer, which waited at Signal, says the offer has expired. No sale opens. Standing alone, BB does not stop, no message arrives, and the clock moves from 23 hours 59 minutes to 24 hours after the lot was offered. Both offers are expired, and the lot is open.

With Code item `expire-sale`, given the worked lot and the open P1 sale of 46,480, with no I've paid, BB stops 23 hours after that sale opened and starts 25 hours after it. 59 seconds after signal-cli answers `subscribeReceive`, the sale is open and reserved fiat is 46,480. One minute after that answer, the sale is expired. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. Standing alone, the P1's I've paid waited at Signal. One minute after that answer, the sale is open and reserved fiat stays 46,480.

With Code item `expire-sale`, given that sale again, the fake holds its answers to P2's sends to `+910000000000`, and P2 sends `menu`. 23 hours 59 minutes after that sale opened, that P1 sends `1`, I've paid, and BB stops. BB starts 25 hours after that sale opened. The sale is marked I've paid before any clock command is sent. One minute after signal-cli answers `subscribeReceive`, the sale is open and reserved fiat is 46,480.

With Code item `expire-sale`, given that sale again, BB does not stop, and the fake leaves each `getAttachment` unanswered. 2 seconds before the 24 hours end, P2 sends file `rate.png` in Note to Self, and that P1 sends `1`, I've paid. 2 seconds after the 24 hours end, the fake answers that `getAttachment`. The sale stays open, and reserved fiat stays 46,480.

With Code item `expire-sale`, given that sale again, BB does not stop. 2 seconds before the 24 hours end, another P1, on the P1 main menu, sends `2`, Check bitcoin price, and the price oracle answers 4 seconds later. Meanwhile, the first P1 sends `1`, I've paid. The sale stays open, and reserved fiat stays 46,480. Standing alone, P2 sends `menu` in place of that I've paid, no backup key and no backup holder are set, and a backup falls due as the 24 hours end. P2 gets the notice of the sale expiry, then the reminder that no backup was sent.

With Code item `expire-sale`, that sale's pay screen did not reach that P1 on the network, and its next try is due 1 second before the 24 hours end ([messaging](messaging.md)). The clock commands that BB runs at that time take 2 seconds. The sale expires. That P1 gets the sale-expiry message ([menu](menu.md)), and no pay screen. Standing alone, that P1 has the pay screen, no backup key and no backup holder are set, and a backup falls due at that time. P2 gets the notice of the sale expiry, then the reminder that no backup was sent.

With Code item `expire-sale`, given that sale again, a fault at the persistence port stops BB right after the write that appends its sale expiry, and BB starts again. One minute after signal-cli answers `subscribeReceive`, the lot ledger holds one sale expiry of that sale. Reserved fiat is 0. Saleable sats are 1,066,666. The outbound queue releases one message about it to that P1 and one to P2.

With Code item `expire-sale`, given the offered lot, the P1 sale of 46,480 that opened at the time the lot was offered, with no I've paid, and an external sale of 419,000 sats for 33,520 fiat, BB stops 23 hours after the lot was offered and starts 25 hours after it. At start, the offers are expired, and the lot is closing. Reserved fiat is 46,480. One minute after signal-cli answers `subscribeReceive`, reserved fiat is 0, recovered fiat is 33,520, saleable sats are 647,666, and the lot is open. BB stops and starts again, and two minutes later those figures are the same.
