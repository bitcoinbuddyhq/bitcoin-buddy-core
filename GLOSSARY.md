# Bitcoin Buddy

Vocabulary for this project. Glossary only — no implementation, no flows.

## Roles

**P2**:
The person who runs one BB instance and is the bitcoin counterparty for its trusted circle.
_Avoid_: operator, seller, admin

**P1**:
A person P2 has added who buys bitcoin from P2, including one who has not bought from P2 yet. A P1 may introduce another person to P2. P2's menus show P1s as Friends.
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

**Onboarding**:
The disclaimers a P1 answers once, each with a typed reply, before that P1 can buy.
_Avoid_: welcome, tour, terms

**Announcement**:
The message P2 sends to every P1 who is not deactivated.
_Avoid_: broadcast

**Signal group chat**:
A Signal conversation that every member posts to, as opposed to a one-to-one chat.
_Avoid_: Signal group, group chat, group

## Custody

**Custody**:
P2 controls the keys to bitcoin purchased for a P1.

**Self-custody**:
P1 controls the keys to bitcoin purchased from P2.
_Avoid_: non-custodial

**Custody mode**:
The custody arrangement P2 selects when adding a P1: custody or self-custody.

**Mainnet address**:
A bitcoin mainnet address whose checksum holds: a `bc1` address of segwit version 0 or 1, or a legacy address that starts with `1` or `3`. A Lightning invoice is not one.

**Destination**:
The mainnet address a self-custody purchase is paid to. A custody purchase has none.

**Custodial sats**:
The exact sats from a P1's completed purchases in custody mode that P2 holds and owes to that P1, plus referral commission sats a referral payout adds for a referring P1 in custody mode. It is that sum, counted in sats.
_Avoid_: custodial total

**Custody backing**:
P2's obligation to hold all custodial sats 1:1 across the inventory wallet and custody reserve without reusing them.

**Custody reserve**:
One fresh external address P2 maintains for one inventory lot, holding that lot's custodial sats, its send-later allocations, and the entered acquisition fee paid to P2.
_Avoid_: cold wallet, reserve wallet

**Inventory wallet**:
P2's spend-capable external wallet for bitcoin inventory.
_Avoid_: Electrum wallet

**Electrum plugin**:
Optional local Electrum daemon that can send inventory-wallet payouts.

**Manual payout**:
P2 sends on-chain bitcoin from the inventory wallet outside BB.

**Payout transaction**:
The on-chain transaction for a payout batch or a custody-reserve payout. An external wallet builds and signs it.
_Avoid_: in-process transaction

**Self-custody payout**:
One completed self-custody purchase's sale allocation, paid to that purchase's destination in a payout batch of its lot.

**Payout batch**:
One inventory lot's completed self-custody purchases that are not yet paid, and its send-now external sales, sent together. A lot can have several, and each sale allocation is in at most one.
_Avoid_: batch settlement

**Custody-reserve payout**:
The payout transaction that moves one inventory lot's custodial sats, its send-later allocations, and its entered acquisition fee together to one fresh external reserve address P2 maintains, including when none of that fee is withheld from the lot. A send-now allocation is not in it.

**Payout broadcast**:
The sending of one payout transaction from the inventory wallet.

**Payout acknowledgement**:
P2's confirmation that a payout broadcast has been sent.

**On-chain fee**:
The sats a payout transaction pays to Bitcoin miners.
_Avoid_: mining fee

**On-chain**:
Settlement on the Bitcoin base layer.

## Pricing

**Desk currency**:
The fiat every fiat amount and fiat-per-bitcoin rate on the desk is in: rupees or US dollars. A desk has one.
_Avoid_: country, locale

**Spot**:
The fiat-per-bitcoin rate from the price oracle.

**Base premium**:
The percent P2 records for one P1, inside the base premium range when P2 records it.

**Base premium range**:
The lowest and the highest base premium P2 gives a P1, each from 1% through 20%. Before P2 sets it, it is 1% through 5%.

**Trailing buy volume**:
The fiat of one P1's completed purchases counted toward a sale or an offer, plus that sale's or that offer's fiat.

**Volume adjustment**:
The change trailing buy volume adds to a base premium.

**Volume tier**:
The trailing buy volumes that have one volume adjustment.

**Premium**:
The rate that prices a sale a P1 opens and an offer: that P1's base premium plus the volume adjustment, and at least 1%.
_Avoid_: spread, markup

**Premium amount**:
The fiat-per-bitcoin rate by which a sale's or an offer's price exceeds the lot's base price.

**Premium sats**:
The sats by which the sats a sale's fiat would buy at the lot's base price exceed that sale's allocation.

**Price**:
The fiat-per-bitcoin rate of a sale, an offer, or an external sale.
_Avoid_: btc price, sale btc price

**Price oracle**:
The source of spot.

## Sales

**Sale**:
One P1's priced buy from P2 assigned to one inventory lot: a fiat amount and the sats that amount buys, both fixed from when it opens. An accepted offer is a sale.
_Avoid_: quote, order, fill

**Open sale**:
A sale P2 has not confirmed, that has not been cancelled, and that has not expired. A P1 has at most one.

**Offer**:
The priced buy sent to one P1 who is not deactivated, has finished onboarding, and has no open sale, on an offered lot: for that P1's default trade amount, or on a slot lot for each payment slot.
_Avoid_: broadcast, broadcast sale, quote

**External sale**:
Fiat and sats P2 records against one inventory lot, with no P1. It is send now or send later.
_Avoid_: off-bot sale, inventory sell

**Send now**:
The external sale that pays its sale allocation to a recipient address in that lot's payout batch.
_Avoid_: already paid

**Send later**:
The external sale whose sale allocation leaves on that lot's custody-reserve payout.
_Avoid_: hold

**Sale allocation**:
The sats a sale or an external sale takes from its inventory lot, including while a sale is open.

**Purchase**:
A P1's acquisition of one sale's sats under that P1's custody mode.

**Completed purchase**:
A purchase whose fiat P2 has confirmed.

**Saying**:
One of six fixed lines about bitcoin that BB ends a purchase-complete message with.
_Avoid_: quote, quotation

**Cancellation**:
The end of an open sale by P2, or by the P1 before that P1 has marked the fiat paid.
_Avoid_: refund, reversal, expiry

**Offer expiry**:
The end of an offer that was not accepted, 24 hours after the lot was offered.
_Avoid_: cancellation

**Sale expiry**:
The end of an open sale 24 hours after it opens, when the P1 has not marked the fiat paid and P2 has not confirmed it and has not cancelled it. After that mark, the sale stays open until P2 confirms it or cancels it.
_Avoid_: cancellation, refund

**Default minimum buy**:
The smallest fiat amount P2 accepts for a sale or an offer, aside from a final sale. Before P2 sets it, it is the lowest default minimum buy of the desk currency, and it is at least that.
_Avoid_: minimum trade, floor

**Maximum buy**:
The largest fiat amount of one sale in the desk currency.
_Avoid_: maximum trade

**Maximum available**:
The greatest fiat a sale a P1 opens can still take on any one open lot. It is at least the default minimum buy and not more than the maximum buy, and when the greatest fitting amount is below the default minimum buy there is none.
_Avoid_: max, available sats, purchase cost left

**Oversized request**:
A fiat amount a P1 names for a sale above the maximum available. When there is no maximum available, the named amount is not an oversized request.
_Avoid_: over limit

**Default trade amount**:
The fiat amount P2 records for one P1. For a P1 who is not deactivated, it is at least the default minimum buy and at most the maximum buy.
_Avoid_: default minimum buy, default amount

## Inventory

**Inventory lot**:
The net sats, acquisition price, base price, and fiat accounts P2 records together. It is a split lot or a slot lot. Short form: lot.

**Lot ledger**:
The ordered, append-only record of one inventory lot's lot events.
_Avoid_: lot table, audit log, history

**Lot event**:
One thing that happened to one inventory lot, recorded in its lot ledger.
_Avoid_: lot update, ledger entry, transaction

**Net sats**:
The sats P2 enters for one inventory lot when recording it.
_Avoid_: gross sats, lot size

**Screenshot**:
The image of an offered lot's base price that P2 gives when recording the lot.

**Deposit address**:
An unused address of the inventory wallet.

**Acquisition price**:
The fiat-per-bitcoin rate P2 paid to procure an inventory lot's bitcoin, usually at or below spot.
_Avoid_: acquisition cost

**Base price**:
The quoted fiat-per-bitcoin rate P2 enters for an inventory lot, usually the spot at that time.
_Avoid_: base

**Acquisition fee**:
The sats P2 paid to assemble one inventory lot.
_Avoid_: acquisition cost

**Saleable sats**:
An inventory lot's net sats that are not in a sale allocation. Sats in an open sale's allocation are not saleable. A lot that is not open can still have saleable sats; a sale a P1 opens takes them only on an open lot, and an offer acceptance takes them only on an offered lot.

**Purchase cost**:
The fiat P2 paid for one inventory lot, at its acquisition price.
_Avoid_: lot cost

**Purchase cost left**:
The purchase cost minus recovered fiat and reserved fiat.
_Avoid_: left purchase cost, remaining cost

**Fiat account**:
The account a P1 pays for one sale: one of the fiat accounts of that sale's inventory lot.
_Avoid_: payment account

**Split lot**:
An inventory lot whose fiat accounts each take sales of any fiat amount, up to that account's cap when the lot has caps. A lot with one fiat account is a split lot.
_Avoid_: lot type, ratio lot

**Account cap**:
The most fiat one fiat account of a split lot takes. A split lot has a cap on every fiat account or on none, and its caps add up to its purchase cost.
_Avoid_: ratio, share, limit

**Cap left**:
An account cap minus the recovered fiat and reserved fiat on that fiat account.

**Slot lot**:
An inventory lot whose fiat accounts each take one sale or external sale of an exact fiat amount, aside from an external sale that closes it at a loss.
_Avoid_: lot type, fixed lot

**Payment slot**:
One fiat account of a slot lot and the exact fiat it takes. A slot lot's payment slots add up to its purchase cost. A payment slot is free while no open sale, completed purchase, or external sale is on it.
_Avoid_: slot amount, bucket

**Recovered fiat**:
Gross fiat from lot-linked sales that P2 has confirmed receiving, and from external sales P2 has recorded.
_Avoid_: revenue, proceeds

**Reserved fiat**:
Fiat from open sales held against an inventory lot's unrecovered purchase cost. It is capacity, not recovered fiat.

**Final sale**:
The external sale P2 records for a lot's exact purchase cost left, or for one fiat account's exact cap left, when that remainder is below the default minimum buy. It is not a sale a P1 opens.
_Avoid_: closure sale

**Gross profit sats**:
The sats one inventory lot has left for P2 profit sats and referral commission sats after its sale allocations, its payout on-chain fees, and its acquisition fee, or the negative of the sats taken from other inventory-wallet sats when the lot has none left.

**Referral share**:
The percent of a P1C sale's premium sats that P2 records for that P1C, from 0% through 100%. 2.5% is inside that range.

**Referral commission sats**:
The sats allocated to the referring P1 from a P1C sale when the lot locks. They are at least 0.
_Avoid_: commission

**Referral payout**:
P2's payment of referral commission sats for lots that locked in a calendar quarter that has ended.

**P2 profit sats**:
Gross profit sats left after referral commission sats.

## Inventory lot states

**Offered**:
The lot is on offer for 24 hours and is not open.
_Avoid_: locked

**Open**:
The lot accepts sales.

**Closing**:
Recovered fiat plus reserved fiat equals the purchase cost, and recovered fiat is short of the purchase cost.

**Settlement pending**:
Recovered fiat equals the purchase cost, and a payout the lot owes is still unacknowledged.

**Locked**:
P2 has acknowledged every required payout broadcast of a settlement-pending lot.

**Closed at loss**:
The lot has no saleable sats and no open sale before P2 recovers its purchase cost.

## Backups

**Backup**:
An encrypted copy of BB's whole database that BB sends to the backup holder.
_Avoid_: export, snapshot

**Backup key**:
The public key BB encrypts each new backup to. P2 keeps its secret key away from the phone and gives it to BB only to restore.
_Avoid_: passphrase, password

**Backup holder**:
The Signal number, other than P2's own, that BB sends each backup to.
_Avoid_: backup contact, custodian

**Reminder**:
The message BB sends P2 in Note to Self in place of a backup while the backup key or the backup holder is not set.

**Restored lot**:
An inventory lot that a backup held when P2 restored it.
