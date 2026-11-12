# Roadmap

Specify is written. Code follows the Code list.

Vocabulary is [`GLOSSARY.md`](../GLOSSARY.md). Decisions are [`docs/adr/`](adr/). Behavior is [`docs/spec/`](spec/). Later behavior is [`future.md`](future.md). This file is only the order.

## Specify

### 1. Vocabulary

Settled in [`GLOSSARY.md`](../GLOSSARY.md).

### 2. Inventory and payout specs

One behavior per section. Name the seam.

1. P2 records an inventory lot. Specified in [`inventory.md`](spec/inventory.md). See [ADR-0014](adr/0014-net-sats-depend-on-the-electrum-plugin.md) and [ADR-0016](adr/0016-purchase-cost-is-what-p2-paid.md).
2. P2 adds a P1. Specified in [`p1.md`](spec/p1.md). See [ADR-0018](adr/0018-record-premium-and-default-trade-amount-on-add.md), [ADR-0019](adr/0019-a-p1-has-a-display-name-and-a-nickname.md), and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
3. P2 sets one P1's default trade amount. Specified in [`p1.md`](spec/p1.md).
4. P2 deactivates a P1 only when that P1 has no open sale. Specified in [`p1.md`](spec/p1.md). See [ADR-0020](adr/0020-a-deactivated-p1-stays-recorded.md) and [ADR-0048](adr/0048-p2-deactivates-a-p1-only-when-that-p1-has-no-open-sale.md).
5. P2 lists P1s. Specified in [`p1.md`](spec/p1.md).
6. P2 announces to every P1 who is not deactivated. Specified in [`p1.md`](spec/p1.md).
7. A message from a deactivated P1 gets no reply. Specified in [`p1.md`](spec/p1.md).
8. P2 sets the default minimum buy. Specified in [`minimum-buy.md`](spec/minimum-buy.md). See [ADR-0018](adr/0018-record-premium-and-default-trade-amount-on-add.md) and [ADR-0044](adr/0044-the-default-minimum-buy-starts-at-1000.md).
9. A sale a P1 opens is priced from spot marked up by that P1's premium. Specified in [`sale.md`](spec/sale.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md) and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
10. A price below the lot's base price does not open a sale. Specified in [`sale.md`](spec/sale.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md).
11. An open sale reserves fiat on the oldest open lot the amount fits. Specified in [`sale.md`](spec/sale.md). See [ADR-0045](adr/0045-a-p1-has-at-most-one-open-sale.md) and [ADR-0047](adr/0047-buy-uses-the-oldest-open-lot-the-amount-fits.md).
12. P2's confirm of an offered lot sends offers. Specified in [`inventory.md`](spec/inventory.md) and [`offer.md`](spec/offer.md). See [ADR-0021](adr/0021-an-offer-is-priced-from-the-lot-base-price.md) and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
13. A P1 accepts an offer. Specified in [`offer.md`](spec/offer.md). See [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md), [ADR-0026](adr/0026-a-filled-offered-lot-is-closing.md), and [ADR-0051](adr/0051-acceptance-compares-an-offers-stored-sats.md).
14. An oversized request is rejected. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md). See [ADR-0028](adr/0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md) and [ADR-0033](adr/0033-a-remainder-below-the-default-minimum-buy-is-not-the-maximum-available.md).
15. A final sale is an external sale below the default minimum buy. Specified in [`external-sale.md`](spec/external-sale.md) and [`sale.md`](spec/sale.md). See [ADR-0032](adr/0032-a-final-sale-is-an-external-sale.md).
16. The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. Specified in [`lot.md`](spec/lot.md). The sale-triggered case is shown in [`sale.md`](spec/sale.md).
17. P2 enters the acquisition fee while the lot is closing, settlement pending, or closed at a loss. Specified in [`lot.md`](spec/lot.md) and [`external-sale.md`](spec/external-sale.md). See [ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0027](adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md), and [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
18. During an offered lot's first 24 hours, a cancellation leaves the lot offered. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md). See [ADR-0043](adr/0043-an-offered-lot-stays-offered-for-24-hours.md).
19. P2 confirms fiat for a sale. Specified in [`lot.md`](spec/lot.md), [`offer.md`](spec/offer.md), and [`sale.md`](spec/sale.md).
20. The lot becomes settlement pending when recovered fiat equals the purchase cost. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md). See [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md).
21. P2 records an external sale as send now or send later. Specified in [`external-sale.md`](spec/external-sale.md). See [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md), [ADR-0023](adr/0023-an-external-sale-keeps-its-price.md), [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md), and [ADR-0025](adr/0025-an-external-sale-stays-within-reserved-fiat.md).
22. With the Electrum plugin off, BB returns one manual payout batch. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0011](adr/0011-one-lot-per-payout-batch.md), [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md), and [ADR-0049](adr/0049-a-payout-week-is-seven-calendar-days.md).
23. Confirming fiat for a self-custody purchase does not return a payout. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
24. P2 acknowledges a payout broadcast. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0011](adr/0011-one-lot-per-payout-batch.md).
25. A custody-mode confirmation returns no payout and no destination. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
26. BB returns one custody-reserve payout. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md) and [ADR-0034](adr/0034-p2-gives-the-reserve-address-for-the-custody-reserve-payout.md).
27. The lot locks once every payout it owes is acknowledged. Specified in [`lot.md`](spec/lot.md) and [`payouts.md`](spec/payouts.md).
28. At lock, P2 profit sats stay in the inventory wallet. Specified in [`lot.md`](spec/lot.md).
29. At lock, referral commission sats stay in the inventory wallet. Specified in [`referral.md`](spec/referral.md). See [ADR-0031](adr/0031-scale-referral-commissions-to-gross-profit.md).
30. The lot closes at a loss and pays what it owes from the inventory wallet. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`offer.md`](spec/offer.md), [`payouts.md`](spec/payouts.md), and [`sale.md`](spec/sale.md). See [ADR-0009](adr/0009-saleable-sats-exclude-sale-allocations.md), [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md), and [ADR-0037](adr/0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md).
31. With the Electrum plugin on, BB tells the local Electrum daemon to send each due payout. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), and [`lot.md`](spec/lot.md). See [ADR-0037](adr/0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md) and [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md).
32. A recovered lot pays an uncovered custody-reserve payout fee from other inventory-wallet sats. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0040](adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md).
33. An offer that was not accepted expires 24 hours after the lot was offered. Specified in [`offer.md`](spec/offer.md) and [`lot.md`](spec/lot.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md).
34. An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Specified in [`lot.md`](spec/lot.md) and [`sale.md`](spec/sale.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md) and [ADR-0054](adr/0054-ive-paid-holds-the-open-sale-until-p2-responds.md).

### 3. Transport specs

- The dev-hub seam is in [`messaging.md`](spec/messaging.md). Leave it there.
- The signal-cli loopback seam is specified in [`messaging.md`](spec/messaging.md).
- The on-device check is a local handoff. It does not need a Cloud spec.

### 4. Menu

- P1 and P2 use the numbered menus in [`menu.md`](spec/menu.md). See [ADR-0038](adr/0038-numbered-signal-menus.md), [ADR-0052](adr/0052-status-sums-purchase-cost-left-across-open-lots.md), and [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md).

## Code

The P1 menu is first. The TCP dev hub follows it ([ADR-0056](adr/0056-the-dev-hub-follows-the-p1-menu.md)). P2 functions are with the P2 menu. Where a case starts from an external sale already on the lot, that sale is seeded. Each case runs with the slice for its act. Recording an external sale is item 23.

1. P1 menu with no open sale and no offer. Specified in [`menu.md`](spec/menu.md).
2. TCP dev hub. Specified in [`messaging.md`](spec/messaging.md).
3. Give no reply to a deactivated P1 or to a Signal number that is not a P1. Specified in [`p1.md`](spec/p1.md).
4. Price a sale a P1 opens. Specified in [`sale.md`](spec/sale.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md) and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
5. Refuse a price below the lot's base price. Specified in [`sale.md`](spec/sale.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md).
6. Reserve fiat and take the sale allocation for an open sale. Specified in [`sale.md`](spec/sale.md). See [ADR-0045](adr/0045-a-p1-has-at-most-one-open-sale.md) and [ADR-0047](adr/0047-buy-uses-the-oldest-open-lot-the-amount-fits.md).
7. Accept an offer. Specified in [`offer.md`](spec/offer.md). See [ADR-0026](adr/0026-a-filled-offered-lot-is-closing.md) and [ADR-0051](adr/0051-acceptance-compares-an-offers-stored-sats.md).
8. Reject an oversized request. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md). See [ADR-0028](adr/0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md) and [ADR-0033](adr/0033-a-remainder-below-the-default-minimum-buy-is-not-the-maximum-available.md).
9. Record an inventory lot. Specified in [`inventory.md`](spec/inventory.md).
10. Add a P1. Specified in [`p1.md`](spec/p1.md). See [ADR-0018](adr/0018-record-premium-and-default-trade-amount-on-add.md) and [ADR-0019](adr/0019-a-p1-has-a-display-name-and-a-nickname.md).
11. Set one P1's default trade amount. Specified in [`p1.md`](spec/p1.md).
12. Deactivate a P1 only when that P1 has no open sale. Specified in [`p1.md`](spec/p1.md). See [ADR-0048](adr/0048-p2-deactivates-a-p1-only-when-that-p1-has-no-open-sale.md).
13. List P1s. Specified in [`p1.md`](spec/p1.md).
14. Announce to every P1 who is not deactivated. Specified in [`p1.md`](spec/p1.md).
15. Set the default minimum buy. Specified in [`minimum-buy.md`](spec/minimum-buy.md), [`p1.md`](spec/p1.md), and [`sale.md`](spec/sale.md). See [ADR-0044](adr/0044-the-default-minimum-buy-starts-at-1000.md).
16. Confirming an offered lot sends offers. Specified in [`offer.md`](spec/offer.md). See [ADR-0021](adr/0021-an-offer-is-priced-from-the-lot-base-price.md).
17. Allow a final sale below the default minimum buy. Specified in [`external-sale.md`](spec/external-sale.md) and [`sale.md`](spec/sale.md). See [ADR-0032](adr/0032-a-final-sale-is-an-external-sale.md).
18. Move the lot to closing. Specified in [`lot.md`](spec/lot.md) and [`sale.md`](spec/sale.md).
19. Enter the acquisition fee. Specified in [`lot.md`](spec/lot.md) and [`external-sale.md`](spec/external-sale.md). See [ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0027](adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md), and [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
20. During an offered lot's first 24 hours, a cancellation leaves the lot offered. Specified in [`offer.md`](spec/offer.md) and [`lot.md`](spec/lot.md). See [ADR-0043](adr/0043-an-offered-lot-stays-offered-for-24-hours.md).
21. Confirm fiat. Specified in [`lot.md`](spec/lot.md), [`offer.md`](spec/offer.md), and [`sale.md`](spec/sale.md).
22. Move the lot to settlement pending when the purchase cost is recovered. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md). See [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md).
23. Record an external sale as send now or send later. Specified in [`external-sale.md`](spec/external-sale.md). See [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md).
24. Return a weekly plugin-off manual payout batch. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0049](adr/0049-a-payout-week-is-seven-calendar-days.md).
25. Return no payout when confirming fiat for a self-custody purchase. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
26. Acknowledge a payout broadcast. Specified in [`payouts.md`](spec/payouts.md).
27. Return no payout and no destination when confirming fiat for a custody-mode purchase. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
28. Return one custody-reserve payout. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0034](adr/0034-p2-gives-the-reserve-address-for-the-custody-reserve-payout.md).
29. Lock the lot once every required payout broadcast is acknowledged. Specified in [`lot.md`](spec/lot.md), [`payouts.md`](spec/payouts.md), [`external-sale.md`](spec/external-sale.md), and [`sale.md`](spec/sale.md).
30. Leave P2 profit sats out of a later inventory lot. Specified in [`lot.md`](spec/lot.md).
31. Leave referral commission sats in the inventory wallet at lock. Specified in [`referral.md`](spec/referral.md) and [`lot.md`](spec/lot.md). See [ADR-0031](adr/0031-scale-referral-commissions-to-gross-profit.md).
32. Close the lot at a loss. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`offer.md`](spec/offer.md), [`payouts.md`](spec/payouts.md), and [`sale.md`](spec/sale.md). See [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
33. P1 menu routes a sale and an offer. The P1 can cancel the open sale before I've paid. Specified in [`menu.md`](spec/menu.md) and [`lot.md`](spec/lot.md). See [ADR-0055](adr/0055-a-p1-can-cancel-before-ive-paid.md).
34. With the Electrum plugin on, send the payout through the local Electrum daemon. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), and [`lot.md`](spec/lot.md). See [ADR-0037](adr/0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md) and [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md).
35. On a recovered lot, pay an uncovered custody-reserve payout fee from other inventory-wallet sats. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0040](adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md).
36. signal-cli on loopback. Specified in [`messaging.md`](spec/messaging.md).
37. On-device check on P2's phone. Local only.
38. P2 menu. Specified in [`menu.md`](spec/menu.md). See [ADR-0038](adr/0038-numbered-signal-menus.md), [ADR-0052](adr/0052-status-sums-purchase-cost-left-across-open-lots.md), and [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md).
39. Expire an offer that was not accepted. Specified in [`offer.md`](spec/offer.md) and [`lot.md`](spec/lot.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md).
40. Expire an open sale when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Specified in [`lot.md`](spec/lot.md) and [`sale.md`](spec/sale.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md) and [ADR-0054](adr/0054-ive-paid-holds-the-open-sale-until-p2-responds.md).

## Not scheduled

The referral payout is specified in [`referral.md`](spec/referral.md). See [ADR-0030](adr/0030-pay-referral-commission-for-an-ended-calendar-quarter.md). Its code waits until the code list above is done.

Leave these until the code list above is done. The missing rules are not settled:

- Custody release, and a change of custody mode.
- Recovery after P2 incapacity.
- Plugin-on inventory-wallet balance (`inventory_wallet_balance`). It stays specified in [`electrum-plugin.md`](spec/electrum-plugin.md) and is not a seam until it is scheduled. It stays untested.
- P2-managed recurring buys (the predecessor's SIP): daily prepaid and installment confirm. The base premium is one fraction per P1. FAQ explains that P2 configures one when a P1 asks. The P1 menu does not configure it.
- P2 creates, updates, deletes, and reads a group. P2 adds a P1 to a group and removes that P1 from it. A P1, including a P1C, may be in more than one group. Whether a deactivated P1 stays in a group is not settled.
- P2 chooses groups to decide which P1s receive an offer, and which P1s receive an announcement.
