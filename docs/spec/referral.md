# Referral

Referral commission is paid in sats and does not reduce recovered fiat. The worked lot in [sale](sale.md). The P1C sale's premium sats are the 99,000 fewer sats than that fiat buys at the base price. The referral share is the 50% recorded for that P1C. Referral commission sats are 49,500, that share of the premium sats floored to a whole sat, fixed when the lot locks. The P1 sale's 21,000 fewer sats are not referral commission. An external sale allocates none. Gross profit sats are 153,666, and P2 profit sats are 104,166. The referring P1 is not deactivated when the lot locks. On one lot the referral commission sats sum to not more than the lot's gross profit sats ([ADR-0010](../adr/0010-acquisition-fee-comes-out-before-referral.md), [ADR-0031](../adr/0031-scale-referral-commissions-to-gross-profit.md)). With a withheld acquisition fee of 140,000 sats, gross profit sats are 43,666, referral commission sats are 43,666, and P2 profit sats are 0. The lock and later-lot accounting are in [lot](lot.md).

When the referring P1 is deactivated before the lot locks, referral commission sats are 0 and P2 profit sats are 153,666. A lot closed at a loss allocates 0 referral commission sats even when the referring P1 is still active. A recovered lot whose custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees also allocates 0. When the lot locks while the referring P1 is active, a later deactivation leaves the 49,500 allocated ([ADR-0030](../adr/0030-pay-referral-commission-for-an-ended-calendar-quarter.md)).

Two P1C sales that stand alone, both referring P1s active and in custody mode. Gross profit sats are 40,000. One sale has premium sats 60,000 and referral share 50%. Its uncapped commission is 30,000. The other has premium sats 40,000 and referral share 50%. Its uncapped commission is 20,000. The commissions are 24,000 and 16,000. P2 profit sats are 0. The same sales with gross profit sats 40,001 leave commissions 24,000 and 16,000, and P2 profit sats are 1. A sale whose referring P1 is deactivated at lock has an uncapped commission of 0. With gross profit sats 40,000, deactivating the referring P1 of the 60,000-sat sale leaves that commission at 0 and the other at 20,000. P2 profit sats are 20,000.

## Referral payout

This behavior is specified for later work and remains under Not scheduled in the [roadmap](../roadmap.md#not-scheduled).

P2 runs one referral payout for every calendar quarter that has ended and has not been paid, on the phone's local calendar. The quarters are 1 January–31 March, 1 April–30 June, 1 July–30 September, and 1 October–31 December. One total per referring P1. Lock does not pay the referring P1. The lock state and sats at lock are in [lot](lot.md).

The worked lot locks on 15 February. Those 49,500 sats belong to 1 January–31 March. A run on 15 March pays nothing for that quarter. A run on 2 April pays it.

The referring P1 in the worked lot is in self-custody. The payout pays 49,500 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the destination of that P1's payout batch for 560,000 sats. P2 acknowledges that broadcast with an on-chain fee of 500 sats. The fee does not reduce the 49,500. A referring P1 in self-custody with no completed self-custody purchase stays unpaid until a later run, after such a purchase has a destination.

When the referring P1 is in custody mode, the run adds the quarter's sats to the custodial sats P2 owes. There is no address and no broadcast. The sats stay in the inventory wallet. BB does not verify custody backing.

## Seams

### `run_referral_payout`

`bitcoin_buddy::application::referral::run_referral_payout`

The test waits until the code list is green ([roadmap](../roadmap.md)).

Given the worked lot locked on 15 February while the referring P1 is active, and that P1's completed self-custody purchase paid to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a run on 15 March pays nothing. A run on 2 April pays 49,500 sats to that destination. Acknowledging that broadcast with an on-chain fee of 500 sats records the fee, and the commission stays 49,500. A second run pays that quarter nothing more. Deactivating that P1 after the lock leaves the 2 April payment in place.

When that referring P1 is in custody mode, the 2 April run adds 49,500 to the custodial sats P2 owes, with no destination and no broadcast.

When that referring P1 is deactivated before the lot locks, the 2 April run pays nothing and adds nothing.

When that referring P1 is in self-custody and has no completed self-custody purchase, the 2 April run pays nothing. After a completed self-custody purchase to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a later run pays the 49,500 sats to that destination.

Given that worked lot locked on 15 February with a withheld acquisition fee of 140,000 sats, while the referring P1 is active, gross profit sats are 43,666 and referral commission sats are 43,666. The 2 April run pays 43,666 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. P2 profit sats are 0.

Given a lot locked on 15 February with gross profit sats 40,000, two P1C sales, and both referring P1s active and in custody mode, one sale has premium sats 60,000 and referral share 50%, and the other has premium sats 40,000 and referral share 50%. The 2 April run adds 24,000 to the custodial sats P2 owes the referring P1 of the 60,000-sat sale and 16,000 to the custodial sats P2 owes the referring P1 of the 40,000-sat sale. There is no broadcast. P2 profit sats are 0. The same two sales with gross profit sats 40,001 add 24,000 and 16,000, and P2 profit sats are 1. When the referring P1 of the 60,000-sat sale is deactivated before the lock, and gross profit sats are 40,000, that sale's commission is 0 and the other commission is 20,000. The 2 April run adds 20,000 to the custodial sats P2 owes the referring P1 of the 40,000-sat sale and adds nothing for the other. P2 profit sats are 20,000.
