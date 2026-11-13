# Inventory lot lifecycle

This file owns an inventory lot's states, lifecycle transitions, and accounting. Recording the lot is in [inventory](inventory.md). Sale, offer, and external-sale inputs stay in their capability files; this file owns the lot state those inputs change. Payout contents and fees are in [payouts](payouts.md); this file owns the lot state after those payouts are acknowledged. Referral allocation is in [referral](referral.md).

## States

An inventory lot is offered, open, closing, settlement pending, locked, or closed at a loss.

An offered lot is on offer for 24 hours and is not open. It stays offered for those 24 hours. A cancellation in that time leaves it offered ([ADR-0043](../adr/0043-an-offered-lot-stays-offered-for-24-hours.md)). It becomes closing when recovered fiat plus reserved fiat equals the purchase cost, and settlement pending when recovered fiat equals the purchase cost. Offer expiry is 24 hours after the lot was offered ([ADR-0042](../adr/0042-an-offer-and-an-open-sale-expire-after-24-hours.md)). It does not release an open sale. At that clock, a closing lot stays closing when its open sales have not reached their own 24 hours. A sale that opened when the lot was offered is due at that same clock when the P1 has not marked I've paid. `expire_offers` does not release it. `expire_sale` releases that unmarked sale once. A sale the P1 has marked I've paid stays open. The lot stays closing when recovered fiat plus reserved fiat still equals the purchase cost. The lot is open when that sum is short of the purchase cost, including while another open sale is younger than 24 hours. A settlement-pending lot stays settlement pending. A lot closed at a loss stays closed at a loss. A locked lot stays locked. An acceptance after offer expiry does not open a sale. The worked cases are in [offer](offer.md).

An open lot accepts sales and external sales. A closing lot accepts neither when recovered fiat plus reserved fiat equals the purchase cost. A settlement-pending lot has recovered its purchase cost but still owes one or more payout acknowledgements. A locked lot has all required payouts acknowledged and cannot reopen.

A lot closes at a loss when no saleable sats and no open sale remain before the purchase cost is recovered. It is not settlement pending or locked and cannot reopen. An offered lot closed at a loss is no longer offered ([ADR-0036](../adr/0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)).

## Closing

The lot becomes closing when recovered fiat plus reserved fiat equals the purchase cost. It accepts no new sales. An offer acceptance and an external sale are not part of this.

Given the open P1 sale of 46,480 in the worked lot, the P1C names 33,520. Reserved fiat is 80,000, recovered fiat is 0, and the lot is closing. A further sale does not open.

Given a send-later external sale of 419,000 sats for 33,520 fiat, recovered fiat is 33,520, saleable sats are 647,666, and the lot is open. The P1 sale of 46,480 brings reserved fiat to 46,480. Recovered fiat stays 33,520. The lot is closing. A further sale does not open.

## Acquisition fee

P2 enters the acquisition fee, one total in sats, while the lot is closing, settlement pending, or closed at a loss. Net sats do not change. Up to that total is withheld from the sats left in the lot after the lot's sale allocations, payout-batch fees, and custody-reserve payout fee. When nothing is left, none of the total is withheld from the lot. The entered fee moves with that lot's custodial sats and send-later allocations to the custody reserve. The part not withheld from the lot still moves, from other inventory-wallet sats, including when some of the fee is withheld and when none of it is. With the plugin off, an entry before that payout is acknowledged is in the same returned payout. The entry records the fee and does not send the custody-reserve payout. The fee stays recorded. With the plugin on, `send_payout` sends that payout when it becomes due. With the plugin off, the manual payout is returned when it becomes due. An entry after that send does not record. With the plugin off, an entry after that custody-reserve payout is acknowledged does not record. Referral commission sats come from the gross profit sats that remain. The entry in settlement pending is also possible when an external sale recovers the purchase cost directly ([ADR-0027](../adr/0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md)).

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

A sale that opened at the time the lot was offered is due on the offer window's clock. `expire_offers` does not release it. Given recovered fiat 33,520 from an external sale of 419,000 sats, and that P1 sale of 46,480 open from the offered time, `expire_offers` leaves the lot closing. Reserved fiat stays 46,480. `expire_sale` releases the sale once. Reserved fiat is 0. Recovered fiat stays 33,520. Saleable sats are 647,666. The lot is open. A later `expire_offers` leaves saleable sats at 647,666.

## Seams

### `enter_acquisition_fee`

`bitcoin_buddy::application::inventory::enter_acquisition_fee`

Entering the fee runs with Code item `acquisition-fee`. The case that starts from a returned custody-reserve payout runs with Code item `custody-reserve-payout`. The cases that start from a lot closed at a loss run with Code item `loss-close`, except the plugin-on case, which runs with `send_payout` in Code item `electrum-send` ([roadmap](../roadmap.md)).

Given both worked sales open and the lot closing, when P2 enters 30,000 sats, the acquisition fee is 30,000 sats, no payout is returned, the lot stays closing, and net sats stay 1,066,666. Given the Electrum plugin is off and the worked lot's custody-reserve payout has been returned as 320,000 sats with no acquisition fee and not yet acknowledged, when P2 enters 30,000 sats, the acquisition fee is 30,000 sats and that returned custody-reserve payout is 350,000 sats. Given the Electrum plugin is on, the lot is closed at a loss by send-now allocations of 946,416 sats and 120,250 sats, the entire net sats, with no custodial sats, no send-later allocation, and no reserve address. That payout batch is acknowledged. When P2 enters 30,000 sats, the acquisition fee is 30,000 sats, the daemon is not told to send, and no manual payout is returned. The lot stays closed at a loss. Standing alone, the Electrum plugin is off and that same lot has no reserve address. When P2 enters 30,000 sats, the call returns no payout. The adapter was not called. The lot stays closed at a loss. Standing alone, the lot is closed at a loss after the P1C confirmation, with custodial sats 120,250, a send-later allocation of 946,416 sats, and no acquisition fee entered. Its custody-reserve payout of 1,066,666 sats has been returned and acknowledged. When P2 enters 30,000 sats, the fee does not record. The payout stays 1,066,666 sats. No further custody-reserve payout is returned. The lot stays closed at a loss.

### `cancel_sale`

`bitcoin_buddy::application::sale::cancel_sale`

This runs with Code item `cancel-sale` ([roadmap](../roadmap.md)).

Cancelling an open sale releases its reserved fiat and sale allocation. The P1 can cancel that P1's open sale before I've paid. After I've paid, the P1's cancel leaves the sale open. Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, cancelling the P1 sale leaves reserved fiat 33,520, recovered fiat 0, saleable sats 746,666, the lot open, the acquisition fee at 30,000, and net sats at 1,066,666. The offered case is in [offer](offer.md). Given the worked lot and the open P1 sale of 46,480, with no I've paid, the P1's cancel leaves reserved fiat 0, saleable sats 1,066,666, recovered fiat 0, and the lot open. There is no open sale. After I've paid, the P1's cancel leaves the sale open. Reserved fiat stays 46,480.

Given a send-later external sale of 946,416 sats for 59,151 fiat and an open P1C sale of 10,101, cancelling that sale leaves reserved fiat 0, saleable sats 120,250, recovered fiat 59,151, and the lot open rather than closed at a loss.

### `confirm_fiat`

`bitcoin_buddy::application::payouts::confirm_fiat`

Counting the gross fiat as recovered fiat, and the lot becoming settlement pending, run with Code item `confirm-fiat`. No payout for the self-custody receipt runs with Code item `self-custody-no-payout`. No payout and no destination for the custody-mode receipt run with Code item `custody-mode-no-payout`. The loss close with no payout at confirmation runs with Code item `loss-close` ([roadmap](../roadmap.md)).

Confirming a sale releases its reserved fiat and counts its gross fiat as recovered fiat. Custodial sats include a purchase only once P2 has confirmed the fiat, and only in custody mode. That sale allocation is not profit. A send-later allocation is not custodial sats. When recovered fiat reaches the purchase cost, the lot becomes settlement pending and is not locked by confirmation. A loss close has no payout at confirmation; its later payouts are in [payouts](payouts.md).

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, confirming the P1 receipt of 46,480 returns no payout, does not call the adapter, and leaves recovered fiat 46,480, reserved fiat 33,520, saleable sats 186,666, and the lot closing. Confirming the P1C receipt of 33,520 then returns no payout and no destination, does not call the adapter, and leaves recovered fiat 80,000, reserved fiat 0, saleable sats 186,666, custodial sats 320,000, and the lot settlement pending. No payout acknowledgement is recorded by confirmation.

Given a send-later external sale of 946,416 sats for 59,151 fiat and an open P1C sale of 10,101, confirming that sale leaves recovered fiat 69,252, saleable sats 0, custodial sats 120,250, and the lot closed at a loss. No payout and no destination are returned at confirmation, and referral commission sats are 0.

### `acknowledge_payout`

`bitcoin_buddy::application::payouts::acknowledge_payout`

The lock runs with Code item `lock-lot`. P2 profit sats staying in the inventory wallet run with Code item `p2-profit-at-lock`. Referral commission sats at lock run with Code item `referral-at-lock`, in [referral](referral.md). A loss-closed lot staying closed at a loss runs with Code item `loss-close` ([roadmap](../roadmap.md)).

A settlement-pending lot locks after every payout it owes is acknowledged. A loss-closed lot stays closed at a loss after the same acknowledgements. Given the worked lot locked with a payout-batch on-chain fee of 2,000 sats, a custody-reserve payout on-chain fee of 1,000 sats, and an acquisition fee of 30,000 sats withheld from the lot, gross profit sats are 153,666, referral commission sats are 49,500, and P2 profit sats are 104,166, and both remain in the inventory wallet. When P2 then records a later plugin-off lot with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, P2 profit sats on the locked lot stay 104,166, the later lot has 1,066,666 net sats, custodial sats stay 320,000, and there is no broadcast. The referral commission figures are the lock seam in [referral](referral.md).

### `expire_sale`

`bitcoin_buddy::application::sale::expire_sale`

This runs with Code item `expire-sale` ([roadmap](../roadmap.md)).

An open sale expires 24 hours after it opens when the P1 has not marked I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. The release matches a cancellation. A completed purchase does not expire.

Given the worked lot and the open P1 sale of 46,480, a clock 23 hours after that sale opened leaves it open. Reserved fiat stays 46,480. A clock 24 hours after it opened, with no I've paid, expires it. Reserved fiat is 0. Saleable sats are 1,066,666. Recovered fiat is 0. The lot stays open. It is not a completed purchase. I've paid, then a clock 24 hours after it opened, leaves the sale open. Reserved fiat stays 46,480. Recovered fiat stays 0. It is not a completed purchase.

Given both worked sales open, the lot closing, and an acquisition fee of 30,000 sats, a clock 24 hours after the P1 sale opened and less than 24 hours after the P1C sale opened expires the P1 sale. Reserved fiat is 33,520. Saleable sats are 746,666. The lot is open. The acquisition fee stays 30,000. The P1C sale stays open. A clock 24 hours after both opened expires both. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. The acquisition fee stays 30,000.

Given that P1 sale confirmed for 46,480 before the clock, a clock 24 hours after the sale opened leaves recovered fiat 46,480. The purchase does not expire.

Given both worked offers accepted, the lot closing, and an acquisition fee of 30,000 sats, a clock 24 hours after the P1 sale opened and less than 24 hours after the P1C sale opened expires the P1 sale. Reserved fiat is 33,520. Saleable sats are 666,666. The P1C allocation of 400,000 sats stays. The lot is open. The acquisition fee stays 30,000. The P1C sale stays open. A clock 24 hours after the P1C sale opened expires that sale. Reserved fiat is 0. Saleable sats are 1,066,666. The lot stays open. The acquisition fee stays 30,000. Given the P1 sale opens at the time the lot was offered, and an external sale of 419,000 sats for 33,520 fiat has recovered 33,520, `expire_sale` at that clock releases that sale once. Reserved fiat is 0. Recovered fiat stays 33,520. Saleable sats are 647,666. The lot is open. Offer expiry does not release that allocation. Saleable sats stay 647,666.
