# A P1 can cancel an open sale before I've paid

The 24 hours are the time for the P1 to pay and mark I've paid. Until that mark, the P1 can cancel the open sale, and the release is the same as P2's cancellation. After I've paid, the sale stays open until P2 confirms it or cancels it ([ADR-0054](0054-ive-paid-holds-the-open-sale-until-p2-responds.md)).

## Considered options

- Only P2 cancels. The P1 waits out the 24 hours, or waits for P2.
- The P1 can cancel after I've paid. The marked payment would have no open sale left for P2 to confirm.
