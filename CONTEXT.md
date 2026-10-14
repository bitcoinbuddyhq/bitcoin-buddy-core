# BB

Vocabulary for this project. Glossary only — no implementation, no flows.

## Roles

**P2**:
The person who runs one BB instance and is the bitcoin counterparty for its trusted circle. P2 chooses who may participate, sets the sale terms, confirms fiat receipts, and fulfills purchases.
_Avoid_: operator, seller, admin

**P1**:
A person who buys bitcoin from P2. A P1 may introduce another person to P2.
_Avoid_: buyer, customer, whitelist, contact

**P1C**:
A P1 whose relationship with P2 began through an introduction from another P1. `C` records that referral relationship; P1C is otherwise functionally a P1.
_Avoid_: referred, referred buyer, second circle

**Signal number**:
The E.164 number Signal uses for a person.
_Avoid_: phone, whitelist

**Display name**:
The name a P1 sees as their own.
_Avoid_: nickname

**Nickname**:
The name only P2 sees for a P1.
_Avoid_: display name, internal name

**Deactivated**:
A recorded P1 P2 has taken out of the active circle. The record stays.
_Avoid_: deleted, removed, unwhitelisted

**Announcement**:
The message P2 sends to every P1 who is not deactivated.
_Avoid_: broadcast

**Group**:
A named set of P1s. One P1 may belong to more than one group.
_Avoid_: Signal group, contact list

## Custody

**Custody**:
P2 controls the keys to bitcoin purchased for a P1.

**Self-custody**:
P1 controls the keys to bitcoin purchased from P2.
_Avoid_: non-custodial

**Custody mode**:
The custody arrangement P2 selects when adding a P1: custody or self-custody.

**Custodial sats**:
The exact sats from a P1's completed purchases in custody mode that P2 holds and owes to that P1, plus referral commission sats a referral payout adds for a referring P1 in custody mode. It is that sum, counted in sats.
_Avoid_: custodial total

**Custody backing**:
P2's obligation to hold all custodial sats 1:1 across the inventory wallet and custody reserve without reusing them. The withheld acquisition fee at the custody reserve is P2's, outside that count, and BB does not verify the obligation.

**Custody reserve**:
One fresh external address P2 maintains for one inventory lot, holding that lot's custodial sats, its send-later allocations, and the withheld acquisition fee paid to P2. BB neither watches nor controls it.
_Avoid_: cold wallet, reserve wallet

**Inventory wallet**:
P2's spend-capable external wallet for bitcoin inventory. BB does not store its seed.
_Avoid_: Electrum wallet

**Electrum plugin**:
Optional local Electrum daemon that can send inventory-wallet payouts.

**Manual payout**:
P2 sends on-chain bitcoin from the inventory wallet outside BB and then acknowledges the broadcast.

**Payout transaction**:
The on-chain transaction for a payout batch or a custody-reserve payout. An external wallet builds and signs it.
_Avoid_: in-process transaction

**Self-custody payout**:
One completed self-custody purchase's sale allocation, paid to that purchase's destination in a payout batch of its lot.

**Payout batch**:
One inventory lot's completed self-custody purchases that are not yet paid, and its send-now external sales, sent together about once a week. Each send-now external sale is paid to its recipient address. Its on-chain fee comes out of that lot before gross profit when the lot has sats left. On a lot closed at a loss, a fee beyond the lot's net sats is negative P2 profit. Another lot is never in it. A lot with nothing unpaid has no payout batch.
_Avoid_: batch settlement

**Custody-reserve payout**:
The payout transaction that moves one inventory lot's custodial sats, its send-later allocations, and its withheld acquisition fee together to one fresh external reserve address P2 maintains. A send-now allocation is not in it. Its on-chain fee comes out of that lot before gross profit when the lot has sats left. On a lot closed at a loss, a fee beyond the lot's net sats is negative P2 profit. On a recovered lot, the part of that fee beyond the sats left after sale allocations and payout-batch fees comes from other inventory-wallet sats and is negative P2 profit. A lot with none of those three has no custody-reserve payout. A lot closed at a loss has one when it has any of those three.

**Payout broadcast**:
The sending of one payout transaction from the inventory wallet.

**Payout acknowledgement**:
P2's confirmation that a payout broadcast has been sent. With the Electrum plugin off, P2 enters that transaction's on-chain fee, including for a self-custody payout. With the plugin on, the recorded fee is the one the local Electrum daemon reported when BB told it to send, and P2 is not asked for a fee.

**On-chain**:
Settlement on the Bitcoin base layer. BB settles this way now and is not tied to it.

## Pricing

**Spot**:
The fiat-per-bitcoin rate from the price oracle.

**Base premium**:
The percent P2 records for one P1, from 1% through 5%.

**Trailing buy volume**:
The fiat of one buyer's completed purchases in the 30 days before a sale or an offer opens, plus that sale's or that offer's fiat.

**Volume adjustment**:
The change trailing buy volume adds to a base premium.

**Premium**:
The rate that prices a sale a P1 opens and an offer: that P1's base premium plus the volume adjustment, and at least 1%.
_Avoid_: spread, markup

**Premium amount**:
The fiat by which a sale's or an offer's price exceeds the lot's base price. Referral commission is split from it.

**Price**:
The fiat-per-bitcoin rate for a sale a P1 opens: spot marked up by that P1's premium. An offer's price is the lot's base price marked up by that premium. An external sale's price is its fiat for its sats, kept from when P2 records it. Below the lot's base price, there is no sale. When the oracle has no spot, a sale a P1 opens has no price.
_Avoid_: btc price, sale btc price

**Price oracle**:
The source of spot.

## Sales

**Sale**:
One P1's priced buy from P2 assigned to one inventory lot: a fiat amount and the sats that amount buys, both fixed from when it opens. An open sale is one P2 has not confirmed or cancelled, and that has not expired. An accepted offer is a sale. The words `trade` and `buy` open the P1 menu. They are not a sale.
_Avoid_: quote, order, fill

**Offer**:
What P2 sends one P1 who is not deactivated, for a lot that is offered, when P2 confirms that lot: that P1's default trade amount, showing the lot's base price and the price marked up by that P1's premium. It becomes a sale when the P1 accepts. An offer that was not accepted expires 24 hours after the lot was offered, unless the lot is settlement pending or closed at a loss.
_Avoid_: broadcast, broadcast sale, quote

**External sale**:
Fiat and sats P2 records against one inventory lot, with no P1. It is send now or send later. Its fiat is recovered fiat and fits in the purchase cost left after recovered fiat and reserved fiat. Its price is that fiat for those sats, kept from when it is recorded.
_Avoid_: off-bot sale, inventory sell

**Send now**:
The external sale that pays its sale allocation to a recipient address in that lot's payout batch.
_Avoid_: already paid

**Send later**:
The external sale whose sale allocation leaves on that lot's custody-reserve payout, including when the lot is closed at a loss.
_Avoid_: hold

**Sale allocation**:
The sats a sale or an external sale takes from its inventory lot, including while a sale is open. For a completed purchase in custody mode, that allocation is custodial sats, not profit. A send-later allocation is not custodial sats.

**Purchase**:
A P1's acquisition of one sale's sats under that P1's custody mode.

**Completed purchase**:
A purchase whose fiat P2 has confirmed. Custodial sats include a purchase only then, and only in custody mode.

**Cancellation**:
P2's end of an open sale. It releases that sale's reserved fiat and sale allocation, and recovered fiat stays as it was.
_Avoid_: refund, reversal, expiry

**Offer expiry**:
The end of an offer that was not accepted, 24 hours after the lot was offered, when that lot is not settlement pending and not closed at a loss. An acceptance then does not open a sale.
_Avoid_: cancellation

**Sale expiry**:
The end of an open sale 24 hours after it opens, when P2 has not confirmed it and has not cancelled it. It releases that sale's reserved fiat and sale allocation, and recovered fiat stays as it was.
_Avoid_: cancellation, refund

**Default minimum buy**:
The smallest fiat amount P2 accepts for a sale, aside from a final sale.
_Avoid_: minimum trade, floor

**Maximum buy**:
The largest fiat amount of one sale, 50,000.
_Avoid_: maximum trade

**Maximum available**:
The most fiat a sale a P1 opens can still take on one lot. It is at least the default minimum buy, and it is not more than the maximum buy.
_Avoid_: max, available sats, purchase cost left

**Oversized request**:
A fiat amount a P1 names for a sale above the maximum available.
_Avoid_: over limit

**Default trade amount**:
The fiat amount P2 records for one P1.
_Avoid_: default minimum buy, default amount

## Inventory

**Inventory lot**:
The purchase cost, acquisition price, base price, and fiat account P2 records together. Its net sats are the purchase cost divided by the acquisition price, floored to a whole sat. Short form: lot.

**Net sats**:
The sats one inventory lot's purchase cost buys at its acquisition price, the division floored to a whole sat. P1 never sees them. With the Electrum plugin off, they have already arrived in an external wallet. With the plugin on, they are what P2 will send to the deposit address. A later fee entry does not change them.
_Avoid_: gross sats, lot size

**Deposit address**:
An unused address of the inventory wallet, shown for a lot only while the Electrum plugin is on. P2 sends that lot's net sats there, and BB does not wait for them to arrive.

**Acquisition price**:
The fiat-per-bitcoin rate P2 paid to procure an inventory lot's bitcoin, usually at or below spot. P1 never sees it.
_Avoid_: acquisition cost

**Base price**:
The quoted fiat-per-bitcoin rate P2 enters for an inventory lot, usually the spot at that time, which the screenshot on an offered lot shows. It is not the purchase cost.
_Avoid_: base

**Acquisition fee**:
The sats P2 paid to assemble one inventory lot, entered as one total while the lot is closing, settlement pending, or closed at a loss.
1. Up to that total is withheld from the sats left in the lot after the lot's sale allocations, payout-batch fees, and custody-reserve payout fee. When nothing is left, none of the total is withheld from the lot.
2. The withheld sats are paid to P2 by moving with that lot's custodial sats and send-later allocations to the custody reserve.
3. Net sats do not change; referral commission comes from the gross profit that remains.
4. On a lot closed at a loss, the whole entered total then comes from other sats in the inventory wallet, leaves on the custody-reserve payout, and is part of the negative P2 profit.
5. On a recovered lot, when nothing is left after the custody-reserve payout fee, the whole entered total comes from other inventory-wallet sats, leaves on that payout, and is part of the negative P2 profit.
_Avoid_: acquisition cost

**Saleable sats**:
An inventory lot's net sats that are not in a sale allocation. Sats in an open sale's allocation are not saleable.

**Purchase cost**:
The fiat P2 paid for one inventory lot, at its acquisition price. Sales and external sales recover this amount. The base price and the acquisition fee stand outside it.
_Avoid_: lot cost

**Fiat account**:
The account a P1 pays for a sale from one inventory lot.

**Recovered fiat**:
Gross fiat from lot-linked sales that P2 has confirmed receiving, and from external sales P2 has recorded. Referral commission is paid in sats and does not reduce recovered fiat.
_Avoid_: revenue, proceeds

**Reserved fiat**:
Fiat from open sales held against an inventory lot's unrecovered purchase cost. It is capacity, not recovered fiat.

**Final sale**:
The external sale P2 records for a lot's exact remaining purchase cost when that remainder is below the default minimum buy. It may be smaller than the default minimum buy.
_Avoid_: closure sale, P1 sale

**Gross profit sats**:
P2 profit sats plus referral commission sats: a lot's net sats left after sale allocations, payout-batch fees, the custody-reserve payout fee, and the withheld acquisition fee. It is zero when the withheld acquisition fee covers the sats left in the lot. On a recovered lot, when the custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees, gross profit sats are the negative of that excess and of any acquisition fee taken from other inventory-wallet sats. On a lot closed at a loss, nothing is left in the lot, and gross profit sats are the negative of the sats the inventory wallet spends that are not that lot's net sats.

**Referral share**:
The percent of a P1C sale's premium amount that P2 records for that P1C. It runs from 0% through 100%. The default is 50%. The referring P1 is the P1 who introduced that P1C.

**Referral commission sats**:
Sats for the referring P1, allocated at lock from a P1C sale's premium amount by the referral share recorded for that P1C. On one lot they sum to not more than that lot's gross profit sats. They sit in the inventory wallet until a referral payout. Lock does not pay the referring P1. A lot that locks while that referring P1 is deactivated allocates none for that sale. A lot closed at a loss allocates none. A recovered lot whose custody-reserve payout fee exceeds the sats left allocates none.
_Avoid_: commission

**Referral payout**:
P2's payment of referral commission sats for lots that locked in a calendar quarter that has ended.

**P2 profit sats**:
Gross profit sats left after referral commission sats. On a lot closed at a loss they are that negative figure, and referral commission sats are 0. On a recovered lot whose custody-reserve payout fee exceeds the sats left, they are that negative figure, and referral commission sats are 0. They are not an inventory lot, and BB does not verify that they stay unspent in the inventory wallet.

## Inventory lot states

**Offered**:
The lot is on offer for 24 hours and is not open. It stays offered for those 24 hours. A cancellation in that time leaves it offered. It becomes closing when recovered fiat plus reserved fiat equals the purchase cost, and settlement pending when recovered fiat equals the purchase cost. It closes at a loss, and is not offered, when no saleable sats and no open sale remain before the purchase cost is recovered. Offer expiry leaves the lot open when the purchase cost is uncovered. A closing lot stays closing. A settlement-pending lot stays settlement pending. A lot already closed at a loss stays closed at a loss.
_Avoid_: locked

**Open**:
The lot accepts sales.

**Closing**:
Recovered fiat plus reserved fiat equals the purchase cost, so the lot accepts no new sales. An external sale does not record.
1. P2 enters the acquisition fee here.
2. Cancellations and sale expiries that leave the purchase cost uncovered return the lot to open, except during an offered lot's first 24 hours, when a cancellation leaves the lot offered; the entered fee stays.

**Settlement pending**:
Recovered fiat equal to the purchase cost, including an external sale on an offered lot before the 24 hours end. P2 can enter the acquisition fee here. The lot locks only from here, once every payout batch and the custody-reserve payout it owes are acknowledged.

**Locked**:
P2 has acknowledged every required payout broadcast of a settlement-pending lot. The lot cannot reopen. A lot closed at a loss can acknowledge every payout it owes and stays closed at a loss.
1. Custodial sats, send-later allocations, and any withheld acquisition fee have moved together to the custody reserve. The withheld acquisition fee is paid to P2.
2. P2 profit sats and referral commission sats remain in the inventory wallet; BB does not verify that they stay unspent.
3. P2 profit sats are not a later inventory lot.

**Closed at loss**:
The lot has no saleable sats and no open sale before P2 recovers its purchase cost. It is not locked.
1. It cannot reopen.
2. It still asks for the acquisition fee, the reserve address, and the payout acknowledgements. The owed allocations are paid in full from the inventory wallet.
3. Sats spent beyond the lot's net sats are negative P2 profit. Referral commission sats are not allocated.
