# Batch one lot's self-custody payouts

One payout batch holds one lot, so its mining fee belongs to that lot. Batches repeat while the lot is open rather than waiting until the lot is fully recovered. The batch's contents, due days, and fees are specified in [payouts](../spec/payouts.md).

## Considered options

- One payout per purchase when fiat is confirmed. Each payout pays its own mining fee.
- One weekly transaction for every lot. One mining fee would then belong to more than one lot.
- One transaction for every self-custody purchase the lot will ever have, sent only when the lot is fully recovered. Completed purchases would wait out the whole lot.
