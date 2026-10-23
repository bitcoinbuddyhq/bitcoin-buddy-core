# An offer and an open sale expire after 24 hours

An offered lot that is not settlement pending or closed at a loss, and an open sale the P1 has not marked I've paid, would otherwise keep reserved fiat until P2 acted. An offer that was not accepted expires 24 hours after the lot was offered without releasing an open sale, while that open sale expires 24 hours after it opens and releases its reservation. After I've paid, the sale stays open until P2 confirms it or cancels it ([ADR-0054](0054-ive-paid-holds-the-open-sale-until-p2-responds.md)). The resulting lot states are specified in [lot](../spec/lot.md) and [offer](../spec/offer.md).

## Considered options

- Leave an open sale until P2 confirms or cancels. Reserved fiat could hold a closing lot with no end.
- Expire a closing lot's open sales at the offer window when those sales are younger than 24 hours. A sale accepted late in the window would end early.
