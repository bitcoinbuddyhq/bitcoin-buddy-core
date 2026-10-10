# Batch one lot's self-custody payouts

A self-custody purchase keeps the sats it opened with. About once a week, that lot's completed self-custody purchases that are not yet paid go out in one payout transaction and share its mining fee.

1. The fee comes out of that lot before gross profit; payout acknowledgement records it, possibly days after fiat confirmation.
2. A lot open longer than a week has several batches.
3. Another lot is never in the same transaction; the custody-reserve payout stays its own transaction.
4. A fully recovered lot stays settlement pending until every batch and the custody-reserve payout are acknowledged. That payout moves the withheld acquisition fee with the custodial sats to the reserve address ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md), [ADR-0012](0012-one-reserve-address-for-the-fee-and-custodial-sats.md)).

## Considered options

- One payout per purchase when fiat is confirmed. Each payout pays its own mining fee.
- One weekly transaction for every lot. One mining fee would then belong to more than one lot.
- One transaction for every self-custody purchase the lot will ever have, sent only when the lot is fully recovered. Completed purchases would wait out the whole lot.
