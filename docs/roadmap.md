# Roadmap

Specify first. Code last.

No tests and no implementation until every item under Specify is written. Code then follows the Code list, one behavior at a time: a failing test, review, then implementation after `green`.

Vocabulary is [`CONTEXT.md`](../CONTEXT.md). Decisions are [`docs/adr/`](adr/). Behavior is [`docs/spec/`](spec/). Later behavior is [`future.md`](future.md). This file is only the order.

## Specify

### 1. Vocabulary

Settled in [`CONTEXT.md`](../CONTEXT.md): sale and open sale, offer, external sale, send now, send later, sale allocation, purchase and completed purchase, cancellation, default minimum buy, final sale, maximum available, oversized request, default trade amount, signal number, display name, nickname, deactivated, announcement, net sats, saleable sats ([ADR-0009](adr/0009-saleable-sats-exclude-sale-allocations.md)), self-custody payout, payout batch and its fee ([ADR-0011](adr/0011-one-payout-batch-per-lot.md)), custody-reserve payout and its fee, which moves the withheld acquisition fee with that lot's custodial sats and send-later allocations to one reserve address P2 maintains ([ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md)), payout broadcast, payout acknowledgement, closed at a loss ([ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)), offer expiry, and sale expiry ([ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md)).

### 2. Inventory and payout specs

One behavior per section. Name the seam. Leave the tests unwritten.

1. P2 records an inventory lot: the purchase cost, the acquisition price, the base price, and the fiat account. The purchase cost is the fiat P2 paid. The net sats are that fiat divided by the acquisition price, floored to a whole sat. P1 does not see them. Sales and external sales recover the purchase cost. The lot is open, or offered for 24 hours. Specified in [`inventory.md`](spec/inventory.md). See [ADR-0014](adr/0014-net-sats-depend-on-the-electrum-plugin.md) and [ADR-0016](adr/0016-purchase-cost-is-what-p2-paid.md).
2. P2 adds a P1. P2 enters the Signal number, the display name, the nickname, the base premium, the introduction, the referral share, the default trade amount, and the custody mode. The default trade amount is at least the default minimum buy and at most the maximum buy. Skipping the introduction yields a P1. Naming an existing P1 yields a P1C. Specified in [`p1.md`](spec/p1.md). See [ADR-0018](adr/0018-record-premium-and-default-trade-amount-on-add.md), [ADR-0019](adr/0019-a-p1-has-a-display-name-and-a-nickname.md), and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
3. P2 sets one P1's default trade amount. The new amount is at least the default minimum buy and at most the maximum buy. Specified in [`p1.md`](spec/p1.md).
4. P2 deactivates a P1. The record stays. Specified in [`p1.md`](spec/p1.md). See [ADR-0020](adr/0020-a-deactivated-p1-stays-recorded.md).
5. P2 lists P1s. Specified in [`p1.md`](spec/p1.md).
6. P2 announces to every P1 who is not deactivated. Specified in [`p1.md`](spec/p1.md).
7. A message from a deactivated P1 gets no reply. A Signal number that is not a P1 gets no reply. Specified in [`p1.md`](spec/p1.md).
8. P2 sets the default minimum buy. Before that, it is 1,000, and P2 cannot set it below 1,000. Every confirm, including the first, replaces it only when no open sale, no offer that was not accepted and has not expired, and no offered or open lot exists. A rise lifts a recorded default trade amount below it, except a deactivated P1. Lowering does not reduce a recorded amount. A confirm above the maximum buy does not replace the minimum. Specified in [`minimum-buy.md`](spec/minimum-buy.md). See [ADR-0018](adr/0018-record-premium-and-default-trade-amount-on-add.md) and [ADR-0044](adr/0044-the-default-minimum-buy-starts-at-1000.md).
9. A sale a P1 opens gets its fiat amount and its sats from spot marked up by that P1's premium. The premium is that P1's base premium plus the volume adjustment, and at least 1%. There is no price when the oracle has no spot. The premium amount is that price minus the base price. The sale keeps that fiat and those sats from when it opens. A fiat amount below the default minimum buy does not open a sale. Specified in [`sale.md`](spec/sale.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md) and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
10. A price below the lot's base price does not open a sale. Specified in [`sale.md`](spec/sale.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md).
11. An open sale reserves fiat against one open lot and takes its sale allocation from that lot. Reserved fiat stays within the unrecovered purchase cost. Specified in [`sale.md`](spec/sale.md).
12. P2's confirm of an offered lot sends one offer to each P1 who is not deactivated and who has no open sale. A P1 who has an open sale has that offer dropped, including one already on the outbound queue. Confirming a lot that is not offered sends none. The price is the lot's base price marked up by that P1's premium. Sending an offer reserves nothing. Specified in [`inventory.md`](spec/inventory.md) and [`offer.md`](spec/offer.md). See [ADR-0021](adr/0021-an-offer-is-priced-from-the-lot-base-price.md) and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
13. A P1 accepts an offer. That opens a sale on the offered lot for the offer's fiat and sats when that fiat fits in the purchase cost left after recovered fiat and reserved fiat, and those sats fit in the saleable sats. When accepted offers reserve the whole purchase cost, the lot is closing. When recovered fiat later equals the purchase cost, the lot is settlement pending. Specified in [`offer.md`](spec/offer.md). See [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md) and [ADR-0026](adr/0026-a-filled-offered-lot-is-closing.md).
14. An oversized request is rejected. BB reports the maximum available, which is at least the default minimum buy. Specified in [`sale.md`](spec/sale.md). See [ADR-0028](adr/0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md) and [ADR-0033](adr/0033-the-maximum-available-is-at-least-the-default-minimum-buy.md).
15. A final sale may be below the default minimum buy. It is an external sale for the lot's exact remaining purchase cost. A sale a P1 opens does not take it. Specified in [`external-sale.md`](spec/external-sale.md) and [`sale.md`](spec/sale.md). See [ADR-0032](adr/0032-a-final-sale-is-an-external-sale.md).
16. The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new sales. Specified in [`lot.md`](spec/lot.md). The sale-triggered case is shown in [`sale.md`](spec/sale.md).
17. P2 enters the acquisition fee, one total in sats, while the lot is closing, settlement pending, or closed at a loss. That fee stays on the lot if a cancellation returns the lot to offered or to open. It is withheld before referral commission and does not change net sats. Specified in [`lot.md`](spec/lot.md) and [`external-sale.md`](spec/external-sale.md). See [ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0027](adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md), and [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
18. During an offered lot's first 24 hours, a cancellation that leaves the purchase cost uncovered leaves the lot offered. The lot becomes open when those 24 hours end and recovered fiat is short of the purchase cost. After those 24 hours, that cancellation returns the lot to open. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md). See [ADR-0043](adr/0043-an-offered-lot-stays-offered-for-24-hours.md).
19. P2 confirms fiat for a sale. That gross fiat becomes recovered fiat. Specified in [`lot.md`](spec/lot.md).
20. The lot becomes settlement pending when recovered fiat equals the purchase cost, including an offered lot before the 24 hours end, and it locks only from settlement pending. Any payout the lot still owes is unacknowledged at that point. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md). See [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md).
21. P2 records an external sale as send now or send later, including on an offered lot. Send now asks for a recipient address. Send later does not. The external sale keeps the price of that fiat and those sats. Its fiat fits in the purchase cost left after recovered fiat and reserved fiat. A recording that recovers the purchase cost makes an offered lot settlement pending. Specified in [`external-sale.md`](spec/external-sale.md). See [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md), [ADR-0023](adr/0023-an-external-sale-keeps-its-price.md), [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md), and [ADR-0025](adr/0025-an-external-sale-stays-within-reserved-fiat.md).
22. About once a week, with the Electrum plugin off, BB returns one manual payout batch for each inventory lot that has completed self-custody purchases not yet paid, or a send-now external sale not yet paid, and does not call Electrum. The automatic batches stay due a week after the lot opened, and then every week after that. P2 can ask before one is due, and BB returns the amounts not already in a returned batch. An ask does not move those days. Each purchase in the batch is paid its sale allocation to its destination. Each send-now external sale is paid its sale allocation to its recipient address. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0011](adr/0011-one-payout-batch-per-lot.md) and [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md).
23. Confirming fiat for a self-custody purchase does not return a payout. Specified in [`lot.md`](spec/lot.md).
24. P2 acknowledges a payout broadcast. That records the on-chain fee. Acknowledging a payout batch does not lock an open lot. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0011](adr/0011-one-payout-batch-per-lot.md).
25. A custody-mode confirmation returns no payout and no destination. Specified in [`lot.md`](spec/lot.md).
26. Once the lot is settlement pending and every payout batch it owes is acknowledged, BB returns one custody-reserve payout when the lot has custodial sats, a send-later allocation, or a withheld acquisition fee. Those sats move together to one fresh external reserve address P2 gives. A send-now allocation is not in it. If none of those three payout sources exists, there is no custody-reserve payout. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md) and [ADR-0034](adr/0034-p2-gives-the-reserve-address-when-the-payout-is-returned.md).
27. The lot locks once P2 has acknowledged every payout batch it owes and, when the lot has one, the custody-reserve payout. The lot cannot reopen. The custody reserve stays outside BB. Specified in [`lot.md`](spec/lot.md) and [`payouts.md`](spec/payouts.md).
28. At lock, P2 profit sats stay in the inventory wallet and are not a later inventory lot. BB does not verify that they stay unspent. The withheld acquisition fee does not remain there. Specified in [`lot.md`](spec/lot.md).
29. At lock, referral commission sats stay in the inventory wallet. The referral share is the one recorded for that P1C. The lot's commissions sum to not more than its gross profit sats. Lock does not pay the referring P1. Specified in [`referral.md`](spec/referral.md). See [ADR-0031](adr/0031-scale-referral-commissions-to-gross-profit.md).
30. The lot closes at a loss when no saleable sats and no open sale remain before the purchase cost is recovered. It does not lock. It still pays what it owes from the inventory wallet, and sats spent beyond its net sats are negative P2 profit. With the Electrum plugin off, P2 enters every payout's on-chain fee, including a self-custody payout. With the plugin on, the fee is the one Electrum reports. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`offer.md`](spec/offer.md), and [`payouts.md`](spec/payouts.md). See [ADR-0009](adr/0009-saleable-sats-exclude-sale-allocations.md), [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md), and [ADR-0037](adr/0037-p2-enters-the-mining-fee-only-when-electrum-is-off.md).
31. With the Electrum plugin on, BB tells the local Electrum daemon to send each due payout and records the on-chain fee Electrum reports. An early ask sends the amounts not already sent. The automatic sends stay due a week after the lot opened, and then every week after that. An ask does not move those days. P2 is not asked for a fee. P2's acknowledgement still locks the lot. BB does not read a seed. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md). See [ADR-0037](adr/0037-p2-enters-the-mining-fee-only-when-electrum-is-off.md) and [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md).
32. A recovered lot whose custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees pays that excess from other inventory-wallet sats. The excess is negative P2 profit. An entered acquisition fee the lot cannot withhold is still in that payout, from those other sats. Referral commission sats are 0. The lot still locks. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0040](adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md).
33. An offer that was not accepted expires 24 hours after the lot was offered. The lot becomes open when the purchase cost is uncovered. A closing lot stays closing. A settlement-pending lot stays settlement pending. A lot closed at a loss stays closed at a loss. A locked lot stays locked. A later acceptance does not open a sale. Specified in [`offer.md`](spec/offer.md) and [`lot.md`](spec/lot.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md).
34. An open sale expires 24 hours after it opens. Reserved fiat and the sale allocation are released. Recovered fiat stays. The lot returns to open when the purchase cost is uncovered. An acquisition fee already entered stays. A completed purchase does not expire. P1 does not end an open sale. Specified in [`lot.md`](spec/lot.md) and [`sale.md`](spec/sale.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md).

### 3. Transport specs

- The dev-hub seam is in [`messaging.md`](spec/messaging.md). Leave it there.
- The signal-cli loopback seam is specified in [`messaging.md`](spec/messaging.md). Production connects to `tcp://127.0.0.1:7583` unless settings override that URL, and sends go through one outbound queue.
- The on-device check is a local handoff. It does not need a Cloud spec.

### 4. Menu

- P1 and P2 use the numbered menus in [`menu.md`](spec/menu.md). A row marked later answers `later` and stays on its digit. See [ADR-0038](adr/0038-numbered-signal-menus.md).

## Code

Start only after Specify is done. The P1 menu is first. P2 functions are with the P2 menu. One red commit, stop for review, then green. Where a case starts from an external sale already on the lot, that sale is seeded. Each case runs with the slice for its act. Recording an external sale is item 22.

1. P1 menu with no open sale and no offer. Wake words, the numbered rows, Back, and a P1 later row. No price, no sale, no offer, no payout, and no P2 menu.
2. Give no reply to a deactivated P1 or to a Signal number that is not a P1.
3. Price a sale a P1 opens from spot marked up by that P1's premium. The premium is the base premium plus the volume adjustment, and at least 1%. There is no price when the oracle has no spot. A fiat amount below the default minimum buy does not open a sale. A fiat amount above 50,000 does not open a sale.
4. Refuse a price below the lot's base price.
5. Reserve fiat and take the sale allocation for an open sale on one lot. A P1 who already has an open sale does not open another, on that lot or on another lot.
6. Accept an offer and open a sale on that offered lot when the fiat and the sats both fit. A P1 who already has an open sale, including on another lot, does not open another. A filled lot is closing, and a further acceptance does not open a sale.
7. Reject an oversized request.
8. Record an inventory lot.
9. Add a P1 with a Signal number, display name, nickname, base premium, introduction, referral share, default trade amount, and custody mode.
10. Set one P1's default trade amount.
11. Deactivate a P1. The record stays.
12. List P1s.
13. Announce to every P1 who is not deactivated.
14. Set the default minimum buy. Before that, it is 1,000, and P2 cannot set it below 1,000. Every confirm, including the first, replaces it only when no open sale, no offer that was not accepted and has not expired, and no offered or open lot exists. A rise lifts a recorded default trade amount below it, except a deactivated P1. Lowering does not reduce a recorded amount. A confirm above the maximum buy does not replace the minimum. A default trade amount below the minimum then set does not record. A sale a P1 opens below that minimum does not open.
15. Confirming an offered lot sends one offer to each P1 who is not deactivated and who has no open sale. A P1 who has an open sale has that offer dropped, including one already on the outbound queue. Confirming a lot that is not offered sends none.
16. Allow a final sale, an external sale, below the default minimum buy. A sale a P1 opens does not take that remainder. The external sale that left it is seeded.
17. Move the lot to closing.
18. Enter the acquisition fee.
19. During an offered lot's first 24 hours, a cancellation leaves the lot offered. After those 24 hours, a cancellation that leaves the purchase cost uncovered returns the lot to open.
20. Confirm fiat and count it as recovered fiat.
21. Move the lot to settlement pending when the purchase cost is recovered, including an offered lot.
22. Record an external sale as send now or send later, inside the purchase cost left after recovered fiat and reserved fiat.
23. Return a weekly plugin-off manual payout batch for one lot's unpaid self-custody purchases and send-now external sales. The automatic batches stay due a week after the lot opened, and then every week after that. P2 can ask before one is due. An ask does not move those days. A new amount after the ask is in the next automatic batch.
24. Return no payout when confirming fiat for a self-custody purchase.
25. Acknowledge a payout broadcast.
26. Return no payout when confirming fiat for a custody-mode purchase.
27. Once the lot is settlement pending and every payout batch it owes is acknowledged, return one custody-reserve payout when the lot has custodial sats, a send-later allocation, or a withheld acquisition fee.
28. Lock the lot once every required payout broadcast is acknowledged.
29. Leave P2 profit sats out of a later inventory lot.
30. Leave referral commission sats in the inventory wallet at lock, using the referral share recorded for that P1C. The lot's commissions sum to not more than its gross profit sats.
31. Close the lot at a loss. It does not lock. Pay what it owes from the inventory wallet, and record sats spent beyond its net sats as negative P2 profit.
32. P1 menu routes a sale and an offer: the price, purchases, Confirm, the destination, I've paid, and Accept. An offer during an open sale is dropped. It is not shown and it is not kept. The open sale's reserved fiat stays. No P2 menu.
33. With the Electrum plugin on, tell the local Electrum daemon to send the payout and record the fee it reports. P2's acknowledgement still locks the lot.
34. On a recovered lot, pay an uncovered custody-reserve payout fee from other inventory-wallet sats and record negative P2 profit. An entered acquisition fee the lot cannot withhold stays in that payout.
35. TCP dev hub.
36. signal-cli on loopback.
37. On-device check on P2's phone. Local only.
38. P2 menu. A row marked later answers `later`.
39. Expire an offer that was not accepted, 24 hours after the lot was offered. The lot becomes open when the purchase cost is uncovered. A closing lot stays closing. A settlement-pending lot stays settlement pending. A lot closed at a loss stays closed at a loss. A locked lot stays locked.
40. Expire an open sale 24 hours after it opens. Release its reserved fiat and sale allocation. A completed purchase does not expire.

## Not scheduled

The referral payout is specified in [`referral.md`](spec/referral.md). See [ADR-0030](adr/0030-pay-referral-commission-for-an-ended-calendar-quarter.md). Its code waits until the code above is green.

Leave these until the code above is green. The missing rules are not settled:

- Custody release, and a change of custody mode.
- Recovery after P2 incapacity.
- Plugin-on inventory-wallet balance (`inventory_wallet_balance`). It stays specified in [`electrum-plugin.md`](spec/electrum-plugin.md) and is not a seam until it is scheduled. It stays untested.
- Operator-managed recurring buys (the predecessor's SIP): daily prepaid and installment confirm. The base premium is one fraction per P1.
- P2 creates, updates, deletes, and reads a group. P2 adds a P1 to a group and removes that P1 from it. A P1, including a P1C, may be in more than one group. Whether a deactivated P1 stays in a group is not settled.
- P2 chooses groups to decide which P1s receive an offer, and which P1s receive an announcement. Until that is specified, an offer still goes to each P1 who is not deactivated and who has no open sale. An announcement still goes to every P1 who is not deactivated.
