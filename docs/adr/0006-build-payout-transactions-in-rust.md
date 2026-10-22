---
status: superseded by ADR-0039
---

# 0006 — Use Rust now; build payout transactions later

Superseded by [ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md). [ADR-0003](0003-phone-stack.md) states that the phone process is a Rust binary. The reason below is not the live one.

BB was going to build each on-chain payout transaction itself, so the phone process would be a Rust binary rather than the Python toolchain. That construction was listed under Not scheduled in the [roadmap](../roadmap.md). [ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md) removes that work from the roadmap. The inventory-wallet seed stays out of BB ([ADR-0001](0001-keep-custody-with-p2.md)).
