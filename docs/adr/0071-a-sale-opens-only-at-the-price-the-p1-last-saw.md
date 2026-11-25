# A sale opens only at the price the P1 last saw

A sale's price is fixed when it opens, which is after Confirm and the address, and spot can move before then, by hours when BB was stopped. When the price has changed since BB showed it, BB shows the price screen again and opens no sale until the P1 confirms the new price. The P1 never buys at a price they have not seen, and P2 does not carry the move while the screen is open.

## Considered options

- Hold the price the screen showed until the P1 confirms it. A screen never times out, so a P1 could confirm a price from days ago, and P2 would take the whole move.
- Open the sale at the price then. The pay screen shows the fiat account and the amount, so the P1 would not see the new price.

## Consequences

A spot that moved between every two replies would show the screen again without end, so BB keeps a spot it fetched for a set time ([sale](../spec/sale.md)). P2 carries a move until BB fetches again.
