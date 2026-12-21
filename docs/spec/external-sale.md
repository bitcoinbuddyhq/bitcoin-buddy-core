# External sale

P2 records an external sale on one lot: sats, fiat, an optional note, and send now or send later. On a lot with more than one fiat account, it also names one fiat account or payment slot ([fiat account](fiat-account.md)). P2 chooses for each one, rather than every external sale joining the weekly payout batch or every one joining the custody-reserve payout. An external sale is not a sale, because it has no P1. It does not open a sale. Its price is that fiat for those sats, as fiat per bitcoin, kept from when it is recorded. Spot is not that price, because it would not match the fiat and sats P2 already took. A price below the base price still records, because the external sale records fiat already received. Fiat is recovered when recorded. Fiat above the purchase cost left after recovered fiat and reserved fiat does not record, so that recovered fiat and reserved fiat together stay within the purchase cost. A closing lot has none left, so an external sale does not record there. Sats above saleable sats do not record. 0 sats do not record, because they would recover fiat and take nothing from the lot. A price above 18,446,744,073,709,551,615 fiat per bitcoin, the most fiat BB holds in one figure, does not record, because BB could not show it.

The worked lot is the open, plugin-off lot in [sale](sale.md). Each recording below stands alone on that lot. Purchase cost 80,000. Saleable sats 1,066,666. Base price 8,000,000 per bitcoin. No note.

80,001 fiat does not record. 1,066,667 sats do not record. 100,000 sats for 7,000 fiat has a price of 7,000,000 per bitcoin, below the base price, and it records. Recovered fiat is 7,000.

## Send now

P2 gives a recipient address. The sale allocation is paid to that address in a payout batch of that lot, with that lot's unpaid self-custody purchases. It is not in the custody-reserve payout. With no recipient, it does not record. Below 546 sats, it does not record, because Bitcoin Core by default does not relay a transaction with an output that small to some address types, and that would hold every payment in the batch. 546 sats is the highest of those limits, so one floor covers every recipient address. Send later has no such floor, because its sats are one sum with the rest of the custody-reserve payout. P2 cannot correct the recipient once the external sale records, so the confirm shows it first.

Seeded: 50,000 sats for 4,000 fiat, recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The price is 8,000,000 per bitcoin. Recovered fiat is 4,000. The next payout batch for that lot includes 50,000 sats to that recipient. The lot stays open.

## Send later

P2 gives no recipient. The sale allocation leaves on the custody-reserve payout that lot owes before it locks, together with custodial sats and the entered acquisition fee, including when the lot is closed at a loss and none of that fee is withheld from the lot. It is not in a payout batch.

Seeded: 100,000 sats for 8,000 fiat. The price is 8,000,000 per bitcoin. Recovered fiat is 8,000. The sale allocation is 100,000 on that custody-reserve payout. The lot stays open.

## Purchase cost left

The worked lot plus the open P1 sale in [sale](sale.md): reserved fiat 46,480, sale allocation 560,000 sats. 50,000 sats for 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. 419,000 sats for 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing.

That lot with the P1 sale and the P1C sale from [sale](sale.md) both open: reserved fiat 80,000, and the lot is closing. 4,000 fiat does not record.

## Final sale

The final sale is the external sale for the purchase cost left after recovered fiat and reserved fiat when that remainder is below the default minimum buy. The default minimum buy is 1,000. P2 records that exact fiat, so the lot still recovers its purchase cost exactly. That remainder is below the amount P2 accepts for a sale a P1 opens. A sale a P1 opens does not take it ([sale](sale.md)). Fiat above that remainder does not record. An external sale for less than the remainder is not a final sale. The final sale for one fiat account's cap left is in [fiat account](fiat-account.md). Send now asks for a recipient. Send later does not. Each recording stands alone.

Given an external sale of 795,720 sats for 79,572 fiat, recovered fiat is 79,572, saleable sats left are 270,946, and purchase cost left is 428. The lot is open.

P2 records send later, 4,280 sats, 428 fiat, and no note. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The sale allocation is 4,280 on that lot's custody-reserve payout, not in a payout batch. The lot is settlement pending.

P2 records send now, 4,280 sats, 428 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The next payout batch for that lot includes 4,280 sats to that recipient. The custody-reserve payout does not include those sats. The lot is settlement pending.

4,280 sats for 429 fiat does not record. Recovered fiat stays 79,572. Reserved fiat stays 0. The lot stays open. Send now with no recipient does not record.

Send later for 4,000 sats and 400 fiat, with no note, records. The price is 10,000,000 per bitcoin. Recovered fiat is 79,972. Reserved fiat stays 0. The lot stays open. It is not a final sale.

## Offered lot

The offered lot in [offer](offer.md), before any acceptance, can record an external sale. Each recording stands alone. 50,000 sats for 4,000 fiat records. Recovered fiat is 4,000. The lot stays offered. 1,000,000 sats for 80,000 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 80,000. The lot is settlement pending. P2 enters the acquisition fee in settlement pending, below. Lock waits until P2 has acknowledged the payout broadcasts it owes.

That offered lot after the P1 accepts: reserved fiat 46,480, sale allocation 560,000 sats, and the lot is still offered. 50,000 sats for 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. 419,000 sats for 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing.

## Acquisition fee in settlement pending

The offered lot above, after an external sale of 1,000,000 sats for 80,000 fiat, is settlement pending. P2 enters an acquisition fee of 30,000 sats. Net sats stay 1,066,666. That total is withheld before referral commission sats. Recovered fiat stays 80,000. The lot stays settlement pending and is not locked. The closing entry is in [lot](lot.md).

## Locked lot

A locked lot does not record an external sale. The lot stays locked. The lock is in [lot](lot.md) and [payouts](payouts.md).

Given the worked lot locked, send now for 50,000 sats and 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` does not record. Recovered fiat stays 80,000. The lot stays locked.

## Closed at a loss

Recording an external sale that takes the last saleable sats, for fiat short of the purchase cost left, closes the lot at a loss when no open sale remains. The lot does not lock. It is not settlement pending. It cannot reopen. P2 can enter the acquisition fee here. An acquisition fee already entered stays. When nothing remains in the lot, the entered acquisition fee comes from other sats in the inventory wallet and leaves on the custody-reserve payout ([lot](lot.md)). A further external sale does not record. The unrecovered purchase cost is not a final sale. The open-sale case is in [sale](sale.md). The payouts are in [payouts](payouts.md). The offered lot is below.

Given the worked lot, send later for 946,416 sats and 59,151 fiat, with no note, records. The price is 6,250,000 per bitcoin, below the base price. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays open.

Given that sale, send later for 120,250 sats and 4,810 fiat, with no note, records. The price is 4,000,000 per bitcoin. Recovered fiat is 63,961. Reserved fiat is 0. Saleable sats are 0. The lot is closed at a loss. It is not locked. P2 enters an acquisition fee of 30,000 sats. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. Net sats stay 1,066,666. Send now for 50,000 sats and 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` does not record. Recovered fiat stays 63,961. The lot stays closed at a loss. The custody-reserve payout includes the 946,416 sats, the 120,250 sats, and the 30,000.

Given that first sale again, and the open P1C sale in [sale](sale.md), send later for 120,250 sats and 4,810 fiat does not record. Saleable sats stay 0. Recovered fiat stays 59,151. Reserved fiat stays 10,101. The lot stays open. It is not closed at a loss.

Send now, on a fresh worked lot, for 946,416 sats and 59,151 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, records. The price is 6,250,000 per bitcoin. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays open. Send now for 120,250 sats and 4,810 fiat, no note, and recipient `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, records. The price is 4,000,000 per bitcoin. Recovered fiat is 63,961. Saleable sats are 0. The lot is closed at a loss. The next payout batch for that lot pays 946,416 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and 120,250 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. Those two allocations are the entire net sats. With the Electrum plugin off, P2 enters that batch's on-chain fee. Those fee sats are negative P2 profit sats ([payouts](payouts.md)). The custody-reserve payout does not include those sats. Standing alone, P2 enters an acquisition fee of 30,000 sats. None of it is withheld from the lot. That entered fee leaves on a custody-reserve payout of 30,000 sats from other inventory-wallet sats. Those send-now allocations are not in it.

On the offered lot in [offer](offer.md), before any acceptance, send later for 946,416 sats and 59,151 fiat records. The price is 6,250,000 per bitcoin. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays offered. Send later for 120,250 sats and 4,810 fiat records. The price is 4,000,000 per bitcoin. Recovered fiat is 63,961. Saleable sats are 0. The lot is closed at a loss. It is not offered. When the 24 hours end, the offers expire and the lot stays closed at a loss.

## Seams

### Command: record an external sale — send now

P2 records an external sale on one lot.

The cases run with Code item `external-sale`, except these. The lot becoming closing, and a case that starts from a closing lot, run with Code item `lot-closing`. The lot becoming settlement pending runs with Code item `settlement-pending`. The cases after the P1 accepts run with Code item `accept-offer`. The payout batch runs with Code item `payout-batch`. The custody-reserve payout runs with Code item `custody-reserve-payout` ([roadmap](../roadmap.md)).

Given the worked lot, P2 records send now, 50,000 sats, 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The price is 8,000,000 per bitcoin. Recovered fiat is 4,000. The next payout batch for that lot includes 50,000 sats to that recipient. The custody-reserve payout does not include those sats. The lot stays open. Send now with no recipient does not record. Standing alone, send now for 545 sats and 40 fiat, with that recipient, does not record, and recovered fiat stays 0. Standing alone, send now for 546 sats and 40 fiat, with that recipient, records, and recovered fiat is 40. 80,001 fiat does not record. 1,066,667 sats do not record. 0 sats for 4,000 fiat do not record. With that open P1 sale reserving 46,480, send now for 50,000 sats and 50,000 fiat, with that recipient, does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send now for 419,000 sats and 33,520 fiat, with that recipient, records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing. Given the worked lot with the P1 sale and the P1C sale both open, reserved fiat 80,000, and the lot closing, 4,000 fiat does not record. On the offered lot in [offer](offer.md), before any acceptance, send now for 50,000 sats and 4,000 fiat, with that recipient, records. Recovered fiat is 4,000. The lot stays offered. On that fresh offered lot, send now for 1,000,000 sats and 80,000 fiat, with that recipient, records. The price is 8,000,000 per bitcoin. Recovered fiat is 80,000. The lot is settlement pending. Lock waits until P2 has acknowledged the payout broadcasts it owes. On that offered lot after the P1 accepts, reserved fiat 46,480 and the lot still offered, send now for 50,000 sats and 50,000 fiat, with that recipient, does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send now for 419,000 sats and 33,520 fiat, with that recipient, records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing. Given a lot of 184,467,440,738 net sats, acquisition price and base price 100,000,000 per bitcoin, and purchase cost 184,467,440,738, send now for 1 sat and 184,467,440,738 fiat, with that recipient, does not record, because 1 sat is below 546 sats, and its price, 18,446,744,073,800,000,000 per bitcoin, is above the most fiat BB holds.

### Command: record an external sale — send later

P2 records an external sale on one lot.

The cases run with Code item `external-sale`, except these. The lot becoming closing, and a case that starts from a closing lot, run with Code item `lot-closing`. The lot becoming settlement pending runs with Code item `settlement-pending`. The cases after the P1 accepts run with Code item `accept-offer`. The payout batch runs with Code item `payout-batch`. The custody-reserve payout runs with Code item `custody-reserve-payout` ([roadmap](../roadmap.md)).

Given the worked lot, P2 records send later, 100,000 sats, 8,000 fiat, and no note. The price is 8,000,000 per bitcoin. Recovered fiat is 8,000. The sale allocation is 100,000 on that lot's custody-reserve payout, not in a payout batch. The lot stays open. 100,000 sats for 7,000 fiat records with a price of 7,000,000 per bitcoin, and recovered fiat is 7,000. Standing alone, send later for 545 sats and 40 fiat records, and recovered fiat is 40. 80,001 fiat does not record. 1,066,667 sats do not record. 0 sats for 4,000 fiat do not record. With that open P1 sale reserving 46,480, send later for 50,000 sats and 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send later for 419,000 sats and 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing. Given the worked lot with the P1 sale and the P1C sale both open, reserved fiat 80,000, and the lot closing, 4,000 fiat does not record. On the offered lot in [offer](offer.md), before any acceptance, send later for 50,000 sats and 4,000 fiat records. Recovered fiat is 4,000. The lot stays offered. On that fresh offered lot, send later for 1,000,000 sats and 80,000 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 80,000. The lot is settlement pending. Lock waits until P2 has acknowledged the payout broadcasts it owes. On that offered lot after the P1 accepts, reserved fiat 46,480 and the lot still offered, send later for 50,000 sats and 50,000 fiat does not record. Recovered fiat stays 0. Reserved fiat stays 46,480. Send later for 419,000 sats and 33,520 fiat records. The price is 8,000,000 per bitcoin. Recovered fiat is 33,520. Reserved fiat stays 46,480. The lot is closing. Given a lot of 184,467,440,738 net sats, acquisition price and base price 100,000,000 per bitcoin, and purchase cost 184,467,440,738, send later for 1 sat and 184,467,440,738 fiat does not record, because its price, 18,446,744,073,800,000,000 per bitcoin, is above the most fiat BB holds.

### Command: record an external sale — final sale

P2 records an external sale on one lot.

This runs with Code item `final-sale`. The payout batch runs with Code item `payout-batch`. The custody-reserve payout runs with Code item `custody-reserve-payout` ([roadmap](../roadmap.md)).

The default minimum buy is 1,000. Given an external sale of 795,720 sats for 79,572 fiat, recovered fiat is 79,572, saleable sats left are 270,946, and purchase cost left is 428. The lot is open. Each recording stands alone. Send later for 4,280 sats and 428 fiat, with no note, records. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The sale allocation is 4,280 on that lot's custody-reserve payout, not in a payout batch. The lot is settlement pending. Send now for 4,280 sats and 428 fiat, with no note and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, records. The price is 10,000,000 per bitcoin. Recovered fiat is 80,000. Reserved fiat stays 0. The next payout batch for that lot includes 4,280 sats to that recipient. The custody-reserve payout does not include those sats. The lot is settlement pending. 4,280 sats for 429 fiat does not record. Recovered fiat stays 79,572. Reserved fiat stays 0. The lot stays open. Send now with no recipient does not record. Send later for 4,000 sats and 400 fiat, with no note, records. The price is 10,000,000 per bitcoin. Recovered fiat is 79,972. Reserved fiat stays 0. The lot stays open. It is not a final sale.

### Command: enter the acquisition fee — settlement pending

P2 enters one lot's acquisition fee.

This runs with Code item `acquisition-fee` ([roadmap](../roadmap.md)).

Given the offered lot and an external sale of 1,000,000 sats for 80,000 fiat, recovered fiat is 80,000 and the lot is settlement pending. When P2 enters 30,000 sats, the acquisition fee is 30,000 sats. Net sats stay 1,066,666. Recovered fiat stays 80,000. The lot stays settlement pending and is not locked.

### Command: record an external sale — locked lot

P2 records an external sale on one lot.

This runs with Code item `lock-lot` ([roadmap](../roadmap.md)).

Given the worked lot locked, send now for 50,000 sats and 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` does not record. Recovered fiat stays 80,000. The lot stays locked.

### Command: record an external sale — closed at a loss

P2 records an external sale on one lot.

This runs with Code item `loss-close`. The end of the 24 hours runs with Code item `expire-offer` ([roadmap](../roadmap.md)).

Given the worked lot, send later for 946,416 sats and 59,151 fiat, with no note, records. The price is 6,250,000 per bitcoin, below the base price. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays open. Send later for 120,250 sats and 4,810 fiat, with no note, records. The price is 4,000,000 per bitcoin. Recovered fiat is 63,961. Reserved fiat is 0. Saleable sats are 0. The lot is closed at a loss. It is not locked. P2 enters an acquisition fee of 30,000 sats. Nothing remains in the lot, so those 30,000 come from other sats in the inventory wallet. Net sats stay 1,066,666. Send now for 50,000 sats and 4,000 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` does not record. Recovered fiat stays 63,961. The lot stays closed at a loss. The custody-reserve payout is 1,096,666 sats: the 946,416 sats, the 120,250 sats, and the 30,000. Given that first sale again, and the open P1C sale in [sale](sale.md), send later for 120,250 sats and 4,810 fiat does not record. Saleable sats stay 0. Recovered fiat stays 59,151. Reserved fiat stays 10,101. The lot stays open. It is not closed at a loss. On a fresh worked lot, send now for 946,416 sats and 59,151 fiat, no note, and recipient `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, records. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays open. Send now for 120,250 sats and 4,810 fiat, no note, and recipient `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, records. The price is 4,000,000 per bitcoin. Recovered fiat is 63,961. Saleable sats are 0. The lot is closed at a loss. The next payout batch pays 946,416 sats to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` and 120,250 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. Those two allocations are the entire net sats. With the Electrum plugin off, P2 enters that batch's on-chain fee. Those fee sats are negative P2 profit sats. The custody-reserve payout does not include those sats. Standing alone, P2 enters an acquisition fee of 30,000 sats. None of it is withheld from the lot. That entered fee leaves on a custody-reserve payout of 30,000 sats from other inventory-wallet sats. Those send-now allocations are not in it. On the offered lot in [offer](offer.md), before any acceptance, send later for 946,416 sats and 59,151 fiat records. Recovered fiat is 59,151. Saleable sats left are 120,250. The lot stays offered. Send later for 120,250 sats and 4,810 fiat records. Recovered fiat is 63,961. Saleable sats are 0. The lot is closed at a loss. It is not offered. When the 24 hours end, the offers expire and the lot stays closed at a loss.
