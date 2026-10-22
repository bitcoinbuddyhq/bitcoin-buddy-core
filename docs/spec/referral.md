# Referral

Referral commission is paid in sats and does not reduce recovered fiat. The worked lot in [sale](sale.md). The P1C sale's premium sats are the 99,000 by which the sats that fiat would buy at the base price exceed the sale allocation. The referral share is the 50% recorded for that P1C. Referral commission sats are 49,500, that share of the premium sats floored to a whole sat, fixed when the lot locks. The referral share of the 7,920 fiat those premium sats are worth at the base price is 3,960 fiat, which is 49,500 sats at that base price. The P1 sale's 21,000 premium sats are not referral commission. An external sale allocates none. Gross profit sats are 153,666, and P2 profit sats are 104,166. The referring P1 is not deactivated when the lot locks. On one lot the referral commission sats sum to not more than the lot's gross profit sats ([ADR-0010](../adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0031](../adr/0031-scale-referral-commissions-to-gross-profit.md)). With an acquisition fee of 140,000 sats withheld from the lot, gross profit sats are 43,666, referral commission sats are 43,666, and P2 profit sats are 0. The lock and later-lot accounting are in [lot](lot.md).

When the referring P1 is deactivated before the lot locks, referral commission sats are 0 and P2 profit sats are 153,666. A lot closed at a loss allocates 0 referral commission sats even when the referring P1 is still active. A recovered lot whose custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees also allocates 0. When the lot locks while the referring P1 is active, a later deactivation leaves the 49,500 allocated ([ADR-0030](../adr/0030-pay-referral-commission-for-an-ended-calendar-quarter.md)).

Two P1C sales that stand alone, both referring P1s active and in custody mode. Gross profit sats are 40,000. One sale has premium sats 60,000 and referral share 50%. Its uncapped commission is 30,000. The other has premium sats 40,000 and referral share 50%. Its uncapped commission is 20,000. The commissions are 24,000 and 16,000. P2 profit sats are 0. The same sales with gross profit sats 40,001 leave commissions 24,000 and 16,000, and P2 profit sats are 1. A sale whose referring P1 is deactivated at lock has an uncapped commission of 0. With gross profit sats 40,000, deactivating the referring P1 of the 60,000-sat sale leaves that commission at 0 and the other at 20,000. P2 profit sats are 20,000.

## Referral payout

This behavior is specified for later work and remains under Not scheduled in the [roadmap](../roadmap.md#not-scheduled).

P2 runs one referral payout for every calendar quarter that has ended and has not been paid, on the phone's local calendar. The quarters are 1 January–31 March, 1 April–30 June, 1 July–30 September, and 1 October–31 December. One total per referring P1. Lock does not pay the referring P1. The lock state and sats at lock are in [lot](lot.md).

The worked lot locks on 15 February. Those 49,500 sats belong to 1 January–31 March. A run on 15 March pays nothing for that quarter. A run on 2 April pays it.

The referring P1 in the worked lot is in self-custody. The payout pays 49,500 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the destination of that P1's latest completed self-custody purchase, the one for 560,000 sats. On 1 October 15:00 the worked lot is recorded and is not open. A second lot is the open lot, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-newer@fixture`. Spot is 8,000,000 per bitcoin. The referring P1's self-custody purchase on that lot, fiat 2,500 and sale allocation 29,205 sats, is confirmed then to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. On 1 November 15:00 the worked lot is open. The second lot's purchase cost left is 17,500. The sale of 46,480 opens on the worked lot. That October purchase is outside the 30 days, so the trailing buy volume stays 46,480 and the sale allocation stays 560,000 sats. It is confirmed at 2 November 15:00 to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The payment stays on that later destination. Latest is the confirmation that comes after the other, not a later clock reading. A P1 has at most one open sale, so one confirmation follows the other even when the clock reads the same instant ([ADR-0045](../adr/0045-a-p1-has-at-most-one-open-sale.md), [ADR-0050](../adr/0050-either-tied-self-custody-destination-can-take-the-referral-payout.md)). The commission stays on the quarterly run. P2 acknowledges that broadcast with an on-chain fee of 500 sats. The fee does not reduce the 49,500. A referring P1 in self-custody with no completed self-custody purchase stays unpaid until a later run, after such a purchase has a destination.

When the referring P1 is in custody mode, the run adds the quarter's sats to the custodial sats P2 owes. There is no address and no broadcast. The sats stay in the inventory wallet. BB does not verify custody backing.

## Seams

### `acknowledge_payout` — referral commission at lock

`bitcoin_buddy::application::payouts::acknowledge_payout`

This runs with Code item 30 ([roadmap](../roadmap.md)).

Given the worked lot locked while the referring P1 is active, with a payout-batch fee of 2,000 sats, a custody-reserve payout fee of 1,000 sats, and an acquisition fee of 30,000 sats withheld from the lot, referral commission sats are 49,500, gross profit sats are 153,666, and P2 profit sats are 104,166. Both remain in the inventory wallet. The lock does not pay the referring P1.

When the referring P1 is deactivated before that lock, referral commission sats are 0 and P2 profit sats are 153,666.

Given that worked lot locked with an acquisition fee of 140,000 sats withheld from the lot, the same payout-batch fee, and the same custody-reserve payout fee, while the referring P1 is active, gross profit sats are 43,666, referral commission sats are 43,666, and P2 profit sats are 0.

Given a lot locked with gross profit sats 40,000, two P1C sales, and both referring P1s active and in custody mode, one sale has premium sats 60,000 and referral share 50%, and the other has premium sats 40,000 and referral share 50%. Referral commission sats are 24,000 and 16,000. P2 profit sats are 0. The same two sales with gross profit sats 40,001 leave those commissions 24,000 and 16,000, and P2 profit sats are 1. When the referring P1 of the 60,000-sat sale is deactivated before the lock, and gross profit sats are 40,000, that commission is 0 and the other is 20,000. P2 profit sats are 20,000.

### `run_referral_payout`

`bitcoin_buddy::application::referral::run_referral_payout`

The test waits until the code list is green ([roadmap](../roadmap.md)).

Given the worked lot locked on 15 February while the referring P1 is active, and that P1's completed self-custody purchase paid to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a run on 15 March pays nothing. A run on 2 April pays 49,500 sats to that destination. On 1 October 15:00 the worked lot is recorded and is not open. A second lot is the open lot, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-newer@fixture`. Spot is 8,000,000 per bitcoin. The referring P1's self-custody purchase on that lot, fiat 2,500 and sale allocation 29,205 sats, is confirmed then to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. On 1 November 15:00 the worked lot is open. The second lot's purchase cost left is 17,500. The sale of 46,480 opens on the worked lot. That October purchase is outside the 30 days. The trailing buy volume is 46,480. The sale allocation is 560,000 sats. It is confirmed at 2 November 15:00 to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The 2 April payment stays on that later destination. Latest is the confirmation that comes after the other, so the 2 November confirmation follows the 1 October confirmation even when the clock reads the same instant. Acknowledging that broadcast with an on-chain fee of 500 sats records the fee, and the commission stays 49,500. A second run pays that quarter nothing more. Deactivating that P1 after the lock leaves the 2 April payment in place.

When that referring P1 is in custody mode, the 2 April run adds 49,500 to the custodial sats P2 owes, with no destination and no broadcast.

When that referring P1 is deactivated before the lot locks, the 2 April run pays nothing and adds nothing.

When that referring P1 is in self-custody and has no completed self-custody purchase, the 2 April run pays nothing. After a completed self-custody purchase to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a later run pays the 49,500 sats to that destination.

Given that worked lot locked on 15 February with an acquisition fee of 140,000 sats withheld from the lot, while the referring P1 is active, gross profit sats are 43,666 and referral commission sats are 43,666. The 2 April run pays 43,666 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. P2 profit sats are 0.

Given a lot locked on 15 February with gross profit sats 40,000, two P1C sales, and both referring P1s active and in custody mode, one sale has premium sats 60,000 and referral share 50%, and the other has premium sats 40,000 and referral share 50%. The 2 April run adds 24,000 to the custodial sats P2 owes the referring P1 of the 60,000-sat sale and 16,000 to the custodial sats P2 owes the referring P1 of the 40,000-sat sale. There is no broadcast. P2 profit sats are 0. The same two sales with gross profit sats 40,001 add 24,000 and 16,000, and P2 profit sats are 1. When the referring P1 of the 60,000-sat sale is deactivated before the lock, and gross profit sats are 40,000, that sale's commission is 0 and the other commission is 20,000. The 2 April run adds 20,000 to the custodial sats P2 owes the referring P1 of the 40,000-sat sale and adds nothing for the other. P2 profit sats are 20,000.
