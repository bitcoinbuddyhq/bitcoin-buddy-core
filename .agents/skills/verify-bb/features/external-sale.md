# External sale

P2 records fiat and sats sold on a lot with no P1, from the lot screen's External sale: sats, fiat, an optional note, send now (with a recipient address) or send later, the fiat account or payment slot when the lot has more than one, then a confirm. External sales that recover the purchase cost move the lot to closing, settlement pending, or closed at a loss.

## Sub-features

- `ext-send-now`: send now with a note and a recipient address.
- `ext-send-later`: send later, with no address.
- `ext-fiat-account`: the fiat account, on a lot with more than one.
- `ext-payment-slot`: the payment slot, on a lot with more than one.
- `ext-refusals`: refused sats, a fiat amount that doesn't fit, a refused address, and send now below 546 sats.
- `ext-closing`: recovering the cost while P1 sales are open: `closing`.
- `ext-settlement-pending`: recovering the cost with no open sale: `settlement pending`.
- `ext-loss`: selling every sat below the cost: `closed at a loss`.
- `ext-final-sale`: recording the last Rs. 428, below the default minimum buy.

## How to get to it (user POV)

- P2: `menu`, `3` (Inventory), `2` (Open a lot), `1` (External sale).

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`, and [baselines/lot-1.txt](../baselines/lot-1.txt) played. `ext-closing` needs a launch of its own.

- **Sats (`ext-refusals`).** As P2: `menu`, `3`, `2`, `1`. P2 gets `Enter the sats sold.` and `0. Go back`. `abc` gets `That was not accepted.` above it. `50000` gets `Enter the fiat received, like 10,000.`.
- **Fiat that doesn't fit (`ext-refusals`).** `99999` gets `The fiat or the sats do not fit.`, then the lot's `Current:` line, then the fiat prompt.
- **Note.** `4000` gets `Add a note? You can skip it.`, `1. Enter`, `2. Skip`, `0. Go back`. `1` gets `Enter the note.`. `cash at the meetup` gets `Send the sats now or later?`, `1. Send now (To a recipient address, in the next payout batch)`, `2. Send later (With the custody-reserve payout)`, `0. Go back`.
- **Recipient (`ext-send-now`).** `1` gets `Enter the recipient's bitcoin address.`. `lnbc1qfixture` gets `That was not accepted.` above it. `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` gets `Confirm this external sale on lot 1.`, `Sats: 50,000`, `Fiat: Rs. 4,000`, `Price: Rs. 80,00,000 per bitcoin`, `Note: cash at the meetup`, `Send now`, `Recipient: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, `1. Confirm`, `0. Go back`.
- **Confirm.** `1` gets `External sale recorded.` and the lot screen, with `7. Pay now` ([inventory.md](./inventory.md)).
- **Send later (`ext-send-later`).** `1`, `100000`, `8000`, `2`, `2` gets a confirm that ends `No note`, `Send later`, `1. Confirm`, `0. Go back`. `1` gets `External sale recorded.`.
- **Send now below 546 sats (`ext-refusals`).** `1`, `545`, `40`, `2`, `1` gets `Send now takes 546 sats or more.` above the send menu. `0` four times goes back to the lot screen.
- **Check the lot ledger.** `$B db "select kind, fields from lot_event where kind = 'external sale';"` shows `{"fiat":4000,"fiat_account":0,"note":"cash at the meetup","sats":50000,"send":{"now":"bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"}}` and `{"fiat":8000,"fiat_account":0,"sats":100000,"send":"later"}`. Lot sales lists both as `External sale` rows.
- **Fiat account (`ext-fiat-account`).** On the lot with caps of [record-lot.md](./record-lot.md), record `500000` sats for `44000`, `2`, `2`. P2 gets `Which fiat account?`, `1. p2-upi1@fixture`, `2. p2-upi2@fixture`, `0. Go back`. `2` gets `The fiat or the sats do not fit.`, `p2-upi2@fixture: Rs. 40,000 left of Rs. 40,000`, then that menu. `1` gets the confirm with `Fiat account: p2-upi1@fixture` above `1. Confirm`. `1` gets `External sale recorded.`, and the lot screen shows `p2-upi1@fixture: Rs. 1,000 left of Rs. 45,000`.
- **Payment slot (`ext-payment-slot`).** On the lot with payment slots of [record-lot.md](./record-lot.md), send `400000` sats, then `38000`. P2 gets `The fiat or the sats do not fit.`, the lot's `Current:` line, `Payment slots:` with both slots `: free`, then the fiat prompt. `38520`, `2`, `2` gets `Which payment slot?`, `1. p2-upi1@fixture, Rs. 46,480: free`, `2. p2-upi2@fixture, Rs. 38,520: free`, `0. Go back`. `1` gets `The fiat or the sats do not fit.`, `p2-upi1@fixture, Rs. 46,480: free`, then that menu. `2` gets the confirm with `Payment slot: p2-upi2@fixture, Rs. 38,520` above `1. Confirm`. `1` gets `External sale recorded.`, and the lot screen shows `p2-upi2@fixture, Rs. 38,520: taken`.
- **Closing (`ext-closing`).** Run `cleanup`, then `launch --spot 9000000`, so lot 1 has no external sale. Play [baselines/p1-asha.txt](../baselines/p1-asha.txt) and [baselines/lot-1.txt](../baselines/lot-1.txt), and open Asha's Rs. 10,000 sale ([buy.md](./buy.md) up to the pay screen). Then as P2, record a send-later external sale on lot 1 of `500000` sats for `75000`. The lot screen starts `Lot 1: closing`, with `Rs. 0 to recover`.
- **Settlement pending (`ext-settlement-pending`).** On a lot like lot 1 with no sale, record `850000` sats for `85000`. The lot screen starts `Lot <n>: settlement pending`, with `Current: 150,000 sats left, Rs. 0 to recover`.
- **Final sale (`ext-final-sale`).** On a lot like lot 1 with no sale, record `850000` sats for `84572`. The lot screen starts `Lot <n>: open`, with `Current: 150,000 sats left, Rs. 428 to recover`. Then `1`, `4280`, `429` gets `The fiat or the sats do not fit.`. `428`, `2`, `2`, `1` gets `External sale recorded.`, and the lot screen starts `Lot <n>: settlement pending`.
- **Closed at a loss (`ext-loss`).** On a lot like lot 1 with no sale, record `1000000` sats for `50000`. The lot screen starts `Lot <n>: closed at a loss`, with `Current: 0 sats left, Rs. 35,000 to recover`.

## Gotchas

- Fiat must not be above the purchase cost left, and sats must not be above the sats left. Otherwise the reply is the does-not-fit lines.
- No message goes to P2 or any P1 when a lot's state changes. Inventory and the lot screen are the only proof.
- A lot closed at a loss stays on Inventory and never locks. Its screen offers `6. Acquisition fee` until that fee is entered, or until its custody-reserve payout is returned or sent. BB still returns the payout batches and the custody-reserve payout that it owes ([desk.md](./desk.md)). A lot whose only sales are send-later external sales owes no payout batch.
- A lot that is closing, settlement pending, or closed at a loss takes no new P1 sale: Buy says `I can't fill this right now. Try a smaller amount, or check back later.`.
