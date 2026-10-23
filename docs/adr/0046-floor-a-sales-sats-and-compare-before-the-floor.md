# Floor a sale's sats and compare the division before the floor

A named fiat amount can divide by the price to a fraction of a sat, and the allocation stored on the sale is that division floored to a whole sat, as net sats are. The amount fits in the saleable sats only when the division before that floor is at most the saleable sats, because flooring first would accept an amount whose unfloored division does not fit. The worked figures are specified in [sale](../spec/sale.md).

## Considered options

- Floor first, then compare. An amount whose unfloored division exceeds the saleable sats could still open.
- Round to the nearest sat. The stored sats would not be the floored division.
