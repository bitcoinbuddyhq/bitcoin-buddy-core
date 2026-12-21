# Inventory lot lifecycle

This file owns an inventory lot's lot ledger, states, lifecycle transitions, and accounting. Recording the lot is in [inventory](inventory.md). Sale, offer, and external-sale inputs stay in their capability files; this file owns the lot state those inputs change. Payout contents and fees are in [payouts](payouts.md); this file owns the lot state after those payouts are acknowledged. Referral allocation is in [referral](referral.md).

## Lot ledger

Each inventory lot has one lot ledger. It holds the lot's lot events in append order, in the one SQLite file ([ADR-0003](../adr/0003-phone-stack.md), [ADR-0059](../adr/0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)). BB stores no state and no figure for the lot. Replay of the lot events gives the lot's state and these figures: net sats, saleable sats, purchase cost left, recovered fiat, reserved fiat, the cap left on each fiat account, the free payment slots, custodial sats, the acquisition fee, the sats the custody-reserve payout moves, and gross profit sats ([Profit](#profit)). The sats the custody-reserve payout moves leave out its on-chain fee ([payouts](payouts.md)).

A lot event is one of these:

- The lot recorded ([inventory](inventory.md)). It lists the lot's fiat accounts, with each account cap or payment slot ([fiat account](fiat-account.md)).
- The lot restored, from Code item `restore` ([backup](backup.md#restore)). It makes the lot a restored lot and changes no state and no figure. The lot ledger accepts it in every state.
- A sale opened, by a sale a P1 opens ([sale](sale.md)) or by an offer acceptance ([offer](offer.md)). It names the P1 by BB's own id ([ADR-0074](../adr/0074-name-a-p1-in-a-lot-event-by-fss-own-id.md)), and keeps the sale's fiat, sats, price, fiat account, and the P1's custody mode from when it opens, with the purchase's destination in self-custody.
- I've paid for one sale.
- A cancellation of one sale, by P2 or by the P1.
- A sale expiry of one sale.
- A fiat confirmation of one sale.
- An external sale, send now with its recipient address or send later, on one fiat account ([external sale](external-sale.md)).
- An offer expiry.
- The acquisition fee entered.
- The reserve address given ([payouts](payouts.md)). A later one replaces it ([ADR-0082](../adr/0082-replace-a-reserve-address-until-its-payout-is-made.md)).
- A payout batch returned, with the Electrum plugin off or for a restored lot, or sent, with it on ([payouts](payouts.md#restored-lot)). A sent payout batch carries the signed payout transaction, its txid, and the on-chain fee the daemon reported. It is appended before that transaction is broadcast ([electrum plugin](electrum-plugin.md)).
- A custody-reserve payout returned or sent the same way. It carries no amount of its own. Its amount is the replay figure, and a sent one's transaction pays that figure. It stays fixed once the payout is returned or sent, because that happens only once the lot is settlement pending or closed at a loss, where no sale, external sale, or fiat confirmation can follow, and the lot ledger then refuses an acquisition fee.
- A payout acknowledgement, with the on-chain fee P2 entered when the payout was returned.

Each lot event carries the time it was appended. Sending an offer is not a lot event.

Replay reads no clock, spot, or Electrum daemon. An offer expiry or a sale expiry changes the lot only once its lot event is appended. A time check compares the times the lot events carry.

The lot ledger keeps these guarantees after every lot event it accepts or refuses:

1. An appended lot event is never changed or removed. In a database file BB created, a statement that tries to change or remove one is refused. A statement that drops that guard is outside this guarantee ([ADR-0059](../adr/0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)).
2. The same lot events replay to the same state and figures. Opening the database file again changes none of the lot's lot events, state, or figures. Replay of the lot events up to any one of them gives the state and figures BB showed at that point.
3. Order is append order, not a clock reading. It is one order over the lot events of every lot, because the [referral payout](../future.md#5-referral-payout) reads which of two lots' fiat confirmations came after the other.
4. An append is checked against every earlier lot event of that lot in the same write. A refused append, and an append that does not complete, leave the lot ledger, the state, and the figures unchanged.
5. The lot's sale allocations together are never more than its net sats.
6. Recovered fiat plus reserved fiat is never more than the purchase cost.
7. Each sale allocation is in at most one payout batch ([payouts](payouts.md)).
8. Recovered fiat plus reserved fiat on a fiat account is never more than its account cap, or than its payment slot's fiat ([fiat account](fiat-account.md)).

The lot ledger refuses a lot event the lot's own lot events do not accept, under these rules. A link names the file that states the rule. A rule with no link is stated here:

- a lot event before the lot is recorded
- a second lot recorded
- fiat above the purchase cost left, sats above the saleable sats, 0 sats, a sale of 0 fiat, a send-now external sale below the fewest sats it takes, or an external sale whose price is above the most fiat BB holds ([sale](sale.md), [offer](offer.md), [external sale](external-sale.md))
- a sale or an external sale on no fiat account of the lot, fiat above its fiat account's cap left, or on a slot lot, fiat other than that of a free payment slot, aside from less on an external sale that takes the last saleable sats while no open sale remains ([fiat account](fiat-account.md))
- a sale a P1 opens on a lot that is not open, an offer acceptance on a lot that is not offered or once its offer expiry is due ([offer](offer.md)), or an external sale on a lot that is neither open nor offered ([external sale](external-sale.md))
- a lot event naming a sale that is not open, or an acknowledgement naming no payout of the lot
- a sale expiry before it is due or after I've paid, or a P1's cancellation after I've paid ([Sale expiry](#sale-expiry))
- an offer expiry before it is due, or a second offer expiry
- an acquisition fee of 0 sats, one outside closing, settlement pending, and closed at a loss, a second one, or one after the custody-reserve payout is returned or sent ([Acquisition fee](#acquisition-fee))
- a reserve address or a custody-reserve payout the payout rules do not allow ([payouts](payouts.md))
- a reserve address after the custody-reserve payout is returned or sent, or a second custody-reserve payout
- an acknowledgement of a returned payout with no on-chain fee, or of a sent payout with one ([payouts](payouts.md))
- a second acknowledgement of one payout
- a payout batch with no sale allocation, with one that no payout batch pays, or with one already in a payout batch ([payouts](payouts.md))

Each address a lot event carries is a mainnet address ([GLOSSARY](../GLOSSARY.md)), because the lot ledger takes no other ([ADR-0081](../adr/0081-check-a-mainnet-address-in-the-domain-crate.md)).

Rules that need another lot, a P1's record, spot, or the default minimum buy are not the lot ledger's. Their Code items check them before the append. They are pricing, including a price at least the base price and the division before the floor ([sale](sale.md)), the default minimum buy ([minimum buy](minimum-buy.md)), the maximum buy, one open sale per P1, an offer that was dropped ([offer](offer.md)), and the oldest open lot.

P2 profit sats and referral commission sats are not replay figures. They need the referring P1's record at lock, so they stay with Code items `lock-lot` and `referral-at-lock` ([roadmap](../roadmap.md), [referral](referral.md)).

## States

An inventory lot is offered, open, closing, settlement pending, locked, or closed at a loss.

An offered lot is on offer for 24 hours and is not open. It stays offered for those 24 hours. A cancellation in that time leaves it offered, because an offer still out would otherwise have no offered lot to accept on. It becomes closing when recovered fiat plus reserved fiat equals the purchase cost, including before the 24 hours end, so that P2 can enter the acquisition fee before the fiat is confirmed and no further acceptance opens a sale. It becomes settlement pending when recovered fiat equals the purchase cost, including before the 24 hours end, because staying offered and then becoming open would let a recovered lot take new sales. Offer expiry is 24 hours after the lot was offered. It does not release an open sale. At that clock, a closing lot stays closing when its open sales have not reached their own 24 hours. A sale that opened when the lot was offered is due at that same clock when the P1 has not marked I've paid. The offer-expiry command does not release it. The sale-expiry command releases that unmarked sale once. A sale the P1 has marked I've paid stays open. The lot stays closing when recovered fiat plus reserved fiat still equals the purchase cost. The lot is open when that sum is short of the purchase cost, including while another open sale is younger than 24 hours. A settlement-pending lot stays settlement pending. A lot closed at a loss stays closed at a loss. A locked lot stays locked. An acceptance after offer expiry does not open a sale. The worked cases are in [offer](offer.md).

An open lot accepts sales and external sales. A closing lot accepts neither when recovered fiat plus reserved fiat equals the purchase cost. A settlement-pending lot has recovered its purchase cost but still owes one or more payout acknowledgements. A locked lot has all required payouts acknowledged and cannot reopen.

A lot closes at a loss when no saleable sats and no open sale remain before the purchase cost is recovered. It is not settlement pending or locked and cannot reopen. An offered lot closed at a loss is no longer offered.

## Closing

The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new sales. An offer acceptance and an external sale are not part of this.

## Acquisition fee

P2 enters the acquisition fee, one total in sats, while the lot is closing, settlement pending, or closed at a loss. P2 enters it once, and only until the custody-reserve payout is returned or sent, so that the amount BB shows P2 is the amount BB records. With the plugin off, P2 broadcasts a returned payout before acknowledging it, and BB cannot tell whether that broadcast has happened. An entry of 0 does not record, because P2 skips a fee that was not paid. So an entered acquisition fee always has sats for the custody-reserve payout to move. Any other entry is refused for how often or when it is made, not for its size. A second entry does not record, and the fee entered first stays. Net sats do not change. Up to that total is withheld from the sats left in the lot after the lot's sale allocations, payout-batch fees, and custody-reserve payout fee. When nothing is left, none of the total is withheld from the lot. The entered fee moves with that lot's custodial sats and send-later allocations to the custody reserve. The part not withheld from the lot still moves, from other inventory-wallet sats, including when some of the fee is withheld and when none of it is. With the plugin off, an entry before that payout is returned is in it. The entry records the fee and does not send the custody-reserve payout. The fee stays recorded. With the plugin on, BB tells the daemon to send that payout when it becomes due. With the plugin off, the manual payout is returned when it becomes due. An entry after that send does not record. With the plugin off, an entry after that custody-reserve payout is returned does not record. Referral commission sats come from the gross profit sats that remain, after the fee, because they are a share of P2's margin and the referring P1 did not pay the fee. The fee moves in the custody-reserve payout, so that it pays no on-chain fee of its own. The entry in settlement pending is also possible when an external sale recovers the purchase cost directly, because that lot was never closing, and the fee needs a state to be entered in on every path to lock. A lot does not wait in closing for the fee, because P2 may skip it.

When the lot has no sats left, the entered fee comes from other sats in the inventory wallet, is in the custody-reserve payout, and is negative gross profit sats on a loss close and on a recovered lot. An acquisition fee already entered stays if a cancellation or a sale expiry returns the lot to offered or to open.

## Cancellation

Cancelling an open sale releases that sale's reserved fiat and sale allocation. When recovered fiat plus reserved fiat then falls short of the purchase cost, the lot is open, except during an offered lot's first 24 hours, when that cancellation leaves the lot offered. An acquisition fee already entered stays. The offered case is in [offer](offer.md). Sale expiry releases the same fiat and the same allocation.

## Fiat confirmation

P2 confirms fiat for a sale. That gross fiat becomes recovered fiat, and that sale's reserved fiat is released. The sale becomes a completed purchase and its sale allocation stays. Custodial sats include a purchase only once P2 has confirmed the fiat, and only in custody mode. That sale allocation is not profit. A send-later allocation is not custodial sats. A self-custody confirmation returns no payout; the completed purchase joins a later payout batch. A custody-mode confirmation returns no payout and no destination. With the Electrum plugin off, confirmation does not call the adapter. The later payout behavior is in [payouts](payouts.md).

When recovered fiat equals the purchase cost, the lot becomes settlement pending. It is not locked, and every payout it still owes remains unacknowledged. The offered case is in [offer](offer.md).

## Settlement pending

A lot can reach settlement pending from closing after sale confirmations, or directly from an external sale or an offered lot whose recovered fiat reaches the purchase cost. It stays settlement pending until every payout it owes is acknowledged. It does not lock when the fiat is confirmed, because those payouts are still unacknowledged.

The acquisition fee can be entered here. P2 can also provide the reserve address here when the lot has a custody-reserve payout ([payouts](payouts.md)).

## Profit

Gross profit sats are the sats left for P2 profit sats and referral commission sats: the lot's net sats left after sale allocations, payout-batch fees, the custody-reserve payout fee, and the acquisition fee, including an acquisition fee taken from other inventory-wallet sats. They are zero when the whole acquisition fee is withheld from the lot and that fee covers the sats left. When the custody-reserve payout fee fits in the sats left and part of the acquisition fee is taken from other inventory-wallet sats, gross profit sats are the negative of that part, not zero: the part withheld from the lot covers only what the lot had left. On a recovered lot, when the custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees, they are the negative of that excess and of any acquisition fee taken from other inventory-wallet sats. On a lot closed at a loss, nothing is left in the lot, and they are the negative of the sats the inventory wallet spends that are not that lot's net sats.

P2 profit sats are gross profit sats left after referral commission sats. On a lot closed at a loss they are that negative figure, and referral commission sats are 0. On a recovered lot whose custody-reserve payout fee exceeds the sats left, they are that negative figure, and referral commission sats are 0. When the custody-reserve payout fee fits and part of the acquisition fee is taken from other inventory-wallet sats, P2 profit sats are the negative of that part, and referral commission sats are 0.

## Lock

The lot locks from settlement pending once P2 has acknowledged every payout batch it owes and, when the lot has one, the custody-reserve payout. It cannot reopen. A settlement-pending lot with no custody-reserve payout locks when its last required payout batch is acknowledged.

At lock:

1. Custodial sats, send-later allocations, and the entered acquisition fee have moved to the custody reserve.
2. P2 profit sats and referral commission sats remain in the inventory wallet. BB does not verify that they stay unspent.
3. P2 profit sats are not a later inventory lot.
4. Referral commission sats are not paid by the lock; their later payout is in [future](../future.md#5-referral-payout).

A recovered lot whose custody-reserve payout fee exceeds the sats left after sale allocations and payout-batch fees still locks. The excess, and an acquisition fee taken from other inventory-wallet sats, are negative P2 profit sats. When that fee fits and part of the acquisition fee is taken from other inventory-wallet sats, that part is negative P2 profit sats and the lot still locks ([payouts](payouts.md)).

## Closed at a loss

A lot is closed at a loss when no saleable sats and no open sale remain, and recovered fiat is short of the purchase cost. Saleable sats leave out every sale allocation, including an open sale's, because a second sale could otherwise take the same sats. While an open sale holds the last saleable sats, the lot stays open: cancellation or sale expiry returns those sats, and confirmation recovers that sale's fiat. The P1C open-sale case is specified in [sale](sale.md).

A loss-closed lot still asks for the acquisition fee, the payout acknowledgements it owes, and, when it has custodial sats, a send-later allocation, or an entered acquisition fee, the reserve address. Its owed allocations are paid in full from the inventory wallet. Sats spent beyond its net sats are negative P2 profit sats. Referral commission sats are 0. The lot does not lock, because its purchase cost is still short.

An external sale that takes the last saleable sats is specified in [external-sale](external-sale.md). An offered-lot case is specified in [offer](offer.md). The payouts are specified in [payouts](payouts.md).

## Sale expiry

An open sale expires 24 hours after it opens, when the P1 has not marked I've paid and P2 has not confirmed it and has not cancelled it. Without that expiry, an unmarked sale would keep its reserved fiat until P2 acted, and could hold a closing lot with no end. The 24 hours are the time for the P1 to pay the fiat and mark I've paid. After that mark, the sale stays open until P2 confirms it or cancels it, so that its reservation is still there when P2 responds. Before that mark, the P1 can cancel the sale, rather than wait for P2 or for the 24 hours to end. The release is the same as P2's cancellation. After that mark, the P1's cancel does not end the sale, because P2 would have no open sale to confirm the marked payment on. Recovered fiat stays as it was. A completed purchase does not expire. BB answers the messages that waited at Signal before the clock driver sends the sale-expiry command ([clock](clock.md)). BB tells the P1 and P2 ([menu](menu.md)).

Each open sale expires on its own clock, so a sale younger than 24 hours stays open when an older one expires. A sale that opened when the lot was offered is due at the offer window's clock. The offer-expiry command does not release it, the sale-expiry command releases it once, and a later offer-expiry command leaves the lot as that release left it.

## Seams

Each block's cases are data, under its heading in [the lot cases](cases/lot.toml), on [the worked lot](cases/worked-lot.toml). The slice that builds a case runs it ([tests](../../tests/README.md)).

### Command: enter the acquisition fee

P2 enters one lot's acquisition fee.

Entering the fee runs with Code item `acquisition-fee`. The case that starts from a returned custody-reserve payout runs with Code item `custody-reserve-payout`. The cases that start from a lot closed at a loss run with Code item `loss-close`, except the plugin-on case, which runs with the send-through-Electrum seam in Code item `electrum-send` ([roadmap](../roadmap.md)).

Entering the fee records it, returns no payout, and leaves the lot's state and net sats as they were. An entry of 0 does not record. A second entry does not record, and the fee entered first stays. An entry after the custody-reserve payout is returned does not record, that payout stays as it was returned, and on a lot closed at a loss no further custody-reserve payout is returned. On a lot closed at a loss with no custodial sats, no send-later allocation, and no reserve address, the entry records and returns no payout. With the plugin off it does not call the adapter, and with the plugin on the daemon is not told to send. The lot stays closed at a loss.

### Command: cancel a sale

P2, or the P1 whose open sale it is, cancels one open sale.

This runs with Code item `cancel-sale` ([roadmap](../roadmap.md)).

Cancelling an open sale releases its reserved fiat and sale allocation. An acquisition fee already entered stays, and net sats do not change. The P1 can cancel that P1's open sale before I've paid. After I've paid, the P1's cancel leaves the sale open. Cancelling a sale that holds the last saleable sats leaves the lot open, not closed at a loss. The offered case is in [offer](offer.md).

### Command: confirm fiat

P2 confirms fiat for one open sale.

This runs with Code item `confirm-fiat`. The loss close with no payout at confirmation runs with Code item `loss-close` ([roadmap](../roadmap.md)).

Confirming a sale releases its reserved fiat and counts its gross fiat as recovered fiat. Custodial sats include a purchase only once P2 has confirmed the fiat, and only in custody mode. That sale allocation is not profit. A send-later allocation is not custodial sats. When recovered fiat reaches the purchase cost, the lot becomes settlement pending and is not locked by confirmation. A loss close has no payout at confirmation; its later payouts are in [payouts](payouts.md).

Confirmation records no payout acknowledgement. On a loss close, referral commission sats are 0.

### Command: acknowledge a payout

P2 acknowledges one payout broadcast.

The lock, and P2 profit sats staying in the inventory wallet, run with Code item `lock-lot`. Referral commission sats at lock, and P2 profit sats on a lot whose referral commission sats are above 0, run with Code item `referral-at-lock`, in [referral](referral.md). A loss-closed lot staying closed at a loss runs with Code item `loss-close` ([roadmap](../roadmap.md)).

A settlement-pending lot locks after every payout it owes is acknowledged. A loss-closed lot stays closed at a loss after the same acknowledgements. At lock, P2 profit sats and referral commission sats remain in the inventory wallet. A later lot P2 records leaves them, and the locked lot's custodial sats, as they were, and nothing is broadcast. The referral commission figures are the lock seam in [referral](referral.md).

### Command: sale expiry

The clock expires each open sale that is due at its time. It does not expire an offer.

This runs with Code item `expire-sale` ([roadmap](../roadmap.md)).

An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. The release matches a cancellation. A completed purchase does not expire.

### Command: append a lot event — recovered lot

Each lot event the case names is appended to one lot's lot ledger, one at a time, in order. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

Each case appends the lot events it names, in its order. Those lot events are the input under test, not givens another slice creates ([ADR-0060](../adr/0060-the-lot-ledger-seams-take-lot-events-as-input.md)).

### Command: append a lot event — offered lot

Each lot event the case names is appended to one lot's lot ledger, one at a time, in order. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

The offered lot is the plugin-off lot in [inventory](inventory.md) recorded as offered.

### Command: append a lot event — closed at a loss

Each lot event the case names is appended to one lot's lot ledger, one at a time, in order. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

### Command: append a lot event — refused

One lot event is appended after the lot events the case names, and the lot ledger accepts or refuses it.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)), except the send-now external sale below the fewest sats it takes and the external sale whose price is above the most fiat BB holds, which run with Code item `external-sale`, and the acquisition fee of 0 sats, which runs with Code item `acquisition-fee`.

The lot ledger accepts or refuses one lot event against the lot's earlier lot events. A refused lot event is not appended, and the lot stays as it was.

### Command: append a lot event — database file

Lot events are appended to a lot ledger in a database file BB created. The case then acts on that file at the persistence boundary: a statement runs on it, an append stops before it completes, or BB opens it again. One case starts from a file that already holds lot events.

This runs with Code item `lot-ledger` ([roadmap](../roadmap.md)).

BB keeps each lot ledger in the SQLite file. BB refuses there what the lot ledger refuses, in the same write. BB reads a stored lot event as it was stored ([ADR-0073](../adr/0073-keep-each-lot-event-as-one-json-row.md)). BB names one it cannot read by its lot and place, and shows none of its fields, because P2 may share that error.

### Command: append a lot event — any sequence

A random sequence of lot events is appended to one lot's lot ledger, one at a time, in order. Other lots are recorded, and BB opens the database file again, at random points in it. Read queries give the lot's state and figures.

This runs with Code item `lot-ledger`. The lot restored joins the sequences with Code item `restore` ([roadmap](../roadmap.md)). The lot ledger accepts each one once the lot is recorded. It changes no state and no figure, and the lot is a restored lot from then on and not before.

After each lot event, accepted or refused, guarantees 3, 4, 5, 6, 7, and 8 of the [lot ledger](#lot-ledger) hold, guarantee 8 from Code item `split-lot`, with slot lots from `slot-lot`. Each time BB opens the database file again, guarantee 2 holds. Opening it after every lot event would hide an append that never committed, so a sequence has several lot events between two openings.

### Command: any sequence of commands

P1, P2, and the clock send a random sequence of the commands below, and BB stops and starts again on the same database file at random points in it. Read queries give each lot's state and figures.

Each command joins the sequences with its Code item ([roadmap](../roadmap.md)): recording an inventory lot with `record-lot`, opening a sale with `reserve-fiat`, I've paid with `mark-paid`, recording an external sale with `external-sale`, accepting an offer with `accept-offer`, entering the acquisition fee with `acquisition-fee`, cancelling a sale with `cancel-sale`, confirming fiat with `confirm-fiat`, Pay now, a payout batch falling due, and the retry of due payouts with `payout-batch`, acknowledging a payout with `acknowledge-payout`, giving the reserve address with `custody-reserve-payout`, the plugin-on payouts with `electrum-send`, offer expiry with `expire-offer`, and sale expiry with `expire-sale`.

After each command, recorded or not, guarantees 4, 5, 6, 7, and 8 of the [lot ledger](#lot-ledger) hold for each lot. After each start, guarantees 1, 5, 6, 7, and 8 hold for each lot. For guarantee 1, the lot events from before the stop come first, unchanged and in the same order. A start can append more ([clock](clock.md)). Guarantees 5 and 6 are checked from Code item `reserve-fiat`, guarantee 7 from `payout-batch`, and guarantee 8 from `split-lot`, with slot lots from `slot-lot`.
