# Fiat account

This file owns split lots, slot lots, and which fiat account a sale or an external sale is on ([ADR-0078](../adr/0078-a-sale-names-the-fiat-account-it-pays.md)). Pricing and the oldest open lot are in [sale](sale.md). Offers are in [offer](offer.md). External sales are in [external sale](external-sale.md). The screens are in [menu](menu.md).

## Record the fiat accounts

P2 records a lot as a split lot or a slot lot ([inventory](inventory.md)). A split lot has one or more fiat accounts. It has an account cap on every fiat account or on none. Each cap is at least the default minimum buy, and the caps add up to the purchase cost. P2 can enter the same account more than once. Each entry is its own fiat account, with its own account cap when the lot has caps. A slot lot has one or more payment slots. Each is at least the default minimum buy and not more than the maximum buy, and they add up to the purchase cost, so the lot recovers its purchase cost exactly when every payment slot is paid ([ADR-0002](../adr/0002-lock-lots-at-exact-cost-recovery.md)). A cap or a payment slot outside those bounds, or caps or payment slots that do not add up to the purchase cost, do not record the lot. The default minimum buy does not change while a lot is offered or open ([minimum buy](minimum-buy.md)), so a cap or a payment slot stays within it.

## Split lot

A sale fits on a split lot when it fits as in [sale](sale.md) or [offer](offer.md), and on a lot with caps, when its fiat is at most one fiat account's cap left. BB puts the sale on the fiat account, among those it fits, with the least recovered fiat and reserved fiat on it. A tie goes to the fiat account P2 entered first. A sale a P1 opens and an offer acceptance pick the same way. The pay screen, the I've-paid notice to P2, and that sale in Open sales show that fiat account, so P2 checks that account for the fiat before confirming it. A cancellation or a sale expiry releases that sale's reserved fiat from its fiat account. A fiat confirmation recovers it there.

On a lot with caps, the maximum available is also at most the greatest cap left on that lot ([sale](sale.md#oversized-request)). An offer is not sent to a P1 whose default trade amount is above every account cap, because no fiat account could take it. The offer does not name a fiat account, because the account is picked when the offer is accepted.

An external sale on a split lot with more than one fiat account names one, which P2 picks. On a lot with caps, fiat above that fiat account's cap left does not record. A final sale is the external sale for one fiat account's exact cap left when it is below the default minimum buy ([external sale](external-sale.md#final-sale)).

## Slot lot

A sale fits on a slot lot when it fits as in [sale](sale.md) or [offer](offer.md), and its fiat is that of a free payment slot. It takes that payment slot. Of two free payment slots with that fiat, it takes the one P2 entered first. The pay screen, the I've-paid notice, and Open sales show that payment slot's fiat account. A cancellation or a sale expiry frees that payment slot.

A sale a P1 opens still opens on the oldest open lot it fits ([sale](sale.md#p1-opens-a-sale)). A slot lot adds to the maximum available the greatest fiat of its free payment slots that fits. A named amount that fits no open lot, that is not an oversized request, and that is at least the default minimum buy, does not open a sale, and BB reports the fiat of each free payment slot that fits, once for each fiat, from the oldest open lot first and in the order P2 entered them. A free payment slot that does not fit is not reported, because naming its fiat would open no sale. When no amount fits on any open lot, there is no maximum available, and BB reports no payment slot. A slot lot has no final sale, because each payment slot is at least the default minimum buy.

An offer on a slot lot lists each payment slot, with its fiat and sats, and is not for that P1's default trade amount. Each payment slot is priced as an offer for that payment slot's fiat ([offer](offer.md#send-offers)), so its trailing buy volume includes that fiat. An acceptance names one payment slot and takes that one, even when another free payment slot has the same fiat. When that payment slot is not free, the acceptance does not open a sale, and the offer stays.

An external sale on a slot lot names one free payment slot, which P2 picks. Fiat other than that payment slot's fiat does not record, except fiat below it on an external sale that takes the last saleable sats while no open sale remains. That external sale records and closes the lot at a loss ([external sale](external-sale.md#closed-at-a-loss)). Without it, a slot lot whose sats no longer cover its free payment slots could never close. With an open sale, it does not record, because that sale's cancellation would free a payment slot while the lot keeps sats no free payment slot can take.

## Worked lots

The open, plugin-off lot in [inventory](inventory.md): net sats 1,066,666, acquisition price 7,500,000 per bitcoin, purchase cost 80,000, and base price 8,000,000 per bitcoin. The P1 and the P1C are those in [sale](sale.md): base premium 4% and 5%, with no completed purchase in the 30 days. Spot is 8,000,000 per bitcoin. Each lot below stands alone.

- Split lot, no caps: fiat accounts `p2-upi1@fixture` and `p2-upi2@fixture`.
- Split lot with caps: `p2-upi1@fixture` up to 40,000 and `p2-upi2@fixture` up to 40,000.
- Slot lot: `p2-upi1@fixture` for 46,480 and `p2-upi2@fixture` for 33,520.

## Seams

### Command: record an inventory lot — fiat accounts

P2 confirms an inventory lot with its fiat accounts.

The split-lot cases run with Code item `split-lot`. The slot-lot cases run with Code item `slot-lot` ([roadmap](../roadmap.md)).

Given the worked lot's net sats, prices, and purchase cost of 80,000, and the default minimum buy 1,000, fiat accounts `p2-upi1@fixture` and `p2-upi2@fixture` with no caps record an open split lot with those two fiat accounts. Caps of 40,000 and 40,000 record it with those caps. Caps of 40,000 and 39,999 do not record a lot, and with the Electrum plugin on BB asks the daemon for no deposit address. Caps of 40,000 and 40,001 do not record a lot. Caps of 999 and 79,001 do not record a lot. Payment slots `p2-upi1@fixture` for 46,480 and `p2-upi2@fixture` for 33,520 record an open slot lot with those payment slots. Payment slots of 46,480 and 33,519 do not record a lot. Payment slots of 29,999 and 50,001 do not record a lot. Payment slots of 999 and 79,001 do not record a lot. Payment slots of 50,000, 29,001, and 999 do not record a lot.

### Command: open a sale — fiat account

A P1 names a fiat amount on a split lot or a slot lot.

The split-lot cases run with Code item `split-lot`. The slot-lot cases run with Code item `slot-lot`.

Given the split lot with no caps, the P1 names 46,480. The sale opens on `p2-upi1@fixture`, with price 8,300,000 per bitcoin and sale allocation 560,000 sats. The P1C then names 33,520. The sale opens on `p2-upi2@fixture`, with price 8,380,000 per bitcoin and sale allocation 400,000 sats. Reserved fiat is 80,000. The lot is closing.

Given the split lot with caps, the P1 names 46,480. No sale opens. The maximum available is 40,000, which buys 481,927 sats. Reserved fiat stays 0. The P1 names 40,000. The sale opens on `p2-upi1@fixture`, with price 8,300,000 per bitcoin and sale allocation 481,927 sats. The P1C then names 33,520. The sale opens on `p2-upi2@fixture`, with sale allocation 400,000 sats. Cap left is 0 on `p2-upi1@fixture` and 6,480 on `p2-upi2@fixture`. Reserved fiat is 73,520. The lot stays open. Another P1, with base premium 4%, no completed purchase, and no open sale, names 6,481. No sale opens. The maximum available is 6,480, which buys 77,142 sats. Reserved fiat stays 73,520.

Given the slot lot, the P1 names 2,500. No sale opens. It is not an oversized request. BB reports free payment slots of 46,480 and 33,520. Reserved fiat stays 0. The P1 names 46,480. The sale opens on `p2-upi1@fixture`, with sale allocation 560,000 sats. The P1C then names 46,480. No sale opens. The maximum available is 33,520, which buys 400,000 sats. The P1C names 33,520. The sale opens on `p2-upi2@fixture`, with sale allocation 400,000 sats. Reserved fiat is 80,000. The lot is closing.

Given the slot lot, the P1 names 999. No sale opens, and BB reports the default minimum buy of 1,000. Given a slot lot with payment slots `p2-upi1@fixture` for 40,000 and `p2-upi2@fixture` for 40,000, the P1 names 2,500. No sale opens. BB reports free payment slots of 40,000, once. The P1 names 40,000. The sale opens on `p2-upi1@fixture`. Given two open slot lots, the older with payment slots of 46,480 and 33,520 and the newer with payment slots of 40,000, 33,520, and 6,480, the P1 names 2,500. No sale opens. BB reports free payment slots of 46,480, 33,520, 40,000, and 6,480. Given a slot lot with payment slots of 46,000, 24,000, and 10,000, and spot 7,700,000 per bitcoin, the price of 46,000 is below the base price. The P1 names 2,500. No sale opens. BB reports free payment slots of 24,000 and 10,000. The P1 names 46,000. No sale opens. The maximum available is 24,000, which buys 299,700 sats. Given the slot lot and spot 7,600,000 per bitcoin, the prices of 46,480 and 33,520 are 7,885,000 per bitcoin, below the base price. The P1 names 2,500, whose price is 8,132,000 per bitcoin, at least the base price. No sale opens. BB reports no maximum available, and no payment slot. The P1 names 46,480. No sale opens. BB reports a price below the base price, not that there is no maximum available.

### Command: cancel a sale and confirm fiat — fiat account

P2 cancels a sale or confirms its fiat, then a P1 names a fiat amount.

The split-lot cases run with Code item `split-lot`. The slot-lot case runs with Code item `slot-lot`.

Given the split lot with caps and the P1's open sale of 40,000 on `p2-upi1@fixture`, P2 cancels it. Cap left on `p2-upi1@fixture` is 40,000. The P1 names 40,000. The sale opens on `p2-upi1@fixture`. Standing alone, P2 confirms fiat for that sale. Recovered fiat is 40,000. Cap left on `p2-upi1@fixture` is 0. Another P1, with base premium 4% and no completed purchase, names 40,000. The sale opens on `p2-upi2@fixture`.

Given the split lot with no caps and the P1's open sale of 46,480 on `p2-upi1@fixture`, P2 confirms fiat for that sale. The P1C names 33,520. The sale opens on `p2-upi2@fixture`.

Given the slot lot and the P1's open sale of 46,480 on `p2-upi1@fixture`, P2 cancels it. The P1C names 46,480. The sale opens on `p2-upi1@fixture`, with price 8,380,000 per bitcoin and sale allocation 554,653 sats.

### Command: send offers — fiat account

P2 confirms an offered split lot or slot lot.

The split-lot case runs with Code item `split-lot`. The slot-lot case runs with Code item `slot-lot`.

Given the split lot with caps, offered, the P1 with default trade amount 46,480, and the P1C with default trade amount 33,520, the confirm sends one offer. It is the P1C's, at price 8,380,000 per bitcoin, for 33,520 and 400,000 sats. The P1 gets no offer. Nothing is reserved.

Given the slot lot, offered, the P1 with default trade amount 10,000, and the P1C with default trade amount 33,520, the confirm sends two offers, 15 seconds apart. The P1's offer lists 46,480 at price 8,300,000 per bitcoin for 560,000 sats, and 33,520 at price 8,300,000 per bitcoin for 403,855 sats. The P1C's offer lists 46,480 at price 8,380,000 per bitcoin for 554,653 sats, and 33,520 at price 8,380,000 per bitcoin for 400,000 sats. Nothing is reserved. Given an offered slot lot with payment slots of 46,480, 23,520, and 10,000, the P1's offer lists 46,480 at price 8,300,000 per bitcoin for 560,000 sats, 23,520 at price 8,320,000 per bitcoin for 282,692 sats, and 10,000 at price 8,320,000 per bitcoin for 120,192 sats.

### Command: accept an offer — fiat account

A P1 accepts an offer on a split lot, or one payment slot of an offer on a slot lot.

The split-lot case runs with Code item `split-lot`. The slot-lot case runs with Code item `slot-lot`.

Given the split lot with caps and the P1C's offer sent, the P1C accepts. The sale opens on `p2-upi1@fixture`, with fiat 33,520 and sale allocation 400,000 sats. Cap left is 6,480 on `p2-upi1@fixture` and 40,000 on `p2-upi2@fixture`. The lot stays offered. Standing alone, a send-later external sale of 100,000 sats and 8,000 fiat on each fiat account leaves each a cap left of 32,000, and the P1C accepts. No sale opens. Reserved fiat stays 0. The lot stays offered. Standing alone, the P1 has an offer on the offered lot in [offer](offer.md), and P2 then confirms the split lot with caps, offered. The P1 gets no offer on the split lot with caps, and keeps the earlier one. The P1 accepts. The sale opens on the earlier lot, with fiat 46,480 and sale allocation 560,000 sats.

Given the slot lot and both offers sent, the P1 accepts 46,480. The sale opens on `p2-upi1@fixture`, with sale allocation 560,000 sats. The P1C accepts 46,480. No sale opens. The offer stays. Reserved fiat stays 46,480. The P1C accepts 33,520. The sale opens on `p2-upi2@fixture`, with sale allocation 400,000 sats. Reserved fiat is 80,000. The lot is closing.

Given an offered slot lot with payment slots `p2-upi1@fixture` for 40,000 and `p2-upi2@fixture` for 40,000, and its offers sent, the P1 accepts the `p2-upi2@fixture` payment slot. The sale opens on `p2-upi2@fixture`.

### Command: record an external sale — fiat account

P2 records an external sale on a split lot or a slot lot, naming a fiat account or a payment slot.

The split-lot cases run with Code item `split-lot`. The slot-lot cases run with Code item `slot-lot`. The payouts of the lot closed at a loss are Code item `loss-close`.

Given the split lot with caps, send later on `p2-upi1@fixture` for 493,750 sats and 39,500 fiat records. Recovered fiat is 39,500. Cap left on `p2-upi1@fixture` is 500. The lot stays open. Send later on `p2-upi1@fixture` for 6,262 sats and 501 fiat does not record. Send later on `p2-upi1@fixture` for 6,250 sats and 500 fiat records. Recovered fiat is 40,000. Cap left on `p2-upi1@fixture` is 0. The lot stays open.

Given the split lot with no caps and send later on `p2-upi1@fixture` for 100,000 sats and 8,000 fiat, the P1 names 46,480. The sale opens on `p2-upi2@fixture`.

Given the slot lot, send later on the `p2-upi1@fixture` payment slot for 900,000 sats and 46,480 fiat records. Saleable sats are 166,666. Send later on the `p2-upi2@fixture` payment slot for 100,000 sats and 13,000 fiat does not record. Send later there for 166,666 sats and 13,000 fiat records. Recovered fiat is 59,480. Saleable sats are 0. The lot is closed at a loss.

Given the slot lot and the P1's open sale of 46,480 on `p2-upi1@fixture`, saleable sats are 506,666. Send later on the `p2-upi2@fixture` payment slot for 506,666 sats and 33,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. The lot stays open.

Given the slot lot, send later on the `p2-upi2@fixture` payment slot for 412,500 sats and 33,000 fiat does not record. Send later there for 419,000 sats and 33,520 fiat records. Recovered fiat is 33,520. The P1C names 33,520. No sale opens. The P1 names 46,480. The sale opens on `p2-upi1@fixture`. The lot is closing.

### Command: append a lot event — fiat account

A sale or an external sale is appended to a lot's lot ledger, naming a fiat account.

The split-lot cases run with Code item `split-lot`. The slot-lot cases run with Code item `slot-lot`.

Given the split lot with caps and an external sale of 493,750 sats and 39,500 fiat on `p2-upi1@fixture`, whose cap left is then 500, each lot event below stands alone. The lot ledger refuses a sale of 6,250 sats and 500 fiat on no fiat account of the lot, and an external sale of them there. It refuses a sale of 6,262 sats and 501 fiat on `p2-upi1@fixture`, and an external sale of them there. It accepts a sale of 6,250 sats and 500 fiat on `p2-upi1@fixture`, and an external sale of them there.

Given the slot lot offered and an external sale of 419,000 sats and 33,520 fiat on `p2-upi2@fixture`, each lot event below stands alone. The lot ledger refuses an offer acceptance's sale of 560,000 sats and 46,480 fiat on `p2-upi2@fixture`. It accepts that sale on `p2-upi1@fixture`.
