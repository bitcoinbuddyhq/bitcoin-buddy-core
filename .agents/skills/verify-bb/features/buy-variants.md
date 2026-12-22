# Buy variants

The other paths through Buy: another amount, Change amount, a refused address, a custody-mode P1 who gives no address, what `trade` shows during an open sale, and each reply for an amount that opens no sale.

## Sub-features

- `buy-other`: Other amount prompts for a fiat amount and refuses text.
- `buy-change`: Change amount opens that prompt; `0` there shows Buy.
- `buy-address-refused`: a Lightning invoice repeats the address prompt; `0` there shows the price screen.
- `buy-custody`: a custody P1's Confirm goes straight to the pay screen.
- `buy-during-sale`: `trade` shows the open sale's pay screen.
- `buy-cancel`: the P1's Cancel on the pay screen ends the sale.
- `buy-cancel-seen-by-p2`: P2's row on a sale the P1 has cancelled says there is no open sale.
- `buy-not-onboarded`: a wake word before onboarding is finished shows the disclaimer to answer, not the P1 menu.
- `no-sale-price`: no spot: `There is no price now.`.
- `no-sale-lot`: no open lot: `I can't fill this right now. Try a smaller amount, or check back later.`, and a notice to P2.
- `no-sale-minimum`: below 1,000: `That is below the default minimum buy of Rs. 1,000.`.
- `no-sale-maximum`: above 50,000 while the lots can sell that much: `That is above the maximum buy of Rs. 50,000.`.
- `no-sale-remainder`: less than 1,000 left to recover: the `no-sale-lot` reply, and a notice to P2.
- `no-sale-slot`: an amount that is no free payment slot: the free ones, then Change amount.
- `no-sale-sats`: every open lot's base price above the price: `Sats are not available for sale now.`.

## How to get to it (user POV)

- P1: `trade` or `buy`, then `1` (Buy), then a row, or `5` (Other amount).

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`, unless a step names another.
- [baselines/p1-asha.txt](../baselines/p1-asha.txt) and [baselines/lot-1.txt](../baselines/lot-1.txt) played, except for the three no-sale steps that start with no lot.
- Each P1 can have only one open sale. Use a P1 with no open sale for each step that opens one, or cancel the open one first.

- **Other amount (`buy-other`).** As Asha: `trade`, `1`, `5`. She gets `Enter the amount, like 10,000.` and `0. Go back`. `abc` gets `That was not accepted.` above that prompt. `20000` gets `Amount: Rs. 20,000`, `You receive: 217,864 sats`, `Spot: Rs. 90,00,000 per bitcoin`, `Your price: Rs. 91,80,000 per bitcoin`, `Your premium: 2%`, `1. Confirm`, `2. Change amount`, `0. Go back`.
- **Change amount (`buy-change`).** On that screen, `2` gets the amount prompt again. `0` there gets Buy's six rows.
- **Refused address (`buy-address-refused`).** `3`, then `1` gets `Enter your bitcoin address.`. `lnbc1qfixture` gets `That was not accepted.` above that prompt. `0` gets the Rs. 10,000 price screen again.
- **Open the sale.** `1`, then `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` gets `Pay Rs. 10,000 to p2@upi.`, `1. I've paid`, `2. Cancel`.
- **During the sale (`buy-during-sale`).** `trade` gets the same pay screen.
- **Cancel (`buy-cancel`).** `2` gets `You cancelled your sale of Rs. 10,000.` and `trade or buy opens the menu`. P2 receives nothing but the `2` itself. `1` then gets no reply, and `trade` gets the P1 menu. `$B db "select fields from lot_event where kind = 'cancellation';"` prints `{"by":"P1","sale":1}`.
- **A sale cancelled under P2 (`buy-cancel-seen-by-p2`).** Open the sale again. As P2: `menu`, `1`, `1` gets `Asha — Rs. 10,000`. As Asha, `2` cancels it. P2's `2` gets `There is no open sale.` above the main menu, and records nothing. With P2 on Cancel's confirm instead, P2's `1` gets the same.
- **Custody (`buy-custody`).** Add `+910000000003` Ravi as in [add-p1c.md](./add-p1c.md) (custody, base premium 3) and onboard him. As Ravi: `buy`, `1`, `2` gets `Amount: Rs. 5,000`, `You receive: 53,418 sats`, `Spot: Rs. 90,00,000 per bitcoin`, `Your price: Rs. 93,60,000 per bitcoin`, and `Your premium: 4%`. `1` gets `Pay Rs. 5,000 to p2@upi.` with no address prompt. `$B db "select fields from lot_event where kind = 'sale opened';"` shows his row with `"custody_mode":"custody"` and no `destination`.
- **Not onboarded (`buy-not-onboarded`).** Add a P1 and send `trade`. The P1 gets the first disclaimer, `1/5 ...`, ending `Reply: SIP`. `1` ends with no reply, and `buy` gets that disclaimer again.
- **No open lot (`no-sale-lot`).** On a launch with only [baselines/p1-asha.txt](../baselines/p1-asha.txt) played, so no lot is recorded: as Asha, `trade`, `1`, `3`. She gets `I can't fill this right now. Try a smaller amount, or check back later.`, `2. Change amount`, `0. Go back`, and P2 gets `Asha wants to buy Rs. 10,000, and no lot is open. Record an open lot in Inventory.` `1` repeats her screen, and P2 gets nothing.
- **Below minimum (`no-sale-minimum`).** `0` gets Buy's six rows. Then `5`, then `999` gets `That is below the default minimum buy of Rs. 1,000.`, `2. Change amount`, `0. Go back`.
- **Above the maximum (`no-sale-maximum`).** Play [baselines/lot-1.txt](../baselines/lot-1.txt). As Asha, `0` gets Buy's six rows. Then `5`, then `50001` gets `That is above the maximum buy of Rs. 50,000.`, `2. Change amount`, `0. Go back`, and P2 gets nothing.
- **No maximum available (`no-sale-remainder`).** On a launch with only Asha and lot 1, record the external sale that leaves Rs. 428 to recover ([external-sale.md](./external-sale.md), `ext-final-sale`). As Asha: `trade`, `1`, `5`, then `1000` gets `I can't fill this right now. Try a smaller amount, or check back later.`, `2. Change amount`, `0. Go back`, and P2 gets `Asha wants to buy Rs. 1,000, and no open lot has room for it. Record an open lot in Inventory.` `2`, then `428` gets the same screen.
- **No free payment slot (`no-sale-slot`).** On a launch with only Asha, record the lot with payment slots of [record-lot.md](./record-lot.md). As Asha: `trade`, `1`, `3` gets `That amount is no free payment slot. The free ones are:`, `Rs. 46,480`, `Rs. 38,520`, `2. Change amount`, `0. Go back`. `2`, then `46480` gets `Amount: Rs. 46,480`, `You receive: 507,562 sats`, `Spot: Rs. 90,00,000 per bitcoin`, `Your price: Rs. 91,57,500 per bitcoin`, `Your premium: 1.75%`. `1`, then an address gets `Pay Rs. 46,480 to p2-upi1@fixture.`, and the lot screen shows `p2-upi1@fixture, Rs. 46,480: taken`. Her `2` cancels, and the lot screen shows it `: free` again.
- **No price (`no-sale-price`).** On a launch with no `--spot`, an onboarded P1's `trade`, `1` gets `There is no price now.` above the P1 menu.
- **No sats (`no-sale-sats`).** On a launch with `--spot 8000000` and lot 1 recorded, an onboarded P1's `trade`, `1` gets `Sats are not available for sale now.` above the P1 menu.

## Gotchas

- The figures above hold only for spot 90,00,000 and a P1 with no completed purchase. The premium carries a volume adjustment that depends on the amount: at base premium 2 it is 5% for 2,500, 3% for 5,000, and 2% for 10,000.
- `0` on Change amount's prompt shows Buy, not the price screen it came from.
- The `no-sale-lot` reply also comes when every lot is closing, settlement pending, or closed at a loss ([external-sale.md](./external-sale.md)).
- The P1's own text outside a menu gets no reply, so `say` ends with `(no reply to <number>)`.
