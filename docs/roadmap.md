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
- default minimum buy
- payout acknowledgement

### 2. Inventory and payout specs

One behavior per section. Name the seam. Leave the tests unwritten.

1. P2 records an inventory lot: the net sats and one purchase cost. The lot is open.
2. P2 adds a P1 and selects that P1's custody mode.
3. P2 sets the default minimum buy.
4. An open trade reserves fiat against one open lot and assigns that sale to the lot. Reserved fiat stays within the unrecovered purchase cost.
5. An oversized request is rejected. BB reports the maximum available.
6. A final sale may be below the default minimum buy. It is capped to the lot's exact remaining purchase cost.
7. The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new trades.
8. The lot returns to open when cancellations leave the purchase cost uncovered.
9. P2 confirms fiat for a sale. That gross fiat becomes recovered fiat. When confirmed fiat equals the purchase cost and a required payout is still unacknowledged, the lot is settlement pending. With the Electrum plugin off, BB returns a manual payout for that purchase's destination and sats and does not call Electrum. Revise the existing [`confirm_fiat`](spec/electrum-plugin.md) seam so it is this confirmation.
10. P2 acknowledges every required payout broadcast, including the custody-reserve payout. The lot locks and cannot reopen. P2 profit sats stay in the inventory wallet and cannot fund another inventory lot. The custody reserve stays outside BB.
11. The lot closes at a loss when no saleable sats remain before the purchase cost is recovered.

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
4. Reserve fiat on one lot and assign the sale.
5. Reject an oversized request.
6. Allow a final sale below the default minimum buy.
7. Move the lot to closing.
8. Return the lot to open after a cancellation.
9. Confirm fiat, count recovered fiat, and return a plugin-off manual payout.
10. Acknowledge the payout broadcasts and lock the lot.
11. Close the lot at a loss.
12. TCP dev hub.
13. signal-cli on loopback.
14. On-device check on the operator's phone. Local only.

## Not scheduled

Leave these until the code above is green. The missing rules are not settled:

- Referral commission sats. The calculation is not settled.
- A custody-reserve payout whose fee the lot cannot cover.
- Custody release, and a change of custody mode.
- Recovery after P2 incapacity.

Plugin-on inventory-wallet balance stays out of this order.
