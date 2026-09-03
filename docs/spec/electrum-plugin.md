# Electrum plugin

The Electrum plugin is off by default. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

## Plugin off

After P2 confirms fiat, BB returns a manual payout for the purchase destination and sats. It does not call Electrum.

Seeded example: destination `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, 50,000 sats.

## Plugin on

With the plugin on, seeded `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed. RPC stays on a Unix socket discovered from the Electrum datadir, or on an explicit loopback TCP URL.

This seam is specified for a later slice. Do not test it in the plugin-off red.

## Seams

### `confirm_fiat` — plugin disabled

`bitcoin-buddy.application.payouts.confirm_fiat`

Given the Electrum plugin is off and a recording Electrum adapter, when P2 confirms fiat for 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result is a manual payout for those exact sats and that destination, and the adapter was not called.

### `inventory_wallet_balance` — plugin enabled

`bitcoin-buddy.application.payouts.inventory_wallet_balance`

Later slice. Given the Electrum plugin is on, `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, the result is that confirmed balance and no seed is read.
