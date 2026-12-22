# Sale

This file owns P1 sale pricing, capacity, and opening. Inventory-lot states, cancellation, sale expiry, fiat confirmation, and accounting are canonical in [lot](lot.md). Payout behavior is canonical in [payouts](payouts.md), and referral allocation is canonical in [referral](referral.md).

## Premium

The premium is that P1's base premium plus the volume adjustment for the trailing buy volume, and it is at least 1%. One rate with no volume adjustment would ignore how much that P1 has purchased. The base premium range ([P1](p1.md#set-the-base-premium-range)) bounds the base premium, not the premium, so that the adjustment for a low trailing buy volume adds to the highest base premium too.

Trailing buy volume is that P1's own completed purchases confirmed later than 30 days before the sale opens, plus this sale's fiat. The 30 days are 720 hours ([clock](clock.md#clock-driver)). A purchase confirmed at 1 October 15:00 is outside a sale that opens at 1 November 15:00. A purchase confirmed at 2 October 15:00 is outside a sale that opens at 1 November 15:00. A purchase confirmed at 2 October 15:01 is inside a sale that opens at 1 November 15:00. Another open sale is outside the sum. A P1 and a P1C do not share a sum.

| Trailing buy volume | Volume adjustment |
| --- | --- |
| Under 5,000 | +3% |
| 5,000 up to under 10,000 | +1% |
| 10,000 up to under 25,000 | 0 |
| 25,000 through 50,000 | −0.25% |
| Above 50,000 | −0.5% |

A base premium of 5% and a trailing buy volume under 5,000 price the sale at 8%. A base premium of 1% and a trailing buy volume above 50,000 price the sale at 1%. The rate is fixed when the sale opens.

The maximum buy is 50,000 fiat. A named amount above 50,000 does not open a sale. A named amount of 50,000 is within the maximum buy.

These two stand alone on the worked lot below. They are not the filling sales.

Base premium 5%, no completed purchase in the 30 days, P1 names 4,860, spot 8,000,000 per bitcoin. The trailing buy volume is 4,860. The premium is 8%. The price is 8,640,000 per bitcoin. The sale allocation is 56,250 sats. Reserved fiat is 4,860. The lot stays open.

Base premium 1%, completed purchases of 10,000 confirmed in the 30 days, P1 names 40,400, spot 8,000,000 per bitcoin. The trailing buy volume is 50,400. The premium is 1%. The price is 8,080,000 per bitcoin. The sale allocation is 500,000 sats. Reserved fiat is 40,400. The lot stays open.

## Spot

BB keeps the last spot it fetched, with the time it fetched it, in its database ([backup](backup.md)). When a screen or a command needs spot, and none is kept or the kept one is at least 5 minutes old, BB fetches a new one. When that fetch gives none, BB uses the kept one until it is more than 65 minutes old. After that, or with none kept, the oracle has no spot. BB keeps a spot for those 5 minutes, because a spot that moved between every two replies would show a P1 the changed price without end ([menu](menu.md)). P2 carries a move only until BB fetches again. Outside the spot seam, the spot a case gives is the one BB keeps. In production, on a rupee desk, the price oracle asks CoinDCX for spot in rupees, and asks Zebpay when CoinDCX gives none. A dollar desk asks Coinbase and Kraken ([desk currency](currency.md#dollar-spot)). A fetch gives none only when both give none.

CoinDCX gives the price of its latest BTCINR trade. Zebpay gives the `market` price of its BTC-INR ticker. Spot is that price to the nearest whole fiat, with a half rounded up, so a screen shows the spot that prices a sale. An exchange gives none when its whole answer has not arrived within 5 seconds, when that answer is a redirect, an error, longer than 64 KiB, for another market, or has no price, and when its price, so rounded, is outside the Rs. 1,00,000 to Rs. 10,00,00,000 per bitcoin that Record a lot takes ([menu](menu.md)). CoinDCX also gives none when that trade is at least 5 minutes old or has no time, so a market that stopped trading gives no spot. Zebpay's ticker has no time, so BB cannot tell how old its price is. BB answers no message while it waits ([ADR-0080](../adr/0080-fetch-spot-inside-the-messages-write.md)), so a fetch takes at most 10 seconds.

## A worked lot

The open, plugin-off lot in [inventory](inventory.md). One P1 has base premium 4% and custody mode self-custody. One P1C, introduced by that P1, has base premium 5%, referral share 50%, and custody mode custody. Neither has a completed purchase in the 30 days before these sales open. Each price is that sale's spot marked up by that P1's premium. The premium amount is the price minus the base price. Each sale keeps its fiat and its sats from when it opens. There is no price when the oracle has no spot. Outside this model: spot with no premium, which drops the premium P2 runs the desk to earn; the purchase cost as the sale rate, which folds the loss path into the price; a per-P1 base price. An offer is priced from the lot's base price, in [offer](offer.md).

### 1. Lot

| | |
| --- | --- |
| Purchase cost | 80,000 |
| Acquisition price | 7,500,000 per bitcoin |
| Base price | 8,000,000 per bitcoin |
| Net sats | 1,066,666 |
| Fiat account | `p2-lot@fixture` |

### 2. Sales

| | P1 | P1C |
| --- | --- | --- |
| Base premium | 4% | 5% |
| Referral share | | 50% |
| Trailing buy volume | 46,480 | 33,520 |
| Volume adjustment | −0.25% | −0.25% |
| Premium | 3.75% | 4.75% |
| Spot | 8,000,000 per bitcoin | 10,000,000 per bitcoin |
| Price | 8,300,000 per bitcoin | 10,475,000 per bitcoin |
| Fiat amount | 46,480 | 33,520 |
| Sale allocation | 560,000 sats | 320,000 sats |
| Spot above the base price | 0 | 2,000,000 per bitcoin |
| Premium fraction on spot | 300,000 per bitcoin | 475,000 per bitcoin |
| Premium amount | 300,000 per bitcoin | 2,475,000 per bitcoin |
| Sats this fiat would take at the base price | 581,000 | 419,000 |
| Premium sats | 21,000 | 99,000 |
| Those premium sats at the base price | 1,680 fiat | 7,920 fiat |

The worked lot's lifecycle and accounting are canonical in [lot](lot.md), its payout behavior is canonical in [payouts](payouts.md), and its referral allocation is canonical in [referral](referral.md).

## P1 opens a sale

P1 names a fiat amount. When one lot is open, the sale opens on that lot. When more than one lot is open, the sale opens on the oldest open lot in which the named amount fits. The oldest lot is the one recorded earlier. A sale is not split across lots. A newer lot is used only when the amount does not fit an older one. The amount fits on a lot when the fiat fits in that lot's purchase cost left after recovered fiat and reserved fiat, the division by that lot's price before the floor is at most that lot's saleable sats, the price is at least that lot's base price, the amount is at least the default minimum buy and not more than the maximum buy, and it fits a fiat account of that lot ([fiat account](fiat-account.md)). A price below that lot's base price would spend the margin between the base price and the acquisition price. When the amount fits on no open lot, no sale opens. The premium is that P1's base premium plus the volume adjustment, and at least 1%. The price is spot marked up by that premium, so a rise in spot after P2 entered the base price is in it. The premium amount is that price minus the base price, so a rise of spot above the base price is in the premium amount, and in the premium sats a P1C's referral share applies to. For a P1C, referral commission sats are specified in [referral](referral.md). The sale keeps that fiat and those sats from when it opens. The sats are that fiat divided by the price, floored to a whole sat. They fit in the saleable sats only when that division, before the floor, is at most the saleable sats, because flooring first would accept an amount whose division does not fit. A P1 who already has an open sale does not open another, on that lot or on another lot, because the menu shows that sale and offers no Buy, and a second sale would reserve more purchase cost. The sale reserves that fiat against the lot and takes that sale allocation from the lot. Reserved fiat stays within the unrecovered purchase cost. The default minimum buy, an oversized request, and a final sale are not part of this. A fiat amount above the maximum buy does not open a sale.

Seeded, on the worked lot: the P1's base premium is 4%, with no completed purchase in the 30 days. P1 names 46,480 and spot is 8,000,000 per bitcoin. The premium is 3.75%. The price is 8,300,000 per bitcoin. Fiat is 46,480. The sale allocation is 560,000 sats. Reserved fiat is 46,480. The lot stays open.

When the oracle has no spot, there is no price and no sale.

Spot 6,000,000 per bitcoin and premium 3.75% make a price of 6,225,000 per bitcoin. That price is below the base price of 8,000,000 per bitcoin, so no sale opens.

P1 names 50,001. No sale opens.

## Last sale allocation

Given a send-later external sale of 946,416 sats for 59,151 fiat, recovered fiat is 59,151 and saleable sats left are 120,250. The lot is open. The P1C's base premium is 5%, referral share is 50%, and custody mode is custody. With no completed purchase in the 30 days, the P1C names 10,101 and spot is 8,000,000 per bitcoin. The trailing buy volume is 10,101, the volume adjustment is 0, the premium is 5%, and the price is 8,400,000 per bitcoin. The sale allocation is 120,250 sats. Reserved fiat is 10,101, saleable sats are 0, and the lot stays open rather than closing at a loss. Another P1, with no open sale, names 2,500. No sale opens, and the lot stays open.

Given that sale is confirmed, recovered fiat is 69,252 and the lot is closed at a loss. A later request by the P1C for 10,101 does not open a sale. Recovered fiat stays 69,252, reserved fiat stays 0, and the lot stays closed at a loss. Loss-close accounting and payouts are in [lot](lot.md) and [payouts](payouts.md).

## Oversized request

P1 names a fiat amount above the maximum available. No sale opens. BB reports the maximum available and the sats that amount buys at its price. A smaller sale does not open, because that would be a different amount than the one P1 named. BB does not report the purchase cost left alone, because that fiat can be more than the saleable sats cover. The maximum available is the greatest whole fiat amount that fits in the purchase cost left after recovered fiat and reserved fiat, whose division by the price, before it is floored to a whole sat, is at most the saleable sats, whose price is at least that lot's base price, and it is at least the default minimum buy and not more than the maximum buy. Each such amount uses the premium for its own trailing buy volume. An amount whose price is below that lot's base price does not count. A lot on which no amount has a price at least its base price contributes none. When the greatest amount that fits is below the default minimum buy, there is no maximum available, because a P1 cannot buy that amount. When more than one lot is open, the maximum available is the greatest such amount on any open lot. A split lot with caps and a slot lot bound it further ([fiat account](fiat-account.md)). A fitting amount, a final sale, the default minimum buy, an offer acceptance, and an external sale are not part of this. An oracle with no spot is not part of this. A named amount whose own price is below the base price on every open lot is still an oversized request when there is a maximum available, because the P1 can still buy the maximum available. Each single-lot case stands alone on the worked lot. The P1's base premium is 4%, with no completed purchase in the 30 days. Spot is 8,000,000 per bitcoin. The premium is that base premium plus the volume adjustment for the amount.

Purchase cost left is 80,000. Saleable sats are 1,066,666. A named amount of 50,000 has trailing buy volume 50,000, premium 3.75%, and price 8,300,000 per bitcoin. Those sats fit in the saleable sats. The maximum available is 50,000. P1 names 50,001. No sale opens. The maximum available is 50,000. P1 names 80,001. No sale opens. The maximum available is 50,000. Reserved fiat stays 0. The lot stays open.

With the open P1 sale of 46,480, reserved fiat is 46,480 and saleable sats left are 506,666. Purchase cost left is 33,520. A named amount of 33,520 has trailing buy volume 33,520, premium 3.75%, and price 8,300,000 per bitcoin. Those sats fit in the saleable sats. Another P1, with the same base premium, no completed purchase, and no open sale, names 33,521. No sale opens. The maximum available is 33,520. Reserved fiat stays 46,480. The lot stays open.

Given an external sale of 1,000,000 sats for 40,000 fiat, the price of that external sale is 4,000,000 per bitcoin. Recovered fiat is 40,000. Saleable sats left are 66,666. The lot stays open. A named amount of 5,599 has trailing buy volume 5,599, premium 5%, and price 8,400,000 per bitcoin. That division floors to 66,654 sats, and before the floor it is within the 66,666 saleable sats. A named amount of 5,600 is above those saleable sats before the floor. P1 names 40,000. No sale opens. The maximum available is 5,599. Recovered fiat stays 40,000. Reserved fiat stays 0. P1 names 5,600. No sale opens. The maximum available is 5,599.

Spot is 7,700,000 per bitcoin. P1 names 30,000. The named amount has trailing buy volume 30,000, premium 3.75%, and price 7,988,750 per bitcoin, below the base price of 8,000,000 per bitcoin. A named amount of 24,999 has trailing buy volume 24,999, premium 4%, and price 8,008,000 per bitcoin, at least the base price. 25,000 has premium 3.75%, so its price is also 7,988,750 per bitcoin. No sale opens. The maximum available is 24,999. Reserved fiat stays 0.

The worked lot is recorded first and has a send-later external sale of 975,000 sats for 78,000 fiat. Purchase cost left is 2,000. Saleable sats left are 91,666. A newer lot is open, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, net sats 266,666, and recovered fiat 0. Spot is 8,000,000 per bitcoin. P1 names 25,000. No sale opens. On the worked lot, 2,000 has trailing buy volume 2,000, premium 7%, and price 8,560,000 per bitcoin. That division is within the 91,666 saleable sats, and 2,000 is the purchase cost left. On the newer lot, 20,000 has trailing buy volume 20,000, premium 4%, and price 8,320,000 per bitcoin. That division is within the 266,666 saleable sats, and 20,000 is the purchase cost. The maximum available is 20,000. Reserved fiat on both lots stays 0.

Standing alone, the worked lot is recorded first, with no recovered fiat, purchase cost 80,000, and saleable sats 1,066,666. The newer lot has purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and net sats 266,666. It has a send-later external sale of 240,000 sats for 18,000 fiat. Recovered fiat is 18,000. Saleable sats left are 26,666. Purchase cost left is 2,000. Spot is 8,000,000 per bitcoin. P1 names 50,001. No sale opens. On the worked lot, 50,000 has trailing buy volume 50,000, premium 3.75%, and price 8,300,000 per bitcoin. That division is within the 1,066,666 saleable sats. On the newer lot, 2,000 has trailing buy volume 2,000, premium 7%, and price 8,560,000 per bitcoin. That division is within the 26,666 saleable sats. The maximum available is 50,000. Reserved fiat on both lots stays 0.

Standing alone, the worked lot is open with no recovered fiat and base price 8,000,000 per bitcoin. The newer lot has purchase cost 20,000, acquisition price 4,000,000 per bitcoin, base price 5,000,000 per bitcoin, and net sats 500,000. Spot is 6,000,000 per bitcoin. P1 names 25,000. The named amount has trailing buy volume 25,000, premium 3.75%, and price 6,225,000 per bitcoin. On the worked lot the highest price is 6,420,000 per bitcoin, from premium 7% on an amount under 5,000. That price is below the base price of 8,000,000 per bitcoin, so the worked lot contributes none. On the newer lot, 20,000 has trailing buy volume 20,000, premium 4%, and price 6,240,000 per bitcoin. That price is at least the base price of 5,000,000 per bitcoin, and that division is within the 500,000 saleable sats. The maximum available is 20,000. No sale opens. Reserved fiat on both lots stays 0.

## Below the default minimum buy

The default minimum buy is 1,000. A sale a P1 opens below that amount does not open. When the purchase cost left after recovered fiat and reserved fiat is below the default minimum buy, a sale a P1 opens does not open. The named amount is not capped. That remainder is a final sale, the external sale in [external sale](external-sale.md). It is below the default minimum buy, so it is not the maximum available. No price, and a price below the base price, are not part of this. Each case stands alone on the worked lot. The P1's base premium is 4%, with no completed purchase in the 30 days. Spot is 8,000,000 per bitcoin.

P1 names 999. The trailing buy volume is 999. The premium is 7%. The price is 8,560,000 per bitcoin. Purchase cost left is 80,000. No sale opens. Reserved fiat stays 0. The lot stays open.

P1 names 1,000. The trailing buy volume is 1,000. The premium is 7%. The price is 8,560,000 per bitcoin. The sale allocation is 11,682 sats. A sale opens. Reserved fiat is 1,000. The lot stays open.

When the default minimum buy is 2,500, P1 names 2,499. The trailing buy volume is 2,499. The premium is 7%. The price is 8,560,000 per bitcoin. No sale opens. Reserved fiat stays 0. The lot stays open.

Given an external sale of 795,720 sats for 79,572 fiat, the price of that external sale is 10,000,000 per bitcoin. Recovered fiat is 79,572. Saleable sats left are 270,946. Purchase cost left is 428. The lot stays open. P1 names 428. No sale opens. It is not an oversized request. BB reports no maximum available. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. Given that external sale again, P1 names 400. No sale opens. It is not an oversized request. BB reports no maximum available. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. Given that external sale again, P1 names 1,000. The trailing buy volume is 1,000. The premium is 7%. The price is 8,560,000 per bitcoin. 428 fiat is 5,000 sats, and those sats fit in the saleable sats. 428 is below the default minimum buy, so it is not the maximum available. No sale opens. It is not an oversized request. BB reports no maximum available. The named amount is not capped. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open.

## Lot lifecycle

Closing, acquisition-fee entry, cancellation, sale expiry, fiat confirmation, settlement pending, lock, and loss close are specified in [lot](lot.md). An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. The P1 can cancel it before I've paid. After that mark, the P1's cancel does not end it. The payout consequences are specified in [payouts](payouts.md).

The lot's lock and its P2-profit and referral-commission outcomes are specified in [lot](lot.md) and [referral](referral.md). A locked lot rejects a new sale; the locked-lot seam remains below.

## Seams

### Message: spot

A P1 opens Check bitcoin price ([menu](menu.md)). The price oracle fake gives the spot a case sets, or none, and counts the fetches.

This runs with Code item `check-price` ([roadmap](../roadmap.md)).

Given a price oracle at 8,000,000 per bitcoin, Check bitcoin price shows `Spot: Rs. 80,00,000 per bitcoin`, and the fake counts one fetch. The oracle moves to 10,000,000 per bitcoin. 4 minutes 59 seconds after that fetch, the screen shows `Spot: Rs. 80,00,000 per bitcoin`, and the fake counts one fetch. 5 minutes after it, the screen shows `Spot: Rs. 1,00,00,000 per bitcoin`, and the fake counts two. 4 minutes 59 seconds after that second fetch, the screen shows `Spot: Rs. 1,00,00,000 per bitcoin`, and the fake counts two. Standing alone, the oracle gives no spot after the first fetch. 65 minutes after it, the screen shows `Spot: Rs. 80,00,000 per bitcoin`. 65 minutes and 1 second after it, the screen says `There is no price now.` Standing alone, BB stops and starts again, and 1 minute after the first fetch the screen shows `Spot: Rs. 80,00,000 per bitcoin`, and the fake counts one fetch.

### Message: spot from CoinDCX and Zebpay

A P1 with base premium 4% opens Check bitcoin price ([menu](menu.md)), with no spot kept. The HTTP price oracle runs real, against a fake CoinDCX and a fake Zebpay on loopback. Each fake answers only the request that its exchange takes, with status 404 for any other, and counts the requests it reads.

This runs with Code item `price-oracle` ([roadmap](../roadmap.md)).

In each case, the fake Zebpay's market price is 10,000,000 per bitcoin, and the fake CoinDCX's latest trade was made when the P1 sends the message, unless the case says otherwise. Given the fake CoinDCX's latest trade at 8,000,000 per bitcoin, the screen shows `Spot: Rs. 80,00,000 per bitcoin`, and the fake Zebpay counts no request. Standing alone, that trade is at 8,000,049.5 per bitcoin, and the screen shows `Spot: Rs. 80,00,050 per bitcoin` and `Your price: Rs. 83,20,052 per bitcoin, at your base premium`. Standing alone, that trade is at 8,000,049.4999999999999999 per bitcoin, and the screen shows `Spot: Rs. 80,00,049 per bitcoin`. Standing alone, that trade is at 100,000 per bitcoin, and the screen shows `Spot: Rs. 1,00,000 per bitcoin`. Standing alone, it is at 100,000,000 per bitcoin, and the screen shows `Spot: Rs. 10,00,00,000 per bitcoin`. Standing alone, the trade at 8,000,000 per bitcoin was made 1 millisecond less than 5 minutes before the P1's message, and the screen shows `Spot: Rs. 80,00,000 per bitcoin`. Standing alone, it was made 1 second after that message, while BB fetches, and the screen shows `Spot: Rs. 80,00,000 per bitcoin`.

In each of these cases, standing alone, the fake CoinDCX gives none, and the screen shows `Spot: Rs. 1,00,00,000 per bitcoin`: it answers status 503; it answers status 200 with no trades; it answers status 200 with an HTML page; it answers status 200 with a latest trade at 8,000,000 per bitcoin and 1 MiB of spaces after it; its latest trade is in ETHINR, at 300,000; its latest trade, at 8,000,000 per bitcoin, was made 5 minutes before the P1's message; its latest trade, at 8,000,000 per bitcoin, has no time; it redirects to a server whose latest trade is at 8,000,000 per bitcoin; its latest trade is at 99,999 per bitcoin; its latest trade is at 100,000,001 per bitcoin; its latest trade is at 10,000,000,000,000,000 per bitcoin. Standing alone, the fake CoinDCX reads the request and never answers, and the screen shows `Spot: Rs. 1,00,00,000 per bitcoin` no sooner than 5 seconds and within 7 seconds after the P1's message. Standing alone, it does the same when it answers status 200 and then sends one byte of its body every half second.

Standing alone, the fake CoinDCX answers status 503 and the fake Zebpay's market price is 10,000,049.5 per bitcoin, and the screen shows `Spot: Rs. 1,00,00,050 per bitcoin`. Standing alone, both answer status 503, and the screen says `There is no price now.` Standing alone, the fake CoinDCX answers status 503 and the fake Zebpay's ticker is for ETH-INR, at 300,000, and the screen says `There is no price now.`

### Command: open a sale

A P1 names a fiat amount.

The premium, the price, no spot, and a fiat amount above 50,000 run with Code item `price-sale`. A price below the base price runs with Code item `below-base-price`. Reserved fiat, the sale allocation, and a second name by the same P1 run with Code item `reserve-fiat`. The cases that start from a completed purchase run with Code item `confirm-fiat`, which confirms it ([roadmap](../roadmap.md)).

Given the worked lot and a P1 with base premium 4% and no completed purchase in the 30 days, when P1 names 46,480 and spot is 8,000,000 per bitcoin, the result is an open sale with premium 3.75%, price 8,300,000 per bitcoin, fiat 46,480, sale allocation 560,000 sats, and reserved fiat 46,480. The lot stays open. When the oracle has no spot, the result is no sale. When spot is 6,000,000 per bitcoin, the price is 6,225,000 per bitcoin, below the base price, and the result is no sale. When P1 names 50,001, the result is no sale. Given that open sale of fiat 46,480 on the worked lot, when that same P1 names 2,500 on that lot and spot is 8,000,000 per bitcoin, no sale opens. Reserved fiat stays 46,480. Given that open sale on the worked lot, when that same P1 names 2,500 on another open lot with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, and spot is 8,000,000 per bitcoin, no sale opens. Reserved fiat on the worked lot stays 46,480. The other lot's reserved fiat stays 0.

Standing alone on that lot, base premium 5%, no completed purchase in the 30 days, P1 names 4,860, and spot is 8,000,000 per bitcoin: the premium is 8%, the price is 8,640,000 per bitcoin, the sale allocation is 56,250 sats, and reserved fiat is 4,860. The price screen shows `Amount: Rs. 4,860`, `You receive: 56,250 sats`, `Spot: Rs. 80,00,000 per bitcoin`, `Your price: Rs. 86,40,000 per bitcoin`, and `Your premium: 8%` ([menu](menu.md)). Standing alone, base premium 1%, completed purchases of 10,000 confirmed in the 30 days, P1 names 40,400, and spot is 8,000,000 per bitcoin: the premium is 1%, the price is 8,080,000 per bitcoin, the sale allocation is 500,000 sats, and reserved fiat is 40,400. Standing alone, P1 names 2,500, with base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin. The trailing buy volume is 2,500. The premium is 7%. The price is 8,560,000 per bitcoin. The sale allocation is 29,205 sats. Reserved fiat is 2,500. The lot stays open. Standing alone on that lot, for that P1 with base premium 4% and spot 8,000,000 per bitcoin, a completed purchase of 10,000 confirmed at 2 October 15:00 is outside a sale of 46,480 that opens at 1 November 15:00, so the trailing buy volume stays 46,480, the premium is 3.75%, and the sale allocation is 560,000 sats; when that 10,000 purchase is confirmed at 2 October 15:01, it is inside that 1 November 15:00 sale, and the trailing buy volume is 56,480.

These price screens run with Code item `price-sale` ([menu](menu.md)). Each stands alone, with base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin. Each shows `Spot: Rs. 80,00,000 per bitcoin` below the sats. Buy `2` shows `Amount: Rs. 5,000`, `You receive: 59,523 sats`, `Your price: Rs. 84,00,000 per bitcoin`, and `Your premium: 5%`. Buy `3` shows `Amount: Rs. 10,000`, `You receive: 120,192 sats`, `Your price: Rs. 83,20,000 per bitcoin`, and `Your premium: 4%`. Buy `4` shows `Amount: Rs. 25,000`, `You receive: 301,204 sats`, `Your price: Rs. 83,00,000 per bitcoin`, and `Your premium: 3.75%`. With base premium 1%, Buy `4` shows `Amount: Rs. 25,000`, `You receive: 309,405 sats`, `Your price: Rs. 80,80,000 per bitcoin`, and `Your premium: 1%`, because the premium is at least 1%. Other amount `50000` is within the maximum buy and shows `Amount: Rs. 50,000`, `You receive: 602,409 sats`, `Your price: Rs. 83,00,000 per bitcoin`, and `Your premium: 3.75%`. Each screen ends with `1. Confirm`, `2. Change amount`, and `0. Go back`.

### Command: open a sale — oldest open lot

A P1 names a fiat amount.

This runs with Code item `reserve-fiat`. The cases that start from an external sale run with Code item `external-sale` ([roadmap](../roadmap.md)).

The worked lot is recorded first. A newer lot is recorded after it, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-newer@fixture`. Its net sats are 266,666. Both lots are open. The P1's base premium is 4%, with no completed purchase in the 30 days and no open sale. Spot is 8,000,000 per bitcoin.

When P1 names 2,500, the sale opens on the worked lot. The premium is 7%. The price is 8,560,000 per bitcoin. The sale allocation is 29,205 sats. Reserved fiat on the worked lot is 2,500. Reserved fiat on the newer lot is 0. Saleable sats on the newer lot stay 266,666.

Standing alone, the worked lot has a send-later external sale of 975,000 sats for 78,000 fiat. Recovered fiat is 78,000. Saleable sats left are 91,666. The newer lot is open with saleable sats 266,666 and recovered fiat 0. When P1 names 10,000, no sale opens on the worked lot. The sale opens on the newer lot. The premium is 4%. The price is 8,320,000 per bitcoin. The sale allocation is 120,192 sats. Reserved fiat on the newer lot is 10,000. Reserved fiat on the worked lot stays 0. Recovered fiat on the worked lot stays 78,000.

Standing alone, the worked lot has that external sale, recovered fiat 78,000. The newer lot has a send-later external sale of 240,000 sats for 18,000 fiat. Recovered fiat is 18,000. Saleable sats left are 26,666. When P1 names 2,500, no sale opens. The maximum available is 2,000, which buys 23,364 sats. That report runs with Code item `oversized-request`. Reserved fiat on both lots stays 0.

Standing alone, the worked lot is open with no recovered fiat. The newer lot has purchase cost 20,000, acquisition price 4,000,000 per bitcoin, base price 5,000,000 per bitcoin, and fiat account `p2-newer@fixture`. Its net sats are 500,000. Spot is 6,000,000 per bitcoin. When P1 names 2,500, the price is 6,420,000 per bitcoin, below the worked lot's base price. No sale opens on the worked lot. The sale opens on the newer lot. The premium is 7%. The sale allocation is 38,940 sats. Reserved fiat on the newer lot is 2,500. Reserved fiat on the worked lot stays 0.

### Command: open a sale — last sale allocation

A P1 names a fiat amount.

The open sale and its sale allocation run with Code item `external-sale`, which records the external sale they start from. Confirming that sale runs with Code item `confirm-fiat`. The lot closed at a loss runs with Code item `loss-close` ([roadmap](../roadmap.md)).

Given a send-later external sale of 946,416 sats for 59,151 fiat, recovered fiat is 59,151 and saleable sats left are 120,250. When the P1C names 10,101, with base premium 5%, referral share 50%, custody mode custody, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin, the result is an open sale with premium 5%, price 8,400,000 per bitcoin, fiat 10,101, and sale allocation 120,250 sats. Reserved fiat is 10,101, saleable sats are 0, and the lot stays open rather than closing at a loss. When another P1, with no open sale, names 2,500, no sale opens and the lot stays open. Given that sale confirmed, recovered fiat is 69,252 and the lot is closed at a loss. When the P1C names 10,101 again, no sale opens and the lot stays closed at a loss.

### Command: open a sale — oversized request

A P1 names a fiat amount.

This runs with Code item `oversized-request` ([roadmap](../roadmap.md)).

Each case stands alone on the worked lot, with a P1 of base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin. When P1 names 50,001, no sale opens. The maximum available is 50,000, which buys 602,409 sats. When P1 names 80,001, no sale opens. The maximum available is 50,000. Reserved fiat stays 0. The lot stays open. With Code item `confirm-fiat`, standing alone, that P1 has a completed purchase of 10,000 confirmed in the 30 days. When P1 names 18,446,744,073,709,551,615, the greatest amount BB reads, no sale opens. The maximum available is 50,000. Reserved fiat stays 0. The lot stays open. With the open P1 sale of 46,480, when another P1, with the same base premium, no completed purchase, and no open sale, names 33,521, no sale opens. The maximum available is 33,520, which buys 403,855 sats. Reserved fiat stays 46,480. The lot stays open. Given an external sale of 1,000,000 sats for 40,000 fiat, recovered fiat is 40,000 and saleable sats left are 66,666. When P1 names 40,000, no sale opens. The maximum available is 5,599. That amount floors to 66,654 sats, and before the floor it is within the 66,666 saleable sats. Recovered fiat stays 40,000. Reserved fiat stays 0. The lot stays open. When P1 names 5,600, no sale opens. 5,600 is above those saleable sats before the floor. The maximum available is 5,599. Standing alone, spot is 7,700,000 per bitcoin. When P1 names 30,000, no sale opens. Its price is 7,988,750 per bitcoin, below the base price. 24,999 has price 8,008,000 per bitcoin. The maximum available is 24,999, which buys 312,175 sats. Reserved fiat stays 0. The multi-lot cases run with Code item `oversized-request`. The P1's base premium is 4%, with no completed purchase in the 30 days and no open sale. Standing alone, the worked lot is recorded first and has a send-later external sale of 975,000 sats for 78,000 fiat. Purchase cost left is 2,000 and saleable sats left are 91,666. A newer lot is open, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, net sats 266,666, and recovered fiat 0. Spot is 8,000,000 per bitcoin. When P1 names 25,000, no sale opens. On the worked lot, 2,000 has price 8,560,000 per bitcoin and is the purchase cost left. On the newer lot, 20,000 has price 8,320,000 per bitcoin and is the purchase cost. The maximum available is 20,000, which buys 240,384 sats. Reserved fiat on both lots stays 0. Standing alone, the worked lot is recorded first, with no recovered fiat, purchase cost 80,000, and saleable sats 1,066,666. The newer lot has purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and net sats 266,666, and a send-later external sale of 240,000 sats for 18,000 fiat. Recovered fiat is 18,000. Saleable sats left are 26,666. Purchase cost left is 2,000. Spot is 8,000,000 per bitcoin. When P1 names 50,001, no sale opens. On the worked lot, 50,000 has price 8,300,000 per bitcoin. On the newer lot, 2,000 has price 8,560,000 per bitcoin. The maximum available is 50,000. Reserved fiat on both lots stays 0. Standing alone, the worked lot is open with no recovered fiat and base price 8,000,000 per bitcoin. The newer lot has purchase cost 20,000, acquisition price 4,000,000 per bitcoin, base price 5,000,000 per bitcoin, and net sats 500,000. Spot is 6,000,000 per bitcoin. When P1 names 25,000, the highest price on the worked lot is 6,420,000 per bitcoin, below its base price, so that lot contributes none. On the newer lot, 20,000 has price 6,240,000 per bitcoin, at least its base price. The maximum available is 20,000, which buys 320,512 sats. No sale opens. Reserved fiat on both lots stays 0.

### Command: open a sale — below the default minimum buy

A P1 names a fiat amount.

Each case below names its Code item ([roadmap](../roadmap.md)).

Naming 999 runs with Code item `price-sale`. The default minimum buy is 1,000. The case stands alone on the worked lot, with a P1 of base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin. When P1 names 999, no sale opens. The trailing buy volume is 999. The premium is 7%. The price is 8,560,000 per bitcoin. Reserved fiat stays 0. The lot stays open.

Naming 1,000 runs with Code item `reserve-fiat`. On that lot, when P1 names 1,000, the trailing buy volume is 1,000, the premium is 7%, and the price is 8,560,000 per bitcoin. The sale allocation is 11,682 sats. A sale opens. Reserved fiat is 1,000. The lot stays open.

Naming 2,499 when the default minimum buy is 2,500 runs with Code item `default-minimum-buy`. On that lot, the trailing buy volume is 2,499, the premium is 7%, and the price is 8,560,000 per bitcoin. No sale opens. Reserved fiat stays 0. The lot stays open.

The remainder cases run with Code item `final-sale`. An external sale of 795,720 sats for 79,572 fiat is recorded on the worked lot. Recovered fiat is 79,572 and saleable sats left are 270,946. When P1 names 428, no sale opens. It is not an oversized request. BB reports no maximum available. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. With that external sale, when P1 names 400, no sale opens. It is not an oversized request. BB reports no maximum available. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. With that external sale, when P1 names 1,000, the trailing buy volume is 1,000, the premium is 7%, and the price is 8,560,000 per bitcoin. 428 fiat is 5,000 sats. 428 is below the default minimum buy, so it is not the maximum available. No sale opens. It is not an oversized request. BB reports no maximum available. The named amount is not capped. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open.

### Command: open a sale — lot closing

A P1 names a fiat amount.

This runs with Code item `lot-closing` ([roadmap](../roadmap.md)).

Given the open P1 sale of 46,480, when the P1C names 33,520, with base premium 5%, no completed purchase in the 30 days, and spot 10,000,000 per bitcoin, the result is an open sale with trailing buy volume 33,520, premium 4.75%, price 10,475,000 per bitcoin, fiat 33,520, and sale allocation 320,000 sats. Reserved fiat is 80,000. Recovered fiat is 0. The lot is closing. When another P1, with no open sale, names 2,500, no sale opens. Reserved fiat stays 80,000. Recovered fiat stays 0. The lot stays closing. Given a send-later external sale of 419,000 sats for 33,520 fiat, recovered fiat is 33,520, saleable sats left are 647,666, and the lot is open. When P1 names 46,480, with base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin, the result is an open sale with trailing buy volume 46,480, premium 3.75%, price 8,300,000 per bitcoin, fiat 46,480, and sale allocation 560,000 sats. Reserved fiat is 46,480. Recovered fiat stays 33,520. The lot is closing. When another P1, with no open sale, names 2,500, no sale opens. Reserved fiat stays 46,480. Recovered fiat stays 33,520. The lot stays closing.

### Command: open a sale — locked lot

A P1 names a fiat amount.

This runs with Code item `lock-lot` ([roadmap](../roadmap.md)).

Given the worked lot locked, when P1 names 46,480 and spot is 8,000,000 per bitcoin, the completed purchase of 46,480 is inside the 30 days. The trailing buy volume is 92,960. The volume adjustment is −0.5%. The premium is 3.5%. The price is 8,280,000 per bitcoin. No sale opens. Reserved fiat stays 0. Recovered fiat stays 80,000. The lot stays locked.
