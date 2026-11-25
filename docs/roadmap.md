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
31. With the Electrum plugin on, BB tells the local Electrum daemon to send each due payout. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), and [`lot.md`](spec/lot.md). See [ADR-0037](adr/0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md), [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md), and [ADR-0066](adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md).
32. A recovered lot pays an uncovered custody-reserve payout fee from other inventory-wallet sats. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0040](adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md).
33. An offer that was not accepted expires 24 hours after the lot was offered. Specified in [`offer.md`](spec/offer.md) and [`lot.md`](spec/lot.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md).
34. An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Specified in [`lot.md`](spec/lot.md) and [`sale.md`](spec/sale.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md) and [ADR-0054](adr/0054-ive-paid-holds-the-open-sale-until-p2-responds.md).

### 3. Transport specs

- The signal-cli loopback seam and the fake signal-cli seam are in [`messaging.md`](spec/messaging.md).
- The on-device check is a local handoff. It does not need a Cloud spec.

### 4. Menu

- P1 and P2 use the numbered menus in [`menu.md`](spec/menu.md). See [ADR-0038](adr/0038-numbered-signal-menus.md), [ADR-0052](adr/0052-status-sums-purchase-cost-left-across-open-lots.md), [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md), [ADR-0069](adr/0069-a-screen-survives-a-restart.md), and [ADR-0071](adr/0071-a-sale-opens-only-at-the-price-the-p1-last-saw.md).

### 5. Backup

- BB backs up its database to the backup holder and restores it on a phone. Specified in [`backup.md`](spec/backup.md). See [ADR-0065](adr/0065-send-backups-to-a-backup-holder.md) and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md).

### 6. Clock

- One clock driver sends every clock command that is due, including one that fell due while BB was stopped. Specified in [`clock.md`](spec/clock.md). See [ADR-0070](adr/0070-one-clock-driver-reads-what-is-due-from-the-records.md).

## Code

The P1 menu is first. signal-cli on loopback and its fake follow it ([ADR-0056](adr/0056-the-dev-hub-follows-the-p1-menu.md), [ADR-0063](adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md)). After them, each item follows the items that create what its cases start from ([ADR-0057](adr/0057-a-slice-follows-the-slices-that-create-its-givens.md)), and lands the P1 and P2 screens that call its functions ([ADR-0058](adr/0058-a-slice-lands-the-screens-that-call-it.md)). A spec names an item by the name in backticks, not by its number, so a change of order touches only this list.

1. `p1-menu`: P1 menu with no open sale and no offer. Specified in [`menu.md`](spec/menu.md).
2. `signal-cli`: signal-cli on loopback, and the fake signal-cli that stands in for it in development and the seam tests. Specified in [`messaging.md`](spec/messaging.md). See [ADR-0063](adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md).
3. `lot-ledger`: Store each inventory lot as an append-only lot ledger. It lands no screen, an exception to ADR-0058 that ADR-0060 records. Specified in [`lot.md`](spec/lot.md). See [ADR-0059](adr/0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md) and [ADR-0060](adr/0060-the-lot-ledger-seams-take-lot-events-as-input.md).
4. `record-lot`: Record an inventory lot. The P2 main menu lands with it, and from it a screen survives a restart. Specified in [`inventory.md`](spec/inventory.md), [`menu.md`](spec/menu.md), [`messaging.md`](spec/messaging.md), and [`lot.md`](spec/lot.md). See [ADR-0038](adr/0038-numbered-signal-menus.md), [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md), and [ADR-0069](adr/0069-a-screen-survives-a-restart.md).
5. `add-p1`: Add a P1. The outbound queue and the clock driver land with it, and the fake signal-cli delivers its sends. Specified in [`p1.md`](spec/p1.md), [`menu.md`](spec/menu.md), [`messaging.md`](spec/messaging.md), and [`clock.md`](spec/clock.md). See [ADR-0018](adr/0018-record-premium-and-default-trade-amount-on-add.md), [ADR-0019](adr/0019-a-p1-has-a-display-name-and-a-nickname.md), [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md), and [ADR-0070](adr/0070-one-clock-driver-reads-what-is-due-from-the-records.md).
6. `backup`: Back up the database to the backup holder, encrypted to the backup key, and restore a backup on a phone. Desk and its Backups row land with it. Specified in [`backup.md`](spec/backup.md), [`menu.md`](spec/menu.md), [`messaging.md`](spec/messaging.md), [`clock.md`](spec/clock.md), and [`lot.md`](spec/lot.md). See [ADR-0065](adr/0065-send-backups-to-a-backup-holder.md) and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md).
7. `deactivate-p1`: Deactivate a P1 only when that P1 has no open sale. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md). See [ADR-0048](adr/0048-p2-deactivates-a-p1-only-when-that-p1-has-no-open-sale.md).
8. `no-reply`: Give no reply to a deactivated P1 or to a Signal number that is neither P2 nor a P1. Specified in [`p1.md`](spec/p1.md), [`messaging.md`](spec/messaging.md), and [`menu.md`](spec/menu.md).
9. `price-sale`: Price a sale a P1 opens. The price oracle port and its fixed-spot fake land with it. Specified in [`sale.md`](spec/sale.md), [`menu.md`](spec/menu.md), and [`messaging.md`](spec/messaging.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md) and [ADR-0029](adr/0029-premium-is-base-premium-plus-volume-adjustment.md).
10. `below-base-price`: Refuse a price below the lot's base price. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md). See [ADR-0017](adr/0017-premium-amount-is-price-minus-base-price.md).
11. `reserve-fiat`: Reserve fiat and take the sale allocation for an open sale. Specified in [`sale.md`](spec/sale.md), [`p1.md`](spec/p1.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md). See [ADR-0045](adr/0045-a-p1-has-at-most-one-open-sale.md), [ADR-0047](adr/0047-buy-uses-the-oldest-open-lot-the-amount-fits.md), [ADR-0052](adr/0052-status-sums-purchase-cost-left-across-open-lots.md), and [ADR-0071](adr/0071-a-sale-opens-only-at-the-price-the-p1-last-saw.md).
12. `external-sale`: Record an external sale as send now or send later. Specified in [`external-sale.md`](spec/external-sale.md), [`sale.md`](spec/sale.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md). See [ADR-0022](adr/0022-p2-chooses-send-now-or-send-later.md) and [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md).
13. `lot-closing`: Move the lot to closing. Specified in [`lot.md`](spec/lot.md), [`sale.md`](spec/sale.md), and [`external-sale.md`](spec/external-sale.md).
14. `settlement-pending`: Move the lot to settlement pending when the purchase cost is recovered. Specified in [`lot.md`](spec/lot.md) and [`external-sale.md`](spec/external-sale.md). See [ADR-0024](adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md).
15. `oversized-request`: Reject an oversized request. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md). See [ADR-0028](adr/0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md) and [ADR-0033](adr/0033-a-remainder-below-the-default-minimum-buy-is-not-the-maximum-available.md).
16. `default-trade-amount`: Set one P1's default trade amount. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
17. `list-p1s`: List P1s. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
18. `announce`: Announce to every P1 who is not deactivated. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md). See [ADR-0053](adr/0053-an-optional-field-skips-from-a-menu-row.md).
19. `send-offers`: Confirming an offered lot sends offers. Specified in [`offer.md`](spec/offer.md), [`menu.md`](spec/menu.md), and [`inventory.md`](spec/inventory.md). See [ADR-0021](adr/0021-an-offer-is-priced-from-the-lot-base-price.md).
20. `accept-offer`: Accept an offer. Specified in [`offer.md`](spec/offer.md), [`p1.md`](spec/p1.md), [`external-sale.md`](spec/external-sale.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md). See [ADR-0026](adr/0026-a-filled-offered-lot-is-closing.md) and [ADR-0051](adr/0051-acceptance-compares-an-offers-stored-sats.md).
21. `default-minimum-buy`: Set the default minimum buy. Specified in [`minimum-buy.md`](spec/minimum-buy.md), [`p1.md`](spec/p1.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md). See [ADR-0044](adr/0044-the-default-minimum-buy-starts-at-1000.md).
22. `final-sale`: Allow a final sale below the default minimum buy. Specified in [`external-sale.md`](spec/external-sale.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md). See [ADR-0032](adr/0032-a-final-sale-is-an-external-sale.md).
23. `acquisition-fee`: Enter the acquisition fee. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), and [`menu.md`](spec/menu.md). See [ADR-0010](adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0027](adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md), and [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
24. `cancel-sale`: During an offered lot's first 24 hours, a cancellation leaves the lot offered. Specified in [`offer.md`](spec/offer.md), [`lot.md`](spec/lot.md), and [`menu.md`](spec/menu.md). See [ADR-0043](adr/0043-an-offered-lot-stays-offered-for-24-hours.md) and [ADR-0055](adr/0055-a-p1-can-cancel-before-ive-paid.md).
25. `confirm-fiat`: Confirm fiat. Specified in [`lot.md`](spec/lot.md), [`offer.md`](spec/offer.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
26. `payout-batch`: Return a weekly plugin-off manual payout batch. Specified in [`payouts.md`](spec/payouts.md), [`external-sale.md`](spec/external-sale.md), [`menu.md`](spec/menu.md), [`clock.md`](spec/clock.md), and [`lot.md`](spec/lot.md). See [ADR-0049](adr/0049-a-payout-week-is-seven-calendar-days.md).
27. `self-custody-no-payout`: Return no payout when confirming fiat for a self-custody purchase. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
28. `acknowledge-payout`: Acknowledge a payout broadcast. Specified in [`payouts.md`](spec/payouts.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
29. `custody-mode-no-payout`: Return no payout and no destination when confirming fiat for a custody-mode purchase. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
30. `custody-reserve-payout`: Return one custody-reserve payout. Specified in [`payouts.md`](spec/payouts.md), [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), and [`menu.md`](spec/menu.md). See [ADR-0034](adr/0034-p2-gives-the-reserve-address-for-the-custody-reserve-payout.md).
31. `lock-lot`: Lock the lot once every required payout broadcast is acknowledged. Specified in [`lot.md`](spec/lot.md), [`payouts.md`](spec/payouts.md), [`external-sale.md`](spec/external-sale.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
32. `p2-profit-at-lock`: Leave P2 profit sats out of a later inventory lot. Specified in [`lot.md`](spec/lot.md).
33. `referral-at-lock`: Leave referral commission sats in the inventory wallet at lock. Specified in [`referral.md`](spec/referral.md) and [`lot.md`](spec/lot.md). See [ADR-0031](adr/0031-scale-referral-commissions-to-gross-profit.md).
34. `loss-close`: Close the lot at a loss. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`offer.md`](spec/offer.md), [`payouts.md`](spec/payouts.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md). See [ADR-0036](adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
35. `electrum-send`: With the Electrum plugin on, send the payout through the local Electrum daemon. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), [`lot.md`](spec/lot.md), [`menu.md`](spec/menu.md), and [`clock.md`](spec/clock.md). See [ADR-0037](adr/0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md), [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md), [ADR-0066](adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md), and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md).
36. `uncovered-reserve-fee`: On a recovered lot, pay an uncovered custody-reserve payout fee from other inventory-wallet sats. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0040](adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md).
37. `on-device-check`: On-device check on P2's phone. Local only. It first settles whether the bot answers a sender signal-cli knows only by UUID.
38. `expire-offer`: Expire an offer that was not accepted. Specified in [`offer.md`](spec/offer.md), [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`payouts.md`](spec/payouts.md), [`menu.md`](spec/menu.md), and [`clock.md`](spec/clock.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md).
39. `expire-sale`: Expire an open sale when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Specified in [`lot.md`](spec/lot.md), [`sale.md`](spec/sale.md), [`payouts.md`](spec/payouts.md), [`menu.md`](spec/menu.md), [`offer.md`](spec/offer.md), and [`clock.md`](spec/clock.md). See [ADR-0042](adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md) and [ADR-0054](adr/0054-ive-paid-holds-the-open-sale-until-p2-responds.md).

## Not scheduled

The referral payout is specified in [`referral.md`](spec/referral.md). See [ADR-0030](adr/0030-pay-referral-commission-for-an-ended-calendar-quarter.md). Its code waits until the code list above is done.

Leave these until the code list above is done. The missing rules are not settled:

- Custody release, and a change of custody mode.
- Recovery after P2 incapacity.
- Plugin-on inventory-wallet balance. It stays specified in [`electrum-plugin.md`](spec/electrum-plugin.md) and is not a seam until it is scheduled. It stays untested.
- P2-managed recurring buys (the predecessor's SIP): daily prepaid and installment confirm. The base premium is one fraction per P1. FAQ explains that P2 configures one when a P1 asks. The P1 menu does not configure it.
- P2 creates, updates, deletes, and reads a group. P2 adds a P1 to a group and removes that P1 from it. A P1, including a P1C, may be in more than one group. Whether a deactivated P1 stays in a group is not settled.
- P2 chooses groups to decide which P1s receive an offer, and which P1s receive an announcement.
