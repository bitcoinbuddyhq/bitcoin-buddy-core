# External sale

P2 records an external sale on one lot: sats, fiat, an optional note, and send now or send later ([ADR-0022](../adr/0022-p2-chooses-send-now-or-send-later.md)). An external sale is not a sale. It does not open a sale. Its price is that fiat for those sats, as fiat per bitcoin, kept from when it is recorded ([ADR-0023](../adr/0023-an-external-sale-keeps-its-price.md)). Spot is not that price. A price below the base price still records. Fiat is recovered when recorded. Fiat above the purchase cost left after recovered fiat and reserved fiat does not record. A closing lot has none left, so an external sale does not record there. Sats above saleable sats do not record.

The worked lot is the open, plugin-off lot in [sale](sale.md). Each recording below stands alone on that lot. Purchase cost 80,000. Saleable sats 1,066,666. Base price 8,000,000 per bitcoin. No note.

80,001 fiat does not record. 1,066,667 sats do not record. 100,000 sats for 7,000 fiat has a price of 7,000,000 per bitcoin, below the base price, and it records. Recovered fiat is 7,000.

## Send now

P2 gives a recipient address. The sale allocation is paid to that address in the lot's weekly payout batch, with that lot's unpaid self-custody purchases. It is not in the custody-reserve payout. With no recipient, it does not record.

Seeded: 50,000 sats for 4,000 fiat, recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The price is 8,000,000 per bitcoin. Recovered fiat is 4,000. The next payout batch for that lot includes 50,000 sats to that recipient. The lot stays open.

## Send later

P2 gives no recipient. The sale allocation leaves on the custody-reserve payout that lot owes before it locks, together with custodial sats and the withheld acquisition fee. It is not in a payout batch.

Seeded: 100,000 sats for 8,000 fiat. The price is 8,000,000 per bitcoin. Recovered fiat is 8,000. The sale allocation is 100,000 on that custody-reserve payout. The lot stays open.

## Purchase cost left

The worked lot plus the open P1 sale in [sale](sale.md): reserved fiat 46,480, sale allocation 560,000 sats. 50,000 sats for 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. 419,000 sats for 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing.

That lot with the P1 sale and the P1C sale from [sale](sale.md) both open: reserved fiat 80,000, and the lot is closing. 4,000 fiat does not record.

## Final sale

The final sale is the external sale for the purchase cost left after recovered fiat and reserved fiat when that remainder is below the default minimum buy ([ADR-0032](../adr/0032-a-final-sale-is-an-external-sale.md)). The default minimum buy is 1,000. P2 records that exact fiat. It may be below the default minimum buy. A sale a P1 opens does not take it ([sale](sale.md)). Fiat above that remainder does not record. An external sale for less than the remainder is not a final sale. Send now asks for a recipient. Send later does not. Each recording stands alone.

Given an external sale of 795,720 sats for 79,572 fiat, recovered fiat is 79,572, saleable sats left are 270,946, and purchase cost left is 428. The lot is open.

P2 records send later, 4,280 sats, 428 fiat, and no note. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The sale allocation is 4,280 on that lot's custody-reserve payout, not in a payout batch. The lot is settlement pending.

P2 records send now, 4,280 sats, 428 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The next payout batch for that lot includes 4,280 sats to that recipient. The custody-reserve payout does not include those sats. The lot is settlement pending.

4,280 sats for 429 fiat does not record. Recovered fiat stays 79,572. Reserved fiat stays 0. The lot stays open. Send now with no recipient does not record.

Send later for 4,000 sats and 400 fiat, with no note, records. The price is 10,000,000 per bitcoin. Recovered fiat is 79,972. Reserved fiat stays 0. The lot stays open. It is not a final sale.

## Offered lot

The offered lot in [offer](offer.md), before any acceptance, can record an external sale. Each recording stands alone. 50,000 sats for 4,000 fiat records. Recovered fiat is 4,000. The lot stays offered. 1,000,000 sats for 80,000 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 80,000. The lot is settlement pending ([ADR-0024](../adr/0024-an-offered-lot-becomes-settlement-pending-when-recovered.md)). P2 enters the acquisition fee in settlement pending, below ([ADR-0027](../adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md)). Lock waits until P2 has acknowledged the payout broadcasts it owes.

That offered lot after the P1 accepts: reserved fiat 46,480, sale allocation 560,000 sats, and the lot is still offered. 50,000 sats for 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. 419,000 sats for 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing.

## Acquisition fee in settlement pending

The offered lot above, after an external sale of 1,000,000 sats for 80,000 fiat, is settlement pending. P2 enters an acquisition fee of 30,000 sats ([ADR-0027](../adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md)). Net sats stay 1,066,666. That total is withheld before referral commission. Recovered fiat stays 80,000. The lot stays settlement pending and is not locked. The closing entry is in [sale](sale.md).

## Locked lot

A locked lot does not record an external sale. The lot stays locked. The lock is in [electrum plugin](electrum-plugin.md).

Given the worked lot locked, send now for 50,000 sats and 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` does not record. Recovered fiat stays 80,000. The lot stays locked.

## Seams

### `record_external_sale` — send now

`bitcoin_buddy::application::sale::record_external_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot, P2 records send now, 50,000 sats, 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The price is 8,000,000 per bitcoin. Recovered fiat is 4,000. The next payout batch for that lot includes 50,000 sats to that recipient. The custody-reserve payout does not include those sats. The lot stays open. Send now with no recipient does not record. 80,001 fiat does not record. 1,066,667 sats do not record. With that open P1 sale reserving 46,480, send now for 50,000 sats and 50,000 fiat, with that recipient, does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send now for 419,000 sats and 33,520 fiat, with that recipient, records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing. Given the worked lot with the P1 sale and the P1C sale both open, reserved fiat 80,000, and the lot closing, 4,000 fiat does not record. On the offered lot in [offer](offer.md), before any acceptance, send now for 50,000 sats and 4,000 fiat, with that recipient, records. Recovered fiat is 4,000. The lot stays offered. On that fresh offered lot, send now for 1,000,000 sats and 80,000 fiat, with that recipient, records. The price is 8,000,000 per bitcoin. Recovered fiat is 80,000. The lot is settlement pending. Lock waits until P2 has acknowledged the payout broadcasts it owes. On that offered lot after the P1 accepts, reserved fiat 46,480 and the lot still offered, send now for 50,000 sats and 50,000 fiat, with that recipient, does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send now for 419,000 sats and 33,520 fiat, with that recipient, records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing.

### `record_external_sale` — send later

`bitcoin_buddy::application::sale::record_external_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot, P2 records send later, 100,000 sats, 8,000 fiat, and no note. The price is 8,000,000 per bitcoin. Recovered fiat is 8,000. The sale allocation is 100,000 on that lot's custody-reserve payout, not in a payout batch. The lot stays open. 100,000 sats for 7,000 fiat records with a price of 7,000,000 per bitcoin, and recovered fiat is 7,000. 80,001 fiat does not record. 1,066,667 sats do not record. With that open P1 sale reserving 46,480, send later for 50,000 sats and 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send later for 419,000 sats and 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing. Given the worked lot with the P1 sale and the P1C sale both open, reserved fiat 80,000, and the lot closing, 4,000 fiat does not record. On the offered lot in [offer](offer.md), before any acceptance, send later for 50,000 sats and 4,000 fiat records. Recovered fiat is 4,000. The lot stays offered. On that fresh offered lot, send later for 1,000,000 sats and 80,000 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 80,000. The lot is settlement pending. Lock waits until P2 has acknowledged the payout broadcasts it owes. On that offered lot after the P1 accepts, reserved fiat 46,480 and the lot still offered, send later for 50,000 sats and 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send later for 419,000 sats and 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing.

### `record_external_sale` — final sale

`bitcoin_buddy::application::sale::record_external_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

The default minimum buy is 1,000. Given an external sale of 795,720 sats for 79,572 fiat, recovered fiat is 79,572, saleable sats left are 270,946, and purchase cost left is 428. The lot is open. Each recording stands alone. Send later for 4,280 sats and 428 fiat, with no note, records. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The sale allocation is 4,280 on that lot's custody-reserve payout, not in a payout batch. The lot is settlement pending. Send now for 4,280 sats and 428 fiat, with no note and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, records. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The next payout batch for that lot includes 4,280 sats to that recipient. The custody-reserve payout does not include those sats. The lot is settlement pending. 4,280 sats for 429 fiat does not record. Recovered fiat stays 79,572. Reserved fiat stays 0. The lot stays open. Send now with no recipient does not record. Send later for 4,000 sats and 400 fiat, with no note, records. The price is 10,000,000 per bitcoin. Recovered fiat is 79,972. Reserved fiat stays 0. The lot stays open. It is not a final sale.

### `enter_acquisition_fee` — settlement pending

`bitcoin_buddy::application::inventory::enter_acquisition_fee`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the offered lot and an external sale of 1,000,000 sats for 80,000 fiat, recovered fiat is 80,000 and the lot is settlement pending. When P2 enters 30,000 sats, the acquisition fee is 30,000 sats. Net sats stay 1,066,666. Recovered fiat stays 80,000. The lot stays settlement pending and is not locked.

### `record_external_sale` — locked lot

`bitcoin_buddy::application::sale::record_external_sale`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Given the worked lot locked, send now for 50,000 sats and 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` does not record. Recovered fiat stays 80,000. The lot stays locked.
