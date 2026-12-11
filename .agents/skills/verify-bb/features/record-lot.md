# Record a lot

P2 records an inventory lot through Inventory, then Record a lot, in 7 steps: net sats, acquisition price, base price, fiat account, offered or not, comment, confirm. Confirm stores a `lot recorded` lot event and shows the lot on Inventory. With the Electrum plugin on, the confirm also shows a deposit address.

## Sub-features

- `lot-steps`: the 7 steps, each with its `n/7` prompt.
- `lot-comment`: a comment entered at 6/7 shows on the confirm and on the lot screen.
- `lot-confirm`: the summary, with the purchase cost worked out, then `Lot <n> recorded.`.
- `lot-deposit-address`: with `--deposit-address`, the confirm shows `Deposit address:`.
- `lot-offered`: 5/7 `Yes` asks for a screenshot. Not reachable in dev: it needs a file.
- `lot-fiat-forms`: split accounts, caps, and payment slots. Not built: 4/7 takes one fiat account as typed.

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
- **Comment (`lot-comment`).** Record another lot the same way, but at 6/7 send `1`. P2 gets `6/7 Enter the comment.`. `March buy` gets the confirm with `Comment: March buy` in place of `No comment`. After `1`, Inventory's `2` asks `Enter the lot number.`, because two lots are listed. `7` gets `That was not accepted.` above that prompt. `2` opens the lot screen, which shows `Comment: March buy`.
- **Deposit address (`lot-deposit-address`).** Launch with `--spot 8000000 --deposit-address bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` and record the lot above. The confirm shows `Deposit address: bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` between `No comment` and `1. Confirm`.
- **Offered (`lot-offered`).** At 5/7 send `1`. P2 gets `5/7 Send a screenshot of the base price.` and `0. Go back`. Any text gets `That was not accepted.` above that prompt. `0` returns to 5/7. Report the rest as skipped (file).

## Gotchas

- `--spot` must come before `--deposit-address`. `dev` takes no other order.
- The deposit address is kept in no lot event. The confirm screen is its only proof.
- 4/7 takes any text as the fiat account. The split, caps, and payment-slot menus in `docs/spec/inventory.md` are not built yet, and nothing answers `To be implemented.` for them.
- Amounts are typed without grouping, as in `8500000`. Replies show Indian grouping, as in `Rs. 85,00,000`.
- [baselines/lot-1.txt](../baselines/lot-1.txt) plays the first lot above: `$B play .agents/skills/verify-bb/baselines/lot-1.txt`.
