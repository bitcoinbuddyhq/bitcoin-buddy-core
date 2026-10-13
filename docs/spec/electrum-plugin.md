# Electrum plugin

The Electrum plugin is off by default. The daemon is the signed upstream 4.8.1 tarball. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

Payout batches, custody-reserve payouts, acknowledgements, fees, and lock behavior are canonical in [payouts](payouts.md). This file owns only the Electrum-specific integration.

## Plugin on

With the plugin on, seeded `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed. RPC stays on a Unix socket discovered from the Electrum datadir, or on an explicit loopback TCP URL.

This seam is [not scheduled](../roadmap.md#not-scheduled). Do not test it until the roadmap schedules it.

## Seams

### `inventory_wallet_balance` — plugin enabled

`bitcoin_buddy::application::payouts::inventory_wallet_balance`

Not scheduled. Given the Electrum plugin is on, `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, the result is that confirmed balance and no seed is read.

### `on_chain_fee` — plugin enabled

`bitcoin_buddy::application::payouts::acknowledge_payout`

Not scheduled. Directing Electrum to send a payout stays outside Specify ([ADR-0006](../adr/0006-build-payout-transactions-in-rust.md)). When that send is scheduled, the recorded fee is the one Electrum reports and P2 is not asked for a fee.
