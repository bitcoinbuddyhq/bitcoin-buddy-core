# A lot keeps the net sats P2 entered

P2 records a lot from its net sats and its acquisition price ([inventory](../spec/inventory.md)). Sats and fiat are whole numbers, so those sats at that price are rarely a whole fiat amount, and one of the three figures has to carry the rounding. The lot recorded keeps the net sats and the price as P2 entered them, and the purchase cost is those sats at that price, rounded to the nearest whole fiat. The net sats are what the inventory wallet holds and what BB sells and pays out, so they match it to the sat, and BB shows no fiat smaller than 1.

## Considered options

- Keep the purchase cost, and work the net sats back from it. 1,066,666 sats at 7,500,000 per bitcoin cost 79,999.95. Rounded down to 79,999, that cost buys 1,066,653 sats, so BB counts 13 sats fewer than the wallet holds. Rounded up, a cost can buy more sats than the wallet holds.
- Enter the net sats and the fiat P2 paid, and work the price back. P2 agrees a price per bitcoin when buying, and enters the base price the same way.
- Store the net sats and the price alone, and compute the purchase cost on each read. A lot event's row is never rewritten ([ADR-0073](0073-keep-each-lot-event-as-one-json-row.md)), and a row written before this choice holds a purchase cost and no net sats.
