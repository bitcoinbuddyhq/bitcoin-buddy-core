# Buy

A P1 opens Buy, names an amount, sees the sats, the price, and their premium, confirms, gives a mainnet address (self-custody), and gets the pay screen. `I've paid` tells P2. P2 then sees the sale in Open sales, and can cancel it.

## Sub-features

- `buy-price`: Buy `3` shows fiat, sats, price, and premium.
- `buy-address`: Confirm asks for a mainnet address, and the address opens the sale.
- `buy-paid`: `I've paid` replies to the P1 and tells P2.
- `open-sales`: P2's Open sales lists the sale and opens it.
- `confirm-fiat`: P2's Confirm fiat. Not built: `To be implemented.`.
- `p2-cancel-confirm`: P2's Cancel asks first, and `2` there repeats the question.
- `p2-cancel`: Confirm there ends the sale and tells the P1 not to pay.

## How to get to it (user POV)

- P1: `trade` or `buy`, then `1` (Buy).
- P2: `menu`, then `1` (Open sales).

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`.
- [add-p1.md](./add-p1.md) done through onboarding: `+910000000001`, base premium 2, self-custody.
- [record-lot.md](./record-lot.md) done: Lot 1, base price 88,00,000, fiat account `p2@upi`.
- P2's terminal is open, which those recipes leave it.

- **Open Buy.** Run `$B say +910000000001 trade`, then `1`. The P1 gets `1. Rs. 2,500`, `2. Rs. 5,000`, `3. Rs. 10,000`, `4. Rs. 25,000`, `5. Other amount`, `0. Go back`.
- **Name the amount.** Run `$B say +910000000001 3`. The P1 gets `Rs. 10,000 — 108,932 sats at Rs. 91,80,000 per bitcoin`, `Your premium: 2%`, `1. Confirm`, `2. Change amount`, `0. Go back`.
- **Confirm.** Run `$B say +910000000001 1`. The P1 gets `Enter your bitcoin address.`.
- **Give the address.** Run `$B say +910000000001 bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The P1 gets `Pay Rs. 10,000 to p2@upi.`, `1. I've paid`, `2. Cancel`.
- **Mark I've paid.** Run `$B say +910000000001 1`. The P1 gets `You marked I've paid Rs. 10,000 to p2@upi. I'll confirm once it arrives.`. P2 receives `Asha marked I've paid on a sale of Rs. 10,000. Check p2@upi, then confirm the fiat in Open sales.`.
- **Check the lot ledger.** Run `$B db "select place, kind, fields from lot_event where place > 0;"`. It prints a `sale opened` row with `"fiat":10000`, `"sats":108932`, and `"destination":"bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"`, then `I've paid` with `{"sale":1}`.
- **Open the sale as P2.** Run `$B say +910000000000 menu`. The main menu shows `1. Open sales (1)`. Then `1` gets `Choose the sale to open.` and `1. Asha — Rs. 10,000`. Then `1` gets `Asha — Rs. 10,000`, `Fiat account: p2@upi`, `1. Confirm fiat`, `2. Cancel`, `0. Go back`.
- **Confirm fiat (`confirm-fiat`).** Run `$B say +910000000000 1`. It answers `To be implemented.` and shows the sale again. Report it as not built until Code item `confirm-fiat` lands.
- **Cancel's confirm (`p2-cancel-confirm`).** Run `$B say +910000000001 2` first. After I've paid, the P1's `2` repeats `You marked I've paid Rs. 10,000 to p2@upi. I'll confirm once it arrives.`. Then run `$B say +910000000000 2`. P2 gets `Cancel Asha's sale of Rs. 10,000?`, `1. Confirm`, `0. Go back`, and the P1 receives nothing. `2` again gets the same screen. `0` gets the sale, and `2` there gets the confirm again.
- **Cancel (`p2-cancel`).** Run `$B say +910000000000 1`. P2 gets `Asha's sale of Rs. 10,000 cancelled.` above the main menu, which shows `1. Open sales (0)`. The P1 receives `I cancelled your sale of Rs. 10,000. Do not pay it. If you already paid, message me.` and `trade or buy opens the menu`. The P1's `1` then gets no reply, and `trade` gets the P1 menu.
- **Check the cancellation.** Run `$B db "select place, kind, fields from lot_event where kind = 'cancellation';"`. It prints one row with `{"by":"P2","sale":1}`.

## Gotchas

- In dev a sale ends only by a cancel: Confirm fiat is not built, and expiry takes 24 hours on the system clock. After I've paid, only P2's Cancel ends it.
- Without `--spot`, there is no price, and Buy doesn't open a sale.
- The figures above hold only for spot 90,00,000, base premium 2, and no earlier purchase. The premium carries a volume adjustment that depends on the amount, so another amount shows another premium.
- A Lightning invoice, or any text that is not a mainnet address, repeats the address prompt.
- A P1 has at most one open sale. While it is open, `trade` shows that sale, not Buy.
