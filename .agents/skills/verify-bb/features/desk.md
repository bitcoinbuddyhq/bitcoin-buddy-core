# Desk, Reports, and Payouts

P2's Desk shows Status (spot, saleable sats, open sales, reserved fiat, purchase cost left) and Backups ([backups.md](./backups.md)). Its other rows, the main menu's Payouts and Reports, and Open sales with no sale are covered here too.

## Sub-features

- `desk-status`: Status with a spot, and with none.
- `desk-minimum`: Default minimum buy: its prompt, the amounts it refuses, a confirm that a lot or a sale blocks, and a new minimum.
- `desk-later`: Wallet and Phone. Not built: `To be implemented.`.
- `main-payouts`: Payouts. Not built: `To be implemented.`.
- `main-reports`: Reports. Not built: `To be implemented.`.
- `main-no-sale`: Open sales with no open sale.

## How to get to it (user POV)

- P2: `menu`, then `6` (Desk), `2` (Payouts), `5` (Reports), or `1` (Open sales).

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`, and nothing recorded yet, unless a step says otherwise.

- **No open sale (`main-no-sale`).** As P2: `menu`, then `1`. P2 gets `There is no open sale.` above the main menu.
- **Payouts and Reports (`main-payouts`, `main-reports`).** `2` and `5` each get `To be implemented.` above the main menu, which still shows `2. Payouts (0)`.
- **Desk.** `6` gets `1. Status`, `2. Default minimum buy`, `3. Wallet`, `4. Phone`, `5. Backups`, `0. Go back`.
- **Status (`desk-status`).** `1` gets `Spot: Rs. 90,00,000 per bitcoin`, `Saleable sats: 0`, `Open sales: 0`, `Reserved fiat: Rs. 0`, `Purchase cost left: Rs. 0`, `0. Go back`. Other digits show Status again.
- **Later rows (`desk-later`).** `0` returns to Desk from Status. Then `3` and `4` each get `To be implemented.` above Desk.
- **Default minimum buy (`desk-minimum`).** From Desk, `2` gets `Enter the default minimum buy, like 2,500.` and `0. Go back`. `999` gets `That is below the lowest default minimum buy of Rs. 1,000.` above the prompt, `50001` gets `That is above the maximum buy of Rs. 50,000.`, and `abc` gets `That was not accepted.` `2500` gets `Default minimum buy set.` above Desk. `$B db "select * from default_minimum_buy;"` shows 2500. A P1 whose default trade amount was lower now has 2500 in `p1`.
- **Default minimum buy, blocked (`desk-minimum`).** With lot 1 open, `2500` on that prompt gets `A lot is open.` above it. With a sale open on lot 1 too, it gets `There is an open sale.`, then `A lot is open.`
- **Status with a sale.** With lot 1 and Asha's Rs. 10,000 sale open ([buy.md](./buy.md)), Status shows `Saleable sats: 891,068`, `Open sales: 1`, `Reserved fiat: Rs. 10,000`, `Purchase cost left: Rs. 75,000`.
- **Status with no spot.** On a launch with no `--spot`, Status starts `There is no spot now.`.

## Gotchas

- `2. Payouts (0)` is a fixed count until Code item `payout-batch` lands.
- Set the default minimum buy before you record a lot. While a lot is offered or open, every confirm is blocked. The line for an offer that waits needs an offered lot, which dev can't record.
