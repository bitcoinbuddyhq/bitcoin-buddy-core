# Payouts

This file owns payout batches, custody-reserve payouts, payout acknowledgements, and their fees. Settlement is on-chain now. BB is not tied to on-chain. An external wallet builds and signs each payout transaction ([ADR-0039](../adr/0039-an-external-wallet-builds-and-signs-every-transaction.md)). The optional Electrum integration is in [electrum plugin](electrum-plugin.md). Inventory-lot state and accounting are in [lot](lot.md).

## Manual payout batch

With the plugin off, P2 sends the bitcoin from the inventory wallet outside BB and then acknowledges the broadcast. About once a week, with the Electrum plugin off, BB returns one manual payout batch for each inventory lot that has completed self-custody purchases not yet paid, or a send-now external sale not yet paid. A lot's automatic batches are due seven calendar days after the lot opened, at the time of day it opened, and then every seven calendar days after that, at that time of day ([ADR-0049](../adr/0049-a-payout-week-is-seven-calendar-days.md)). An ask does not move those days. Becoming settlement pending or closed at a loss does not make a payout batch due. It is due on those days, or when P2 uses Pay now. P2 can ask for that lot's payout batch before it is due. BB returns the amounts not already in a returned batch. Taking a sale allocation into a payout batch is one step. Each sale allocation is in at most one payout batch. Amounts already returned are not in the automatic batch. When Pay now and the automatic clock take the same allocation together, one batch contains it and the other does not. A second Pay now for that same allocation returns no batch for it. A lot with nothing unpaid returns no batch. It does not call Electrum. Each purchase in the batch is paid its sale allocation to its destination. Each send-now external sale is paid its sale allocation to its recipient address ([external sale](external-sale.md)). Another lot is never in it. When the lot has sats left, the on-chain fee comes out of that lot before gross profit. On a lot closed at a loss, a fee beyond the lot's net sats is negative P2 profit.

Seeded example: destination `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, 50,000 sats. Send-now recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, 50,000 sats.

A lot that opened on 1 March at 15:00, on the phone's local calendar, is due on 8 March at 15:00. That local time exists once on 8 March. A clock at 8 March 14:59 returns no batch. A clock at 8 March 15:00 returns it. When that calendar springs forward or falls back on a day between those dates, the due time stays 15:00. The next automatic batch is due on 15 March at 15:00. The phone's timezone does not change. A lot that opened at 2:30, on a due date whose local clock skips from 2:00 to 3:00, is due at 3:00. A clock at 3:00 returns the batch. A lot that opened at 1:30, on a due date whose local clock repeats the hour from 1:00 to 2:00, is due at the first 1:30. A clock at the first 1:29 returns no batch. A clock at the first 1:30 returns the batch.

## Payout acknowledgement

P2 acknowledges a payout broadcast. With the plugin off, P2 enters the on-chain fee for every payout transaction, including a self-custody payout ([ADR-0037](../adr/0037-p2-enters-the-mining-fee-only-when-electrum-is-off.md)). With the plugin on, BB tells the local Electrum daemon to send the payout, and the recorded fee is the one Electrum reports. P2 still acknowledges the broadcast and is not asked for a fee ([electrum plugin](electrum-plugin.md)).

Acknowledging a payout batch does not lock an open lot. Acknowledging the custody-reserve payout is the acknowledgement that can complete a settlement-pending lot's lock. A lot can have more than one payout batch returned or sent and not yet acknowledged. The automatic batch still returns or sends on its day while an earlier batch is unacknowledged. `acknowledge_payout` acknowledges one of those batches. Acknowledging one leaves the others unacknowledged.

Seeded example, plugin off: the lot is open, and P2 enters an on-chain fee of 2,000 sats for its self-custody payout. The lot stays open.

## Custody-reserve payout

Once every payout batch the lot owes is acknowledged, BB returns one custody-reserve payout for a settlement-pending lot, and for a lot closed at a loss, when the lot has custodial sats, a send-later allocation, or a withheld acquisition fee ([ADR-0011](../adr/0011-one-payout-batch-per-lot.md), [ADR-0022](../adr/0022-p2-chooses-send-now-or-send-later.md), [ADR-0034](../adr/0034-p2-gives-the-reserve-address-when-the-payout-is-returned.md)). Those sats move together, one sum, to one fresh external reserve address P2 gives. A send-now allocation is not in it. A self-custody sale allocation is not in it. When the lot has sats left, the on-chain fee comes out of that lot before gross profit.

With the plugin off, BB does not call Electrum. An open lot and a closing lot return no payout. A lot whose payout batch is still unacknowledged returns no payout. Giving no address returns no payout. A lot with none of those three payout sources returns no payout. A return to a settlement-pending lot leaves it settlement pending and unacknowledged. A loss-closed lot returns one when it has custodial sats, a send-later allocation, or a withheld acquisition fee, and that return leaves it closed at a loss ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)).

Entering the acquisition fee before the custody-reserve payout is acknowledged includes the withheld total in that same payout. An acquisition fee does not enter once the lot is locked.

Reserve address: `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`.

The worked lot in [sale](sale.md), settlement pending, with an acquisition fee of 30,000 sats. Custodial sats are 320,000. The P1's 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` are not yet paid. P2 gives the reserve address. No payout is returned. When that payout batch has been acknowledged with an on-chain fee of 2,000 sats, BB returns one custody-reserve payout of 350,000 sats to the reserve address. The 560,000 is not in it. The lot stays settlement pending.

With no address, no payout is returned. With no acquisition fee entered, and that payout batch acknowledged with an on-chain fee of 2,000 sats, the payout is 320,000 sats to the reserve address. P2 can then enter an acquisition fee of 30,000 sats, and the payout is 350,000 sats. Standing alone, with an acquisition fee of 140,000 sats and that payout batch acknowledged with an on-chain fee of 2,000 sats, the payout is 460,000 sats.

The offered lot in [external sale](external-sale.md), send later of 1,000,000 sats for 80,000 fiat, is settlement pending and owes no payout batch. P2 gives the reserve address. With no acquisition fee entered, BB returns 1,000,000 sats to it. With an acquisition fee of 30,000 sats entered before that payout is acknowledged, BB returns 1,030,000 sats.

That offered lot with a send-now external sale of 1,000,000 sats for 80,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` is settlement pending and has an acquisition fee of 30,000 sats. Before that payout batch is acknowledged, no custody-reserve payout is returned. After it is acknowledged with an on-chain fee of 2,000 sats, BB returns 30,000 sats to the reserve address. The 1,000,000 is not in it. With no acquisition fee entered, that acknowledgement returns no custody-reserve payout and locks the lot.

## Lock

The lot locks from settlement pending once P2 has acknowledged every payout batch it owes and, when the lot has one, the custody-reserve payout. Acknowledging that custody-reserve payout records the on-chain fee. Acknowledging a payout batch leaves a settlement-pending lot settlement pending while a custody-reserve payout is still owed. When the lot owes no custody-reserve payout, acknowledging its last required payout batch locks it. The lot cannot reopen. A loss-closed lot stays closed at a loss after its acknowledgements.

The custody reserve stays outside BB. BB neither watches nor controls it. The withheld acquisition fee there is P2's, outside the custodial-sat count, and BB does not verify that P2 holds custodial sats 1:1 across the inventory wallet and the custody reserve. With the plugin off, BB does not call Electrum, and it does not watch the reserve address. With the plugin on, the send is in [electrum plugin](electrum-plugin.md). After the lot locks, BB returns no further custody-reserve payout.

Worked lot: acknowledging the custody-reserve payout of 350,000 sats with an on-chain fee of 1,000 sats locks the lot. That payout includes a withheld 30,000 entered after the payout was first returned as 320,000. Acknowledging the 320,000 sats with no acquisition fee entered, and an on-chain fee of 1,000 sats, also locks the lot. An acquisition fee of 30,000 sats does not enter. Acknowledging the payout batch of 560,000 sats with an on-chain fee of 2,000 sats leaves the lot settlement pending.

The offered lot's send-now sale of 1,000,000 sats for 80,000 fiat, with no acquisition fee, no custodial sats, and no send-later allocation, locks when its payout batch is acknowledged with an on-chain fee of 2,000 sats.

## Loss close

A lot closed at a loss still pays what it owes from the inventory wallet ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)). It asks for the acquisition fee, reserve address, and payout acknowledgements. A completed self-custody purchase and a send-now external sale still join its payout batch, paid in full. When it has custodial sats, a send-later allocation, or a withheld acquisition fee, BB returns one custody-reserve payout of those sats, paid in full. Sats spent beyond the lot's net sats are negative P2 profit. The lot stays closed at a loss and does not lock. Referral commission sats are 0.

The worked lot in [lot](lot.md), closed at a loss after the P1C confirmation, has custodial sats of 120,250, a send-later allocation of 946,416 sats, and an acquisition fee of 30,000 sats. Nothing remains in the lot, so those 30,000 come from other inventory-wallet sats. With the plugin off, P2 gives the reserve address. BB returns one custody-reserve payout of 1,096,666 sats. P2 enters a mining fee of 1,000 sats. P2 profit sats are −31,000, gross profit sats are −31,000, and referral commission sats are 0. The lot stays closed at a loss.

The worked lot in [external sale](external-sale.md), closed at a loss by send-now sales of 946,416 sats and 120,250 sats, returns one manual payout batch seven calendar days after it opened, at the time of day it opened. P2 enters an on-chain fee of 2,000 sats. Those 2,000 sats are negative P2 profit. The lot stays closed at a loss.

## Uncovered custody-reserve payout fee

A recovered lot can owe a custody-reserve payout whose on-chain fee is larger than the sats left after sale allocations and payout-batch fees. The payout's outputs stay paid in full. The part of the fee the lot cannot cover comes from other inventory-wallet sats. Gross profit sats and P2 profit sats are the negative of that excess, and of an acquisition fee taken from those other sats. Referral commission sats are 0. The lot still locks when P2 acknowledges that broadcast ([ADR-0040](../adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md)). When nothing is left after that fee, an entered acquisition fee comes from those other sats and is in the payout.

Standing alone, with the plugin off: custodial sats are 500,000. Sats left after sale allocations and payout-batch fees are 500. The custody-reserve payout is 500,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. P2 acknowledges that broadcast with an on-chain fee of 1,000 sats. The payout stays 500,000 sats. Gross profit sats are −500. P2 profit sats are −500. Referral commission sats are 0. The lot locks. With an acquisition fee of 30,000 sats entered, nothing remains in the lot after the mining fee, so those 30,000 come from other inventory-wallet sats. The payout is 530,000 sats. Gross profit sats are −30,500. P2 profit sats are −30,500. Referral commission sats are 0. The lot locks.

With the plugin on, the daemon reports an on-chain fee of 1,000 sats and P2 acknowledges that broadcast. P2 is not asked for a fee. The same figures are recorded ([electrum plugin](electrum-plugin.md)).

## Seams

### `manual_payout_batch` — plugin disabled

`bitcoin_buddy::application::payouts::manual_payout_batch`

The test waits until Specify is done ([roadmap](../roadmap.md)).

A lot that opened on 1 March at 15:00, on the phone's local calendar, is not due at 8 March 14:59. It is due at 8 March 15:00. That local time exists once on 8 March. When that calendar springs forward or falls back on a day between those dates, the due time stays 15:00. The next automatic batch is due on 15 March at 15:00. The phone's timezone does not change. A lot that opened at 2:30, on a due date whose local clock skips from 2:00 to 3:00, is due at 3:00. A lot that opened at 1:30, on a due date whose local clock repeats the hour from 1:00 to 2:00, is due at the first 1:30. A clock at the first 1:29 returns no batch. A clock at the first 1:30 returns the batch.

Given the Electrum plugin is off, a recording Electrum adapter, and a clock seven calendar days after the lot opened, at the time of day it opened, when an inventory lot has one completed self-custody purchase not yet paid, 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the result is one manual payout batch for that sale allocation and destination, and the adapter was not called. When the lot has one send-now external sale not yet paid, 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, and no unpaid self-custody purchase, the result is one manual payout batch for that sale allocation and recipient, and the adapter was not called. When the lot has both unpaid allocations, the result is one batch paying both outputs, and the adapter was not called. Given a clock before those seven calendar days, when P2 asks for that lot's payout batch and the lot has the completed self-custody purchase of 50,000 sats not yet paid, the result is that same batch, and the adapter was not called. Before those seven calendar days, a send-now external sale of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` records. A clock seven calendar days after the lot opened, at the time of day it opened, returns one batch for that send-now sale only. The 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` are not in it. The adapter was not called. When the lot has nothing unpaid and P2 asks, the result is no payout batch. When Pay now and the clock seven calendar days after the lot opened, at the time of day it opened, take the 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` together, one batch contains those sats and the other does not. A second Pay now for those sats returns no batch for them. The adapter was not called.

### `acknowledge_payout` — plugin disabled

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, an open inventory lot, and a returned manual payout batch for a completed self-custody purchase of 50,000 sats, when P2 enters an on-chain fee of 2,000 sats, the fee is recorded, the lot stays open, and the adapter was not called. Given that batch still unacknowledged, and a second returned batch for a send-now external sale of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, acknowledging the send-now batch with an on-chain fee of 2,000 sats records that fee and leaves the self-custody batch unacknowledged. The lot stays open.

### `custody_reserve_payout` — plugin disabled

`bitcoin_buddy::application::payouts::custody_reserve_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and the worked lot settlement pending before those seven calendar days, with an acquisition fee of 30,000 sats, custodial sats 320,000, and the P1's 560,000 sats not yet in a payout batch, without Pay now, that payout batch is not returned. When P2 gives the reserve address, the result is no payout, and the adapter was not called. When that payout batch has been acknowledged with an on-chain fee of 2,000 sats, the result is one custody-reserve payout of 350,000 sats to that address. The 560,000 is not in it. The lot stays settlement pending. The adapter was not called. With no address, the result is no payout. With no acquisition fee entered, and that payout batch acknowledged with an on-chain fee of 2,000 sats, the result is 320,000 sats. When P2 then enters an acquisition fee of 30,000 sats, the result is 350,000 sats. Standing alone, with an acquisition fee of 140,000 sats, the result is 460,000 sats.

Given the offered lot, send later of 1,000,000 sats for 80,000 fiat, settlement pending, and no payout batch owed, with no acquisition fee entered, the result is 1,000,000 sats to the reserve address. With an acquisition fee of 30,000 sats entered before that payout is acknowledged, the result is 1,030,000 sats.

Given that offered lot, send now of 1,000,000 sats for 80,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, and an acquisition fee of 30,000 sats, before that payout batch is acknowledged the result is no payout. After it is acknowledged with an on-chain fee of 2,000 sats, the result is 30,000 sats to the reserve address. The 1,000,000 is not in it. With no acquisition fee entered, the acknowledgement returns no custody-reserve payout and locks the lot.

### `acknowledge_payout` — custody-reserve payout locks the lot

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and the worked lot's returned custody-reserve payout of 350,000 sats, when P2 acknowledges that broadcast with an on-chain fee of 1,000 sats, the fee is recorded, the lot locks, a further custody-reserve payout is not returned, and the adapter was not called. Given that payout returned as 320,000 sats with no acquisition fee, and P2 then enters 30,000 sats, the payout is 350,000 sats. Acknowledging it with an on-chain fee of 1,000 sats locks the lot. An acquisition fee does not enter after the lot locks. Acknowledging the payout batch of 560,000 sats with an on-chain fee of 2,000 sats leaves the lot settlement pending. The adapter was not called.

Given the offered lot's send-now sale of 1,000,000 sats for 80,000 fiat, with no acquisition fee, no custodial sats, and no send-later allocation, when that payout batch is acknowledged with an on-chain fee of 2,000 sats, the lot locks, no custody-reserve payout is returned, and the adapter was not called.

### `manual_payout_batch` — closed at a loss

`bitcoin_buddy::application::payouts::manual_payout_batch`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off, a recording Electrum adapter, and a clock seven calendar days after the lot opened, at the time of day it opened, when the lot is closed at a loss with send-now allocations of 946,416 sats and 120,250 sats, the result is one manual payout batch paying both allocations, and the adapter was not called. When P2 enters an on-chain fee of 2,000 sats for that batch, the fee is recorded and P2 profit sats are −2,000. The lot stays closed at a loss.

### `custody_reserve_payout` — closed at a loss

`bitcoin_buddy::application::payouts::custody_reserve_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the Electrum plugin is off and the lot is closed at a loss after the P1C confirmation in [lot](lot.md), with custodial sats 120,250, a send-later allocation of 946,416 sats, and an acquisition fee of 30,000 sats, when P2 gives the reserve address, the result is one custody-reserve payout of 1,096,666 sats. The adapter was not called. When P2 enters a mining fee of 1,000 sats, the fee is recorded, P2 profit sats are −31,000, gross profit sats are −31,000, and referral commission sats are 0. The lot stays closed at a loss and does not lock.

### `acknowledge_payout` — uncovered custody-reserve payout fee

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until the code list reaches this item ([roadmap](../roadmap.md)).

Given the Electrum plugin is off and a recovered lot with custodial sats 500,000 and 500 sats left after sale allocations and payout-batch fees, when P2 acknowledges its custody-reserve payout of 500,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` with an on-chain fee of 1,000 sats, the payout stays 500,000 sats, gross profit sats are −500, P2 profit sats are −500, referral commission sats are 0, and the lot locks. The adapter was not called. With an acquisition fee of 30,000 sats entered, the payout is 530,000 sats, gross profit sats are −30,500, P2 profit sats are −30,500, and referral commission sats are 0. The lot locks.
