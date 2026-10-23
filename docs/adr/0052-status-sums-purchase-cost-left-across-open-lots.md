# Status sums purchase cost left across open lots

Desk Status shows purchase cost left for the lots a P1 can still buy from: the sum of every open lot's purchase cost left, and 0 when no lot is open. While at least one lot is open, Status also includes every open lot in saleable sats and reserved fiat alongside any offered or closing lot that has an open sale, because dropping an open lot that has no open sale when open sales span more than one lot would hide an open lot that can still take a sale. The full Status lot set and worked figures are specified in [menu](../spec/menu.md).

## Considered options

- Show purchase cost left only when more than one lot is on the screen.
- Include an offered lot's purchase cost left.
- The oldest open lot only.
- The open lot that has the sale.
- The closing lot only.
- Drop an open lot with no open sale from saleable sats when open sales are on more than one lot and at least one is offered or closing.
