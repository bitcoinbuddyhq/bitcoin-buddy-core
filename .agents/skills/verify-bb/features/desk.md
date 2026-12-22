# Desk, Reports, and Payouts

P2's first message on a fresh desk gets the desk currency pick, which stays until P2 picks. P2's Desk shows Status (spot, saleable sats, open sales, reserved fiat, purchase cost left) and Backups ([backups.md](./backups.md)). Its other rows, the main menu's Payouts and Reports, and Open sales with no sale are covered here too.

## Sub-features

- `desk-currency-pick`: the pick on a fresh desk, the texts that repeat it, a pick, and the pick across a restart.
- `desk-status`: Status with a spot, and with none.
- `desk-minimum`: Default minimum buy: its prompt, the amounts it refuses, a confirm that a lot or a sale blocks, and a new minimum.
- `desk-later`: Wallet and Phone. Not built: `To be implemented.`.
- `main-payouts`: Payouts with no payout batch and no custody-reserve payout, and its rows not built yet: `To be implemented.`.
- `payout-batches`: the payout batches P2 has not acknowledged, and one batch with each address and its sats.
- `acknowledge-payout`: Acknowledge on a payout batch: the on-chain fee, a confirm, and the batch gone from Payouts.
- `custody-reserve-payout`: the custody-reserve payout a lot owes: its reserve address, a changed one, its return, and its acknowledgement.
- `electrum-send`: with the Electrum plugin on, Pay now and the acknowledgement send each payout through the fixture daemon, and Acknowledge asks for no fee.
- `main-reports`: Reports. Not built: `To be implemented.`.
- `main-no-sale`: Open sales with no open sale.

## How to get to it (user POV)

- P2, on a fresh desk: any message, then `1` (US dollars) or `2` (Indian rupees).
- P2: `menu`, then `6` (Desk), `2` (Payouts), `5` (Reports), or `1` (Open sales).

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`, and nothing recorded yet, unless a step says otherwise.

- **Desk currency pick (`desk-currency-pick`).** Right after launch, as P2: `menu` gets `Pick the desk currency. It cannot be changed later.`, `1. US dollars`, `2. Indian rupees`. `hello`, `9`, `0`, and `menu` each get it again. Run `$B restart`, then `2` gets `Desk currency set to Indian rupees.` above the main menu, which shows `1. Open sales (0)`. `$B db "select * from desk_currency;"` prints `1|rupees`. `menu` then gets the main menu. Every step below needs this pick.
- **No open sale (`main-no-sale`).** As P2: `menu`, then `1`. P2 gets `There is no open sale.` above the main menu.
- **Reports (`main-reports`).** `5` gets `To be implemented.` above the main menu.
- **Payouts (`main-payouts`).** `2` gets `1. Payout batches`, `2. Custody-reserve payouts`, `3. Referral payout`, `4. Broadcast with Electrum`, `0. Go back`. `1` gets `There is no payout batch.` above those rows, `2` gets `There is no custody-reserve payout.` above them, and `3` and `4` each get `To be implemented.` above them. `0` gets the main menu.
- **Payout batches (`payout-batches`).** After Pay now in [inventory.md](./inventory.md), `menu` shows `2. Payouts (1)`. `2`, then `1` gets `Choose the payout batch to open.`, `1. Lot 1 — 158,932 sats`, `0. Go back`. `1` gets `Lot 1 — payout batch of 158,932 sats`, `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh — 108,932 sats`, `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 50,000 sats`, `1. Acknowledge`, `2. Mark one paid`, `3. Payment failed`, `0. Go back`. `2` and `3` each get `To be implemented.` above that screen. `0` gets the list, and `0` again gets Payouts.
- **Acknowledge (`acknowledge-payout`).** From Payouts, `1`, then `1` opens that batch again. There `1` gets `Enter the on-chain fee in sats.`, `0. Go back`. `abc` gets `That was not accepted.` above the prompt. `2000` gets `Acknowledge this payout batch of lot 1.`, `Payout batch: 158,932 sats`, `On-chain fee: 2,000 sats`, `2. Confirm`, `0. Go back`. `1` repeats that confirm. `0` gets the prompt, and `2,000` gets that confirm again. `2` gets `Payout batch of 158,932 sats acknowledged.` above Payouts. `menu` shows `2. Payouts (0)`. `$B db "select fields from lot_event where kind = 'payout acknowledgement';"` shows one row with an on-chain fee of 2000.
- **Reserve address (`custody-reserve-payout`).** On a launch of its own with [baselines/lot-1.txt](../baselines/lot-1.txt) played, record a send-now external sale of `50000` sats for `4000` to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, a send-later one of `500000` sats for `81000` ([external-sale.md](./external-sale.md)), and an acquisition fee of `30,000` ([inventory.md](./inventory.md)). `menu` shows `2. Payouts (1)`. `2`, then `2` gets `Choose the custody-reserve payout to open.`, `1. Lot 1 — 530,000 sats`, `0. Go back`. `1` gets `Enter lot 1's reserve address, a new address outside the inventory wallet.`, `0. Go back`. `lnbc1qfixture` gets `That was not accepted.` above the prompt. `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` gets `Confirm this reserve address for lot 1.`, that address, `Custodial sats: 0`, `Send-later sats: 500,000`, `Acquisition fee: 30,000 sats`, `1. Confirm`, `0. Go back`. `1` gets `Reserve address recorded.`, `Lot 1 — custody-reserve payout of 530,000 sats`, `No payout is returned yet. Acknowledge each payout batch of this lot first.`, the same three source lines, `Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, `1. Change the reserve address`, `0. Go back`.
- **Change the reserve address (`custody-reserve-payout`).** `1` gets the prompt again. `bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3` gets its confirm, and `1` gets `Reserve address recorded.` above the payout with that address.
- **Return it (`custody-reserve-payout`).** Pay now on the lot screen gets `Payout batch of 50,000 sats returned. It is in Payouts.`, and `menu` shows `2. Payouts (2)`. Acknowledge that batch as above, with `2000`. P2 gets `Payout batch of 50,000 sats acknowledged.`, then `Custody-reserve payout of 530,000 sats returned. It is in Payouts.`, above Payouts.
- **Acknowledge it (`custody-reserve-payout`).** `2`, then `1` gets `Lot 1 — custody-reserve payout of 530,000 sats`, the three source lines, `Reserve address: bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3`, `1. Acknowledge`, `0. Go back`. `1` gets `Enter the on-chain fee in sats.`, `0. Go back`. `abc` gets `That was not accepted.` above the prompt. `1000` gets `Acknowledge this custody-reserve payout of lot 1.`, `Custody-reserve payout: 530,000 sats`, `On-chain fee: 1,000 sats`, `2. Confirm`, `0. Go back`. `1` repeats that confirm. `2` gets `Custody-reserve payout of 530,000 sats acknowledged.` above Payouts. `menu` shows `2. Payouts (0)`. `$B db "select kind, fields from lot_event where kind in ('reserve address', 'custody-reserve payout', 'payout acknowledgement');"` shows both addresses in the order given, the batch's acknowledgement with an on-chain fee of 2000, one custody-reserve payout, then its acknowledgement with an on-chain fee of 1000.
- **Return it as the address is confirmed (`custody-reserve-payout`).** On a launch of its own with lot 1, record only a send-later external sale of `850000` sats for `85000`. Open its custody-reserve payout and send `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. The confirm has `Acquisition fee: none`, then `Confirm returns this payout. Its address and the acquisition fee cannot change after that.` above `1. Confirm`. `1` gets `Custody-reserve payout of 850,000 sats returned.` above that payout, which has `1. Acknowledge`. The lot screen has no `6. Acquisition fee`.
- **Sent with the plugin on (`electrum-send`).** On a launch of its own with `--spot 9000000 --deposit-address bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` and [baselines/lot-1.txt](../baselines/lot-1.txt) played, record the two external sales and the acquisition fee of the reserve-address step above, and give `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` as there. `menu`, `3`, `2`, `7` gets `Payout batch of 50,000 sats sent. It is in Payouts.` above the lot screen without its `7` row. `menu` shows `2. Payouts (2)`. `2`, `1` gets `1. Lot 1 — 50,000 sats`, and `1` gets that batch with `1. Acknowledge`. `1` gets `Payout batch of 50,000 sats acknowledged.` above Payouts, with no fee prompt. `2`, `1` gets `Lot 1 — custody-reserve payout of 530,000 sats`, the three source lines, the reserve address, `1. Acknowledge`, `0. Go back`. `1` gets `Custody-reserve payout of 530,000 sats acknowledged.` above Payouts, with no fee prompt. `menu` shows `2. Payouts (0)`, and Archive lists `Lot 1: locked`. `$B db "select kind, fields from lot_event where kind in ('payout batch', 'custody-reserve payout', 'payout acknowledgement');"` shows the batch and the custody-reserve payout each with `sent` and an on-chain fee of 2000, and both acknowledgements with an on-chain fee of null.
- **Desk.** `6` gets `1. Status`, `2. Default minimum buy`, `3. Wallet`, `4. Phone`, `5. Backups`, `0. Go back`.
- **Status (`desk-status`).** `1` gets `Spot: Rs. 90,00,000 per bitcoin`, `Saleable sats: 0`, `Open sales: 0`, `Reserved fiat: Rs. 0`, `Purchase cost left: Rs. 0`, `0. Go back`. Other digits show Status again.
- **Later rows (`desk-later`).** `0` returns to Desk from Status. Then `3` and `4` each get `To be implemented.` above Desk.
- **Default minimum buy (`desk-minimum`).** From Desk, `2` gets `Enter the default minimum buy, like 2,500.` and `0. Go back`. `999` gets `That is below the lowest default minimum buy of Rs. 1,000.` above the prompt, `50001` gets `That is above the maximum buy of Rs. 50,000.`, and `abc` gets `That was not accepted.` `2500` gets `Default minimum buy set.` above Desk. `$B db "select * from default_minimum_buy;"` shows 2500. A P1 whose default trade amount was lower now has 2500 in `p1`.
- **Default minimum buy, blocked (`desk-minimum`).** With lot 1 open, `2500` on that prompt gets `A lot is open.` above it. With a sale open on lot 1 too, it gets `There is an open sale.`, then `A lot is open.`
- **Status with a sale.** With lot 1 and Asha's Rs. 10,000 sale open ([buy.md](./buy.md)), Status shows `Saleable sats: 891,068`, `Open sales: 1`, `Reserved fiat: Rs. 10,000`, `Purchase cost left: Rs. 75,000`.
- **Status with no spot.** On a launch with no `--spot`, Status starts `There is no spot now.`.

## Gotchas

- Dev makes the automatic payout batch too, with the plugin off. BB returns it to Payouts at the first weekly boundary after P2 confirmed the fiat or recorded the send-now external sale. A lot's first boundary is 168 hours after it was recorded.
- A custody-reserve payout counts in `2. Payouts (n)` from the moment the lot owes it, before it has a reserve address.
- Set the default minimum buy before you record a lot. While a lot is offered or open, every confirm is blocked. The line for an offer that waits needs an offered lot, which dev can't record.
