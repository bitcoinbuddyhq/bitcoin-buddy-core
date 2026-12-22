# P1 menu

An onboarded P1 opens the P1 menu with `trade` or `buy`. Its rows are Buy, Check bitcoin price, Purchases, FAQ, More, and Back to chat. Outside a menu, a P1's text gets no reply. A deactivated P1 and a number that is not a P1 get no reply to anything.

## Sub-features

- `p1-wake`: `trade` and `buy` open the P1 menu.
- `p1-faq`: FAQ and its three answers.
- `p1-more`: More's one row, Refer a friend. Not built: `To be implemented.`.
- `p1-purchases`: Purchases with no completed purchase. [buy.md](./buy.md) shows one with a purchase.
- `p1-back`: `0` closes the menu with a goodbye.
- `p1-no-reply`: text outside a menu, a deactivated P1, and a non-P1 number get no reply.

## How to get to it (user POV)

- P1: `trade` or `buy`, then a digit.

## Driving it with bb.sh

Preconditions:

- [baselines/p1-asha.txt](../baselines/p1-asha.txt) played.

- **Open the menu (`p1-wake`).** Run `$B say +910000000001 trade`. Asha gets `1. Buy`, `2. Check bitcoin price`, `3. Purchases`, `4. FAQ`, `5. More`, `0. Back to chat`. `buy` gets the same.
- **Purchases (`p1-purchases`).** `3` gets `There are no purchases yet.` above the P1 menu.
- **FAQ (`p1-faq`).** `4` gets `1. Premium`, `2. Privacy`, `3. SIP`, `0. Go back`. Then:
  - `1`: `How your premium works`, `Your base premium is 2%. Your buys over 30 days adjust it, with the buy you are making included:`, five lines from `Under Rs. 5,000: +3%, so 5%` to `Above Rs. 50,000: −0.5%, so 1.5%`, `Your premium is never below 1%.`, `Your 30-day volume: Rs. 0`, `Your premium now: 5%`, then FAQ.
  - `2`: `Privacy`, `This desk runs on my phone. It is an app on my device, not a cloud server.`, four lines that start with `•`, `You already trust me in person. I see your Signal number and the details of each purchase.`, then FAQ.
  - `3`: `A SIP is a recurring buy. Ask me and I'll set one up.`, then FAQ.
  - `9`: FAQ again. `0`: the P1 menu.
- **More (`p1-more`).** `5` gets `1. Refer a friend`, `0. Go back`. `1` gets `To be implemented.` above More. `0`: the P1 menu.
- **Text on a menu (`p1-no-reply`).** `hello` gets no reply, and `say` ends with `(no reply to +910000000001)`. The menu stays.
- **Back to chat (`p1-back`).** `0` gets `Thanks for securing generational wealth.` and `trade or buy opens the menu`. After it, `4` gets no reply, because no menu is open.
- **No reply for others (`p1-no-reply`).** `$B say +910000000099 trade` ends with `(no reply to +910000000099)`. For a deactivated P1, see [friends.md](./friends.md).

## Gotchas

- P2's section of `say` shows each message a P1 sends. A missing reply shows as `(no reply to <number>)`, not as an empty `say`.
- After `0` there is no screen, so digits get no reply until `trade` or `buy`.
- While a P1 has an open sale, `trade` shows that sale's pay screen, and the P1 menu can't be reached ([buy-variants.md](./buy-variants.md)).
