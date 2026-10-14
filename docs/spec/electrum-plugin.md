# Electrum plugin

The Electrum plugin is off by default. The daemon is the signed upstream 4.8.1 tarball. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

Payout batches, custody-reserve payouts, acknowledgements, fees, and lock behavior are canonical in [payouts](payouts.md). This file owns only the Electrum-specific integration.

## Plugin on

With the plugin on, seeded `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed. RPC stays on a Unix socket discovered from the Electrum datadir, or on an explicit loopback TCP URL.

This seam is [not scheduled](../roadmap.md#not-scheduled). Do not test it until the roadmap schedules it.

## Payout send

With the plugin on, BB tells the local Electrum daemon to send each due payout. A payout batch and a custody-reserve payout are each a payout. Electrum builds and signs the transaction. The on-chain fee Electrum reports is recorded. P2 is not asked for a fee. BB does not read a seed. BB does not return a manual payout. The lot locks when P2 acknowledges that broadcast ([payouts](payouts.md), [ADR-0037](../adr/0037-p2-enters-the-mining-fee-only-when-electrum-is-off.md)). An uncovered custody-reserve payout fee records the figures in [payouts](payouts.md).

An open lot has one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, due a week after the lot opened. The daemon reports an on-chain fee of 2,000 sats. That fee is recorded. The lot stays open.

The worked lot in [payouts](payouts.md) is settlement pending. Its payout batch of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is due, and then its custody-reserve payout of 350,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. The daemon reports 2,000 sats for the batch. The lot stays settlement pending. The daemon reports 1,000 sats for the custody-reserve payout. That fee is recorded. The lot stays settlement pending. P2 acknowledges that broadcast and is not asked for a fee. The lot locks.

The loss-close lot in [payouts](payouts.md) with send-now allocations of 946,416 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and 120,250 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is due a week after the lot opened. The daemon reports 2,000 sats. P2 profit sats are −2,000. The lot stays closed at a loss.

The other loss-close lot there, with a custody-reserve payout of 1,096,666 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, is due. The daemon reports 1,000 sats. P2 profit sats are −31,000. Gross profit sats are −31,000. Referral commission sats are 0. The lot stays closed at a loss.

## Seams

### `inventory_wallet_balance` — plugin enabled

`bitcoin_buddy::application::payouts::inventory_wallet_balance`

Not scheduled. Given the Electrum plugin is on, `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, the result is that confirmed balance and no seed is read.

### `send_payout` — plugin enabled

`bitcoin_buddy::application::payouts::send_payout`

The test waits until the code list reaches this item ([roadmap](../roadmap.md)).

Given the Electrum plugin is on and a fixture daemon that reports an on-chain fee of 2,000 sats, when an open lot has one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` due a week after the lot opened, the daemon is told to send that output, the recorded fee is 2,000 sats, P2 is not asked for a fee, no seed is read, and the lot stays open. No manual payout is returned.

Given the worked lot settlement pending, when its payout batch of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is due and the daemon reports 2,000 sats, that fee is recorded and the lot stays settlement pending. When its custody-reserve payout of 350,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` is then due and the daemon reports 1,000 sats, that fee is recorded and the lot stays settlement pending. When P2 acknowledges that broadcast, P2 is not asked for a fee, and the lot locks. No seed is read.

Given the loss-close lot with send-now allocations of 946,416 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and 120,250 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when that batch is due and the daemon reports 2,000 sats, both outputs are sent, P2 profit sats are −2,000, and the lot stays closed at a loss. Given the other loss-close lot, when its custody-reserve payout of 1,096,666 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` is due and the daemon reports 1,000 sats, P2 profit sats are −31,000, gross profit sats are −31,000, referral commission sats are 0, and the lot stays closed at a loss. P2 is not asked for a fee. No seed is read.
