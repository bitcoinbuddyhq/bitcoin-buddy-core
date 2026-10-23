# An offer and an open sale expire after 24 hours

An offered lot that is not settlement pending or closed at a loss, and an open sale P2 has not confirmed or cancelled, would otherwise keep reserved fiat until P2 acted. An offer that was not accepted expires 24 hours after the lot was offered without releasing an open sale, while an open sale expires 24 hours after it opens and releases its reservation. The resulting lot states are specified in [lot](../spec/lot.md) and [offer](../spec/offer.md).

## Considered options

- Leave an open sale until P2 confirms or cancels. Reserved fiat could hold a closing lot with no end.
- Expire a closing lot's open sales at the offer window when those sales are younger than 24 hours. A sale accepted late in the window would end early.
