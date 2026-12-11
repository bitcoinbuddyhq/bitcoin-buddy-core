# Record a lot

P2 records an inventory lot through Inventory, then Record a lot, in 7 steps: net sats, acquisition price, base price, fiat account, offered or not, comment, confirm. Confirm stores a `lot recorded` lot event and shows the lot on Inventory.

## Sub-features

- `lot-steps`: the 7 steps, each with its `n/7` prompt.
- `lot-confirm`: the summary, with the purchase cost worked out, then `Lot <n> recorded.`.
- `lot-inventory`: Inventory lists the lot with its state, sats, and purchase cost.

## How to get to it (user POV)

- P2: `menu`, then `3` (Inventory), then `1` (Record a lot).

## Driving it with bb.sh

Preconditions:

- A launch with any flags and no lot recorded yet, so this lot is `Lot 1`.

- **Open Record a lot.** Run `$B say +910000000000 menu`, then `3`. P2 gets `1. Record a lot`, `2. Open a lot`, `3. Archive`, `0. Go back`. Then `1` gets `1/7 Enter the sats to sell.`.
- **Fill the steps.** Send each value as P2 and check P2's reply:
  - `1000000`: `2/7 Enter the acquisition price per bitcoin, like 92,00,000.`
  - `8500000`: `3/7 Enter the base price per bitcoin, like 95,00,000.`
  - `8800000`: `4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.`
  - `p2@upi`: `5/7 Offer this lot to your friends?`, then `1. Yes`, `2. No`, `0. Go back`.
  - `2`: `6/7 Add a comment? You can skip it.`, then `1. Enter`, `2. Skip`, `0. Go back`.
  - `2`: `7/7 Confirm this lot.`, then `Net sats: 1,000,000`, `Acquisition price: Rs. 85,00,000 per bitcoin`, `Purchase cost: Rs. 85,000`, `Base price: Rs. 88,00,000 per bitcoin`, `Fiat account: p2@upi`, `Not offered`, `No comment`, `1. Confirm`, `0. Go back`.
- **Confirm.** Run `$B say +910000000000 1`. P2 gets `Lot 1 recorded.`, `Lot 1: open`, `Lot Opening: 1,000,000 sats, Rs. 85,000 purchased`, `Current: 1,000,000 sats left, Rs. 85,000 to recover`, then the Inventory rows.
- **Check the lot ledger.** Run `$B db "select lot, kind, fields from lot_event;"`. It prints one `1|lot recorded|` row whose fields hold `"net_sats":1000000`, `"offered":false`, `"purchase_cost":85000`, and `"fiat_account":"p2@upi"`.

## Gotchas

- `5/7` `1. Yes` (offered) asks for a screenshot, which is a file. The terminal can't send files, so an offered lot can't be recorded here.
- Step 4 here takes one fiat account. Split accounts, caps, and payment slots are in `docs/spec/inventory.md` and are not mapped yet.
- With `--deposit-address`, the Electrum plugin is on and Confirm shows a deposit address (`docs/spec/electrum-plugin.md`). That variant is not mapped yet.
- Amounts are typed without grouping, as in `8500000`. Replies show Indian grouping, as in `Rs. 85,00,000`.
