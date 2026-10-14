---
status: superseded by ADR-0039
---

# 0006 — Use Rust now; build payout transactions later

Superseded by [ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md).

BB will build each on-chain payout transaction itself, so the phone process is a Rust binary rather than the Python toolchain. That construction is listed under Not scheduled in the [roadmap](../roadmap.md) and is not part of the Specify or Code lists; rust-bitcoin is the library when it is scheduled, and the inventory-wallet seed stays out of BB ([ADR-0001](0001-keep-custody-with-p2.md)).
