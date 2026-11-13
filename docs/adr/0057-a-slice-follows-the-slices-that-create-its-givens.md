---
status: amended by ADR-0060 and ADR-0063
---

# A slice follows the slices that create its givens

The Code list put the P1 trade path ahead of the slices that record what that path reads. No reply, pricing, reserving fiat, and accepting an offer came before recording an inventory lot, adding a P1, deactivating one, sending offers, and recording an external sale. Their seam cases start from "Given" records that no earlier slice could create. The no-reply slice built its deactivated P1 with a constructor that exists only for the test. Its function returned no reply to every sender, because no sender could be a recorded P1, so its test passed without the rule it states. The dev hub could not call it, because the hub's client was not a recorded P1.

After the TCP dev hub, each Code item follows every Code item that creates what its cases start from. A seam case runs with the latest Code item among its own act and the acts that create its givens. A given is created by an earlier slice's function, or by a fake at a boundary that [`tests/README.md`](../../tests/README.md) names. A test does not build it directly, for example with a constructor that exists only for tests. Items 1 and 2 are done and keep their places ([ADR-0056](0056-the-dev-hub-follows-the-p1-menu.md)).

The alternative kept P1-facing behavior first and seeded its givens. It was rejected because a seeded given lets a test pass without the behavior, and the slice that later creates that record rewrites the earlier one. It also bought no earlier P1 use, because that list routed no sale or offer through the P1 menu until its end.
