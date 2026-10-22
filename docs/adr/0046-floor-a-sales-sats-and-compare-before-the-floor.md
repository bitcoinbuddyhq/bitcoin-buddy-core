# Floor a sale's sats and compare the division before the floor

A named fiat amount can divide by the price to a fraction of a sat. The allocation stored on the sale is that division floored to a whole sat, as net sats are. The amount fits in the saleable sats only when the division, before that floor, is at most the saleable sats, so 5,600 stays outside 66,666 saleable sats and an exact fit still opens.

## Considered options

- Floor first, then compare. 5,600 would open for 66,666 sats.
- Round to the nearest sat. The 2,500 buy would store 29,206 sats.
