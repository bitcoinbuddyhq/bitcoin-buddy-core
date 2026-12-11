# Desk, Reports, and Payouts

P2's Desk shows Status (spot, saleable sats, open sales, reserved fiat, purchase cost left) and Backups ([backups.md](./backups.md)). Its other rows, the main menu's Payouts and Reports, and Open sales with no sale are covered here too.

## Sub-features

- `desk-status`: Status with a spot, and with none.
- `desk-later`: Default minimum buy, Wallet, and Phone. Not built: `To be implemented.`.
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
- **Status (`desk-status`).** `1` gets `Spot: Rs. 90,00,000 per bitcoin`, `Saleable sats: 0`, `Open sales: 0`, `Reserved fiat: Rs. 0`, `Purchase cost left: Rs. 0`, `0. Go back`. Other digits show Status again. `0` shows Desk.
- **Later rows (`desk-later`).** `0` returns to Desk from Status. Then `2`, `3`, and `4` each get `To be implemented.` above Desk.
- **Status with a sale.** With lot 1 and Asha's Rs. 10,000 sale open ([buy.md](./buy.md)), Status shows `Saleable sats: 891,068`, `Open sales: 1`, `Reserved fiat: Rs. 10,000`, `Purchase cost left: Rs. 75,000`.
- **Status with no spot.** On a launch with no `--spot`, Status starts `There is no spot now.`.

## Gotchas

- `2. Payouts (0)` is a fixed count until Code item `payout-batch` lands.
- Default minimum buy is fixed at 1,000 until Code item `default-minimum-buy` lands.
