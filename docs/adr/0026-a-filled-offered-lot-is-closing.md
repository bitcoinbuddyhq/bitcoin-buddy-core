# 0026 — A filled offered lot is closing before the fiat is confirmed

When accepted offers reserve fiat equal to the purchase cost, the lot is closing, including before the 24 hours end. P2 can enter the acquisition fee. A further acceptance does not open a sale. A cancellation during those 24 hours leaves the lot offered, and the entered fee stays ([ADR-0043](0043-an-offered-lot-stays-offered-for-24-hours.md)).

## Considered options

- Stay offered until the fiat is confirmed or the 24 hours end. The acquisition fee would have no state to be entered in, and another acceptance could reserve past the purchase cost.
- Return a cancellation to open before the 24 hours end. An offer still inside the window would have no offered lot to accept on.
