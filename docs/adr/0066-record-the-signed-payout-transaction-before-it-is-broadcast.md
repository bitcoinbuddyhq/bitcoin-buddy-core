# Record the signed payout transaction before it is broadcast

Android stops Termux processes, and the spec had the daemon sign and broadcast in one call before BB appended the sent lot event, so a stop between them would leave the payout due and Electrum would build a second transaction from other coins. BB has the daemon sign without broadcasting, appends the sent lot event carrying the signed transaction, its txid, and its on-chain fee, and broadcasts only after that write. It broadcasts that same transaction until the daemon reports a confirmation, whatever the daemon answers and whether or not P2 has acknowledged the payout, because repeating one transaction cannot pay twice.

## Considered options

- Append the sent lot event after the broadcast. A stop between the two sends the payout twice.
- Append an intent before one sign-and-broadcast call, and match the wallet's history against the payout's outputs when BB starts. Two payouts of the same sats to the same destination look alike, and an intent with no match cannot be told from a broadcast the wallet has not seen yet.
- Have the daemon add the transaction to the wallet's history when it signs. A stop before the write leaves a transaction there that BB never recorded and cannot name, holding coins no payout can spend.
- Stop broadcasting once P2 acknowledges. A transaction the network refused or dropped would be lost.
- Refuse P2's acknowledgement until the daemon accepts the broadcast. The network refuses a transaction P2 replaced, and one whose outputs are all spent, so P2 could never acknowledge that payout.
- Record P2's acknowledgement and the custody-reserve payout it makes due in one write. The acknowledgement would fail whenever the daemon cannot sign, so BB records it alone and the clock retries the payout.

## Consequences

The lot ledger is append-only, so it keeps each signed transaction. After P2 replaces a payout transaction outside BB, such as by a fee bump, BB does not rebuild the payout, and the recorded on-chain fee stays the first transaction's. Electrum then refuses to add the first transaction to the wallet's history again. BB counts that as added, because the wallet already holds the replacement that spends those coins, and as an error it would stop every later payout. A payout can spend the change of an earlier transaction, and cannot confirm if P2 replaces the earlier one. BB does not add or broadcast that payout while the wallet does not hold the earlier one, so that no later payout spends change that does not exist. P2 then pays that payout by hand, and its recorded on-chain fee stays the first transaction's too. BB still never builds or signs a transaction ([ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md)).
