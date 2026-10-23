# Batch one lot's self-custody payouts

One payout batch holds one lot, so its on-chain fee belongs to that lot. A lot can have several, rather than one batch held until the lot is fully recovered. The batch's contents, due days, and fees are specified in [payouts](../spec/payouts.md).

## Considered options

- One payout per purchase when fiat is confirmed. Each payout pays its own on-chain fee.
- One weekly transaction for every lot. One on-chain fee would then belong to more than one lot.
- One transaction for every self-custody purchase the lot will ever have, sent only when the lot is fully recovered. Completed purchases would wait out the whole lot.
