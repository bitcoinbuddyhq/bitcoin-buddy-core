# Roadmap

Specify first. Code last.

No tests and no implementation until every item under Specify is written. Code then follows that same order, one behavior at a time: a failing test, review, then implementation after `green`.

Vocabulary is [`CONTEXT.md`](../CONTEXT.md). Decisions are [`docs/adr/`](adr/). Behavior is [`docs/spec/`](spec/). This file is only the order.

## Specify

### 1. Vocabulary

Settled in [`CONTEXT.md`](../CONTEXT.md): sale and open sale, sale allocation, purchase and completed purchase, cancellation, default minimum buy, net sats ([ADR-0008](adr/0008-net-sats-after-the-acquisition-fee.md)), saleable sats ([ADR-0009](adr/0009-saleable-sats-exclude-sale-allocations.md)), self-custody payout, payout batch and its fee ([ADR-0011](adr/0011-one-payout-batch-per-lot.md)), custody-reserve payout and its fee, which moves the withheld acquisition fee with that lot's custodial sats to one reserve address P2 maintains ([ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0012](adr/0012-one-reserve-address-for-the-fee-and-custodial-sats.md)), payout broadcast, and payout acknowledgement.

### 2. Inventory and payout specs

One behavior per section. Name the seam. Leave the tests unwritten.

1. P2 records an inventory lot: the net sats and one purchase cost. The lot is open.
2. P2 adds a P1 and selects that P1's custody mode.
3. P2 sets the default minimum buy.
4. P2 sets one premium for every sale.
5. A sale gets its fiat amount and its sats from spot marked up by the premium. Spot comes from the price oracle. The sale keeps that fiat and those sats from when it opens. BB does not price a sale when the oracle has no spot. Name the price-oracle seam, and the age past which a spot counts as no spot. See [ADR-0005](adr/0005-price-at-spot-plus-premium.md).
6. An open sale reserves fiat against one open lot and takes its sale allocation from that lot. Reserved fiat stays within the unrecovered purchase cost.
7. An oversized request is rejected. BB reports the maximum available.
8. A final sale may be below the default minimum buy. It is capped to the lot's exact remaining purchase cost.
9. The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new sales. P2 enters the acquisition fee, one total in sats. That fee stays on the lot if a cancellation returns the lot to open. It is withheld before referral commission and does not change net sats. See [ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md).
10. The lot returns to open when cancellations leave the purchase cost uncovered.
11. P2 confirms fiat for a sale. That gross fiat becomes recovered fiat.
12. The lot becomes settlement pending when recovered fiat equals the purchase cost, and it locks only from settlement pending. Any payout the lot still owes is unacknowledged at that point.
13. About once a week, with the Electrum plugin off, BB returns one manual payout batch for each inventory lot that has completed self-custody purchases not yet paid, and does not call Electrum. Each purchase in the batch is paid its sale allocation to its destination. Confirming fiat does not itself return that payout. Acknowledging the broadcast records the on-chain fee. Revise [`confirm_fiat`](spec/electrum-plugin.md) accordingly. See [ADR-0011](adr/0011-one-payout-batch-per-lot.md).
14. A custody-mode confirmation returns no payout and no destination. Revise [`confirm_fiat`](spec/electrum-plugin.md) for this purchase.
15. Once the lot is settlement pending and every payout batch it owes is acknowledged, BB returns one custody-reserve payout when the lot has custodial sats or a withheld acquisition fee. Those sats move together to one fresh external reserve address P2 maintains. Name the seam for that address. A lot with neither has no custody-reserve payout.
16. P2 acknowledges every required payout broadcast: each payout batch, and the custody-reserve payout when the lot has one. The lot locks and cannot reopen. The custody reserve stays outside BB.
17. At lock, P2 profit sats stay in the inventory wallet and are not a later inventory lot. BB does not verify that they stay unspent. The withheld acquisition fee does not remain there.
18. At lock, referral commission sats stay in the inventory wallet. Lock does not pay the referring P1.
19. The lot closes at a loss when no saleable sats and no open sale remain before the purchase cost is recovered.

### 3. Transport specs

Write these after the inventory specs. Still no code.

- The dev-hub seam is already in [`messaging.md`](spec/messaging.md). Leave it there.
- Name the signal-cli loopback seam in that spec. Production connects to `tcp://127.0.0.1:7583` unless settings override that URL, and sends go through one outbound queue.
- The on-device check is a local handoff. It does not need a Cloud spec.

## Code

Start only after Specify is done. Same order as the specs above. One red commit, stop for review, then green.

1. Record an inventory lot.
2. Add a P1 and select custody mode.
3. Set the default minimum buy.
4. Set the premium.
5. Price a sale from spot marked up by the premium.
6. Reserve fiat and take the sale allocation for an open sale on one lot.
7. Reject an oversized request.
8. Allow a final sale below the default minimum buy.
9. Move the lot to closing and enter the acquisition fee.
10. Return the lot to open after a cancellation.
11. Confirm fiat and count it as recovered fiat.
12. Move the lot to settlement pending when the purchase cost is recovered.
13. Return a weekly plugin-off manual payout batch for one lot's unpaid self-custody purchases.
14. Return no payout when confirming fiat for a custody-mode purchase.
15. Return the custody-reserve payout, including the withheld acquisition fee, when the lot is settlement pending.
16. Acknowledge the payout broadcasts and lock the lot.
17. Leave P2 profit sats out of a later inventory lot.
18. Leave referral commission sats in the inventory wallet at lock.
19. Close the lot at a loss.
20. TCP dev hub.
21. signal-cli on loopback.
22. On-device check on P2's phone. Local only.

## Not scheduled

Leave these until the code above is green. The missing rules are not settled:

- Referral commission sats. The calculation is not settled, and when they are paid is not settled. Lock does not pay the referring P1.
- A custody-reserve payout whose fee the lot cannot cover.
- Custody release, and a change of custody mode.
- Recovery after P2 incapacity.
- Plugin-on inventory-wallet balance. Its [`inventory_wallet_balance`](spec/electrum-plugin.md) seam stays specified but untested.
- Per-buyer premium bases, trailing-volume tiers, and broadcast-sale pricing. A sale uses one desk-wide premium on spot ([ADR-0005](adr/0005-price-at-spot-plus-premium.md)).
- In-process payout transactions. BB will build them ([ADR-0006](adr/0006-build-payout-transactions-in-rust.md)). That construction is not part of the specify or code list above.
