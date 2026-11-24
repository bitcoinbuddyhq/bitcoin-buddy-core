# Inventory lot lifecycle

This file owns an inventory lot's lot ledger, states, lifecycle transitions, and accounting. Recording the lot is in [inventory](inventory.md). Sale, offer, and external-sale inputs stay in their capability files; this file owns the lot state those inputs change. Payout contents and fees are in [payouts](payouts.md); this file owns the lot state after those payouts are acknowledged. Referral allocation is in [referral](referral.md).

## Lot ledger

Each inventory lot has one lot ledger. It holds the lot's lot events in append order, in the one SQLite file ([ADR-0003](../adr/0003-phone-stack.md), [ADR-0059](../adr/0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)). BB stores no state and no figure for the lot. Replay of the lot events gives the lot's state and these figures: net sats, saleable sats, purchase cost left, recovered fiat, reserved fiat, custodial sats, the acquisition fee, the sats the custody-reserve payout moves, and gross profit sats ([Profit](#profit)). The sats the custody-reserve payout moves leave out its on-chain fee ([payouts](payouts.md)).

A lot event is one of these:

- The lot recorded ([inventory](inventory.md)).
- The lot restored, from Code item `backup` ([backup](backup.md#restore)). It makes the lot a restored lot and changes no state and no figure. The lot ledger accepts it in every state.
- A sale opened, by a sale a P1 opens ([sale](sale.md)) or by an offer acceptance ([offer](offer.md)). It keeps the sale's fiat, sats, price, and the P1's custody mode from when it opens.
- I've paid for one sale.
- A cancellation of one sale, by P2 or by the P1.
- A sale expiry of one sale.
- A fiat confirmation of one sale.
- An external sale, send now with its recipient address or send later ([external sale](external-sale.md)).
- An offer expiry.
- The acquisition fee entered.
- The reserve address given ([payouts](payouts.md)).
- A payout batch returned, with the Electrum plugin off or for a restored lot, or sent, with it on ([payouts](payouts.md#restored-lot)). A sent payout batch carries the signed payout transaction, its txid, and the on-chain fee the daemon reported. It is appended before that transaction is broadcast ([electrum plugin](electrum-plugin.md)).
- A custody-reserve payout returned or sent the same way. It carries no amount of its own. Its amount is the replay figure, and a sent one's transaction pays that figure. It stays fixed once the payout is returned or sent, because that happens only once the lot is settlement pending or closed at a loss, where no sale, external sale, or fiat confirmation can follow, and the lot ledger then refuses an acquisition fee.
- A payout acknowledgement, with the on-chain fee P2 entered when the payout was returned.

Each lot event carries the time it was appended. Sending an offer is not a lot event.

Replay reads no clock, spot, or Electrum daemon. An offer expiry or a sale expiry changes the lot only once its lot event is appended. A time check compares the times the lot events carry.

The lot ledger keeps these guarantees:

1. An appended lot event is never changed or removed. In a database file BB created, a statement that tries to change or remove one is refused. A statement that drops that guard is outside this guarantee ([ADR-0059](../adr/0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)).
2. The same lot events replay to the same state and figures, including after BB restarts. Replay of the lot events up to any one of them gives the state and figures BB showed at that point.
3. Order is append order, not a clock reading.
4. An append is checked against every earlier lot event of that lot in the same write. A refused append, and an append that does not complete, leave the lot ledger unchanged.

The lot ledger refuses a lot event the lot's own lot events do not accept, under these rules. A link names the file that states the rule. A rule with no link is stated here:

- a second lot recorded
- fiat above the purchase cost left, or sats above the saleable sats ([sale](sale.md), [offer](offer.md), [external sale](external-sale.md))
- a sale a P1 opens on a lot that is not open, or an offer acceptance on a lot that is not offered
- a lot event naming a sale that is not open
- a sale expiry before it is due or after I've paid, or a P1's cancellation after I've paid ([Sale expiry](#sale-expiry))
- an offer expiry before it is due, or a second offer expiry
- an acquisition fee outside closing, settlement pending, and closed at a loss, a second one, or one after the custody-reserve payout is returned or sent ([Acquisition fee](#acquisition-fee))
- a reserve address or a custody-reserve payout the payout rules do not allow ([payouts](payouts.md))
- a second reserve address, or a second custody-reserve payout
- an acknowledgement of a returned payout with no on-chain fee, or of a sent payout with one ([payouts](payouts.md))
- a second acknowledgement of one payout
- a sale allocation in a second payout batch ([payouts](payouts.md))

Rules that need another lot, a P1's record, spot, or the default minimum buy are not the lot ledger's. Their Code items check them before the append. They are pricing, including a price at least the base price and the division before the floor ([sale](sale.md)), the default minimum buy ([minimum buy](minimum-buy.md)), the maximum buy, one open sale per P1, an offer that was dropped ([offer](offer.md)), and the oldest open lot.

P2 profit sats and referral commission sats are not replay figures. They need the referring P1's record at lock, so they stay with Code items `p2-profit-at-lock` and `referral-at-lock` ([roadmap](../roadmap.md), [referral](referral.md)).

## States

An inventory lot is offered, open, closing, settlement pending, locked, or closed at a loss.

An offered lot is on offer for 24 hours and is not open. It stays offered for those 24 hours. A cancellation in that time leaves it offered ([ADR-0043](../adr/0043-an-offered-lot-stays-offered-for-24-hours.md)). It becomes closing when recovered fiat plus reserved fiat equals the purchase cost, and settlement pending when recovered fiat equals the purchase cost. Offer expiry is 24 hours after the lot was offered ([ADR-0042](../adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md)). It does not release an open sale. At that clock, a closing lot stays closing when its open sales have not reached their own 24 hours. A sale that opened when the lot was offered is due at that same clock when the P1 has not marked I've paid. The offer-expiry command does not release it. The sale-expiry command releases that unmarked sale once. A sale the P1 has marked I've paid stays open. The lot stays closing when recovered fiat plus reserved fiat still equals the purchase cost. The lot is open when that sum is short of the purchase cost, including while another open sale is younger than 24 hours. A settlement-pending lot stays settlement pending. A lot closed at a loss stays closed at a loss. A locked lot stays locked. An acceptance after offer expiry does not open a sale. The worked cases are in [offer](offer.md).

An open lot accepts sales and external sales. A closing lot accepts neither when recovered fiat plus reserved fiat equals the purchase cost. A settlement-pending lot has recovered its purchase cost but still owes one or more payout acknowledgements. A locked lot has all required payouts acknowledged and cannot reopen.

A lot closes at a loss when no saleable sats and no open sale remain before the purchase cost is recovered. It is not settlement pending or locked and cannot reopen. An offered lot closed at a loss is no longer offered ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)).

## Closing

The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new sales. An offer acceptance and an external sale are not part of this.

Given the open P1 sale of 46,480 in the worked lot, the P1C names 33,520. Reserved fiat is 80,000, recovered fiat is 0, and the lot is closing. A further sale does not open.

Given a send-later external sale of 419,000 sats for 33,520 fiat, recovered fiat is 33,520, saleable sats are 647,666, and the lot is open. The P1 sale of 46,480 brings reserved fiat to 46,480. Recovered fiat stays 33,520. The lot is closing. A further sale does not open.

## Acquisition fee

P2 enters the acquisition fee, one total in sats, while the lot is closing, settlement pending, or closed at a loss. P2 enters it once ([ADR-0061](../adr/0061-enter-the-acquisition-fee-once-before-the-custody-reserve-payout.md)). A second entry does not record, and the fee entered first stays. With an acquisition fee of 30,000 sats entered, an entry of 140,000 sats does not record, and the acquisition fee stays 30,000. Net sats do not change. Up to that total is withheld from the sats left in the lot after the lot's sale allocations, payout-batch fees, and custody-reserve payout fee. When nothing is left, none of the total is withheld from the lot. The entered fee moves with that lot's custodial sats and send-later allocations to the custody reserve. The part not withheld from the lot still moves, from other inventory-wallet sats, including when some of the fee is withheld and when none of it is. With the plugin off, an entry before that payout is returned is in it. The entry records the fee and does not send the custody-reserve payout. The fee stays recorded. With the plugin on, BB tells the daemon to send that payout when it becomes due. With the plugin off, the manual payout is returned when it becomes due. An entry after that send does not record. With the plugin off, an entry after that custody-reserve payout is returned does not record. Referral commission sats come from the gross profit sats that remain. The entry in settlement pending is also possible when an external sale recovers the purchase cost directly ([ADR-0027](../adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md)).

When the lot has no sats left, the entered fee comes from other sats in the inventory wallet, is in the custody-reserve payout, and is negative gross profit sats on a loss close and on a recovered lot. An acquisition fee already entered stays if a cancellation or a sale expiry returns the lot to offered or to open.

## Cancellation

Cancelling an open sale releases that sale's reserved fiat and sale allocation. When recovered fiat plus reserved fiat then falls short of the purchase cost, the lot is open, except during an offered lot's first 24 hours, when that cancellation leaves the lot offered. An acquisition fee already entered stays. The offered case is in [offer](offer.md). Sale expiry releases the same fiat and the same allocation.

## Fiat confirmation

P2 confirms fiat for a sale. That gross fiat becomes recovered fiat, and that sale's reserved fiat is released. The sale becomes a completed purchase and its sale allocation stays. Custodial sats include a purchase only once P2 has confirmed the fiat, and only in custody mode. That sale allocation is not profit. A send-later allocation is not custodial sats. A self-custody confirmation returns no payout; the completed purchase joins a later payout batch. A custody-mode confirmation returns no payout and no destination. With the Electrum plugin off, confirmation does not call the adapter. The later payout behavior is in [payouts](payouts.md).

When recovered fiat equals the purchase cost, the lot becomes settlement pending. It is not locked, and every payout it still owes remains unacknowledged. The offered case is in [offer](offer.md).

## Settlement pending

A lot can reach settlement pending from closing after sale confirmations, or directly from an external sale or an offered lot whose recovered fiat reaches the purchase cost. It stays settlement pending until every payout it owes is acknowledged.

The acquisition fee can be entered here. P2 can also provide the reserve address here when the lot has a custody-reserve payout ([payouts](payouts.md)).

## Profit

Gross profit sats are the sats left for P2 profit sats and referral commission sats: the lot's net sats left after sale allocations, payout-batch fees, the custody-reserve payout fee, and the acquisition fee, including an acquisition fee taken from other inventory-wallet sats. They are zero when the whole acquisition fee is withheld from the lot and that fee covers the sats left. When the custody-reserve payout fee fits in the sats left and part of the acquisition fee is taken from other inventory-wallet sats, gross profit sats are the negative of that part. Sats left after sale allocations and payout-batch fees are 20,000. The custody-reserve payout fee is 1,000 and fits. The acquisition fee is 30,000. 19,000 is withheld from the lot and covers the sats left after that fee. 11,000 is taken from other inventory-wallet sats. Gross profit sats are −11,000. They are not 0. P2 profit sats are −11,000. Referral commission sats are 0. On a recovered lot, when the custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees, they are the negative of that excess and of any acquisition fee taken from other inventory-wallet sats. On a lot closed at a loss, nothing is left in the lot, and they are the negative of the sats the inventory wallet spends that are not that lot's net sats.

P2 profit sats are gross profit sats left after referral commission sats. On a lot closed at a loss they are that negative figure, and referral commission sats are 0. On a recovered lot whose custody-reserve payout fee exceeds the sats left, they are that negative figure, and referral commission sats are 0. When the custody-reserve payout fee fits and part of the acquisition fee is taken from other inventory-wallet sats, P2 profit sats are the negative of that part, and referral commission sats are 0.

## Lock

The lot locks from settlement pending once P2 has acknowledged every payout batch it owes and, when the lot has one, the custody-reserve payout. It cannot reopen. A settlement-pending lot with no custody-reserve payout locks when its last required payout batch is acknowledged.

At lock:

1. Custodial sats, send-later allocations, and the entered acquisition fee have moved to the custody reserve.
2. P2 profit sats and referral commission sats remain in the inventory wallet. BB does not verify that they stay unspent.
3. P2 profit sats are not a later inventory lot.
4. Referral commission sats are not paid by the lock; their later payout is in [referral](referral.md).

A recovered lot whose custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees still locks. The excess, and an acquisition fee taken from other inventory-wallet sats, are negative P2 profit sats. When that fee fits and part of the acquisition fee is taken from other inventory-wallet sats, that part is negative P2 profit sats and the lot still locks ([payouts](payouts.md), [ADR-0040](../adr/0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md)).

On the worked lot, sale allocations, the payout-batch fee, the custody-reserve payout fee, and the acquisition fee withheld from the lot leave gross profit sats of 153,666. Referral commission sats are 49,500, and P2 profit sats are 104,166 ([referral](referral.md)). They remain 104,166 when P2 records a later plugin-off lot with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`. That later lot has 1,066,666 net sats, custodial sats stay 320,000, and there is no broadcast. P2 profit sats are not a later inventory lot.

## Closed at a loss

A lot is closed at a loss when no saleable sats and no open sale remain, and recovered fiat is short of the purchase cost ([ADR-0009](../adr/0009-saleable-sats-exclude-sale-allocations.md)). While an open sale holds the last saleable sats, the lot stays open: cancellation or sale expiry returns those sats, and confirmation recovers that sale's fiat. The P1C open-sale case is specified in [sale](sale.md).

A loss-closed lot still asks for the acquisition fee, the payout acknowledgements it owes, and, when it has custodial sats, a send-later allocation, or an entered acquisition fee, the reserve address. Its owed allocations are paid in full from the inventory wallet. Sats spent beyond its net sats are negative P2 profit sats. Referral commission sats are 0. The lot does not lock ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)).

An external sale that takes the last saleable sats is specified in [external-sale](external-sale.md). An offered-lot case is specified in [offer](offer.md). The payouts are specified in [payouts](payouts.md).

## Sale expiry

An open sale expires 24 hours after it opens, when the P1 has not marked I've paid and P2 has not confirmed it and has not cancelled it ([ADR-0042](../adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md), [ADR-0054](../adr/0054-ive-paid-holds-the-open-sale-until-p2-responds.md)). The 24 hours are the time for the P1 to pay the fiat and mark I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. Before that mark, the P1 can cancel the sale. The release is the same as P2's cancellation. After that mark, the P1's cancel does not end the sale ([ADR-0055](../adr/0055-a-p1-can-cancel-before-ive-paid.md)). Recovered fiat stays as it was. A completed purchase does not expire.

On the worked lot, the open P1 sale is 46,480 fiat and 560,000 sats. A clock 24 hours after that sale opened, with no I've paid, expires it. Reserved fiat is 0. Saleable sats are 1,066,666. Recovered fiat is 0. The lot stays open. I've paid, then a clock 24 hours after that sale opened, leaves the sale open. Reserved fiat stays 46,480. Recovered fiat stays 0. It is not a completed purchase.

Both worked sales are open, the lot is closing, and the acquisition fee is 30,000 sats. A clock 24 hours after the P1 sale opened, and less than 24 hours after the P1C sale opened, expires the P1 sale. Reserved fiat is 33,520. Saleable sats are 746,666. The lot is open. The acquisition fee stays 30,000. The P1C sale stays open. A clock 24 hours after both opened expires both. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. The acquisition fee stays 30,000.

Confirming the P1 receipt of 46,480 before that clock makes a completed purchase. A clock 24 hours after the sale opened leaves recovered fiat 46,480. The purchase does not expire.

On the offered lot, both worked offers are accepted, the lot is closing, and the acquisition fee is 30,000 sats. Those sales are younger than 24 hours when the offer window ends, so the lot stays closing ([offer](offer.md)). A clock 24 hours after the P1 sale opened, and less than 24 hours after the P1C sale opened, expires the P1 sale. Reserved fiat is 33,520. Saleable sats are 666,666. The P1C allocation of 400,000 sats stays. The lot is open. The acquisition fee stays 30,000. The P1C sale stays open. A clock 24 hours after the P1C sale opened expires that sale. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. The acquisition fee stays 30,000.

A sale that opened at the time the lot was offered is due on the offer window's clock. The offer-expiry command does not release it. Given recovered fiat 33,520 from an external sale of 419,000 sats, and that P1 sale of 46,480 open from the offered time, the offer-expiry command leaves the lot closing. Reserved fiat stays 46,480. The sale-expiry command releases the sale once. Reserved fiat is 0. Recovered fiat stays 33,520. Saleable sats are 647,666. The lot is open. A later offer-expiry command leaves saleable sats at 647,666.

## Seams

### Command: enter the acquisition fee

P2 enters one lot's acquisition fee.

Entering the fee runs with Code item `acquisition-fee`. The case that starts from a returned custody-reserve payout runs with Code item `custody-reserve-payout`. The cases that start from a lot closed at a loss run with Code item `loss-close`, except the plugin-on case, which runs with the send-through-Electrum seam in Code item `electrum-send` ([roadmap](../roadmap.md)).

Given both worked sales open and the lot closing, when P2 enters 30,000 sats, the acquisition fee is 30,000 sats, no payout is returned, the lot stays closing, and net sats stay 1,066,666. Given the Electrum plugin is off and the worked lot's custody-reserve payout has been returned as 320,000 sats with no acquisition fee and not yet acknowledged, when P2 enters 30,000 sats, the fee does not record. That returned custody-reserve payout stays 320,000 sats. Given the Electrum plugin is on, the lot is closed at a loss by send-now allocations of 946,416 sats and 120,250 sats, the entire net sats, with no custodial sats, no send-later allocation, and no reserve address. That payout batch is acknowledged. When P2 enters 30,000 sats, the acquisition fee is 30,000 sats, the daemon is not told to send, and no manual payout is returned. The lot stays closed at a loss. Standing alone, the Electrum plugin is off and that same lot has no reserve address. When P2 enters 30,000 sats, the command returns no payout. The adapter was not called. The lot stays closed at a loss. Standing alone, the lot is closed at a loss after the P1C confirmation, with custodial sats 120,250, a send-later allocation of 946,416 sats, and no acquisition fee entered. Its custody-reserve payout of 1,066,666 sats has been returned and acknowledged. When P2 enters 30,000 sats, the fee does not record. The payout stays 1,066,666 sats. No further custody-reserve payout is returned. The lot stays closed at a loss. Standing alone, both worked sales are open, the lot is closing, and an acquisition fee of 30,000 sats is entered. When P2 enters 140,000 sats, the fee does not record. The acquisition fee stays 30,000.

### Command: cancel a sale

P2, or the P1 whose open sale it is, cancels one open sale.

This runs with Code item `cancel-sale` ([roadmap](../roadmap.md)).

Cancelling an open sale releases its reserved fiat and sale allocation. The P1 can cancel that P1's open sale before I've paid. After I've paid, the P1's cancel leaves the sale open. Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, cancelling the P1 sale leaves reserved fiat 33,520, recovered fiat 0, saleable sats 746,666, the lot open, the acquisition fee at 30,000, and net sats at 1,066,666. The offered case is in [offer](offer.md). Given the worked lot and the open P1 sale of 46,480, with no I've paid, the P1's cancel leaves reserved fiat 0, saleable sats 1,066,666, recovered fiat 0, and the lot open. There is no open sale. After I've paid, the P1's cancel leaves the sale open. Reserved fiat stays 46,480.

Given a send-later external sale of 946,416 sats for 59,151 fiat and an open P1C sale of 10,101, cancelling that sale leaves reserved fiat 0, saleable sats 120,250, recovered fiat 59,151, and the lot open rather than closed at a loss.

### Command: confirm fiat

P2 confirms fiat for one open sale.

Counting the gross fiat as recovered fiat, and the lot becoming settlement pending, run with Code item `confirm-fiat`. No payout for the self-custody receipt runs with Code item `self-custody-no-payout`. No payout and no destination for the custody-mode receipt run with Code item `custody-mode-no-payout`. The loss close with no payout at confirmation runs with Code item `loss-close` ([roadmap](../roadmap.md)).

Confirming a sale releases its reserved fiat and counts its gross fiat as recovered fiat. Custodial sats include a purchase only once P2 has confirmed the fiat, and only in custody mode. That sale allocation is not profit. A send-later allocation is not custodial sats. When recovered fiat reaches the purchase cost, the lot becomes settlement pending and is not locked by confirmation. A loss close has no payout at confirmation; its later payouts are in [payouts](payouts.md).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, confirming the P1 receipt of 46,480 returns no payout, does not call the adapter, and leaves recovered fiat 46,480, reserved fiat 33,520, saleable sats 186,666, and the lot closing. Confirming the P1C receipt of 33,520 then returns no payout and no destination, does not call the adapter, and leaves recovered fiat 80,000, reserved fiat 0, saleable sats 186,666, custodial sats 320,000, and the lot settlement pending. No payout acknowledgement is recorded by confirmation.

Given a send-later external sale of 946,416 sats for 59,151 fiat and an open P1C sale of 10,101, confirming that sale leaves recovered fiat 69,252, saleable sats 0, custodial sats 120,250, and the lot closed at a loss. No payout and no destination are returned at confirmation, and referral commission sats are 0.

### Command: acknowledge a payout

P2 acknowledges one payout broadcast.

The lock runs with Code item `lock-lot`. P2 profit sats staying in the inventory wallet run with Code item `p2-profit-at-lock`. Referral commission sats at lock run with Code item `referral-at-lock`, in [referral](referral.md). A loss-closed lot staying closed at a loss runs with Code item `loss-close` ([roadmap](../roadmap.md)).

A settlement-pending lot locks after every payout it owes is acknowledged. A loss-closed lot stays closed at a loss after the same acknowledgements. Given the worked lot locked with a payout-batch on-chain fee of 2,000 sats, a custody-reserve payout on-chain fee of 1,000 sats, and an acquisition fee of 30,000 sats withheld from the lot, gross profit sats are 153,666, referral commission sats are 49,500, and P2 profit sats are 104,166, and both remain in the inventory wallet. When P2 then records a later plugin-off lot with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, P2 profit sats on the locked lot stay 104,166, the later lot has 1,066,666 net sats, custodial sats stay 320,000, and there is no broadcast. The referral commission figures are the lock seam in [referral](referral.md).

### Command: sale expiry

The clock expires each open sale that is due at its time. It does not expire an offer.

This runs with Code item `expire-sale` ([roadmap](../roadmap.md)).

An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. The release matches a cancellation. A completed purchase does not expire.

Given the worked lot and the open P1 sale of 46,480, a clock 23 hours after that sale opened leaves it open. Reserved fiat stays 46,480. A clock 24 hours after it opened, with no I've paid, expires it. Reserved fiat is 0. Saleable sats are 1,066,666. Recovered fiat is 0. The lot stays open. It is not a completed purchase. I've paid, then a clock 24 hours after it opened, leaves the sale open. Reserved fiat stays 46,480. Recovered fiat stays 0. It is not a completed purchase.

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, a clock 24 hours after the P1 sale opened and less than 24 hours after the P1C sale opened expires the P1 sale. Reserved fiat is 33,520. Saleable sats are 746,666. The lot is open. The acquisition fee stays 30,000. The P1C sale stays open. A clock 24 hours after both opened expires both. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. The acquisition fee stays 30,000.

Given that P1 sale confirmed for 46,480 before the clock, a clock 24 hours after the sale opened leaves recovered fiat 46,480. The purchase does not expire.

Given both worked offers accepted, the lot closing, and an acquisition fee of 30,000 sats, a clock 24 hours after the P1 sale opened and less than 24 hours after the P1C sale opened expires the P1 sale. Reserved fiat is 33,520. Saleable sats are 666,666. The P1C allocation of 400,000 sats stays. The lot is open. The acquisition fee stays 30,000. The P1C sale stays open. A clock 24 hours after the P1C sale opened expires that sale. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. The acquisition fee stays 30,000. Given the P1 sale opens at the time the lot was offered, and an external sale of 419,000 sats for 33,520 fiat has recovered 33,520, the sale-expiry command at that clock releases that sale once. Reserved fiat is 0. Recovered fiat stays 33,520. Saleable sats are 647,666. The lot is open. Offer expiry does not release that allocation. Saleable sats stay 647,666.

### Command: append a lot event — recovered lot

Each lot event the case names is appended to one lot's lot ledger, one at a time, in order. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

Each case appends the lot events it names, in its order. Those lot events are the input under test, not givens another slice creates ([ADR-0060](../adr/0060-the-lot-ledger-seams-take-lot-events-as-input.md)).

Given the Electrum plugin is off and the worked lot recorded with a purchase cost of 80,000, an acquisition price of 7,500,000 per bitcoin, a base price of 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, not offered, replay gives an open lot with net sats of 1,066,666. Purchase cost left is 80,000. Saleable sats are 1,066,666. Reserved fiat is 0. The lot has no recovered fiat. A sale opened for the P1 is appended with custody mode self-custody, price 8,300,000 per bitcoin, fiat 46,480, and sale allocation 560,000 sats. Reserved fiat is 46,480 and saleable sats are 506,666. Purchase cost left is 33,520. The lot stays open. A sale opened for the P1C is appended with custody mode custody, price 10,475,000 per bitcoin, fiat 33,520, and sale allocation 320,000 sats. Reserved fiat is 80,000. Recovered fiat is 0. The lot is closing. The acquisition fee of 30,000 sats is appended. The lot stays closing, and net sats stay 1,066,666. A fiat confirmation of the P1 receipt of 46,480 is appended. Recovered fiat is 46,480, reserved fiat is 33,520, saleable sats are 186,666, and the lot stays closing. A fiat confirmation of the P1C receipt of 33,520 is appended. Recovered fiat is 80,000, reserved fiat is 0, saleable sats are 186,666, custodial sats are 320,000, and the lot is settlement pending.

The payout batch of the P1's 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is returned and appended. The reserve address `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` is appended. The acknowledgement of that payout batch with an on-chain fee of 2,000 sats is appended. The custody-reserve payout is 350,000 sats to that address. The 560,000 is not in it. That custody-reserve payout is returned and appended. The lot stays settlement pending. The acknowledgement of the custody-reserve payout of 350,000 sats with an on-chain fee of 1,000 sats is appended. The lot is locked. With the payout-batch on-chain fee of 2,000 sats, the custody-reserve payout on-chain fee of 1,000 sats, and the acquisition fee of 30,000 sats withheld from the lot, gross profit sats are 153,666.

Standing alone, with no acquisition fee appended, that payout batch acknowledged with an on-chain fee of 2,000 sats, and that custody-reserve payout returned and appended, the custody-reserve payout is 320,000 sats. The acquisition fee of 30,000 sats is then refused, and the payout stays 320,000 sats.

Given the Electrum plugin is on and the worked lot settlement pending, the payout batch of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is sent and appended with its signed transaction, txid `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`, and the on-chain fee of 2,000 sats the daemon reported. That batch's recorded transaction is `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa`. The lot stays settlement pending. Its acknowledgement with no on-chain fee is appended. The reserve address `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` is appended. The acquisition fee of 30,000 sats is already in the lot ledger, so the custody-reserve payout sent is 350,000 sats. That send is appended with its signed transaction, txid `cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc`, and the on-chain fee of 1,000 sats the daemon reported. The custody-reserve payout's recorded transaction is `cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc`. Its acknowledgement with no on-chain fee is appended. The lot is locked.

Standing alone, both worked sales opened and the acquisition fee of 30,000 sats are appended to the worked lot. A cancellation of the P1 sale is appended. Reserved fiat is 33,520, recovered fiat is 0, saleable sats are 746,666, and the lot is open. The acquisition fee stays 30,000, and net sats stay 1,066,666. Standing alone, with those same lot events and no cancellation, a sale expiry of the P1 sale is appended 24 hours after it opened and less than 24 hours after the P1C sale opened. Reserved fiat is 33,520. Saleable sats are 746,666. The lot is open.

Given a recovered lot with 20,000 sats left after sale allocations and payout-batch fees and an acquisition fee of 30,000 sats, the acknowledgement of its custody-reserve payout with an on-chain fee of 1,000 sats is appended. Gross profit sats are −11,000.

### Command: append a lot event — offered lot

Each lot event the case names is appended to one lot's lot ledger, one at a time, in order. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

The offered lot is the plugin-off lot in [inventory](inventory.md) recorded as offered. The P1's offer is fiat 46,480 and 560,000 sats at price 8,300,000 per bitcoin. The P1C's offer is fiat 33,520 and 400,000 sats at price 8,380,000 per bitcoin.

Given the offered lot, the P1's offer acceptance is appended. Reserved fiat is 46,480. The sale allocation is 560,000 sats. The lot stays offered. The P1C's offer acceptance is appended. Reserved fiat is 80,000. The lot is closing. The acquisition fee of 30,000 sats is appended. An offer expiry is appended 24 hours after the lot was offered and less than 24 hours after each sale opened. The lot stays closing. Reserved fiat stays 80,000. Recovered fiat stays 0. The acquisition fee stays 30,000. A sale expiry of the P1 sale is then appended 24 hours after it opened and less than 24 hours after the P1C sale opened. Reserved fiat is 33,520. Saleable sats are 666,666. The P1C allocation of 400,000 sats stays. The lot is open.

Standing alone, both offer acceptances and the acquisition fee of 30,000 sats are appended. A cancellation of the P1 sale is appended before the 24 hours end. Reserved fiat is 33,520, the lot is offered, and the acquisition fee stays 30,000. When the 24 hours end, an offer expiry is appended. Recovered fiat is 0, and the lot is open. Reserved fiat stays 33,520. Saleable sats are 666,666.

Standing alone, the P1's offer acceptance is appended, and then an offer expiry 24 hours after the lot was offered and less than 24 hours after that sale opened. The P1 sale stays open. Reserved fiat stays 46,480. The lot is open.

### Command: append a lot event — closed at a loss

Each lot event the case names is appended to one lot's lot ledger, one at a time, in order. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

Given the worked lot, a send-later external sale of 946,416 sats for 59,151 fiat is appended. Recovered fiat is 59,151. Saleable sats are 120,250. The lot stays open. A send-later external sale of 120,250 sats for 4,810 fiat is then appended. Recovered fiat is 63,961. Reserved fiat is 0. Saleable sats are 0. The lot is closed at a loss.

Standing alone, after that first send-later external sale, a sale opened for the P1C is appended with custody mode custody, price 8,400,000 per bitcoin, fiat 10,101, and sale allocation 120,250 sats. Reserved fiat is 10,101, saleable sats are 0, and the lot stays open. A fiat confirmation of that sale is appended. Recovered fiat is 69,252, saleable sats are 0, custodial sats are 120,250, and the lot is closed at a loss. The acquisition fee of 30,000 sats and the reserve address are appended. The custody-reserve payout is 1,096,666 sats. That payout is returned, and its acknowledgement with an on-chain fee of 1,000 sats is appended. Gross profit sats are −31,000. The lot stays closed at a loss.

Standing alone, a send-now external sale of 946,416 sats for 59,151 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq` is appended, and then a send-now external sale of 120,250 sats for 4,810 fiat to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. Recovered fiat is 63,961. Saleable sats are 0. The lot is closed at a loss. There are no custodial sats. When the acquisition fee of 30,000 sats is appended, the custody-reserve payout is 30,000 sats. Those send-now allocations are not in it.

### Command: append a lot event — refused

One lot event is appended after the lot events the case names, and the lot ledger accepts or refuses it.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

The lot ledger accepts or refuses one lot event against the lot's earlier lot events. A refused lot event is not appended, and the lot stays as it was.

Given the worked lot recorded, a second lot recorded is refused.

Given the worked lot, an external sale of 80,001 fiat is refused. An external sale of 1,066,667 sats is refused.

Given the worked lot locked, the P1's sale opened for 46,480 is refused. Reserved fiat stays 0. Recovered fiat stays 80,000. The lot stays locked.

Given the offered lot and an offer expiry 24 hours after the lot was offered, the P1's offer acceptance is refused. A second offer expiry is refused.

Given the worked lot and the P1's open sale of 46,480, a sale expiry 23 hours after that sale opened is refused. Reserved fiat stays 46,480. Once I've paid is appended, a sale expiry 24 hours after the sale opened is refused. Reserved fiat stays 46,480. Recovered fiat stays 0.

Standing alone, after a fiat confirmation of that sale for 46,480, a sale expiry 24 hours after the sale opened is refused. Recovered fiat stays 46,480.

Standing alone, after I've paid, a cancellation by the P1 is refused. Reserved fiat stays 46,480.

Given both worked sales open and the acquisition fee of 30,000 sats appended, an acquisition fee of 140,000 sats is refused. The acquisition fee stays 30,000.

Given the worked lot's custody-reserve payout returned as 320,000 sats with no acquisition fee and not yet acknowledged, the acquisition fee of 30,000 sats is refused. The payout stays 320,000 sats.

Given the Electrum plugin is on, the worked lot settlement pending, and no acquisition fee, its custody-reserve payout of 320,000 sats is sent. The acquisition fee of 30,000 sats is then refused. The payout stays 320,000 sats.

Given the worked lot with no acquisition fee, locked by the acknowledgement of its custody-reserve payout of 320,000 sats with an on-chain fee of 1,000 sats, the acquisition fee of 30,000 sats is refused.

Given the lot closed at a loss by send-now external sales of 946,416 sats and 120,250 sats, with no acquisition fee, the reserve address `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` is refused.

Given the worked lot settlement pending, the reserve address `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` appended, and its payout batch of 560,000 sats not yet acknowledged, a custody-reserve payout is refused.

Given the reserve address `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` appended, a second reserve address is refused.

Given the worked lot's custody-reserve payout returned as 320,000 sats with no acquisition fee and not yet acknowledged, a second custody-reserve payout is refused.

Given the worked lot's returned custody-reserve payout of 350,000 sats acknowledged with an on-chain fee of 1,000 sats, a second custody-reserve payout is refused.

Given the Electrum plugin is on and the custody-reserve payout of 350,000 sats to `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` has been sent, a second custody-reserve payout sent is refused.

Given an open lot with a returned payout batch for a completed self-custody purchase of 50,000 sats, its acknowledgement with no on-chain fee is refused. That batch stays unacknowledged. No fee is recorded. The lot stays open.

Given an open lot whose payout batch for a completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` was sent with a recorded on-chain fee of 2,000 sats, its acknowledgement with an on-chain fee of 9,999 sats is refused. The recorded fee stays 2,000 sats. The lot stays open.

Given an open lot whose completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` is in a returned payout batch, a second payout batch with those sats is refused.

Given the worked lot locked, a second acknowledgement of its payout batch of 560,000 sats with an on-chain fee of 2,000 sats is refused. Gross profit sats stay 153,666.

### Command: append a lot event — database file

Lot events are appended to a lot ledger in a database file BB created. The case then acts on that file at the persistence boundary: a statement runs on it, an append stops before it completes, or BB opens it again.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

BB keeps each lot ledger in the SQLite file. BB refuses there what the lot ledger refuses, in the same write.

Given the worked lot and the P1's open sale of 46,480 appended to a new database file BB created, a statement run on that file that changes that sale's fiat is refused. A statement that removes that lot event is refused. Replay still gives reserved fiat 46,480 and saleable sats 506,666.

With that sale open, an external sale of 50,000 sats for 50,000 fiat is refused. The lot ledger still holds only the lot recorded and that sale opened. Recovered fiat stays 0. Reserved fiat stays 46,480.

Standing alone, after the worked lot and the P1's open sale of 46,480 are appended, an append of the P1C's sale opened stops before it completes. After the file is opened again, replay gives reserved fiat 46,480 and saleable sats 506,666.

Given the worked lot, both worked sales, the acquisition fee of 30,000 sats, and both fiat confirmations appended to a new database file, the file is closed and opened again. Replay gives recovered fiat 80,000, reserved fiat 0, saleable sats 186,666, custodial sats 320,000, and the lot settlement pending.
