# Electrum plugin

The Electrum plugin is off by default. The daemon is the signed upstream 4.8.1 tarball. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

## Manual payout batch

About once a week, with the plugin off, BB returns one manual payout batch for each inventory lot that has completed self-custody purchases not yet paid, or a send-now external sale not yet paid. A lot's first batch is due a week after the lot opened. The next is due a week after that lot's previous payout batch. It does not call Electrum. Each purchase in the batch is paid its sale allocation to its destination. Each send-now external sale is paid its sale allocation to its recipient address ([external sale](external-sale.md)).

Seeded example: destination `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, 50,000 sats. Send-now recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, 50,000 sats.

## Payout acknowledgement

P2 acknowledges a payout broadcast. With the plugin off, P2 enters the on-chain fee for every payout transaction, including a self-custody payout ([ADR-0037](../adr/0037-p2-enters-the-mining-fee-only-when-electrum-is-off.md)). With the plugin on, the on-chain fee is the one Electrum reports, and BB does not ask P2. Directing Electrum to send the transaction stays under Not scheduled ([ADR-0006](../adr/0006-build-payout-transactions-in-rust.md)). Acknowledging a payout batch does not lock an open lot. Lock, below, is the settlement-pending acknowledgement.

Seeded example, plugin off: the lot is open, and P2 enters an on-chain fee of 2,000 sats for its self-custody payout. The lot stays open.

## Self-custody confirmation

Confirming fiat for a self-custody purchase does not return a payout.

## Custody-mode confirmation

A custody-mode confirmation returns no payout and no destination.

## Custody-reserve payout

Once every payout batch the lot owes is acknowledged, BB returns one custody-reserve payout for a settlement-pending lot, and for a lot closed at a loss, when the lot has custodial sats, a send-later allocation, or a withheld acquisition fee ([ADR-0011](../adr/0011-one-payout-batch-per-lot.md), [ADR-0022](../adr/0022-p2-chooses-send-now-or-send-later.md), [ADR-0034](../adr/0034-p2-gives-the-reserve-address-when-the-payout-is-returned.md)). Those sats move together, one sum, to one fresh external reserve address P2 gives. A send-now allocation is not in it. A self-custody sale allocation is not in it. With the plugin off, BB does not call Electrum. An open lot and a closing lot return no payout. A lot whose payout batch is still unacknowledged returns no payout. Giving no address returns no payout. A lot with none of those three returns no payout. A return to a settlement-pending lot leaves it settlement pending and unacknowledged. A lot closed at a loss returns one when it has custodial sats, a send-later allocation, or a withheld acquisition fee, and that return leaves it closed at a loss ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)). Entering the acquisition fee before that acknowledgement includes the withheld total in that same payout. An acquisition fee does not enter once the lot is locked.

Reserve address: `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`.

The worked lot in [sale](sale.md), settlement pending, with an acquisition fee of 30,000 sats. Custodial sats are 320,000. The P1's 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` are not yet paid. P2 gives the reserve address. No payout is returned. When that payout batch has been acknowledged with an on-chain fee of 2,000 sats, BB returns one custody-reserve payout of 350,000 sats to the reserve address. The 560,000 is not in it. The lot stays settlement pending. With no address, no payout is returned. With no acquisition fee entered, and that payout batch acknowledged with an on-chain fee of 2,000 sats, the payout is 320,000 sats to the reserve address. The lot stays settlement pending. P2 then enters an acquisition fee of 30,000 sats. The payout is 350,000 sats to the reserve address. The withheld 30,000 is in it. The lot stays settlement pending. Standing alone, with an acquisition fee of 140,000 sats and that payout batch acknowledged with an on-chain fee of 2,000 sats, the payout is 460,000 sats to the reserve address. The lot stays settlement pending.

The offered lot in [external sale](external-sale.md), send later of 1,000,000 sats for 80,000 fiat, is settlement pending and owes no payout batch. P2 gives the reserve address. With no acquisition fee entered, BB returns 1,000,000 sats to it. The lot stays settlement pending. With an acquisition fee of 30,000 sats entered before that payout is acknowledged, BB returns 1,030,000 sats to that address. The lot stays settlement pending.

That offered lot, send now of 1,000,000 sats for 80,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, is settlement pending, with an acquisition fee of 30,000 sats. Before that payout batch is acknowledged, no custody-reserve payout is returned. After it is acknowledged with an on-chain fee of 2,000 sats, BB returns 30,000 sats to the reserve address. The 1,000,000 is not in it. The lot stays settlement pending. With no acquisition fee entered, that acknowledgement returns no custody-reserve payout, and the lot is locked.

## Lock

The lot locks from settlement pending once P2 has acknowledged every payout batch it owes and, when the lot has one, the custody-reserve payout. Acknowledging that custody-reserve payout records the on-chain fee. Acknowledging a payout batch leaves a settlement-pending lot settlement pending while a custody-reserve payout is still owed. When the lot is settlement pending and owes no custody-reserve payout, acknowledging the payout batch it owes locks the lot. The lot cannot reopen. The same acknowledgements on a lot closed at a loss leave it closed at a loss. The custody reserve stays outside BB. With the plugin off, BB does not call Electrum, and it does not watch the reserve address. Directing Electrum to send a payout stays under Not scheduled ([ADR-0006](../adr/0006-build-payout-transactions-in-rust.md)). After the lot locks, BB returns no further custody-reserve payout. An acquisition fee does not enter. A sale on the locked lot is in [sale](sale.md). An external sale on it is in [external sale](external-sale.md).

Worked lot: acknowledging the custody-reserve payout of 350,000 sats with an on-chain fee of 1,000 sats locks the lot. That 350,000 includes a withheld 30,000 entered after the payout was returned as 320,000. Acknowledging the 320,000 sats with no acquisition fee entered, and an on-chain fee of 1,000 sats, locks the lot. An acquisition fee of 30,000 sats does not enter. Acknowledging the payout batch of the 560,000 sats with an on-chain fee of 2,000 sats leaves the lot settlement pending.

The offered lot's send now of 1,000,000 sats for 80,000 fiat, with no acquisition fee, no custodial sats, and no send-later allocation: acknowledging that payout batch with an on-chain fee of 2,000 sats locks the lot.

## Closed at a loss

A lot closed at a loss still pays what it owes from the inventory wallet ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)). It asks for the acquisition fee, the reserve address, and the payout acknowledgements. A completed self-custody purchase and a send-now external sale still join its payout batch, paid in full. When it has custodial sats, a send-later allocation, or a withheld acquisition fee, BB returns one custody-reserve payout of those sats, paid in full. Sats spent beyond the lot's net sats are negative P2 profit. The lot stays closed at a loss. It does not lock. Referral commission sats are 0.

The worked lot in [sale](sale.md), closed at a loss after the P1C confirmation. Custodial sats are 120,250. The send-later allocation is 946,416 sats. P2 enters an acquisition fee of 30,000 sats. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. With the plugin off, P2 gives `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. BB returns one custody-reserve payout of 1,096,666 sats to that address. It does not call Electrum. P2 enters a mining fee of 1,000 sats. P2 profit sats are −31,000. Gross profit sats are −31,000. Referral commission sats are 0. The lot stays closed at a loss.

The worked lot in [external sale](external-sale.md), closed at a loss by send now of 946,416 sats for 59,151 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and send now of 120,250 sats for 4,810 fiat to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. A week after the lot opened, with the plugin off, BB returns one manual payout batch paying those allocations in full. P2 enters an on-chain fee of 2,000 sats. Those 2,000 are negative P2 profit. The lot stays closed at a loss.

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

Given the Electrum plugin is off, a recording Electrum adapter, an open inventory lot, and a returned manual payout batch for its completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when P2 enters an on-chain fee of 2,000 sats for that self-custody payout, the fee is recorded, the lot stays open, and the adapter was not called.

### `confirm_fiat` — self-custody purchase, plugin disabled

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off and a recording Electrum adapter, when P2 confirms fiat for a self-custody sale whose purchase pays 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result includes no payout, and the adapter was not called.

### `confirm_fiat` — custody-mode purchase, plugin disabled

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off and a recording Electrum adapter, when P2 confirms fiat for a custody-mode purchase, the result has no payout and no destination, and the adapter was not called.

### `custody_reserve_payout` — plugin disabled

`bitcoin_buddy::application::payouts::custody_reserve_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and the worked lot settlement pending with an acquisition fee of 30,000 sats, custodial sats 320,000, and the P1's 560,000 sats not yet paid to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when P2 gives `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, the result is no payout, and the adapter was not called. When that payout batch has been acknowledged with an on-chain fee of 2,000 sats, the result is one custody-reserve payout of 350,000 sats to that address. The 560,000 is not in it. The lot stays settlement pending. The adapter was not called. With no address, the result is no payout. With no acquisition fee entered, and that payout batch acknowledged with an on-chain fee of 2,000 sats, the result is 320,000 sats to that address. The lot stays settlement pending. When P2 then enters an acquisition fee of 30,000 sats, the result is 350,000 sats to that address. The withheld 30,000 is in it. The lot stays settlement pending. Standing alone, with an acquisition fee of 140,000 sats and that payout batch acknowledged with an on-chain fee of 2,000 sats, the result is 460,000 sats to that address. The lot stays settlement pending. Given the worked lot still open, the result is no payout. Given the worked lot closing, the result is no payout.

Given the offered lot, send later of 1,000,000 sats for 80,000 fiat, settlement pending, and no payout batch owed, with no acquisition fee entered, the result is 1,000,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. The lot stays settlement pending. The adapter was not called. With an acquisition fee of 30,000 sats entered before that payout is acknowledged, the result is 1,030,000 sats to that address. The lot stays settlement pending.

Given that offered lot, send now of 1,000,000 sats for 80,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, and an acquisition fee of 30,000 sats, before that payout batch is acknowledged, the result is no payout. After it is acknowledged with an on-chain fee of 2,000 sats, the result is 30,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. The 1,000,000 is not in it. The lot stays settlement pending. The adapter was not called. With no acquisition fee entered, after that batch is acknowledged with an on-chain fee of 2,000 sats, the result is no custody-reserve payout, and the lot is locked.

### `acknowledge_payout` — custody-reserve payout locks the lot

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and the worked lot's returned custody-reserve payout of 350,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, when P2 acknowledges that broadcast with an on-chain fee of 1,000 sats, the fee is recorded, the lot locks, a further custody-reserve payout is not returned, and the adapter was not called. Given that payout returned as 320,000 sats with no acquisition fee, and P2 then enters 30,000 sats, the payout is 350,000 sats to that address. Acknowledging it with an on-chain fee of 1,000 sats locks the lot. The withheld 30,000 is in that payout. No further custody-reserve payout is returned. Acknowledging the 320,000 sats with no acquisition fee entered, and an on-chain fee of 1,000 sats, locks the lot. An acquisition fee of 30,000 sats does not enter. Acknowledging the payout batch of the 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` with an on-chain fee of 2,000 sats leaves the lot settlement pending. The adapter was not called.

Given the offered lot's send now of 1,000,000 sats for 80,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, with no acquisition fee, no custodial sats, and no send-later allocation, when that payout batch is acknowledged with an on-chain fee of 2,000 sats, the lot locks, no custody-reserve payout is returned, and the adapter was not called.

### `inventory_wallet_balance` — plugin enabled

`bitcoin_buddy::application::payouts::inventory_wallet_balance`

Not scheduled. Given the Electrum plugin is on, `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, the result is that confirmed balance and no seed is read.

### `manual_payout_batch` — closed at a loss

`bitcoin_buddy::application::payouts::manual_payout_batch`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and a clock a week after the lot opened, when the lot is closed at a loss with send now of 946,416 sats for 59,151 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and send now of 120,250 sats for 4,810 fiat to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result is one manual payout batch paying 946,416 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and 120,250 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, and the adapter was not called. When P2 enters an on-chain fee of 2,000 sats for that batch, the fee is recorded and P2 profit sats are −2,000. The lot stays closed at a loss.

### `custody_reserve_payout` — closed at a loss

`bitcoin_buddy::application::payouts::custody_reserve_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and the lot closed at a loss after the P1C confirmation in [sale](sale.md), with custodial sats 120,250, a send-later allocation of 946,416 sats, and an acquisition fee of 30,000 sats, when P2 gives `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, the result is one custody-reserve payout of 1,096,666 sats to that address. The adapter was not called. When P2 enters a mining fee of 1,000 sats, the fee is recorded, P2 profit sats are −31,000, gross profit sats are −31,000, and referral commission sats are 0. The lot stays closed at a loss. It does not lock.

### `on_chain_fee` — plugin enabled

`bitcoin_buddy::application::payouts::acknowledge_payout`

Not scheduled. Directing Electrum to send a payout stays outside Specify ([ADR-0006](../adr/0006-build-payout-transactions-in-rust.md)). When that send is scheduled, the recorded fee is the one Electrum reports and P2 is not asked for a fee.
