# 0022 — P2 chooses send now or send later

P2 chooses send now or send later for each external sale. Send now asks for a recipient address and joins a payout batch of that lot, while send later asks for no address and joins the custody-reserve payout the lot owes ([ADR-0011](0011-one-lot-per-payout-batch.md), [ADR-0036](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)).

## Considered options

- Always pay an external sale in the weekly payout batch.
- Always pay an external sale on the custody-reserve payout.
