# I've paid holds the open sale until P2 responds

The 24 hours are the time for the P1 to pay the fiat and mark I've paid. After that mark, the sale stays open until P2 confirms it or cancels it, so the reservation is still there when P2 responds. Until that mark, the sale expires 24 hours after it opens ([ADR-0042](0042-an-offer-and-an-open-sale-expire-after-24-hours.md)).

## Considered options

- Expire the sale 24 hours after it opens even after I've paid. P2's confirmation could arrive after the reservation was released.
- Leave every open sale until P2 confirms or cancels. An unmarked sale would hold reserved fiat with no end ([ADR-0042](0042-an-offer-and-an-open-sale-expire-after-24-hours.md)).
