# Sale

## Premium

The premium is that P1's base premium plus the volume adjustment for the trailing buy volume, and it is at least 1% ([ADR-0029](../adr/0029-premium-is-base-premium-plus-volume-adjustment.md)). The base premium is the percent P2 recorded for that P1, from 1% through 5%.

Trailing buy volume is that buyer's own completed purchases confirmed later than 30 days before the sale opens, to the same time of day, plus this sale's fiat. A purchase confirmed at 1 October 15:00 is outside a sale that opens at 1 November 15:00. Another open sale is outside the sum. A P1 and a P1C do not share a sum.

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
| Fewer sats than that | 21,000 | 99,000 |
| Those fewer sats at the base price | 1,680 fiat | 7,920 fiat |

### 3. From open to lock

1. The P1 sale opens. Reserved fiat is 46,480. The lot stays open.
2. The P1C sale opens. Reserved fiat is 80,000. The lot is closing and accepts no new sales. P2 enters an acquisition fee of 30,000 sats.
3. P2 confirms both receipts. Recovered fiat is 80,000. The lot is settlement pending.
4. One payout batch pays the P1's 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. Acknowledging that broadcast records a payout-batch fee of 2,000 sats.
5. The P1C's 320,000 sats are custodial sats. The custody-reserve payout moves those sats and the withheld 30,000 together, 350,000 sats, to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, the reserve address P2 gives. Acknowledging that broadcast records a custody-reserve payout fee of 1,000 sats. The lot locks.

### 4. Sats left after the sale allocations

| | Sats |
| --- | --- |
| Net sats | 1,066,666 |
| P1 sale allocation | 560,000 |
| P1C sale allocation | 320,000 |
| Left | 186,666 |

| Of the 186,666 | Sats | At the base price |
| --- | --- | --- |
| Priced above the base price, P1 sale | 21,000 | 1,680 fiat |
| Priced above the base price, P1C sale | 99,000 | 7,920 fiat |
| Priced above the base price, both | 120,000 | 9,600 fiat |
| Above the 1,000,000 sats a base-price recovery would take | 66,666 | |
| Left | 186,666 | |

### 5. Gross profit sats

| | Sats |
| --- | --- |
| Left after sale allocations | 186,666 |
| Payout-batch fee | 2,000 |
| Left | 184,666 |
| Custody-reserve payout fee | 1,000 |
| Left | 183,666 |
| Withheld acquisition fee | 30,000 |
| Gross profit sats | 153,666 |

The premium amounts are still 300,000 and 2,475,000 per bitcoin.

### 6. Referral commission

| | |
| --- | --- |
| Split from | the P1C sale's premium amount |
| Premium sats | 99,000 |
| Referral share | 50% |
| Referral commission sats | 49,500 |
| P2 profit sats | 104,166 |
| At lock | both remain in the inventory wallet |

The referral share is the one recorded for that P1C. The share of that sale's premium sats is floored to a whole sat. That result is the sale's uncapped commission. A referring P1 who is deactivated when the lot locks has an uncapped commission of 0. On one lot, the referral commission sats are those uncapped commissions when their sum is not more than the lot's gross profit sats. When the sum is more, each commission is the product of that sale's uncapped sats and the gross profit sats, divided by the uncapped sum, floored to a whole sat ([ADR-0010](../adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0031](../adr/0031-scale-referral-commissions-to-gross-profit.md)). Sats the flooring leaves are P2 profit sats. The referring P1 in this lot is not deactivated, so the commission is allocated. The payout is in [referral](referral.md). With a withheld acquisition fee of 140,000 sats, gross profit sats are 43,666, referral commission sats are 43,666, and P2 profit sats are 0.

Two P1C sales that stand alone, both referring P1s active. Gross profit sats are 40,000. One sale has premium sats 60,000 and referral share 50%. Its uncapped commission is 30,000. The other has premium sats 40,000 and referral share 50%. Its uncapped commission is 20,000. The commissions are 24,000 and 16,000. P2 profit sats are 0. The same sales with gross profit sats 40,001 leave commissions 24,000 and 16,000, and P2 profit sats are 1. Deactivating the referring P1 of the 60,000-sat sale, with gross profit sats 40,000, leaves commissions 0 and 20,000. P2 profit sats are 20,000.

## P1 opens a sale

On one open lot, P1 names a fiat amount. The premium is that P1's base premium plus the volume adjustment, and at least 1%. The price is spot marked up by that premium. The premium amount is that price minus the base price. The sale keeps that fiat and those sats from when it opens. It reserves that fiat against the lot and takes that sale allocation from the lot. Reserved fiat stays within the unrecovered purchase cost. The default minimum buy, an oversized request, a final sale, and fiat confirmation are not part of this. A fiat amount above the maximum buy does not open a sale.

Seeded, on the worked lot: the P1's base premium is 4%, with no completed purchase in the 30 days. P1 names 46,480 and spot is 8,000,000 per bitcoin. The premium is 3.75%. The price is 8,300,000 per bitcoin. Fiat is 46,480. The sale allocation is 560,000 sats. Reserved fiat is 46,480. The lot stays open.

When the oracle has no spot, there is no price and no sale.

Spot 6,000,000 per bitcoin and premium 3.75% make a price of 6,225,000 per bitcoin. That price is below the base price of 8,000,000 per bitcoin, so no sale opens.

P1 names 50,001. No sale opens.

## Oversized request

P1 names a fiat amount above the maximum available. No sale opens. BB reports the maximum available ([ADR-0028](../adr/0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md)). The maximum available is the greatest whole fiat amount that fits in the purchase cost left after recovered fiat and reserved fiat, and whose sats at the price fit in the saleable sats, and it is at least the default minimum buy and not more than the maximum buy. When no such amount exists, there is no maximum available ([ADR-0033](../adr/0033-the-maximum-available-is-at-least-the-default-minimum-buy.md)). A fitting amount, a final sale, the default minimum buy, an offer acceptance, and an external sale are not part of this. No price, and a price below the base price, are not part of this. Each case stands alone on the worked lot. The P1's base premium is 4%, with no completed purchase in the 30 days. Spot is 8,000,000 per bitcoin. The premium is that base premium plus the volume adjustment for the named amount.

Purchase cost left is 80,000. Saleable sats are 1,066,666. A named amount of 50,000 has trailing buy volume 50,000, premium 3.75%, and price 8,300,000 per bitcoin. Those sats fit in the saleable sats. The maximum available is 50,000. P1 names 50,001. No sale opens. The maximum available is 50,000. P1 names 80,001. No sale opens. The maximum available is 50,000. Reserved fiat stays 0. The lot stays open.

With the open P1 sale of 46,480, reserved fiat is 46,480 and saleable sats left are 506,666. Purchase cost left is 33,520. A named amount of 33,520 has trailing buy volume 33,520, premium 3.75%, and price 8,300,000 per bitcoin. Those sats fit in the saleable sats. P1 names 33,521. No sale opens. The maximum available is 33,520. Reserved fiat stays 46,480. The lot stays open.

Given an external sale of 1,000,000 sats for 40,000 fiat, the price of that external sale is 4,000,000 per bitcoin. Recovered fiat is 40,000. Saleable sats left are 66,666. The lot stays open. A named amount of 5,599 has trailing buy volume 5,599, premium 5%, and price 8,400,000 per bitcoin. Those sats fit in the saleable sats. A named amount of 5,600 does not. P1 names 40,000. No sale opens. The maximum available is 5,599. Recovered fiat stays 40,000. Reserved fiat stays 0. P1 names 5,600. No sale opens. The maximum available is 5,599.

## Below the default minimum buy

The default minimum buy is 1,000. A sale a P1 opens below that amount does not open. When the purchase cost left after recovered fiat and reserved fiat is below the default minimum buy, a sale a P1 opens does not open. The named amount is not capped. That remainder is a final sale, the external sale in [external sale](external-sale.md) ([ADR-0032](../adr/0032-a-final-sale-is-an-external-sale.md)). It is below the default minimum buy, so it is not the maximum available ([ADR-0033](../adr/0033-the-maximum-available-is-at-least-the-default-minimum-buy.md)). No price, and a price below the base price, are not part of this. Each case stands alone on the worked lot. The P1's base premium is 4%, with no completed purchase in the 30 days. Spot is 8,000,000 per bitcoin.

P1 names 999. The trailing buy volume is 999. The premium is 7%. The price is 8,560,000 per bitcoin. Purchase cost left is 80,000. No sale opens. Reserved fiat stays 0. The lot stays open.

Given an external sale of 795,720 sats for 79,572 fiat, the price of that external sale is 10,000,000 per bitcoin. Recovered fiat is 79,572. Saleable sats left are 270,946. Purchase cost left is 428. The lot stays open. P1 names 428. No sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. Given that external sale again, P1 names 400. No sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. Given that external sale again, P1 names 1,000. The trailing buy volume is 1,000. The premium is 7%. The price is 8,560,000 per bitcoin. 428 fiat is 5,000 sats, and those sats fit in the saleable sats. 428 is below the default minimum buy, so it is not the maximum available. No sale opens. It is not an oversized request. BB reports no maximum available. The named amount is not capped. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open.

## Closing

The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new sales. An offer acceptance and an external sale are not part of this.

Given the open P1 sale of 46,480, the P1C names 33,520. The P1C's base premium is 5%, with no completed purchase in the 30 days. Spot is 10,000,000 per bitcoin. The trailing buy volume is 33,520. The premium is 4.75%. The price is 10,475,000 per bitcoin. The sale allocation is 320,000 sats. Reserved fiat is 80,000. Recovered fiat is 0. The lot is closing. P1 names 1,000. No sale opens. Reserved fiat stays 80,000. Recovered fiat stays 0. The lot stays closing.

Given a send-later external sale of 419,000 sats for 33,520 fiat, recovered fiat is 33,520, saleable sats left are 647,666, and the lot is open. P1 names 46,480. The base premium is 4%, with no completed purchase in the 30 days. Spot is 8,000,000 per bitcoin. The trailing buy volume is 46,480. The premium is 3.75%. The price is 8,300,000 per bitcoin. The sale allocation is 560,000 sats. Reserved fiat is 46,480. Recovered fiat stays 33,520. The lot is closing. P1 names 1,000. No sale opens. Reserved fiat stays 46,480. Recovered fiat stays 33,520. The lot stays closing.

## Acquisition fee

P2 enters the acquisition fee, one total in sats, while the lot is closing. Net sats do not change. That total is withheld before referral commission. The settlement-pending entry is in [external sale](external-sale.md). The return to open is below.

Given both worked sales open, reserved fiat is 80,000 and the lot is closing. P2 enters 30,000 sats. The acquisition fee is 30,000 sats. Net sats stay 1,066,666. Reserved fiat stays 80,000. Recovered fiat stays 0. The lot stays closing.

Given the open P1 sale of 46,480, the lot is open. An acquisition fee of 30,000 sats does not enter. Net sats stay 1,066,666.

## Cancellation

Cancelling an open sale releases that sale's reserved fiat and sale allocation. When recovered fiat plus reserved fiat then falls short of the purchase cost, the lot is open. An acquisition fee already entered stays. The offered lot is in [offer](offer.md).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, cancelling the P1 sale leaves reserved fiat 33,520 and recovered fiat 0. Saleable sats are 746,666. The lot is open. The acquisition fee stays 30,000. Net sats stay 1,066,666. The P1C sale stays open.

## Fiat confirmation

P2 confirms fiat for a sale. That gross fiat becomes recovered fiat, and that sale's reserved fiat is released. The sale is a completed purchase. Its sale allocation stays. Settlement pending is below. The offered lot is in [offer](offer.md).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, P2 confirms the P1 receipt of 46,480. Recovered fiat is 46,480. Reserved fiat is 33,520. Saleable sats stay 186,666. The lot stays closing. The acquisition fee stays 30,000. Net sats stay 1,066,666. No payout is returned.

## Settlement pending

The lot becomes settlement pending when recovered fiat equals the purchase cost. It is not locked. Any payout it still owes is unacknowledged. The offered case is in [offer](offer.md). The custody-reserve payout and the acknowledgement that locks the lot are in [electrum plugin](electrum-plugin.md).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, P2 confirms the P1 receipt of 46,480 and the P1C receipt of 33,520. Recovered fiat is 80,000. Reserved fiat is 0. Saleable sats are 186,666. The P1C's 320,000 sats are custodial sats. The P1's completed self-custody purchase of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is not yet paid. The lot is settlement pending. The acquisition fee stays 30,000. Net sats stay 1,066,666. No payout acknowledgement is recorded. No payout is returned.

## Lock

The lot locks from settlement pending once every payout it owes is acknowledged ([electrum plugin](electrum-plugin.md)). It cannot reopen.

Given the worked lot locked, P1 names 46,480 and spot is 8,000,000 per bitcoin. The completed purchase of 46,480 is inside the 30 days. The trailing buy volume is 92,960. The volume adjustment is −0.5%. The premium is 3.5%. The price is 8,280,000 per bitcoin. No sale opens. Reserved fiat stays 0. Recovered fiat stays 80,000. The lot stays locked.

P2 profit sats and referral commission sats are the figures above. They stay in the inventory wallet. P2 profit sats are not a later inventory lot. BB does not verify that they stay unspent. The withheld acquisition fee does not remain in the inventory wallet. Lock does not pay the referring P1.

On the worked lot, the payout-batch fee is 2,000 sats and the custody-reserve payout fee is 1,000 sats. P2 profit sats are 104,166 and stay 104,166 when P2 records a later lot, plugin off, with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`. That lot's net sats are 1,066,666. There is no broadcast. Custodial sats stay 320,000. When the referring P1 is deactivated before the lot locks, referral commission sats are 0 and P2 profit sats are 153,666. With a withheld acquisition fee of 140,000 sats and those same fees, the custody-reserve payout is 460,000 sats, gross profit sats are 43,666, referral commission sats are 43,666, and P2 profit sats are 0. The two P1C sales that stand alone are unchanged: with gross profit sats 40,000 the commissions are 24,000 and 16,000 and P2 profit sats are 0; with gross profit sats 40,001 the commissions are 24,000 and 16,000 and P2 profit sats are 1; deactivating the referring P1 of the 60,000-sat sale, with gross profit sats 40,000, leaves commissions 0 and 20,000 and P2 profit sats 20,000.

## Closed at a loss

The lot is closed at a loss when no saleable sats and no open sale remain, and recovered fiat is short of the purchase cost ([ADR-0009](../adr/0009-saleable-sats-exclude-sale-allocations.md)). While an open sale holds the last saleable sats, the lot is not closed at a loss: a cancellation returns those sats, and a confirmation recovers that sale's fiat. The lot does not lock. It is not settlement pending. It cannot reopen. It still asks for the acquisition fee, the reserve address, and the payout acknowledgements. The owed allocations are paid in full from the inventory wallet. Sats spent beyond the lot's net sats are negative P2 profit. Referral commission sats are 0 ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)). A sale does not open. The external sale that takes the last sats is in [external sale](external-sale.md). The payout is in [electrum plugin](electrum-plugin.md). The offered lot is in [offer](offer.md).

Given a send-later external sale of 946,416 sats for 59,151 fiat, the price is 6,250,000 per bitcoin, below the base price. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays open.

The P1C's base premium is 5%, the referral share is 50%, and custody mode is custody. There is no completed purchase in the 30 days. The P1C names 10,101. Spot is 8,000,000 per bitcoin. The trailing buy volume is 10,101. The volume adjustment is 0. The premium is 5%. The price is 8,400,000 per bitcoin. The sale allocation is 120,250 sats. Reserved fiat is 10,101. Recovered fiat stays 59,151. Saleable sats are 0. The lot stays open. It is not closed at a loss. The P1C names 1,000. No sale opens. Reserved fiat stays 10,101. Recovered fiat stays 59,151. The lot stays open.

Cancelling that sale leaves reserved fiat 0 and saleable sats 120,250. Recovered fiat stays 59,151. The lot stays open. It is not closed at a loss.

Given that send-later external sale again, and that open P1C sale, P2 confirms the P1C receipt of 10,101. Recovered fiat is 69,252. Reserved fiat is 0. Saleable sats are 0. The P1C's 120,250 sats are custodial sats. The lot is closed at a loss. It is not locked. Net sats stay 1,066,666. No payout is returned at confirmation, and there is no destination. The referring P1 is not deactivated. Referral commission sats are 0. P2 then enters an acquisition fee of 30,000 sats. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. With the Electrum plugin off, the custody-reserve payout is 1,096,666 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`: the lot's 1,066,666 plus the 30,000. P2 enters a mining fee of 1,000 sats. That 1,000 goes to miners. P2 profit sats are −31,000. Gross profit sats are −31,000.

Given that closed lot, the P1C names 10,101 and spot is 8,000,000 per bitcoin. No sale opens. Recovered fiat stays 69,252. Reserved fiat stays 0. The lot stays closed at a loss.

An acquisition fee already entered stays. Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, cancelling the P1 sale and the P1C sale leaves reserved fiat 0, recovered fiat 0, and saleable sats 1,066,666. The lot is open. The acquisition fee stays 30,000. Send later of 946,416 sats for 59,151 fiat, then send later of 120,250 sats for 4,810 fiat, leaves recovered fiat 63,961 and saleable sats 0. The lot is closed at a loss. The acquisition fee stays 30,000. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. Net sats stay 1,066,666.

## Seams

### `open_sale`

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot and a P1 with base premium 4% and no completed purchase in the 30 days, when P1 names 46,480 and spot is 8,000,000 per bitcoin, the result is an open sale with premium 3.75%, price 8,300,000 per bitcoin, fiat 46,480, sale allocation 560,000 sats, and reserved fiat 46,480. The lot stays open. When the oracle has no spot, the result is no sale. When spot is 6,000,000 per bitcoin, the price is 6,225,000 per bitcoin, below the base price, and the result is no sale. When P1 names 50,001, the result is no sale.

Standing alone on that lot, base premium 5%, no completed purchase in the 30 days, P1 names 4,860, and spot is 8,000,000 per bitcoin: the premium is 8%, the price is 8,640,000 per bitcoin, the sale allocation is 56,250 sats, and reserved fiat is 4,860. Standing alone, base premium 1%, completed purchases of 10,000 confirmed in the 30 days, P1 names 40,400, and spot is 8,000,000 per bitcoin: the premium is 1%, the price is 8,080,000 per bitcoin, the sale allocation is 500,000 sats, and reserved fiat is 40,400.

### `open_sale` — oversized request

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Each case stands alone on the worked lot, with a P1 of base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin. When P1 names 50,001, no sale opens. The maximum available is 50,000. When P1 names 80,001, no sale opens. The maximum available is 50,000. Reserved fiat stays 0. The lot stays open. With the open P1 sale of 46,480, when P1 names 33,521, no sale opens. The maximum available is 33,520. Reserved fiat stays 46,480. The lot stays open. Given an external sale of 1,000,000 sats for 40,000 fiat, recovered fiat is 40,000 and saleable sats left are 66,666. When P1 names 40,000, no sale opens. The maximum available is 5,599. Recovered fiat stays 40,000. Reserved fiat stays 0. The lot stays open. When P1 names 5,600, no sale opens. The maximum available is 5,599.

### `open_sale` — below the default minimum buy

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

The default minimum buy is 1,000. Each case stands alone on the worked lot, with a P1 of base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin. When P1 names 999, no sale opens. The trailing buy volume is 999. The premium is 7%. The price is 8,560,000 per bitcoin. Reserved fiat stays 0. The lot stays open. Given an external sale of 795,720 sats for 79,572 fiat, recovered fiat is 79,572 and saleable sats left are 270,946. When P1 names 428, no sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. Given that external sale again, when P1 names 400, no sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open. Given that external sale again, when P1 names 1,000, the trailing buy volume is 1,000, the premium is 7%, and the price is 8,560,000 per bitcoin. 428 fiat is 5,000 sats. 428 is below the default minimum buy, so it is not the maximum available. No sale opens. It is not an oversized request. BB reports no maximum available. The named amount is not capped. Reserved fiat stays 0. Recovered fiat stays 79,572. The lot stays open.

### `open_sale` — lot closing

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the open P1 sale of 46,480, when the P1C names 33,520, with base premium 5%, no completed purchase in the 30 days, and spot 10,000,000 per bitcoin, the result is an open sale with trailing buy volume 33,520, premium 4.75%, price 10,475,000 per bitcoin, fiat 33,520, and sale allocation 320,000 sats. Reserved fiat is 80,000. Recovered fiat is 0. The lot is closing. When P1 names 1,000, no sale opens. Reserved fiat stays 80,000. Recovered fiat stays 0. The lot stays closing. Given a send-later external sale of 419,000 sats for 33,520 fiat, recovered fiat is 33,520, saleable sats left are 647,666, and the lot is open. When P1 names 46,480, with base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin, the result is an open sale with trailing buy volume 46,480, premium 3.75%, price 8,300,000 per bitcoin, fiat 46,480, and sale allocation 560,000 sats. Reserved fiat is 46,480. Recovered fiat stays 33,520. The lot is closing. When P1 names 1,000, no sale opens. Reserved fiat stays 46,480. Recovered fiat stays 33,520. The lot stays closing.

### `enter_acquisition_fee` — closing

`bitcoin_buddy::application::inventory::enter_acquisition_fee`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given both worked sales open, reserved fiat 80,000, and the lot closing, when P2 enters 30,000 sats, the acquisition fee is 30,000 sats. Net sats stay 1,066,666. Reserved fiat stays 80,000. Recovered fiat stays 0. The lot stays closing. Given the open P1 sale of 46,480 and the lot open, an acquisition fee of 30,000 sats does not enter. Net sats stay 1,066,666.

### `cancel_sale` — open lot returned to open

`bitcoin_buddy::application::sale::cancel_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, when the P1 sale is cancelled, reserved fiat is 33,520, recovered fiat is 0, saleable sats are 746,666, the lot is open, the acquisition fee stays 30,000, and net sats stay 1,066,666.

### `confirm_fiat` — recovered fiat

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, when P2 confirms the P1 receipt of 46,480, recovered fiat is 46,480, reserved fiat is 33,520, and saleable sats stay 186,666. The lot stays closing. The acquisition fee stays 30,000. Net sats stay 1,066,666. No payout is returned.

### `confirm_fiat` — purchase cost recovered

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, when P2 confirms the P1 receipt of 46,480 and the P1C receipt of 33,520, recovered fiat is 80,000 and reserved fiat is 0. Saleable sats are 186,666. The P1C's 320,000 sats are custodial sats. The P1's completed self-custody purchase of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is not yet paid. The lot is settlement pending. The acquisition fee stays 30,000. Net sats stay 1,066,666. No payout acknowledgement is recorded. No payout is returned.

### `open_sale` — locked lot

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot locked, when P1 names 46,480 and spot is 8,000,000 per bitcoin, the completed purchase of 46,480 is inside the 30 days. The trailing buy volume is 92,960. The volume adjustment is −0.5%. The premium is 3.5%. The price is 8,280,000 per bitcoin. No sale opens. Reserved fiat stays 0. Recovered fiat stays 80,000. The lot stays locked.

### `acknowledge_payout` — P2 profit sats stay in the inventory wallet

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot locked, with a payout-batch fee of 2,000 sats and a custody-reserve payout fee of 1,000 sats, P2 profit sats are 104,166. The withheld 30,000 is not among them. BB does not verify that they stay unspent, and the Electrum adapter was not called. They stay 104,166 when P2 records a later lot, plugin off, with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`. That lot's net sats are 1,066,666. With a withheld acquisition fee of 140,000 sats and those same fees, the custody-reserve payout is 460,000 sats, and P2 profit sats are 0.

### `acknowledge_payout` — referral commission sats stay in the inventory wallet

`bitcoin_buddy::application::payouts::acknowledge_payout`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot locked while the referring P1 is not deactivated, with a payout-batch fee of 2,000 sats and a custody-reserve payout fee of 1,000 sats, the referral share is 50%, referral commission sats are 49,500, gross profit sats are 153,666, and P2 profit sats are 104,166. There is no broadcast. Custodial sats stay 320,000. When that referring P1 is deactivated before the lot locks, referral commission sats are 0 and P2 profit sats are 153,666. With a withheld acquisition fee of 140,000 sats and those same fees, the custody-reserve payout is 460,000 sats, gross profit sats are 43,666, referral commission sats are 43,666, and P2 profit sats are 0. Given a lot that locks with gross profit sats 40,000, two P1C sales, and both referring P1s active, one sale has premium sats 60,000 and referral share 50%, and the other has premium sats 40,000 and referral share 50%. The commissions are 24,000 and 16,000. P2 profit sats are 0. The same sales with gross profit sats 40,001 leave commissions 24,000 and 16,000, and P2 profit sats are 1. Deactivating the referring P1 of the 60,000-sat sale, with gross profit sats 40,000, leaves commissions 0 and 20,000. P2 profit sats are 20,000.

### `open_sale` — closed at a loss

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given a send-later external sale of 946,416 sats for 59,151 fiat, recovered fiat is 59,151 and saleable sats left are 120,250. The lot is open. When the P1C names 10,101, with base premium 5%, referral share 50%, custody mode custody, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin, the result is an open sale with trailing buy volume 10,101, volume adjustment 0, premium 5%, price 8,400,000 per bitcoin, fiat 10,101, and sale allocation 120,250 sats. Reserved fiat is 10,101. Recovered fiat stays 59,151. Saleable sats are 0. The lot stays open. It is not closed at a loss. When the P1C names 1,000, no sale opens. Reserved fiat stays 10,101. Recovered fiat stays 59,151. The lot stays open. Given that sale confirmed, recovered fiat 69,252, and the lot closed at a loss, when the P1C names 10,101 and spot is 8,000,000 per bitcoin, no sale opens. Recovered fiat stays 69,252. Reserved fiat stays 0. The lot stays closed at a loss.

### `cancel_sale` — open sale keeps the lot from closing at a loss

`bitcoin_buddy::application::sale::cancel_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given that send-later external sale of 946,416 sats for 59,151 fiat and the open P1C sale of 10,101, saleable sats are 0 and the lot is open. When that sale is cancelled, reserved fiat is 0, saleable sats are 120,250, and recovered fiat stays 59,151. The lot stays open. It is not closed at a loss.

### `confirm_fiat` — closed at a loss

`bitcoin_buddy::application::payouts::confirm_fiat`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given that send-later external sale of 946,416 sats for 59,151 fiat and the open P1C sale of 10,101, when P2 confirms the P1C receipt of 10,101, recovered fiat is 69,252 and reserved fiat is 0. Saleable sats are 0. The P1C's 120,250 sats are custodial sats. The lot is closed at a loss. It is not locked. Net sats stay 1,066,666. No payout is returned at confirmation, and there is no destination. The referring P1 is not deactivated. Referral commission sats are 0.

### `enter_acquisition_fee` — closed at a loss

`bitcoin_buddy::application::inventory::enter_acquisition_fee`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given that lot closed at a loss, when P2 enters an acquisition fee of 30,000 sats, the acquisition fee is 30,000. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. Net sats stay 1,066,666. Recovered fiat stays 69,252. The lot stays closed at a loss. Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats already entered, cancelling the P1 sale and the P1C sale leaves the acquisition fee at 30,000, reserved fiat 0, recovered fiat 0, and saleable sats 1,066,666. The lot is open. After send later of 946,416 sats for 59,151 fiat and send later of 120,250 sats for 4,810 fiat, recovered fiat is 63,961, saleable sats are 0, and the lot is closed at a loss. The acquisition fee stays 30,000. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. Net sats stay 1,066,666.
