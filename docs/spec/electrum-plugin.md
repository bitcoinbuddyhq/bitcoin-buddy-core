# Electrum plugin

The Electrum plugin is off by default. BB does not store the inventory wallet's seed. The daemon is the signed upstream 4.8.1 tarball. When it is off, P2 completes every payout as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

Payout batches, custody-reserve payouts, acknowledgements, fees, and lock behavior are canonical in [payouts](payouts.md). This file owns only the Electrum-specific integration.

## Plugin on

With the plugin on, seeded `electrum_rpc_url = "auto"`, and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed.

This behavior is [not scheduled](../roadmap.md#not-scheduled). It is not a seam until the roadmap schedules it. Do not test it until then.

## RPC

`electrum_rpc_url` turns the plugin on. BB then reaches the local Electrum daemon over its JSON-RPC, and over nothing else. With `auto`, BB uses the Unix socket in the Electrum datadir. Otherwise the URL is an explicit loopback TCP URL. How P2 sets it, the daemon's RPC credentials, and what BB does when the daemon cannot be reached at start are open ([ISSUE.md](../../ISSUE.md)).

## Payout send

With the plugin on, BB tells the local Electrum daemon to send each due payout, except a restored lot's ([payouts](payouts.md#restored-lot)). The rest of this section is about a payout BB tells the daemon to send. When a payout is due is specified in [payouts](payouts.md). When P2 asks for a payout batch before it is due, the daemon is told to send the amounts not already sent. Amounts already sent are not sent again. When Pay now and the automatic clock take the same allocation together, the daemon is told to send it once. A second Pay now does not send it again. The automatic send still happens on its day while an earlier batch is unacknowledged. A payout batch and a custody-reserve payout are each a payout. Electrum builds and signs the transaction. The on-chain fee Electrum reports is recorded. P2 is not asked for a fee. BB does not read a seed. BB does not return a manual payout. That acknowledgement is the acknowledge-a-payout command in [payouts](payouts.md). The command omits the fee argument. The fee recorded when the daemon reported it stays. The lock rules are the ones in [payouts](payouts.md). An uncovered custody-reserve payout fee records the figures in [payouts](payouts.md). The write that records a sent batch tells each self-custody P1 in it that the sats are sent ([payouts](payouts.md#the-p1-is-told)). The worked sends are the send-through-Electrum seam.

When the daemon signs nothing for Pay now or answers with an error, BB records nothing and does not retry that Pay now. BB tells P2, who can use Pay now again. The sale allocations still fall due on their day.

## Restart

Android stops Termux processes, so BB can stop at any point of a payout send. BB sends a payout in three steps, in this order ([ADR-0066](../adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md)):

1. BB tells the daemon to sign the payout transaction, without broadcasting it or adding it to the inventory wallet's history. BB gets the signed transaction, its txid, and its on-chain fee from the daemon.
2. BB appends the sent lot event, which carries all three ([lot](lot.md)). BB appends no other lot event to that lot between step 1 and this write.
3. BB tells the daemon to add that transaction to the inventory wallet's history, and then to broadcast it.

BB records one transaction per payout and never builds another. A transaction the daemon signed and BB did not record is never broadcast. When the daemon returns no signed transaction for a payout that has fallen due, BB records no payout, and the payout stays due ([payouts](payouts.md#restart)).

The broadcast-again command repeats step 3, with the same transaction, for each recorded transaction the daemon does not report as confirmed. The clock sends it when BB starts, and every hour after that. An answer that the daemon already has the transaction counts as sent. P2's acknowledgement does not stop it. Broadcasting a transaction again does not send the payout again.

Before BB tells the daemon to sign a payout, it tells the daemon to add every recorded transaction the daemon does not report as confirmed. BB tells the daemon to sign only after every add succeeds, so two payouts never spend the same coins. An error or no answer to one of these adds has the same result as the daemon signing nothing. No stop sends a payout twice or loses one.

The fixture daemon stands in for the local Electrum daemon at the Electrum RPC port. It signs each payout as the next txid a case gives it, and records each sign, add, and broadcast in order. It can hold its answer to one of them, give none, or answer with an error. It reports 0 confirmations for a transaction unless a case gives another number.

## Seams

### Command: send through Electrum — plugin enabled

With the Electrum plugin on, a payout falls due: the clock makes a payout batch due, P2 uses Pay now, P2 acknowledges a payout batch, or P2 gives the reserve address. The effect under test is what BB tells the daemon to send.

This runs with Code item `electrum-send` ([roadmap](../roadmap.md)).

Given the Electrum plugin is on and a fixture daemon that reports an on-chain fee of 2,000 sats, when an open lot has one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` due 168 hours after the lot was recorded, the daemon is told to send that output, the recorded fee is 2,000 sats, P2 is not asked for a fee, no seed is read, and the lot stays open. No manual payout is returned. When P2 acknowledges that batch, that acknowledgement is the acknowledge-a-payout command in [payouts](payouts.md). It omits the fee argument. The lot stays open. Given a clock before those 168 hours, when P2 asks for that lot's payout batch, the daemon is told to send that output, the recorded fee is 2,000 sats, and no manual payout is returned. Before those 168 hours, a send-now external sale of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` records. A clock 168 hours after the lot was recorded, tells the daemon to send that send-now output only. The 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` are not sent again. When Pay now and the clock 168 hours after the lot was recorded take those sats together, the daemon is told to send them once. A second Pay now does not send them again.

Given a lot recorded on 1 March at 15:00 and a send-now sale of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, the daemon signs nothing for Pay now on 8 March at 14:55. At 14:58 P2 records a second send-now sale of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. At 15:00 BB tells the daemon to sign one batch with both outputs, and Payouts lists `1. Lot 1 — 100,000 sats`. Standing alone, the daemon signs nothing for Pay now on 2 March at 15:00 and answers again at 15:30. Before 8 March at 15:00 BB tells the daemon to sign once, for that Pay now, and Payouts shows `There is no payout batch.` above its rows. At 15:00 BB tells the daemon to sign a batch of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and Payouts lists `1. Lot 1 — 50,000 sats`.

Given a lot recorded on 1 March at 15:00, P2 records a send-now sale of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` on 2 March. The daemon signs nothing at 15:00 on 8 March or at any hourly retry through 14:00 on 15 March. On 9 March P2 records another send-now sale of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. At 15:00 on 15 March the daemon answers. BB tells it to sign one batch with both outputs. Payouts shows `Choose the payout batch to open.`, `1. Lot 1 — 100,000 sats`, and `0. Go back`.

Given the worked lot settlement pending before those 168 hours, without Pay now, the daemon is not told to send its payout batch of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. When that batch is due 168 hours after the lot was recorded, and the daemon reports 2,000 sats, that fee is recorded and the lot stays settlement pending. When P2 acknowledges that payout batch, that acknowledgement is the acknowledge-a-payout command in [payouts](payouts.md). It omits the fee argument. The recorded fee stays 2,000 sats. The lot stays settlement pending. The custody-reserve payout becomes due when that batch is acknowledged, P2 has given `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, and the lot has custodial sats, a send-later allocation, or an entered acquisition fee. BB tells the daemon to send it at that moment. The acquisition fee of 30,000 was entered before that moment, so the payout is 350,000 sats. The daemon reports 1,000 sats, that fee is recorded, and the lot stays settlement pending. When P2 acknowledges that custody-reserve payout, that acknowledgement is the acknowledge-a-payout command. It omits the fee argument. The recorded fee stays 1,000 sats. The lot locks. A further custody-reserve payout is not sent. Standing alone, no acquisition fee has been entered when the daemon sends, so that payout is 320,000 sats. Entering 30,000 after that send does not record. The payout stays 320,000 sats. No further custody-reserve payout is sent. Acknowledging those 320,000 sats omits the fee argument and locks the lot. No seed is read.

Given the loss-close lot with send-now allocations of 946,416 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and 120,250 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when that batch is due and the daemon reports 2,000 sats, both outputs are sent, P2 profit sats are −2,000, and the lot stays closed at a loss. Standing alone, that lot has an entered acquisition fee of 30,000 sats, no custodial sats, and no send-later allocation. None of that fee is withheld from the lot. The payout batch is acknowledged, P2 has given `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, and the 30,000 was entered before the custody-reserve send. BB tells the daemon to send 30,000 sats to that address. Those send-now allocations are not in it. No manual payout is returned. Given the other loss-close lot, when its custody-reserve payout of 1,096,666 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` is due and the daemon reports 1,000 sats, P2 profit sats are −31,000, gross profit sats are −31,000, referral commission sats are 0, and the lot stays closed at a loss. Acknowledging either broadcast through the acknowledge-a-payout command omits the fee argument and does not lock the lot. P2 is not asked for a fee. No seed is read.

Given the Electrum plugin is on and an open restored lot with one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when its payout batch falls due, the result is one manual payout batch for that sale allocation and destination, and the daemon is not told to sign. Acknowledging it with the fee argument omitted does not acknowledge it. Acknowledging it with an on-chain fee of 2,000 sats acknowledges it, and the lot stays open. Standing alone, that batch was sent as txid `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` before the backup was made. After the restore, the daemon is told to add and broadcast `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` and is not told to sign, and acknowledging that batch omits the fee argument. Standing alone, the worked lot is a restored lot, settlement pending, with its payout batch acknowledged and no acquisition fee entered. When P2 gives `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, the result is one manual payout of 320,000 sats to that address, and the daemon is not told to sign. Standing alone, that purchase is on a lot recorded after the restore. When its payout batch falls due, the daemon is told to send it.

Given the Electrum plugin is on and the worked self-custody P1's completed purchase of 560,000 sats on the worked lot, when that payout batch falls due and the daemon signs it, BB sends that P1 the purchase-complete message of [payouts](payouts.md#command-acknowledge-a-payout--the-p1-is-told). When P2 acknowledges that batch, BB sends that P1 nothing. Standing alone, the daemon signs nothing when that batch falls due, and BB sends that P1 nothing. One hour later the daemon signs it, and BB sends that P1 that message once. Standing alone, BB stops right after the write that records the sent batch, and starts again. The daemon is told to broadcast that batch's transaction, and that P1 gets that message once. Standing alone, the worked lot is a restored lot, so BB returns that batch and sends that P1 nothing. When P2 acknowledges it with an on-chain fee of 2,000 sats, BB sends that P1 that message.

### Command: send through Electrum — restart

With the Electrum plugin on, a payout batch falls due, and the clock sends the retry-due-payouts command and the broadcast-again command. BB stops at one point of the send and starts again on the same database file with the same fixture daemon. The effect under test is what BB tells the daemon to sign, add, and broadcast.

This runs with Code item `electrum-send` ([roadmap](../roadmap.md)).

Given the Electrum plugin is on, an open lot with one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a clock 168 hours after the lot was recorded, and a fixture daemon that signs that payout batch first as txid `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` and then as txid `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`, each with an on-chain fee of 2,000 sats, when that batch falls due, the daemon signs `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` and holds its answer, and BB stops. After BB starts again, the daemon signs `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`, the recorded fee is 2,000 sats, and the daemon is told to add and broadcast `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb`. `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` is never broadcast.

Standing alone, a fault at the persistence port stops BB right after the write that appends that batch sent as `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`. After BB starts again, the daemon is told to add and broadcast `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`, and is not told to sign. The recorded fee is 2,000 sats.

Standing alone, the daemon broadcasts `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` and holds its answer, and BB stops. After BB starts again, the daemon is told to add and broadcast `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`, and answers the broadcast with the error `txn-already-in-mempool`. The daemon is not told to sign, and that batch stays sent.

Standing alone, the daemon answers the broadcast of `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` with the error `mempool min fee not met`, and P2 acknowledges that batch. A clock one hour later tells the daemon to add and broadcast `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`. Once the daemon reports 1 confirmation for `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`, a clock one hour later does not.

Standing alone, the daemon gives no answer when that batch falls due. Nothing is recorded. A clock one hour later, when the daemon answers again, sends that batch.

Standing alone, that batch is sent as `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`, and a second open lot's payout batch falls due. The daemon is told to add `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` before it is told to sign the second batch.

Standing alone, that batch is sent as `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`, and a second open lot's payout batch of 50,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` falls due. The daemon answers the add of `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` with the error `could not add transaction` and is not told to sign the second batch. One hour later the daemon adds `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` and is told to sign the second batch. It signs as `bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb` and is told to add and broadcast it.

### Command: reach the daemon — plugin enabled

BB starts with `electrum_rpc_url` set, and a payout falls due. The effect under test is where BB sends the daemon's calls.

This runs with Code item `electrum-rpc` ([roadmap](../roadmap.md)).

Given seeded `electrum_rpc_url = "auto"`, a fake Electrum daemon on the Unix socket in a seeded Electrum datadir, and an open lot with one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, when that batch falls due 168 hours after the lot was recorded, the fake daemon is told through that socket to sign that output, and then to add and broadcast the transaction it signed. No seed is read. Standing alone, given `electrum_rpc_url = "http://127.0.0.1:7777"` and the fake daemon on that port, the same calls reach that port.
