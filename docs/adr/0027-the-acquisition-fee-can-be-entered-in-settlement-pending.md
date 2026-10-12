# 0027 — The acquisition fee can be entered in settlement pending

Recovery can complete in one step: an external sale's fiat is recovered when P2 records it ([ADR-0023](0023-an-external-sale-keeps-its-price.md)), and a lot that reaches its purchase cost that way is settlement pending without first being closing ([ADR-0024](0024-an-offered-lot-becomes-settlement-pending-when-recovered.md)). P2 can enter the acquisition fee while the lot is closing or settlement pending, so the fee keeps a state to be entered in on every path to lock ([ADR-0026](0026-a-filled-offered-lot-is-closing.md)).

## Considered options

- Keep the entry in closing only. A lot recovered by one external sale would never be closing, and the fee would have no state to be entered in.
- Hold the lot in closing until the fee is entered. P2 may skip the fee, so closing would need a skip action to reach settlement pending.
