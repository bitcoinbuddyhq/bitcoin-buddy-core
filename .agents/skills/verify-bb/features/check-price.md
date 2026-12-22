# Check bitcoin price

A P1 opens Check bitcoin price from the P1 menu and sees spot, their price at their base premium, that base premium, and their premium now, then the P1 menu again. No sale opens. With no spot, the reply says there is no price.

## Sub-features

- `price-spot`: with a spot, the three lines, then the P1 menu.
- `price-none`: with no spot, `There is no price now.`.

## How to get to it (user POV)

- P1: `trade` or `buy`, then `2`.

## Driving it with bb.sh

Preconditions:

- [add-p1.md](./add-p1.md) done through onboarding: `+910000000001`, base premium 2.
- For `price-spot`, a launch with `--spot 9000000`. For `price-none`, a launch with no `--spot`.

- **Open the P1 menu.** Run `$B say +910000000001 trade`. The P1 gets the P1 menu.
- **Check the price (`price-spot`).** Run `$B say +910000000001 2`. The P1 gets `Spot: Rs. 90,00,000 per bitcoin`, `Your price: Rs. 91,80,000 per bitcoin, at your base premium`, `Base premium: 2%`, `Premium now: 5%, on a 30-day volume of Rs. 0`, then the P1 menu.
- **Check with no spot (`price-none`).** On a launch with no `--spot`, after onboarding, run `$B say +910000000001 trade`, then `$B say +910000000001 2`. The P1 gets `There is no price now.` (from `docs/spec/sale.md`).
- **No sale opened.** Run `$B db "select count(*) from lot_event where kind = 'sale opened';"`. It prints `0`.

## Gotchas

- The premium now here (5% at base premium 2) is not Buy's premium for a larger amount (2% on Rs. 10,000), because the volume adjustment depends on the amount.
- The spot is fixed for the whole run. To see another one, run `cleanup`, then `launch --spot <n>`.
- `price-none` needs a second launch, so it repeats add-p1.md on that run.
