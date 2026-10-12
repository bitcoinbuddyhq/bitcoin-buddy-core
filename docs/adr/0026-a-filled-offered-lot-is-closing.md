# 0026 — A filled offered lot is closing before the fiat is confirmed

When accepted offers reserve fiat equal to the purchase cost, the lot is closing, including before the 24 hours end. P2 can enter the acquisition fee. A further acceptance does not open a sale. A cancellation that leaves the purchase cost uncovered returns the lot to open, and the entered fee stays.

## Considered options

- Stay offered until the fiat is confirmed or the 24 hours end. The acquisition fee would have no state to be entered in, and another acceptance could reserve past the purchase cost.
- Return a cancellation to offered for the rest of the window. The closing rule already returns the lot to open.
