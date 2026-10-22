# 0022 — P2 chooses send now or send later

P2 chooses send now or send later for each external sale. Send now asks for a recipient address, and that sale allocation joins a payout batch of that lot. Send later asks for no address, and that allocation joins the custody-reserve payout the lot owes before it locks. A lot can have several payout batches, and each sale allocation is in at most one. The lot has one custody-reserve payout ([ADR-0011](0011-one-lot-per-payout-batch.md)). A send-later allocation is a reason for that custody-reserve payout. A lot closed at a loss still owes that payout ([ADR-0036](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)).

## Considered options

- Always pay an external sale in the weekly payout batch.
- Always pay an external sale on the custody-reserve payout.
