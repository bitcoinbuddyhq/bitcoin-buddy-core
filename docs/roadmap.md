# Roadmap

Specify first. Code last.

No tests and no implementation until every item under Specify is written. Code then follows that same order, one behavior at a time: a failing test, review, then implementation after `green`.

Vocabulary is [`CONTEXT.md`](../CONTEXT.md). Decisions are [`docs/adr/`](adr/). Behavior is [`docs/spec/`](spec/). This file is only the order.

## Specify

### 1. Vocabulary

These words are already used in the glossary and have no entries of their own. Settle them in [`CONTEXT.md`](../CONTEXT.md) before any spec that needs them:

- trade, including an open trade
- sale, and sale allocation
- purchase
- completed purchase. Custodial sats count only a completed purchase.
- cancellation. A closing lot returns to open when cancellations leave the purchase cost uncovered.
- default minimum buy
- net sats: net of what, for an inventory lot
- saleable sats: unallocated sats only, or also excluding sats assigned to open trades. Closed at loss depends on it.
- self-custody payout, and its fee
- custody-reserve payout, and its fee.
- payout broadcast, and payout acknowledgement

### 2. Inventory and payout specs

One behavior per section. Name the seam. Leave the tests unwritten.

1. P2 records an inventory lot: the net sats and one purchase cost. The lot is open.
2. P2 adds a P1 and selects that P1's custody mode.
3. P2 sets the default minimum buy.
4. P2 sets one premium for every sale.
5. A trade gets its fiat amount and its sats from spot marked up by the premium. Spot comes from the price oracle. The trade keeps that fiat and those sats from when it opens. BB does not price a trade when the oracle has no spot. Name the price-oracle seam, and the age past which a spot counts as no spot. See [ADR-0005](adr/0005-price-at-spot-plus-premium.md).
6. An open trade reserves fiat against one open lot and assigns that sale to the lot. Reserved fiat stays within the unrecovered purchase cost.
7. An oversized request is rejected. BB reports the maximum available.
8. A final sale may be below the default minimum buy. It is capped to the lot's exact remaining purchase cost.
9. The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new trades.
10. The lot returns to open when cancellations leave the purchase cost uncovered.
11. P2 confirms fiat for a sale. That gross fiat becomes recovered fiat.
12. The lot becomes settlement pending when recovered fiat equals the purchase cost, and it locks only from settlement pending. That confirmation leaves a required payout unacknowledged.
13. With the Electrum plugin off, for a self-custody purchase, BB returns a manual payout for that purchase's destination and sats and does not call Electrum. Revise [`confirm_fiat`](spec/electrum-plugin.md) for this purchase.
14. A custody-mode confirmation returns no payout and no destination. Revise [`confirm_fiat`](spec/electrum-plugin.md) for this purchase.
15. When the lot becomes settlement pending and it has custodial sats, BB returns one custody-reserve payout for those sats. A lot with no custodial sats has no custody-reserve payout.
16. P2 acknowledges every required payout broadcast, the custody-reserve payout included when the lot has one. The lot locks and cannot reopen. The custody reserve stays outside BB.
17. At lock, P2 profit sats stay in the inventory wallet and are not a later inventory lot. BB does not verify that they stay unspent.
18. At lock, referral commission sats stay in the inventory wallet. Lock does not pay the referring P1.
19. The lot closes at a loss when no saleable sats remain before the purchase cost is recovered.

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
5. Price a trade from spot marked up by the premium.
6. Reserve fiat on one lot and assign the sale.
7. Reject an oversized request.
8. Allow a final sale below the default minimum buy.
9. Move the lot to closing.
10. Return the lot to open after a cancellation.
11. Confirm fiat and count it as recovered fiat.
12. Move the lot to settlement pending when the purchase cost is recovered.
13. Return a plugin-off manual payout for a self-custody purchase.
14. Return no payout when confirming fiat for a custody-mode purchase.
15. Return the custody-reserve payout once, for a lot with custodial sats, when it is settlement pending.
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
