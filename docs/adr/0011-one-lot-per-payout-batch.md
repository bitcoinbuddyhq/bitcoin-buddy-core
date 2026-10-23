# Batch one lot's self-custody payouts

One payout batch holds one lot, and a lot can have several batches. A self-custody purchase keeps the sats it opened with. About once a week, that lot's completed self-custody purchases that are not yet paid go out in one payout transaction and share its mining fee. The automatic batches stay due seven calendar days after the lot opened, at the time of day it opened, and then every seven calendar days after that, at that time of day ([ADR-0049](0049-a-payout-week-is-seven-calendar-days.md)). P2 can ask before one is due. With the plugin off, BB returns the amounts not already in a returned batch. With the plugin on, the daemon sends the amounts not already sent. An ask does not move those days. Taking a sale allocation into a payout batch is one step. Each sale allocation is in at most one payout batch. A send-now external sale on that lot joins the same payout batch ([ADR-0022](0022-p2-chooses-send-now-or-send-later.md)).

1. The fee comes out of that lot before gross profit. With the plugin off, payout acknowledgement records it, possibly days after fiat confirmation. With the plugin on, the daemon's send records the fee Electrum reports, possibly days after fiat confirmation, and acknowledgement omits the fee argument.
2. A lot open longer than seven calendar days has several batches.
3. Another lot is never in the same transaction; the custody-reserve payout stays its own transaction.
4. A fully recovered lot stays settlement pending until every payout batch it owes, and the custody-reserve payout it owes, are acknowledged. A lot with neither custodial sats nor an entered acquisition fee has no custody-reserve payout, unless it has a send-later allocation ([ADR-0022](0022-p2-chooses-send-now-or-send-later.md)). An entered fee is in that payout, including when none of it is withheld from the lot. That payout moves the entered acquisition fee with the custodial sats and any send-later allocations to the reserve address ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md)).

## Considered options

- One payout per purchase when fiat is confirmed. Each payout pays its own mining fee.
- One weekly transaction for every lot. One mining fee would then belong to more than one lot.
- One transaction for every self-custody purchase the lot will ever have, sent only when the lot is fully recovered. Completed purchases would wait out the whole lot.
