# Status sums purchase cost left across open lots

Desk Status shows purchase cost left for the lots a P1 can still buy from. That figure is the sum of every open lot's purchase cost left, and 0 when no lot is open. Showing one lot's remainder would hide an open lot that can still take a sale. The worked figures, and the saleable sats on that screen, are specified in [menu](../spec/menu.md).

## Considered options

- Show purchase cost left only when more than one lot is on the screen.
- Include an offered lot's purchase cost left.
- The oldest open lot only.
- The open lot that has the sale.
- The closing lot only.
