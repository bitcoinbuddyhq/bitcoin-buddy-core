# Offer

The offered, plugin-off lot in [inventory](inventory.md), with screenshot `rate.png` of the base price. Base premium is 4% for one P1 and 5% for a P1C that P1 introduced, the same pair as [sale](sale.md). Neither has a completed purchase in the 30 days before these offers are sent. Each offer's trailing buy volume includes that offer's default trade amount, and the premium is chosen as in [sale](sale.md). BB counts each offer's 30 days back from the time that offer is due to go. The offer keeps that price. An offered lot does not take a sale a P1 opens. An offer is priced from the lot's base price, not from spot, so its price does not move during the 24 hours or drift from the base price the screenshot shows. That base price is usually spot. An offer priced from the acquisition price would spend the margin the base price keeps.

## Send offers

P2's confirm of an offered lot sends one offer to each P1 who is not deactivated, who has finished onboarding ([P1](p1.md)), and who has no open sale. Confirming a lot that is not offered sends none. Offers fall due one P1 at a time, 15 seconds apart, on the one outbound queue in [messaging](messaging.md). Each offer carries screenshot `rate.png` and shows the base price and that P1's price. Each offer's 30-day trailing-buy-volume window is measured when that offer is sent. The price is the base price marked up by that P1's premium. The premium amount is that price minus the base price. The offer is that P1's default trade amount. On a split lot with caps and on a slot lot, the offer follows [fiat account](fiat-account.md). Sending an offer reserves nothing. The shown base price is the lot's base price. A deactivated P1 gets no offer. Deactivating a P1 drops an offer already sent or queued to that P1. It is not kept. Accepting it does not open a sale ([p1](p1.md)). A P1 who has an open sale gets no offer, including an open sale on another lot. That offer is dropped, including one already on the outbound queue when that P1 opens a sale on another open lot ([menu](menu.md)). It is not shown and it is not kept. It reserves nothing. The open sale's reserved fiat stays.

Worked offers on that lot. The screenshot shows the base price, 8,000,000 per bitcoin. Spot at send is 10,000,000 per bitcoin. The P1's default trade amount is 46,480, the trailing buy volume is 46,480, and the premium is 3.75%. That offer shows base price 8,000,000 per bitcoin and price 8,300,000 per bitcoin. The sats are 560,000. The P1C's default trade amount is 33,520, the trailing buy volume is 33,520, and the premium is 4.75%. That offer shows base price 8,000,000 per bitcoin and price 8,380,000 per bitcoin. The sats are 400,000. An offer's sats are that fiat divided by that offer's price, floored to a whole sat, as a sale's allocation is in [sale](sale.md). Acceptance compares those stored sats with the saleable sats.

## Accept an offer

Accepting an offer opens a sale on that offered lot for those fixed fiat and sats, and reserves them the same way a sale a P1 opens does, when that fiat fits in the purchase cost left after recovered fiat and reserved fiat, and those stored sats are at most the saleable sats, and it fits a fiat account of that lot ([fiat account](fiat-account.md)). The division of that fiat by the price, before the floor, is not that comparison, because it would refuse an offer whose stored sats still fit. Otherwise the acceptance does not open a sale. A P1 who already has an open sale does not open another, including an open sale on another lot. That offer is dropped. It is not kept. That open sale's reserved fiat stays. A later confirm of the default minimum buy does not replace it while this offer has not expired and was not accepted ([minimum buy](minimum-buy.md)). The offer keeps the fiat it was sent with. A second acceptance by that P1 does not open another sale. An offer that was not accepted reserves nothing and is not a sale. The offered-lot state transitions are in [lot](lot.md).

Seeded: the P1 accepts. Reserved fiat is 46,480. The sale allocation is 560,000 sats. The lot stays offered. The P1C accepts. Reserved fiat is 80,000. The lot is closing. A further acceptance does not open a sale.

Standing alone, the offered lot is confirmed for a P1 with base premium 5%, no completed purchase in the 30 days, and default trade amount 10,000. The trailing buy volume is 10,000. The premium is 5%. The offer shows base price 8,000,000 per bitcoin and price 8,400,000 per bitcoin. The sats are 119,047. The division before the floor is above 119,047. Nothing is reserved. An external sale of 947,619 sats for 40,000 fiat records. Recovered fiat is 40,000. Saleable sats left are 119,047. The lot stays offered. When that P1 accepts, the sale opens. Fiat is 10,000. The sale allocation is 119,047 sats. Reserved fiat is 10,000. Saleable sats are 0. The lot stays offered.

The worked P1 offer is sent, and then an external sale of 1,000,000 sats for 40,000 fiat records on that lot. The price is 4,000,000 per bitcoin. Recovered fiat is 40,000. Saleable sats left are 66,666. The lot stays offered. When the P1 accepts, neither the fiat nor the sats fit. The acceptance does not open a sale. Recovered fiat stays 40,000. Reserved fiat stays 0.

P2 enters an acquisition fee of 30,000 sats. Cancelling the P1 sale before the 24 hours end leaves reserved fiat 33,520. The lot is offered. The acquisition fee stays 30,000. When the 24 hours end, recovered fiat is 0 and the lot is open. An acceptance then does not open a sale.

Both offers accepted, then P2 confirms the P1 receipt of 46,480 and the P1C receipt of 33,520. Confirming the P1 receipt returns no payout, and confirming the P1C receipt returns no payout and no destination. Recovered fiat is 80,000. The lot is settlement pending. Lock waits until P2 has acknowledged the payout broadcasts it owes.

A lot closes at a loss when an external sale takes the last saleable sats and no open sale remains, before the purchase cost is recovered ([external sale](external-sale.md)). It is not offered. An acceptance does not open a sale. When the 24 hours end, the offers expire and the lot stays closed at a loss.

Given the offered lot, send later of 946,416 sats for 59,151 fiat, then send later of 120,250 sats for 4,810 fiat. Recovered fiat is 63,961. Saleable sats are 0. The lot is closed at a loss. When the P1 accepts the offer sent before that close, the acceptance does not open a sale. Recovered fiat stays 63,961. Reserved fiat stays 0. When the 24 hours end, the offers expire and the lot stays closed at a loss.

## Offer expiry

An offer that was not accepted expires 24 hours after the lot was offered. Without that expiry, an offered lot that is not settlement pending or closed at a loss would stay offered, with its reserved fiat, until P2 acted. An acceptance then does not open a sale. Offer expiry does not end an open sale. That sale expires 24 hours after it opened ([lot](lot.md)), because a sale accepted late in the window would otherwise end early.

The offered lot, with no acceptance. A clock 24 hours after the lot was offered expires both offers. Reserved fiat is 0. Recovered fiat is 0. The lot is open. When the P1 accepts, the acceptance does not open a sale.

The P1 has accepted. Reserved fiat is 46,480. The sale allocation is 560,000 sats. The lot is offered. A clock 24 hours after the lot was offered is less than 24 hours after that sale opened. The P1C offer has expired. The P1 sale stays open. Reserved fiat stays 46,480. The lot is open. When the P1C accepts, the acceptance does not open a sale.

Both worked offers are accepted. Reserved fiat is 80,000. The lot is closing. The acquisition fee is 30,000 sats. A clock 24 hours after the lot was offered is less than 24 hours after each sale opened. The lot stays closing. Reserved fiat stays 80,000. Recovered fiat stays 0. The acquisition fee stays 30,000. A further acceptance does not open a sale. Each of those sales expires 24 hours after it opened when the P1 has not marked I've paid ([lot](lot.md)).

The P1 sale opens at the time the lot was offered, and an external sale of 419,000 sats for 33,520 fiat has recovered 33,520. Reserved fiat is 46,480. The lot is closing. A clock 24 hours after the lot was offered expires the offers and does not release that sale. Reserved fiat stays 46,480. Recovered fiat stays 33,520. The lot stays closing. When the P1 has not marked I've paid, the sale-expiry command releases that sale once ([lot](lot.md)). Reserved fiat is 0. Saleable sats are 647,666. The lot is open. A later offer-expiry command leaves saleable sats at 647,666. After I've paid, that clock leaves the sale open and the lot closing. Reserved fiat stays 46,480. Recovered fiat stays 33,520.

Both worked offers are accepted and P2 has confirmed both receipts. Recovered fiat is 80,000. The lot is settlement pending. A clock 24 hours after the lot was offered leaves the lot settlement pending.

The offered lot, before any acceptance, with an external sale of 1,000,000 sats for 80,000 fiat. Recovered fiat is 80,000. The lot is settlement pending. A clock 24 hours after the lot was offered expires the offers. The lot stays settlement pending. When the P1 accepts, the acceptance does not open a sale.

The offers on the lot closed at a loss above expire when that clock is reached. The lot stays closed at a loss.

The offered lot, send later of 1,000,000 sats for 80,000 fiat, is locked after that custody-reserve payout is acknowledged. A clock 24 hours after the lot was offered expires the offers. The lot stays locked. An acceptance does not open a sale.

## Seams

### Command: send offers

P2 confirms an offered lot. That confirm sends its offers, and the outbound queue releases them one at a time.

This runs with Code item `send-offers` ([roadmap](../roadmap.md)).

P2's confirm of that offered lot is this send. Confirming a lot that is not offered sends none. Given that confirm, spot 10,000,000 per bitcoin, a P1 with base premium 4%, no completed purchase in the 30 days, and default trade amount 46,480, a P1C with base premium 5%, no completed purchase in the 30 days, and default trade amount 33,520, and one deactivated P1, the result is two offers, 15 seconds apart, each carrying screenshot `rate.png`. Each offer's second line is `Base price: Rs. 80,00,000 per bitcoin`. The P1 offer shows base price 8,000,000 per bitcoin and price 8,300,000 per bitcoin, and it is 560,000 sats. Its first line is `Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin`. The P1C offer shows base price 8,000,000 per bitcoin and price 8,380,000 per bitcoin, and it is 400,000 sats. Its first line is `Rs. 33,520 — 400,000 sats at Rs. 83,80,000 per bitcoin`. Nothing is reserved. The deactivated P1 is not among the offers. Standing alone, a P1 who has not finished onboarding gets no offer. Given the P1 has an open sale of fiat 46,480 on another lot, that confirm drops that P1's offer. It is not sent. That open sale's reserved fiat stays 46,480. The P1C offer is sent. Given that P1's offer is on the outbound queue and that P1 then opens a sale of fiat 46,480 on another open lot, the queued offer is removed before it is sent. It is not kept. That open sale's reserved fiat stays 46,480. Standing alone, that confirm for a P1 with base premium 5%, no completed purchase in the 30 days, and default trade amount 10,000 sends an offer at price 8,400,000 per bitcoin. Its first line is `Rs. 10,000 — 119,047 sats at Rs. 84,00,000 per bitcoin`. The trailing buy volume is 10,000. The premium is 5%. The sats are 119,047. The division before the floor is above 119,047. Nothing is reserved. This offer runs with Code item `send-offers`.

The next two cases run with Code item `confirm-fiat`, on those two offers of 46,480 and 33,520. Standing alone, that P1 has a completed purchase of 10,000 confirmed in the 30 days. The trailing buy volume is 56,480, the premium is 3.5%, and the first line of that P1's offer is `Rs. 46,480 — 561,352 sats at Rs. 82,80,000 per bitcoin`. Standing alone, that P1C has a completed purchase of 20,000 confirmed 719 hours, 59 minutes, and 50 seconds before P2 confirms the lot. That P1C's offer is due 15 seconds after P2 confirms the lot, so that purchase is outside its 30 days, and its first line is `Rs. 33,520 — 400,000 sats at Rs. 83,80,000 per bitcoin`.

### Command: accept an offer

A P1 accepts that P1's offer on an offered lot.

This runs with Code item `accept-offer` ([roadmap](../roadmap.md)).

Given the P1 offer above, when that P1 accepts, the result is an open sale on the offered lot with fiat 46,480 and sale allocation 560,000 sats. Reserved fiat is 46,480. The lot stays offered. A second acceptance by that P1 does not open another sale. When the P1C accepts, reserved fiat is 80,000 and the lot is closing. A further acceptance does not open a sale. Given that P1 offer sent, and then an external sale of 1,000,000 sats for 40,000 fiat on that lot, the price is 4,000,000 per bitcoin, recovered fiat is 40,000, and saleable sats left are 66,666. When the P1 accepts, the acceptance does not open a sale. Recovered fiat stays 40,000. Reserved fiat stays 0. Given that P1 already has an open sale of fiat 46,480 on another open lot, that P1's offer on this offered lot is already dropped. It is not kept. An acceptance does not open a sale. That open sale's reserved fiat stays 46,480. The offered lot's reserved fiat stays 0. Standing alone, the offered lot is confirmed for a P1 with base premium 5%, no completed purchase in the 30 days, and default trade amount 10,000. The offer is price 8,400,000 per bitcoin and 119,047 sats. An external sale of 947,619 sats for 40,000 fiat records. Recovered fiat is 40,000. Saleable sats left are 119,047. The lot stays offered. When that P1 accepts, the sale opens with fiat 10,000 and sale allocation 119,047 sats. Reserved fiat is 10,000. Saleable sats are 0. The lot stays offered. This acceptance runs with Code item `accept-offer`.

### Command: cancel a sale — offered lot stays offered

P2, or the P1 whose open sale it is, cancels one open sale.

This runs with Code item `cancel-sale`. The end of the 24 hours runs with Code item `expire-offer` ([roadmap](../roadmap.md)).

Given the P1 offer accepted, reserved fiat 46,480, and the lot offered, cancelling that sale before the 24 hours end leaves reserved fiat 0 and the lot offered. When the P1C accepts, reserved fiat is 33,520 and the lot stays offered. Given both worked offers accepted, the lot closing, and an acquisition fee of 30,000 sats entered, when the P1 sale is cancelled before the 24 hours end, reserved fiat is 33,520, the lot is offered, and the acquisition fee stays 30,000. When the 24 hours end, recovered fiat is 0 and the lot is open. An acceptance then does not open a sale.

### Command: confirm fiat — offered lot, purchase cost recovered

P2 confirms fiat for one open sale.

This runs with Code item `confirm-fiat`. The end of the 24 hours runs with Code item `expire-offer` ([roadmap](../roadmap.md)).

Given both worked offers accepted and the lot closing, confirming the P1 receipt of 46,480 returns no payout, and confirming the P1C receipt of 33,520 returns no payout and no destination. Recovered fiat is 80,000. The lot is settlement pending. Lock waits until P2 has acknowledged the payout broadcasts it owes. When the 24 hours end, the lot stays settlement pending.

### Command: accept an offer — closed at a loss

A P1 accepts that P1's offer on an offered lot.

This runs with Code item `loss-close`. The end of the 24 hours runs with Code item `expire-offer` ([roadmap](../roadmap.md)).

Given the offered lot closed at a loss by send later of 946,416 sats for 59,151 fiat and send later of 120,250 sats for 4,810 fiat, recovered fiat is 63,961 and saleable sats are 0. Given the P1 offer sent before the close, when the P1 accepts, the acceptance does not open a sale. Recovered fiat stays 63,961. Reserved fiat stays 0. The lot stays closed at a loss. When the 24 hours end, the offers expire and the lot stays closed at a loss.

### Command: offer expiry

The clock expires each offer that is due at its time. It does not expire an open sale.

This runs with Code item `expire-offer`. The case that starts from the sale-expiry command having released the sale runs with Code item `expire-sale` ([roadmap](../roadmap.md)).

Given the offered lot and no acceptance, a clock 24 hours after the lot was offered expires the offers. Reserved fiat is 0. Recovered fiat is 0. The lot is open. When the P1 accepts, the acceptance does not open a sale.

Given the P1 offer accepted, reserved fiat 46,480 and sale allocation 560,000 sats, a clock 24 hours after the lot was offered is less than 24 hours after that sale opened. The P1C offer has expired. The P1 sale stays open. Reserved fiat stays 46,480. The lot is open. When the P1C accepts, the acceptance does not open a sale.

Given both worked offers accepted, the lot closing, and an acquisition fee of 30,000 sats, a clock 24 hours after the lot was offered is less than 24 hours after each sale opened. The lot stays closing. Reserved fiat stays 80,000. Recovered fiat stays 0. The acquisition fee stays 30,000. A further acceptance does not open a sale. Given the P1 sale opens at the time the lot was offered, and an external sale of 419,000 sats for 33,520 fiat has recovered 33,520, reserved fiat is 46,480 and the lot is closing. A clock 24 hours after the lot was offered expires the offers. It does not release that open sale. Reserved fiat stays 46,480. Recovered fiat stays 33,520. The lot stays closing. Given the sale-expiry command has released that sale, reserved fiat is 0, saleable sats are 647,666, and the lot is open. The offer-expiry command then leaves saleable sats at 647,666. Standing alone, the P1 has marked I've paid. That clock leaves the sale open. Reserved fiat stays 46,480. Recovered fiat stays 33,520. The lot stays closing.

Given both worked offers accepted and both receipts confirmed, recovered fiat is 80,000 and the lot is settlement pending. A clock 24 hours after the lot was offered leaves the lot settlement pending.

Given the offered lot, before any acceptance, and an external sale of 1,000,000 sats for 80,000 fiat, recovered fiat is 80,000 and the lot is settlement pending. A clock 24 hours after the lot was offered expires the offers. The lot stays settlement pending. When the P1 accepts, the acceptance does not open a sale.

Given the offered lot closed at a loss by send later of 946,416 sats for 59,151 fiat and send later of 120,250 sats for 4,810 fiat, a clock 24 hours after the lot was offered expires the offers. The lot stays closed at a loss. Recovered fiat stays 63,961. Reserved fiat stays 0.

Given the offered lot, send later of 1,000,000 sats for 80,000 fiat, locked after that custody-reserve payout is acknowledged, a clock 24 hours after the lot was offered expires the offers. The lot stays locked. An acceptance does not open a sale.
