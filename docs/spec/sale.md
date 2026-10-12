# Sale

## A worked lot

The open, plugin-off lot in [inventory](inventory.md). Premium is 0.25 for one P1 and for a P1C that P1 introduced. Each price is that sale's spot marked up by that premium. The premium amount is the price minus the base price. Each sale keeps its fiat and its sats from when it opens. There is no price when the oracle has no spot. Outside this model: spot with no premium, which drops the premium P2 runs the desk to earn; the purchase cost as the sale rate, which folds the loss path into the price; a per-P1 base. An offer is priced from the lot's base price, in [offer](offer.md).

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
| Custody mode | self-custody | custody |
| Spot | 8,000,000 per bitcoin | 9,600,000 per bitcoin |
| Price | 10,000,000 per bitcoin | 12,000,000 per bitcoin |
| Fiat amount | 32,000 | 48,000 |
| Sale allocation | 320,000 sats | 400,000 sats |
| Spot above the base price | 0 | 1,600,000 per bitcoin |
| Premium fraction on spot | 2,000,000 per bitcoin | 2,400,000 per bitcoin |
| Premium amount | 2,000,000 per bitcoin | 4,000,000 per bitcoin |
| Sats this fiat would take at the base price | 400,000 | 600,000 |
| Fewer sats than that | 80,000 | 200,000 |
| Those fewer sats at the base price | 6,400 fiat | 16,000 fiat |

### 3. From open to lock

1. The P1 sale opens. Reserved fiat is 32,000. The lot stays open.
2. The P1C sale opens. Reserved fiat is 80,000. The lot is closing and accepts no new sales. P2 enters an acquisition fee of 30,000 sats.
3. P2 confirms both receipts. Recovered fiat is 80,000. The lot is settlement pending.
4. One payout batch pays the P1's 320,000 sats. Acknowledging that broadcast records a payout-batch fee of 2,000 sats.
5. The P1C's 400,000 sats are custodial sats. The custody-reserve payout moves those sats and the withheld 30,000 together to one fresh reserve address P2 maintains. Acknowledging that broadcast records a custody-reserve payout fee of 1,000 sats. The lot locks.

### 4. Sats left after the sale allocations

| | Sats |
| --- | --- |
| Net sats | 1,066,666 |
| P1 sale allocation | 320,000 |
| P1C sale allocation | 400,000 |
| Left | 346,666 |

| Of the 346,666 | Sats | At the base price |
| --- | --- | --- |
| Priced above the base price, P1 sale | 80,000 | 6,400 fiat |
| Priced above the base price, P1C sale | 200,000 | 16,000 fiat |
| Priced above the base price, both | 280,000 | 22,400 fiat |
| Above the 1,000,000 sats a base-price recovery would take | 66,666 | |
| Left | 346,666 | |

### 5. Gross profit sats

| | Sats |
| --- | --- |
| Left after sale allocations | 346,666 |
| Payout-batch fee | 2,000 |
| Left | 344,666 |
| Custody-reserve payout fee | 1,000 |
| Left | 343,666 |
| Withheld acquisition fee | 30,000 |
| Gross profit sats | 313,666 |

The premium amounts are still 2,000,000 and 4,000,000 per bitcoin.

### 6. Referral commission

| | |
| --- | --- |
| Split from | the P1C sale's premium amount |
| Referral commission sats | the calculation is not settled |
| P2 profit sats | gross profit sats left after that commission |
| At lock | both remain in the inventory wallet |

## P1 opens a sale

On one open lot, P1 names a fiat amount. The price is spot marked up by that P1's premium. The premium amount is that price minus the base price. The sale keeps that fiat and those sats from when it opens. It reserves that fiat against the lot and takes that sale allocation from the lot. Reserved fiat stays within the unrecovered purchase cost. The default minimum buy, an oversized request, a final sale, and fiat confirmation are not part of this.

Seeded, on the worked lot: spot 8,000,000 per bitcoin, premium 0.25, price 10,000,000 per bitcoin, fiat 32,000, sale allocation 320,000 sats. Reserved fiat is 32,000. The lot stays open.

When the oracle has no spot, there is no price and no sale.

Spot 6,000,000 per bitcoin and premium 0.25 make a price of 7,500,000 per bitcoin. That price is below the base price of 8,000,000 per bitcoin, so no sale opens.

## Oversized request

P1 names a fiat amount above the maximum available. No sale opens. BB reports the maximum available ([ADR-0028](../adr/0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md)). The maximum available is the greatest whole fiat amount that fits in the purchase cost left after recovered fiat and reserved fiat, and whose sats at the price fit in the saleable sats. A fitting amount, a final sale, the default minimum buy, an offer acceptance, and an external sale are not part of this. No price, and a price below the base price, are not part of this. Each case stands alone on the worked lot. Spot is 8,000,000 per bitcoin and the premium is 0.25, so the price is 10,000,000 per bitcoin.

Purchase cost left is 80,000. Saleable sats are 1,066,666. 80,000 fiat is 800,000 sats, which fits. P1 names 80,001. No sale opens. The maximum available is 80,000. Reserved fiat stays 0. The lot stays open.

With the open P1 sale of 32,000, reserved fiat is 32,000 and saleable sats left are 746,666. Purchase cost left is 48,000. 48,000 fiat is 480,000 sats, which fits. P1 names 48,001. No sale opens. The maximum available is 48,000. Reserved fiat stays 32,000. The lot stays open.

Given an external sale of 1,000,000 sats for 40,000 fiat, the price of that external sale is 4,000,000 per bitcoin. Recovered fiat is 40,000. Saleable sats left are 66,666. The lot stays open. 6,666 fiat is 66,660 sats, which fits. 6,667 fiat is 66,670 sats, which does not. P1 names 40,000. No sale opens. The maximum available is 6,666. Recovered fiat stays 40,000. Reserved fiat stays 0. P1 names 6,667. No sale opens. The maximum available is 6,666.

## Seams

### `open_sale`

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot and a P1 with premium 0.25, when P1 names 32,000 and spot is 8,000,000 per bitcoin, the result is an open sale with price 10,000,000 per bitcoin, fiat 32,000, sale allocation 320,000 sats, and reserved fiat 32,000. The lot stays open. When the oracle has no spot, the result is no sale. When spot is 6,000,000 per bitcoin, the price is 7,500,000 per bitcoin, below the base price, and the result is no sale.

### `open_sale` — oversized request

`bitcoin_buddy::application::sale::open_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Each case stands alone on the worked lot, with a P1 of premium 0.25 and spot 8,000,000 per bitcoin. When P1 names 80,001, no sale opens. The maximum available is 80,000. Reserved fiat stays 0. The lot stays open. With the open P1 sale of 32,000, when P1 names 48,001, no sale opens. The maximum available is 48,000. Reserved fiat stays 32,000. The lot stays open. Given an external sale of 1,000,000 sats for 40,000 fiat, recovered fiat is 40,000 and saleable sats left are 66,666. When P1 names 40,000, no sale opens. The maximum available is 6,666. Recovered fiat stays 40,000. Reserved fiat stays 0. The lot stays open. When P1 names 6,667, no sale opens. The maximum available is 6,666.
