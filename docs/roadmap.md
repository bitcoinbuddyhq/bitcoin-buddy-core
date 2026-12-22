# Roadmap

Specify is written. Code follows the Code list.

Vocabulary is [`GLOSSARY.md`](../GLOSSARY.md). Decisions are [`docs/adr/`](adr/). Behavior is [`docs/spec/`](spec/). Later behavior is [`future.md`](future.md). This file is only the order.

## Specify

### 1. Vocabulary

Settled in [`GLOSSARY.md`](../GLOSSARY.md).

### 2. Inventory and payout specs

One behavior per section. Name the seam.

1. P2 records an inventory lot. Specified in [`inventory.md`](spec/inventory.md).
2. P2 adds a P1. Specified in [`p1.md`](spec/p1.md).
3. P2 sets one P1's default trade amount or base premium, or the base premium range. Specified in [`p1.md`](spec/p1.md).
4. P2 deactivates a P1 only when that P1 has no open sale. Specified in [`p1.md`](spec/p1.md).
5. P2 lists P1s. Specified in [`p1.md`](spec/p1.md).
6. P2 announces to every P1 who is not deactivated. Specified in [`p1.md`](spec/p1.md).
7. A message from a deactivated P1 gets no reply. Specified in [`p1.md`](spec/p1.md).
8. P2 sets the default minimum buy. Specified in [`minimum-buy.md`](spec/minimum-buy.md).
9. A sale a P1 opens is priced from spot marked up by that P1's premium. Specified in [`sale.md`](spec/sale.md).
10. A price below the lot's base price does not open a sale. Specified in [`sale.md`](spec/sale.md).
11. An open sale reserves fiat on the oldest open lot the amount fits. Specified in [`sale.md`](spec/sale.md).
12. P2's confirm of an offered lot sends offers. Specified in [`inventory.md`](spec/inventory.md) and [`offer.md`](spec/offer.md).
13. A P1 accepts an offer. Specified in [`offer.md`](spec/offer.md).
14. An oversized request is rejected. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md).
15. A final sale is an external sale below the default minimum buy. Specified in [`external-sale.md`](spec/external-sale.md) and [`sale.md`](spec/sale.md).
16. The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. Specified in [`lot.md`](spec/lot.md). The sale-triggered case is shown in [`sale.md`](spec/sale.md).
17. P2 enters the acquisition fee while the lot is closing, settlement pending, or closed at a loss. Specified in [`lot.md`](spec/lot.md) and [`external-sale.md`](spec/external-sale.md).
18. During an offered lot's first 24 hours, a cancellation leaves the lot offered. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
19. P2 confirms fiat for a sale. Specified in [`lot.md`](spec/lot.md), [`offer.md`](spec/offer.md), and [`sale.md`](spec/sale.md).
20. The lot becomes settlement pending when recovered fiat equals the purchase cost. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
21. P2 records an external sale as send now or send later. Specified in [`external-sale.md`](spec/external-sale.md).
22. With the Electrum plugin off, BB returns one manual payout batch. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0011](adr/0011-one-lot-per-payout-batch.md).
23. Confirming fiat for a self-custody purchase does not return a payout. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
24. P2 acknowledges a payout broadcast. Specified in [`payouts.md`](spec/payouts.md). See [ADR-0011](adr/0011-one-lot-per-payout-batch.md).
25. A custody-mode confirmation returns no payout and no destination. Specified in [`lot.md`](spec/lot.md) and [`offer.md`](spec/offer.md).
26. BB returns one custody-reserve payout. Specified in [`payouts.md`](spec/payouts.md).
27. The lot locks once every payout it owes is acknowledged. Specified in [`lot.md`](spec/lot.md) and [`payouts.md`](spec/payouts.md).
28. At lock, P2 profit sats stay in the inventory wallet. Specified in [`lot.md`](spec/lot.md).
29. At lock, referral commission sats stay in the inventory wallet. Specified in [`referral.md`](spec/referral.md).
30. The lot closes at a loss and pays what it owes from the inventory wallet. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`offer.md`](spec/offer.md), [`payouts.md`](spec/payouts.md), and [`sale.md`](spec/sale.md).
31. With the Electrum plugin on, BB tells the local Electrum daemon to send each due payout. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), and [`lot.md`](spec/lot.md). See [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md) and [ADR-0066](adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md).
32. A recovered lot pays an uncovered custody-reserve payout fee from other inventory-wallet sats. Specified in [`payouts.md`](spec/payouts.md).
33. An offer that was not accepted expires 24 hours after the lot was offered. Specified in [`offer.md`](spec/offer.md) and [`lot.md`](spec/lot.md).
34. An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Specified in [`lot.md`](spec/lot.md) and [`sale.md`](spec/sale.md).
35. A sale or an external sale on a split lot is on one of its fiat accounts, within that account's cap. Specified in [`fiat-account.md`](spec/fiat-account.md). See [ADR-0078](adr/0078-a-sale-names-the-fiat-account-it-pays.md).
36. A sale or an external sale on a slot lot takes one free payment slot for its exact fiat. Specified in [`fiat-account.md`](spec/fiat-account.md).
37. A new P1 finishes onboarding before BB offers Buy or sends an offer. Specified in [`p1.md`](spec/p1.md) and [`offer.md`](spec/offer.md).
38. P2 picks the desk currency, rupees or US dollars, with the first message on a fresh desk, and is then asked for the default minimum buy and the base premium range. Specified in [`currency.md`](spec/currency.md). See [ADR-0083](adr/0083-one-currency-per-desk.md).

### 3. Transport specs

- The signal-cli loopback seam and the fake signal-cli seam are in [`messaging.md`](spec/messaging.md).
- The on-device check is a local handoff. It does not need a Cloud spec.

### 4. Menu

- P1 and P2 use the numbered menus in [`menu.md`](spec/menu.md). See [ADR-0038](adr/0038-numbered-signal-menus.md) and [ADR-0069](adr/0069-a-screen-survives-a-restart.md).

### 5. Backup

- BB backs up its database to the backup holder and restores it on a phone. Specified in [`backup.md`](spec/backup.md). See [ADR-0065](adr/0065-send-backups-to-a-backup-holder.md) and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md).

### 6. Clock

- One clock driver sends every clock command that is due, including one that fell due while BB was stopped. Specified in [`clock.md`](spec/clock.md). See [ADR-0070](adr/0070-one-clock-driver-reads-what-is-due-from-the-records.md).

## Code

The P1 menu is first. signal-cli on loopback and its fake follow it ([ADR-0063](adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md)). After them, each item follows the items that create what its cases start from ([ADR-0057](adr/0057-a-slice-follows-the-slices-that-create-its-givens.md)), and lands the P1 and P2 screens that call its functions ([ADR-0058](adr/0058-a-slice-lands-the-screens-that-call-it.md)). A spec names an item by the name in backticks, not by its number, so a change of order touches only this list.

1. `p1-menu`: P1 menu with no open sale and no offer. Specified in [`menu.md`](spec/menu.md).
2. `signal-cli`: signal-cli on loopback, and the fake signal-cli that stands in for it in development and the seam tests. Specified in [`messaging.md`](spec/messaging.md). See [ADR-0063](adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md).
3. `lot-ledger`: Store each inventory lot as an append-only lot ledger. It lands no screen, an exception to ADR-0058 that ADR-0060 records. Specified in [`lot.md`](spec/lot.md). See [ADR-0059](adr/0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md) and [ADR-0060](adr/0060-the-lot-ledger-seams-take-lot-events-as-input.md).
4. `p2-menu`: P2 main menu in Note to Self. From it a screen survives a restart. Specified in [`menu.md`](spec/menu.md) and [`messaging.md`](spec/messaging.md). See [ADR-0038](adr/0038-numbered-signal-menus.md) and [ADR-0069](adr/0069-a-screen-survives-a-restart.md).
5. `record-lot`: Record an inventory lot that is not offered, with the Electrum plugin off. Inventory lands with it. Specified in [`inventory.md`](spec/inventory.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
6. `offered-lot`: Record an offered lot, with its screenshot. The fake signal-cli delivers a file with a message. Specified in [`inventory.md`](spec/inventory.md), [`menu.md`](spec/menu.md), and [`messaging.md`](spec/messaging.md).
7. `outbound-queue`: Put BB's replies on the outbound queue in the SQLite file, with the clock driver that releases it. The bot reads each message while a send waits, a send rejected for a network failure goes again, and BB skips a sender's messages until signal-cli answers the send that shows that sender's screen. Specified in [`messaging.md`](spec/messaging.md), [`menu.md`](spec/menu.md), and [`clock.md`](spec/clock.md). See [ADR-0070](adr/0070-one-clock-driver-reads-what-is-due-from-the-records.md).
8. `add-p1`: Add a P1 with no introduction. Friends lands with it. Its welcome goes on the outbound queue. Specified in [`p1.md`](spec/p1.md), [`menu.md`](spec/menu.md), and [`messaging.md`](spec/messaging.md).
9. `add-p1c`: Add a P1C, with Add's introduction menu and referral share. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
10. `onboarding`: Before Buy, a new P1 replies to each onboarding disclaimer. The welcome asks for a wake word, which begins it. Specified in [`p1.md`](spec/p1.md), [`menu.md`](spec/menu.md), and [`offer.md`](spec/offer.md).
11. `backup`: P2 sets the backup key and the backup holder in Desk → Backups and asks for a backup. BB sends it to the backup holder, encrypted to the backup key, or sends a reminder when either is not set. Desk and its Backups row land with it. Specified in [`backup.md`](spec/backup.md), [`menu.md`](spec/menu.md), and [`messaging.md`](spec/messaging.md). See [ADR-0065](adr/0065-send-backups-to-a-backup-holder.md).
12. `restore`: Restore a backup on a phone with `bitcoin-buddy restore`. Specified in [`backup.md`](spec/backup.md), [`lot.md`](spec/lot.md), and [`messaging.md`](spec/messaging.md). See [ADR-0065](adr/0065-send-backups-to-a-backup-holder.md) and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md).
13. `backup-schedule`: A backup falls due one hour after a change and seven days after the latest one, a rejected backup goes again in an hour, and a due backup goes at once after a restart. Specified in [`backup.md`](spec/backup.md), [`messaging.md`](spec/messaging.md), and [`clock.md`](spec/clock.md).
14. `list-p1s`: Open a friend lists every P1 and shows one P1's screen. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
15. `deactivate-p1`: Deactivate a P1 only when that P1 has no open sale. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
16. `no-reply`: Give no reply to a deactivated P1 or to a Signal number that is neither P2 nor a P1. Specified in [`p1.md`](spec/p1.md), [`messaging.md`](spec/messaging.md), and [`menu.md`](spec/menu.md).
17. `check-price`: Check bitcoin price shows spot, the P1's price, and the premium. The price oracle port, its fixed-spot fake, and the kept spot land with it. Specified in [`sale.md`](spec/sale.md), [`menu.md`](spec/menu.md), and [`messaging.md`](spec/messaging.md).
18. `price-sale`: Price a sale a P1 opens, on Buy and its price screen, with FAQ. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md).
19. `below-base-price`: Refuse a price below the lot's base price. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md).
20. `reserve-fiat`: Reserve fiat and take the sale allocation for an open sale, from Buy → Confirm, the address prompt, and the pay screen. Specified in [`sale.md`](spec/sale.md), [`p1.md`](spec/p1.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
21. `external-sale`: Record an external sale as send now or send later, from Open a lot → External sale. Specified in [`external-sale.md`](spec/external-sale.md), [`sale.md`](spec/sale.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
22. `lot-sales`: Open a lot → Lot sales lists the sales and external sales on that lot. Specified in [`menu.md`](spec/menu.md).
23. `mark-paid`: Mark I've paid, which tells P2 in Note to Self. Open sales and Desk → Status land with it. Specified in [`menu.md`](spec/menu.md) and [`lot.md`](spec/lot.md).
24. `lot-closing`: Move the lot to closing. Specified in [`lot.md`](spec/lot.md), [`sale.md`](spec/sale.md), and [`external-sale.md`](spec/external-sale.md).
25. `settlement-pending`: Move the lot to settlement pending when the purchase cost is recovered. Specified in [`lot.md`](spec/lot.md) and [`external-sale.md`](spec/external-sale.md).
26. `oversized-request`: Reject an oversized request. Specified in [`sale.md`](spec/sale.md) and [`menu.md`](spec/menu.md).
27. `default-trade-amount`: Set one P1's default trade amount or base premium, or the base premium range. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
28. `announce`: Announce to every P1 who is not deactivated. Specified in [`p1.md`](spec/p1.md) and [`menu.md`](spec/menu.md).
29. `send-offers`: Confirming an offered lot sends offers. Specified in [`offer.md`](spec/offer.md), [`menu.md`](spec/menu.md), and [`inventory.md`](spec/inventory.md).
30. `price-oracle`: In production, fetch spot from an HTTP price oracle at the price oracle port, with a timeout. Specified in [`sale.md`](spec/sale.md) and [`messaging.md`](spec/messaging.md). See [ADR-0003](adr/0003-phone-stack.md) and [ADR-0080](adr/0080-fetch-spot-inside-the-messages-write.md).
31. `accept-offer`: Accept an offer. The fake signal-cli holds its answers to P2's sends to one number. Specified in [`offer.md`](spec/offer.md), [`p1.md`](spec/p1.md), [`external-sale.md`](spec/external-sale.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
32. `default-minimum-buy`: Set the default minimum buy. Specified in [`minimum-buy.md`](spec/minimum-buy.md), [`p1.md`](spec/p1.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
33. `final-sale`: Allow a final sale below the default minimum buy. Specified in [`external-sale.md`](spec/external-sale.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
34. `acquisition-fee`: Enter the acquisition fee. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), and [`menu.md`](spec/menu.md).
35. `cancel-sale`: During an offered lot's first 24 hours, a cancellation leaves the lot offered. Specified in [`offer.md`](spec/offer.md), [`lot.md`](spec/lot.md), and [`menu.md`](spec/menu.md).
36. `confirm-fiat`: Confirm fiat. Specified in [`lot.md`](spec/lot.md), [`offer.md`](spec/offer.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
37. `split-lot`: Record a split lot, and put each sale and external sale on one of its fiat accounts. Specified in [`fiat-account.md`](spec/fiat-account.md), [`inventory.md`](spec/inventory.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md). See [ADR-0078](adr/0078-a-sale-names-the-fiat-account-it-pays.md).
38. `slot-lot`: Record a slot lot, and sell and offer its payment slots. Specified in [`fiat-account.md`](spec/fiat-account.md), [`offer.md`](spec/offer.md), [`sale.md`](spec/sale.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
39. `payout-batch`: Return a weekly plugin-off manual payout batch. Specified in [`payouts.md`](spec/payouts.md), [`external-sale.md`](spec/external-sale.md), [`menu.md`](spec/menu.md), [`clock.md`](spec/clock.md), and [`lot.md`](spec/lot.md).
40. `acknowledge-payout`: Acknowledge a payout broadcast. Specified in [`payouts.md`](spec/payouts.md), [`menu.md`](spec/menu.md), and [`lot.md`](spec/lot.md).
41. `custody-reserve-payout`: Return one custody-reserve payout. Specified in [`payouts.md`](spec/payouts.md), [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), and [`menu.md`](spec/menu.md).
42. `lock-lot`: Lock the lot once every required payout broadcast is acknowledged. Specified in [`lot.md`](spec/lot.md), [`payouts.md`](spec/payouts.md), [`external-sale.md`](spec/external-sale.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
43. `referral-at-lock`: Leave referral commission sats in the inventory wallet at lock. Specified in [`referral.md`](spec/referral.md) and [`lot.md`](spec/lot.md).
44. `loss-close`: Close the lot at a loss. Specified in [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`offer.md`](spec/offer.md), [`payouts.md`](spec/payouts.md), [`sale.md`](spec/sale.md), and [`menu.md`](spec/menu.md).
45. `dollar-desk`: Pick the desk currency with P2's first message on a fresh desk, ask there for the default minimum buy and the base premium range, and run a dollar desk: its figures, its `$` amounts, and spot from Coinbase and Kraken. Dates follow the phone's calendar. Specified in [`currency.md`](spec/currency.md), [`menu.md`](spec/menu.md), [`sale.md`](spec/sale.md), and [`minimum-buy.md`](spec/minimum-buy.md). See [ADR-0083](adr/0083-one-currency-per-desk.md).
46. `electrum-send`: With the Electrum plugin on, send the payout through the local Electrum daemon. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), [`lot.md`](spec/lot.md), [`menu.md`](spec/menu.md), and [`clock.md`](spec/clock.md). See [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md), [ADR-0066](adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md), and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md).
47. `expire-offer`: Expire an offer that was not accepted. Specified in [`offer.md`](spec/offer.md), [`lot.md`](spec/lot.md), [`external-sale.md`](spec/external-sale.md), [`payouts.md`](spec/payouts.md), [`menu.md`](spec/menu.md), and [`clock.md`](spec/clock.md).
48. `expire-sale`: Expire an open sale when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Specified in [`lot.md`](spec/lot.md), [`sale.md`](spec/sale.md), [`payouts.md`](spec/payouts.md), [`menu.md`](spec/menu.md), [`offer.md`](spec/offer.md), and [`clock.md`](spec/clock.md).
49. `deposit-address`: With the Electrum plugin on, Record a lot shows a deposit address. Specified in [`inventory.md`](spec/inventory.md), [`menu.md`](spec/menu.md), and [`electrum-plugin.md`](spec/electrum-plugin.md).
50. `electrum-rpc`: Let P2 turn the Electrum plugin on and off at Desk → Phone → Electrum on or off, with a warning of unconfirmed payouts at Turn off, and reach the local Electrum daemon over its JSON-RPC, only on its Unix socket. Phone lands with it. Until it lands, only `bitcoin-buddy dev` turns the plugin on. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`menu.md`](spec/menu.md), and [`backup.md`](spec/backup.md). See [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md).
51. `verifiable-build`: Build the BB binary for Termux, `aarch64-linux-android`, in a Docker image pinned by digest, so a second build of the same commit on another machine gives the same SHA-256. The on-device check installs that build. See [ADR-0079](adr/0079-publish-a-termux-binary-anyone-can-rebuild.md).
52. `on-device-check`: On-device check on P2's phone. Local only. It first settles whether the bot answers a sender signal-cli knows only by UUID.
53. `publish-binary`: Tag a commit that contains `expire-sale`, build it in the `verifiable-build` image, and publish that binary, with its SHA-256, for P2 to install. [`scripts/install.sh`](../scripts/install.sh) then downloads and checks it, and no longer builds BB on the phone. It follows the on-device check, which verifies the Signal RPC fix. See [ADR-0079](adr/0079-publish-a-termux-binary-anyone-can-rebuild.md).

## Not scheduled

Leave these until the code list above is done. The missing rules are not settled:

- Custody release, and a change of custody mode.
- Recovery after P2 incapacity.
- Plugin-on inventory-wallet balance. It stays specified in [`electrum-plugin.md`](spec/electrum-plugin.md) and is not a seam until it is scheduled. It stays untested.
- P2-managed recurring buys (the predecessor's SIP): daily prepaid and installment confirm. The base premium is one fraction per P1. FAQ explains that P2 configures one when a P1 asks. The P1 menu does not configure it.
