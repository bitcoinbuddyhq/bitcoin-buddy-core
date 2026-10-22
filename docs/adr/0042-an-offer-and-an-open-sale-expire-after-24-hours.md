# An offer and an open sale expire after 24 hours

An offered lot that is not settlement pending or closed at a loss, and an open sale P2 has not confirmed or cancelled, would otherwise keep reserved fiat until P2 acted. An offer that was not accepted expires 24 hours after the lot was offered, in every lot state, and the lot becomes open when the purchase cost is uncovered. A settlement-pending lot stays settlement pending, a lot closed at a loss stays closed at a loss, and a locked lot stays locked. A closing lot stays closing at that moment when its open sales have not reached their own 24 hours. A sale that opened when the lot was offered reaches that clock together with the offer window, so that sale expires, and the lot is open when the purchase cost is then uncovered. Offer expiry does not release that sale. Sale expiry releases its reserved fiat and sale allocation once. An open sale expires 24 hours after it opens and releases its reserved fiat and sale allocation the way a cancellation does. A completed purchase does not expire.

## Considered options

- Leave an open sale until P2 confirms or cancels. Reserved fiat could hold a closing lot with no end.
- Expire a closing lot's open sales at the offer window when those sales are younger than 24 hours. A sale accepted late in the window would end early.
