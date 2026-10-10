# BB

Vocabulary for this project. Glossary only — no implementation, no flows.

## Roles

**P2**:
The person who runs one BB instance and is the bitcoin counterparty for its trusted circle. P2 chooses who may participate, sets the trade terms, confirms fiat receipts, and fulfills purchases.
_Avoid_: operator, seller, admin

**P1**:
A person who buys bitcoin from P2. A P1 may introduce another person to P2.
_Avoid_: buyer, customer

**P1C**:
A P1 whose relationship with P2 began through an introduction from another P1. `C` records that referral relationship; P1C is otherwise functionally a P1.
_Avoid_: referred, referred buyer, second circle

## Custody

**Custody**:
P2 controls the keys to bitcoin purchased for a P1.

**Self-custody**:
P1 controls the keys to bitcoin purchased from P2.
_Avoid_: non-custodial

**Custody mode**:
The custody arrangement P2 selects when adding a P1: custody or self-custody.

**Custodial sats**:
The exact sats from a P1's completed purchases in custody mode that P2 holds and owes to that P1. It is the sum of those purchases, counted in sats.
_Avoid_: custodial total

**Custody backing**:
P2's obligation to hold all custodial sats 1:1 across the inventory wallet and custody reserve without reusing them. BB does not verify this obligation.

**Custody reserve**:
The pooled bitcoin held in P2's external wallet after its source inventory lot locks. BB neither watches nor controls this wallet.
_Avoid_: cold wallet, reserve wallet

**Inventory wallet**:
P2's spend-capable external wallet for bitcoin inventory. BB does not store its seed.
_Avoid_: Electrum wallet

**Electrum plugin**:
Optional local Electrum daemon that can send inventory-wallet payouts.

**Manual payout**:
P2 sends on-chain bitcoin from the inventory wallet outside BB and then acknowledges the broadcast.

**Payout transaction**:
The on-chain transaction for a self-custody payout or a custody-reserve payout. BB does not hold the seed that signs it.

**On-chain**:
Settlement on the Bitcoin base layer. Lightning is outside the current scope.

## Pricing

**Spot**:
The fiat-per-bitcoin rate from the price oracle, before premium.

**Premium**:
The fraction of spot P2 sets for every sale.
_Avoid_: spread, markup

**Price**:
The fiat-per-bitcoin rate for a sale: spot marked up by the premium.

**Price oracle**:
The source of spot. BB does not price a trade when it has no spot.

## Inventory

**Inventory lot**:
The net sats P2 acquired together for one total purchase cost. Short form: lot.

**Purchase cost**:
The single fiat amount P2 enters for an inventory lot, including every acquisition cost. BB does not track its breakdown.
_Avoid_: acquisition price, lot cost

**Recovered fiat**:
Gross fiat from lot-linked sales that P2 has confirmed receiving. Referral commission is paid in sats and does not reduce recovered fiat.
_Avoid_: revenue, proceeds

**Reserved fiat**:
Fiat from open trades held against an inventory lot's unrecovered purchase cost. It is capacity, not recovered fiat.

**Final sale**:
The sale capped to recover a lot's exact remaining purchase cost. It may be smaller than the default minimum buy.

**Gross profit sats**:
P2 profit sats plus referral commission sats, left after a lot's sale allocations, self-custody payout fees, and the custody-reserve payout fee. Custodial sats are sale allocations, not profit.

**Referral commission sats**:
Sats allocated from gross profit to a P1 for purchases by their P1C. They sit in the inventory wallet until paid, lock does not pay the referring P1, and the calculation is not yet settled.

**P2 profit sats**:
Gross profit sats left after referral commission sats. They are not an inventory lot, and BB does not verify that they stay unspent in the inventory wallet.

## Inventory lot states

**Open**:
The lot accepts trades.

**Closing**:
Recovered fiat plus reserved fiat equals the purchase cost, so the lot accepts no new trades. It returns to open if cancellations leave the purchase cost uncovered.

**Settlement pending**:
P2 has confirmed fiat equal to the purchase cost, but one or more self-custody payouts or the custody-reserve payout remain unacknowledged. The lot enters this state whenever recovered fiat reaches the purchase cost, and it locks only from here.

**Locked**:
P2 has acknowledged every required payout broadcast. The lot cannot reopen, its P2 profit sats and referral commission sats remain in the inventory wallet, its P2 profit sats are not a later inventory lot, and BB does not verify that those sats stay unspent.

**Closed at loss**:
The lot has no saleable sats left before P2 recovers its purchase cost.
