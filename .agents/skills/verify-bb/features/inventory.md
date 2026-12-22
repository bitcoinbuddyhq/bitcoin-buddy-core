# Inventory and a lot's screen

P2's Inventory lists each lot that is not locked with its state, then its opening and current figures. Archive lists each locked lot the same way. Open a lot shows one lot's screen with its prices, fiat accounts, and comment, and rows for External sale and Lot sales. Acquisition fee joins them while the lot takes one, and Pay now while the lot has sats to pay that have not fallen due. The other rows are not built yet.

## Sub-features

- `inventory-list`: each lot's three lines, then the Inventory rows. A locked lot is not listed.
- `lot-screen`: Open a lot shows the lot directly when there is one, or asks for the lot number.
- `lot-sales`: each sale and external sale on the lot, with its state.
- `acquisition-fee`: the sats, then a confirm, entered once, while the lot is closing, settlement pending, or closed at a loss.
- `pay-now`: one payout batch of everything unpaid on the lot.
- `lot-later-rows`: Edit the base price, Remove an external sale, and Remove lot. Not built: `To be implemented.`.
- `inventory-archive`: each locked lot's three lines, or that there is no locked lot.

## How to get to it (user POV)

- P2: `menu`, `3` (Inventory), then `2` (Open a lot) or `3` (Archive).

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`, [baselines/p1-asha.txt](../baselines/p1-asha.txt) and [baselines/lot-1.txt](../baselines/lot-1.txt) played, and Asha's Rs. 10,000 sale open ([buy.md](./buy.md) up to the pay screen).

- **List (`inventory-list`).** As P2: `menu`, `3`. P2 gets `Lot 1: open`, `Lot Opening: 1,000,000 sats, Rs. 85,000 purchased`, `Current: 891,068 sats left, Rs. 75,000 to recover`, a blank line, then `1. Record a lot`, `2. Open a lot`, `3. Archive`, `0. Go back`.
- **Lot screen (`lot-screen`).** `2` gets those three lines, then `Base price: Rs. 88,00,000`, `Acquisition price: Rs. 85,00,000`, `Fiat account:`, `p2@upi`, a blank line, `1. External sale`, `2. Lot sales`, `3. Edit the base price`, `4. Remove an external sale`, `5. Remove lot`, `0. Go back`. A lot with several fiat accounts shows `Fiat accounts:`, then one line for each. With caps, a line is like `p2-upi1@fixture: Rs. 45,000 left of Rs. 45,000`. A lot with payment slots shows `Payment slots:`, with lines like `p2-upi1@fixture, Rs. 46,480: free`, or `: taken`.
- **Lot sales (`lot-sales`).** `2` gets `Sales on lot 1:`, `Asha — Rs. 10,000, 108,932 sats, open`, `0. Go back`. After she marks I've paid, her row ends `I've paid`, and after P2 confirms the fiat, `completed`. External sales show as `External sale — Rs. 4,000, 50,000 sats, send now` ([external-sale.md](./external-sale.md)). `0` returns to the lot screen.
- **Later rows (`lot-later-rows`).** `3`, `4`, and `5` each get `To be implemented.` above the lot screen.
- **Acquisition fee (`acquisition-fee`).** Asha's sale is still open here. Once P2 confirms its fiat, the external sale below makes the lot settlement pending, not closing. While lot 1 is open, `6` repeats its screen. Record a send-later external sale on it of `500000` sats for `75000` ([external-sale.md](./external-sale.md)). The lot screen starts `Lot 1: closing` and has `6. Acquisition fee` above `0. Go back`. `6` gets `Enter the acquisition fee in sats.` and `0. Go back`. `00` and `1.5` each get `That was not accepted.` above it. `30,000` gets `Confirm this acquisition fee on lot 1.`, `Sats: 30,000`, `1. Confirm`, `0. Go back`. `1` gets `Acquisition fee of 30,000 sats recorded.`, then the lot screen without its `6` row. `$B db "select fields from lot_event where kind = 'acquisition fee';"` shows one row, `{"sats":30000}`.
- **Pay now (`pay-now`).** On a launch of its own, with the same preconditions, `menu`, `3`, `2` opens the lot screen, and `7` repeats it. As P2, confirm Asha's fiat ([buy.md](./buy.md)). `menu`, `3`, `2` again, and the lot screen has `7. Pay now` above `0. Go back`. Record a send-now external sale of `50000` sats for `4000` to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` ([external-sale.md](./external-sale.md)). `7` gets `Payout batch of 158,932 sats returned. It is in Payouts.`, then the lot screen without its `7` row. `7` again repeats that screen. `$B db "select fields from lot_event where kind = 'payout batch';"` shows one row with two allocations. [desk.md](./desk.md) opens that batch in Payouts.
- **Archive (`inventory-archive`).** `0`, then `3` gets `There is no locked lot.` above the Inventory list.
- **A locked lot (`inventory-archive`).** On a launch of its own with [baselines/lot-1.txt](../baselines/lot-1.txt) played, record a send-now external sale of `1000000` sats for `85000` to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` ([external-sale.md](./external-sale.md)). `7` on the lot screen gets `Payout batch of 1,000,000 sats returned. It is in Payouts.` Acknowledge that batch with `2000` ([desk.md](./desk.md)). `menu`, `3` gets only `1. Record a lot`, `2. Open a lot`, `3. Archive`, `0. Go back`. `2` gets `There is no lot to open.` above them. `3` gets `Lot 1: locked`, `Lot Opening: 1,000,000 sats, Rs. 85,000 purchased`, `Current: 0 sats left, Rs. 0 to recover`, a blank line, `0. Go back`. `9` and `hello` each repeat it, and so does `9` after `$B restart`. `0` gets the Inventory rows.
- **Lot number.** With two or more lots listed, `2` gets `Enter the lot number.` ([record-lot.md](./record-lot.md)).

## Gotchas

- With one lot listed, Open a lot skips the lot number.
- The fee is entered once. With it recorded, `6` repeats the lot screen.
- With the Electrum plugin on (`--deposit-address`), `7` gets `Payout batch of <sats> sats sent. It is in Payouts.` instead ([desk.md](./desk.md)). A custody sale or a send-later external sale does not bring the row.
- Inventory lists every lot but a locked one, which is only on Archive. Archive opens no lot.
