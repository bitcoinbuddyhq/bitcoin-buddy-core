# Electrum plugin

The Electrum plugin is off by default. BB does not store the inventory wallet's seed. The daemon is the signed upstream 4.8.1 tarball. When it is off, P2 completes every payout that BB has not already sent as a manual payout from the inventory wallet. When it is on, BB talks only to a local Electrum daemon and never reads a seed.

Payout batches, custody-reserve payouts, acknowledgements, fees, and lock behavior are canonical in [payouts](payouts.md). This file owns only the Electrum-specific integration.

## Plugin on

With the plugin on and a fixture daemon that returns confirmed `0.001` BTC, BB reports that confirmed balance and does not read a seed.

This behavior is [not scheduled](../roadmap.md#not-scheduled). It is not a seam until the roadmap schedules it. Do not test it until then.

## Turn it on

P2 turns the plugin on and off in Signal, at Desk → Phone → Electrum on or off ([menu](menu.md)), which sends the turn-on-Electrum or the turn-off-Electrum command. BB keeps whether it is on in its database ([backup](backup.md)). Until P2 turns it on, it is off.

A change applies from BB's next call, with no restart. With the plugin off, BB calls no daemon. A payout already sent stays sent, and BB broadcasts it again only once the plugin is on.

A sent payout can still be missing from the inventory wallet, when Electrum stopped before it added it. If P2 then spends the same coins by hand, that payout never confirms. So Turn off warns P2. Before BB turns the plugin off, it asks the daemon for the confirmations of each sent payout, in the order it recorded them. The reply names each payout with none, acknowledged or not. At the first one with no answer, or with an error other than that the transaction is not in the wallet, BB asks no more. The reply then says that BB cannot tell, and names none, because BB keeps no record of confirmations. The plugin is off in every case. When the plugin is already off, Turn off asks the daemon nothing and names no payout. A payout that P2 replaced or sent by hand outside BB never confirms, so each Turn off names it.

## RPC

BB reaches the local Electrum daemon over its JSON-RPC, and over nothing else. It reads only Electrum's default data directory, `~/.electrum`, and calls the daemon only on the Unix socket there, `~/.electrum/daemon_rpc_socket`. P2 leaves Electrum's own `rpcport`, `rpcsock`, and `rpcsockpath` settings unset, or that socket may not open. BB takes no TCP port. Another app on the phone could take the port while the daemon is stopped, and then give BB a deposit address of its own, or get the login. Only Termux can open the socket.

The daemon takes no call without a login ([`daemon.py`](https://github.com/spesmilo/electrum/blob/4.8.1/electrum/daemon.py), `authenticate`). It keeps the login as `rpcuser` and `rpcpassword` in `~/.electrum/config`. For each call, BB reads both there and sends them as HTTP Basic authentication. BB keeps no copy of them and writes them in no log.

BB names no wallet and sends no wallet password in a call. Electrum then uses the wallet it has loaded, and BB does not check which one that is. With another wallet loaded, BB pays from that wallet and shows its address. So each time the daemon starts, P2 loads the inventory wallet in it, as its only wallet, and unlocks it. P2 starts the daemon with no other wallet's name. Until a wallet is loaded and unlocked, the daemon answers a sign with an error.

A call has no answer when the daemon cannot be reached, when `~/.electrum/config` has no login, when the whole answer has not arrived within 5 seconds, or when the answer is not a JSON-RPC result or error.

When BB starts with the plugin on, it asks for the daemon's `version` before it connects to signal-cli, so that the wait for the daemon does not move a sale expiry ([clock](clock.md#clock-driver)). With no answer, or an error, BB writes one line on stderr and starts with the plugin on. Each due payout that BB tells the daemon to send then stays due, as when the daemon signs nothing ([Payout send](#payout-send)).

These are the Electrum 4.8.1 methods behind each call at the Electrum RPC port. Each is in [`commands.py`](https://github.com/spesmilo/electrum/blob/4.8.1/electrum/commands.py).

| BB asks for | Electrum method | What BB takes from the answer |
|---|---|---|
| A deposit address | `is_synchronized`, then `getunusedaddress` | The address. `null` is no address. Until the first answers `true`, the wallet may not know of sats an address has received, as after P2 restores it from its seed. BB then takes no address, and does not ask for one. Electrum gives the same address until sats arrive at it or a payment request names it, so two lots can show one address. |
| A signed payout | `paytomany` with `unsigned` true, then `deserialize`, then `signtransaction` | `paytomany` chooses the coins and the fee, and gives an unsigned transaction. `deserialize` gives the sats of its inputs and outputs, and the on-chain fee is the difference. `signtransaction` gives the signed transaction in hex. None of the three broadcasts it or adds it to the wallet's history. |
| Add a transaction to the wallet's history | `addtransaction` | A txid or `false`. Both count as added. |
| Broadcast a transaction | `broadcast` | Nothing. |
| A transaction's confirmations | `get_tx_status` | `confirmations`. For a transaction that is not in the wallet, Electrum answers with an error, and BB takes that transaction as not confirmed. |

No method gives the txid of a transaction that is only signed. BB computes it from the signed transaction.

BB sends `paytomany` each amount in bitcoin, as text, and no fee, so Electrum's own fee setting applies. When `signtransaction` gives an answer that is not a complete transaction in hex, as a watch-only wallet does, the daemon has signed nothing.

`addtransaction` answers `false` when the wallet holds a transaction from the network that spends the same coins ([`address_synchronizer.py`](https://github.com/spesmilo/electrum/blob/4.8.1/electrum/address_synchronizer.py), `add_transaction`). This happens after P2 replaces a payout transaction outside BB, such as by a fee bump. BB counts it as added, because those coins are already spent in the wallet ([ADR-0066](../adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md)).

## Payout send

With the plugin on, BB tells the local Electrum daemon to send each due payout, except a restored lot's ([payouts](payouts.md#restored-lot)). The rest of this section is about a payout BB tells the daemon to send. When a payout is due is specified in [payouts](payouts.md). When P2 asks for a payout batch before it is due, the daemon is told to send the amounts not already sent. Amounts already sent are not sent again. When Pay now and the automatic clock take the same allocation together, the daemon is told to send it once. A second Pay now does not send it again. The automatic send still happens on its day while an earlier batch is unacknowledged. A payout batch and a custody-reserve payout are each a payout. Electrum builds and signs the transaction. The on-chain fee Electrum reports is recorded. P2 is not asked for a fee. BB does not read a seed. BB does not return a manual payout. That acknowledgement is the acknowledge-a-payout command in [payouts](payouts.md). The command omits the fee argument. The fee recorded when the daemon reported it stays. The lock rules are the ones in [payouts](payouts.md). An uncovered custody-reserve payout fee records the figures in [payouts](payouts.md). The write that records a sent batch tells each self-custody P1 in it that the sats are sent ([payouts](payouts.md#the-p1-is-told)). The worked sends are the send-through-Electrum seam.

When the daemon signs nothing for Pay now or answers with an error, BB records nothing and does not retry that Pay now. BB tells P2, who can use Pay now again. The sale allocations still fall due on their day.

## Restart

Android stops Termux processes, so BB can stop at any point of a payout send. BB sends a payout in three steps, in this order ([ADR-0066](../adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md)):

1. BB tells the daemon to sign the payout transaction, without broadcasting it or adding it to the inventory wallet's history. BB gets the signed transaction and its on-chain fee from the daemon, and computes its txid ([RPC](#rpc)).
2. BB appends the sent lot event, which carries all three ([lot](lot.md)). BB appends no other lot event to that lot between step 1 and this write.
3. BB tells the daemon to add that transaction to the inventory wallet's history, and then to broadcast it.

BB records one transaction per payout and never builds another. A transaction the daemon signed and BB did not record is never broadcast. When the daemon returns no signed transaction for a payout that has fallen due, BB records no payout, and the payout stays due ([payouts](payouts.md#restart)).

The broadcast-again command repeats step 3, with the same transaction, for each recorded transaction the daemon does not report as confirmed. The clock sends it when BB starts, and every hour after that. An answer that the daemon already has the transaction counts as sent. P2's acknowledgement does not stop it. Broadcasting a transaction again does not send the payout again.

When P2 replaces a transaction outside BB, Electrum drops it from the wallet, with each transaction that spends its change. One of those can be a payout BB recorded. It cannot confirm while the replacement stands, but Electrum would take it back, and a later payout could then spend its change, which does not exist. So before BB adds a recorded transaction again, it asks for the confirmations of each transaction that one spends an output of. When Electrum answers that one of them is not in the wallet, BB asks `is_synchronized`. On `true`, BB asks about that one again, because the wallet may have learned of it between those two answers. When it is still not in the wallet, BB skips the recorded transaction: it neither adds nor broadcasts it that time. Until Electrum answers `true`, the wallet may not know of that one yet, as after P2 restores it from its seed. So any other answer counts as no answer to the add. So does an error of another kind, or no answer, about a confirmation. The broadcast-again command then still broadcasts the transaction, because only a skip holds it back. BB takes recorded transactions in the order it recorded them, and asks this about each one after it has added the ones before it.

A payout can also spend a deposit that is not confirmed, because waiting for each deposit would hold payouts back. When the deposit's sender then replaces it, such as by a fee bump, that payout cannot confirm, and BB skips it in the same way.

When BB skips a payout this way, P2 pays it by hand, once the replacement has confirmed. P2 sends it from the inventory wallet with the same outputs, and acknowledges it in BB if P2 has not yet. Its recorded fee stays the first transaction's, so P2 profit sats leave out a difference between the two fees.

Before BB tells the daemon to sign a payout, it tells the daemon to add every recorded transaction the daemon does not report as confirmed, except the ones it skips. BB tells the daemon to sign only after every one of these adds succeeds, so two payouts never spend the same coins. An error or no answer to one of these adds has the same result as the daemon signing nothing. No stop sends a payout twice or loses one.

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

A payout falls due with the plugin on, or P2 or the clock sends another command that calls the daemon. The effect under test is what a fake Electrum daemon at the wire is asked, and what BB records from its answers.

This runs with Code item `electrum-rpc` ([roadmap](../roadmap.md)).

Given the plugin on, a seeded home folder whose `.electrum/config` holds `rpcuser` `user` and `rpcpassword` `fixture`, a fake Electrum daemon on the Unix socket `.electrum/daemon_rpc_socket` there that takes only that login, and an open lot with one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, that batch falls due 168 hours after the lot was recorded. The fake is asked, in this order:

1. `paytomany`, with outputs `[["bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh", "0.0005"]]`, `unsigned` true, and no fee, no wallet, and no password. It answers `cHNidP8fixture`.
2. `deserialize` of `cHNidP8fixture`. It answers one input of 100,000 sats and outputs of 48,000 and 50,000 sats.
3. `signtransaction` of `cHNidP8fixture`. It answers with the signed transaction below.
4. `addtransaction` of that signed transaction.
5. `broadcast` of that signed transaction.

```
0200000000010111111111111111111111111111111111111111111111111111111111111111110000000000fdffffff0280bb000000000000160014751e76e8199196d454941c45d1b3a323f1433bd650c3000000000000160014311564348890e005880a9bc834aaa5884f1b593201010100000000
```

The fake answers `get_tx_status` with `confirmations` 1 for `1111111111111111111111111111111111111111111111111111111111111111`, which that transaction spends from, and `is_synchronized` with `true`, unless a case says otherwise. The recorded txid is `50c3a3f0ae043385c5b0e9514d4dbab67cdd01305fb489f7d48a4c28316144e4`, and the recorded fee is 2,000 sats. No seed is read. Standing alone, `rpcport` is 7777 in `.electrum/config`, and a listener on that port gets no connection.

Standing alone, the fake answers each `get_tx_status` for that txid with the error `Transaction not in wallet.` A clock one hour later asks it to add and broadcast that transaction again. It then answers with `confirmations` 1, and a clock one hour after that asks for neither.

In each of these cases, standing alone, nothing is recorded and the batch stays due, and a clock one hour later, when the fake answers as above, sends it: nothing listens on that socket; `.electrum/config` is not there; `rpcpassword` in it is `other`, so the fake answers status 403; `paytomany` answers with the error `Password required. Unlock the wallet, or add a --password option to your command`; `paytomany` answers status 200 with an HTML page; the fake holds its answer to `paytomany` for more than 5 seconds; `signtransaction` answers `cHNidP8fixture`.

Standing alone, that batch is sent, and a second open lot's payout batch falls due while the fake reports 0 confirmations for the first. The fake answers `addtransaction` with `false`. It is then asked for the second batch's `paytomany`.

Standing alone, that batch is sent, and then a second open lot's payout batch of 20,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` is sent as txid `238c399aecb9153d0f2f66fe26879a37782b066e692a521d67c5790fd0d624c2`, which spends the first one's 48,000 sats of change:

```
02000000000101e4446131284c8ad4f789b45f3001dd7cb6ba4d4d51e9b0c5853304aef0a3c3500000000000fdffffff02204e000000000000160014e8df018c7e326cc253faac7e46cdc51e68542c429065000000000000160014751e76e8199196d454941c45d1b3a323f1433bd601010100000000
```

The fake answers `get_tx_status` for both with the error `Transaction not in wallet.`, and `addtransaction` of the first with `false`. When a third open lot's payout batch falls due, the fake is asked to add the first, is not asked to add the second, and is asked for the third batch's `paytomany`. A clock one hour later asks it to add and broadcast the first, and neither for the second. Then the fake takes the first: it answers `addtransaction` of it with its txid, and from then on `get_tx_status` of it with `confirmations` 0. A clock one hour later asks it to add and broadcast the first, and then the second.

Standing alone, P2 uses Pay now on lot 2, whose batch of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is sent as the first of those two transactions, and then on lot 1, whose batch of 20,000 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` is sent as the second. The fake reports 0 confirmations for both. A clock one hour later asks it to add and broadcast the first, and then the second.

Standing alone, that first batch is sent, and the fake then answers `get_tx_status` with the error `Transaction not in wallet.` for it and for `1111111111111111111111111111111111111111111111111111111111111111`, as after P2 replaces a payout made in Electrum by hand, or a deposit's sender replaces it. When a second open lot's payout batch falls due, the fake is not asked to add the first, and is asked for the second batch's `paytomany`. A clock one hour later asks it neither to add nor to broadcast the first.

Standing alone, that first batch is sent, and the fake then answers `get_tx_status` with that error for the same two, and `is_synchronized` with `false`, as after P2 restores the inventory wallet. When a second open lot's payout batch falls due, the fake is asked neither to add the first nor for `paytomany`, and the second batch stays due. Then the fake answers `is_synchronized` with `true`, and `get_tx_status` with `confirmations` 1 for `1111111111111111111111111111111111111111111111111111111111111111`. A clock one hour later asks it to add the first before it asks for the second batch's `paytomany`.

Standing alone, that first batch is sent, and the fake then answers `get_tx_status` with that error for it, and once for `1111111111111111111111111111111111111111111111111111111111111111`, and `is_synchronized` with `true`. It answers the next `get_tx_status` for `1111111111111111111111111111111111111111111111111111111111111111` with `confirmations` 1. When a second open lot's payout batch falls due, the fake is asked to add the first before it is asked for the second batch's `paytomany`.

Standing alone, that first batch is sent, and the fake then answers `get_tx_status` for it with the error `Transaction not in wallet.`, and for `1111111111111111111111111111111111111111111111111111111111111111` with the error `wallet not loaded`. When a second open lot's payout batch falls due, the fake is asked neither for `is_synchronized`, nor to add the first, nor for `paytomany`, and the second batch stays due. The result is the same when the fake closes the connection with no answer to `get_tx_status` for `1111111111111111111111111111111111111111111111111111111111111111`. In each, a clock one hour later asks it to broadcast the first, and not to add it.

Standing alone, that first batch is sent, and the fake then answers `addtransaction` with the error `could not add transaction`. A clock one hour later asks it to add and broadcast the first.

Standing alone, P2 brings Record a lot to its confirm. The fake answers `is_synchronized` with `true`. It is then asked for `getunusedaddress` and answers `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, and the confirm shows that deposit address. When it answers `null`, the confirm says that Electrum gave no deposit address ([menu](menu.md)). Standing alone, the fake answers `is_synchronized` with `false`. It is not asked for `getunusedaddress`, and the confirm says the same.

### Command: start with the Electrum plugin

BB starts with the plugin on in its database.

This runs with Code item `electrum-rpc` ([roadmap](../roadmap.md)).

Given nothing on the Unix socket, `bitcoin-buddy` starts, writes `The Electrum daemon did not answer. The Electrum plugin stays on.` on stderr, and answers a `trade` from a P1 with the P1 menu. When the fake daemon in the seam above is there, it is asked for `version`, and BB writes no such line. Standing alone, nothing listens at the signal-cli port. That daemon is asked for `version`, and then `bitcoin-buddy` stops with an error.
