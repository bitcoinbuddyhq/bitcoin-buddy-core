# Buy

A P1 opens Buy, names an amount, sees the sats, the price, and their premium, confirms, gives a mainnet address (self-custody), and gets the pay screen. `I've paid` tells P2. P2 then sees the sale in Open sales, and can cancel it or confirm its fiat. A confirmed sale is in that P1's Purchases.

## Sub-features

- `buy-price`: Buy `3` shows fiat, sats, spot, price, and premium.
- `buy-address`: Confirm asks for a mainnet address, and the address opens the sale.
- `buy-paid`: `I've paid` replies to the P1 and sends P2 the alert, which opens the sale when P2 is on the main menu.
- `open-sales`: P2's Open sales lists the sale and opens it.
- `p2-cancel-confirm`: P2's Cancel asks first, and `2` there repeats the question.
- `p2-cancel`: Confirm there ends the sale and tells the P1 not to pay.
- `confirm-fiat-question`: P2's Confirm fiat first asks whether the fiat arrived, and `1` there repeats the question.
- `confirm-fiat`: `2` there ends the sale and tells the P1 that the fiat arrived.
- `purchases`: the P1's Purchases lists the confirmed sale, and their premium counts it.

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
- **Name the amount.** Run `$B say +910000000001 3`. The P1 gets `Amount: Rs. 10,000`, `You receive: 108,932 sats`, `Spot: Rs. 90,00,000 per bitcoin`, `Your price: Rs. 91,80,000 per bitcoin`, `Your premium: 2%`, `1. Confirm`, `2. Change amount`, `0. Go back`.
- **Confirm.** Run `$B say +910000000001 1`. The P1 gets `Enter your bitcoin address.`.
- **Give the address.** Run `$B say +910000000001 bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The P1 gets `Pay Rs. 10,000 to p2@upi.`, `1. I've paid`, `2. Cancel`.
- **Mark I've paid.** Run `$B say +910000000001 1`. The P1 gets `⏳ Waiting for me to confirm your Rs. 10,000 to p2@upi.`, a blank line, and `This may take a few minutes to a few hours. You'll get a message when I confirm it.`. P2, on the main menu, receives `Asha marked Rs. 10,000 as paid.`, `Check p2@upi.`, a blank line, `1. Confirm fiat`, `2. Cancel`, `0. Go back`. On any other screen, P2 receives `Asha marked Rs. 10,000 as paid. Check p2@upi, then confirm the fiat in Open sales.` and stays there.
- **Check the lot ledger.** Run `$B db "select place, kind, fields from lot_event where place > 0;"`. It prints a `sale opened` row with `"fiat":10000`, `"sats":108932`, and `"destination":"bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh"`, then `I've paid` with `{"sale":1}`.
- **Open the sale as P2.** Run `$B say +910000000000 menu`. The main menu shows `1. Open sales (1)`. Then `1` gets `Choose the sale to open.` and `1. Asha — Rs. 10,000`. Then `1` gets `Asha — Rs. 10,000`, `Fiat account: p2@upi`, `1. Confirm fiat`, `2. Cancel`, `0. Go back`.
- **Cancel's confirm (`p2-cancel-confirm`).** Run `$B say +910000000001 2` first. After I've paid, the P1's `2` repeats `⏳ Waiting for me to confirm your Rs. 10,000 to p2@upi.` and the lines below it. Then run `$B say +910000000000 2`. P2 gets `Cancel Asha's sale of Rs. 10,000?`, `1. Confirm`, `0. Go back`, and the P1 receives nothing. `2` again gets the same screen. `0` gets the sale, and `2` there gets the confirm again.
- **Cancel (`p2-cancel`).** Run `$B say +910000000000 1`. P2 gets `Asha's sale of Rs. 10,000 cancelled.` above the main menu, which shows `1. Open sales (0)`. The P1 receives `I cancelled your sale of Rs. 10,000. Do not pay it. If you already paid, message me.` and `trade or buy opens the menu`. The P1's `1` then gets no reply, and `trade` gets the P1 menu.
- **Check the cancellation.** Run `$B db "select place, kind, fields from lot_event where kind = 'cancellation';"`. It prints one row with `{"by":"P2","sale":1}`.
- **Confirm fiat's question (`confirm-fiat-question`).** Open the sale again: as the P1, `trade`, `1`, `3`, `1`, then the address above. As P2, `menu`, `1`, `1`, then `1`. P2 gets `Did Rs. 10,000 from Asha arrive?`, `2. Confirm`, `0. Go back`, and the P1 receives nothing. `1` again gets the same screen. `0` gets the sale, and `1` there gets the question again.
- **Confirm fiat (`confirm-fiat`).** Run `$B say +910000000000 2`. P2 gets `Asha's sale of Rs. 10,000 confirmed.` above the main menu, which shows `1. Open sales (0)`. The P1 receives `✅ I received your Rs. 10,000.`, a blank line, `Your 108,932 sats go out in my next payout, to:`, `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a blank line, and `You'll get a message when they are sent.`. The P1's `1` then gets no reply. `$B db "select fields from lot_event where kind = 'fiat confirmation';"` prints one row.
- **Purchases (`purchases`).** As the P1, `trade`, then `3` gets `Rs. 10,000 — 108,932 sats at Rs. 91,80,000 per bitcoin, ` and today's date, such as `2 Nov 2026`, then `1. Next page`, `2. Add from CSV`, `3. Export to CSV`, `0. Go back`. `1` gets `There are no more purchases.` above that screen. `2` gets `To be implemented.` above it. `0` gets the P1 menu, and `2` there gets `Your price: Rs. 91,80,000 per bitcoin, at your base premium`, `Base premium: 2%`, and `Premium now: 2%, on a 30-day volume of Rs. 10,000`, because the purchase counts toward the volume.

## Gotchas

- In dev a sale ends only by a cancel or by P2's Confirm fiat: expiry takes 24 hours on the system clock. After I've paid, only P2 ends it.
- P2's `2` on Confirm fiat's question confirms the fiat, and no command undoes it. To leave the sale open, send `0`.
- Without `--spot`, there is no price, and Buy doesn't open a sale.
- The figures above hold only for spot 90,00,000, base premium 2, and no earlier purchase. The premium carries a volume adjustment that depends on the amount, so another amount shows another premium.
- A Lightning invoice, or any text that is not a mainnet address, repeats the address prompt.
- A P1 has at most one open sale. While it is open, `trade` shows that sale, not Buy.
