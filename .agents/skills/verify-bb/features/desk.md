# Desk, Reports, and Payouts

P2's Desk shows Status (spot, saleable sats, open sales, reserved fiat, purchase cost left) and Backups ([backups.md](./backups.md)). Its other rows, the main menu's Payouts and Reports, and Open sales with no sale are covered here too.

## Sub-features

- `desk-status`: Status with a spot, and with none.
- `desk-minimum`: Default minimum buy, its prompt, and the refusals while a sale, an offer, or a lot is still for sale.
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
- **Default minimum buy (`desk-minimum`).** `0` returns to Desk from Status. On a launch with nothing recorded, `2` gets `Default minimum buy: Rs. 1,000`, `Enter the default minimum buy, like 2,500.`, `0. Go back`. `999` repeats it with `The default minimum buy is at least Rs. 1,000.` above. `2500` gets `Default minimum buy set.` above Desk, and `db "select * from desk;"` shows `1|2500`. `2` then shows `Rs. 2,500` on the prompt's first line. With a lot recorded, `2500` repeats the prompt with `A lot is open.` above, or `A lot is offered.`.
- **Later rows (`desk-later`).** From Desk, `3` and `4` each get `To be implemented.` above Desk.
- **Status with a sale.** With lot 1 and Asha's Rs. 10,000 sale open ([buy.md](./buy.md)), Status shows `Saleable sats: 891,068`, `Open sales: 1`, `Reserved fiat: Rs. 10,000`, `Purchase cost left: Rs. 75,000`.
- **Status with no spot.** On a launch with no `--spot`, Status starts `There is no spot now.`.

## Gotchas

- `2. Payouts (0)` is a fixed count until Code item `payout-batch` lands.
- Set the default minimum buy before recording a lot. An open or offered lot refuses it.
