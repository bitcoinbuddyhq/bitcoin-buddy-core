# Electrum plugin

The Electrum plugin is off by default. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

## Plugin off

After P2 confirms fiat for a self-custody sale, BB returns a manual payout for that purchase's destination and sats. It does not call Electrum. A custody-mode confirmation returns no payout and no destination. **Will be revised** by the fiat-confirmation items in the [roadmap](../roadmap.md). Do not test this section as written.

Seeded example: destination `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, 50,000 sats.

## Plugin on

With the plugin on, seeded `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed. RPC stays on a Unix socket discovered from the Electrum datadir, or on an explicit loopback TCP URL.

This seam is [not scheduled](../roadmap.md#not-scheduled). Do not test it until the roadmap schedules it.

## Seams

### `confirm_fiat` — plugin disabled

`bitcoin_buddy::application::payouts::confirm_fiat`

**Will be revised** by the fiat-confirmation items in the [roadmap](../roadmap.md). P2 confirms fiat for a sale; the payout sats and destination come from the purchase. Do not test this seam as written.

Given the Electrum plugin is off and a recording Electrum adapter, when P2 confirms fiat for a self-custody sale whose purchase pays 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result is a manual payout for those exact sats and that destination, and the adapter was not called.

### `inventory_wallet_balance` — plugin enabled

`bitcoin_buddy::application::payouts::inventory_wallet_balance`

Not scheduled. Given the Electrum plugin is on, `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, the result is that confirmed balance and no seed is read.
