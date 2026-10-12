# Electrum plugin

The Electrum plugin is off by default. The daemon is the signed upstream 4.8.1 tarball. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

## Manual payout batch

About once a week, with the plugin off, BB returns one manual payout batch for each inventory lot that has completed self-custody purchases not yet paid, or a send-now external sale not yet paid. A lot's first batch is due a week after the lot opened. The next is due a week after that lot's previous payout batch. It does not call Electrum. Each purchase in the batch is paid its sale allocation to its destination. Each send-now external sale is paid its sale allocation to its recipient address ([external sale](external-sale.md)).

Seeded example: destination `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, 50,000 sats. Send-now recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, 50,000 sats.

## Payout acknowledgement

P2 acknowledges a payout broadcast. That records the on-chain fee. Acknowledging a payout batch does not lock the lot.

Seeded example: the lot is open, and the on-chain fee is 2,000 sats. The lot stays open.

## Self-custody confirmation

Confirming fiat for a self-custody purchase does not return a payout.

## Custody-mode confirmation

A custody-mode confirmation returns no payout and no destination.

## Plugin on

With the plugin on, seeded `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed. RPC stays on a Unix socket discovered from the Electrum datadir, or on an explicit loopback TCP URL.

This seam is [not scheduled](../roadmap.md#not-scheduled). Do not test it until the roadmap schedules it.

## Seams

### `manual_payout_batch` — plugin disabled

`bitcoin_buddy::application::payouts::manual_payout_batch`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and a clock a week after the lot opened, when an inventory lot has one completed self-custody purchase not yet paid, 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result is one manual payout batch for that sale allocation and that destination, and the adapter was not called. When the lot has one send-now external sale not yet paid, 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, and no unpaid self-custody purchase, the result is one manual payout batch for that sale allocation and that recipient, and the adapter was not called. When the lot has both that purchase and that send-now external sale unpaid, the result is one manual payout batch paying 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` and 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, and the adapter was not called.

### `acknowledge_payout` — plugin disabled

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, an open inventory lot, and a returned manual payout batch for its completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when P2 acknowledges that broadcast with an on-chain fee of 2,000 sats, the fee is recorded, the lot stays open, and the adapter was not called.

### `confirm_fiat` — self-custody purchase, plugin disabled

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off and a recording Electrum adapter, when P2 confirms fiat for a self-custody sale whose purchase pays 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result includes no payout, and the adapter was not called.

### `confirm_fiat` — custody-mode purchase, plugin disabled

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off and a recording Electrum adapter, when P2 confirms fiat for a custody-mode purchase, the result has no payout and no destination, and the adapter was not called.

### `inventory_wallet_balance` — plugin enabled

`bitcoin_buddy::application::payouts::inventory_wallet_balance`

Not scheduled. Given the Electrum plugin is on, `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, the result is that confirmed balance and no seed is read.
