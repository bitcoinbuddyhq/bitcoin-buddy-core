# An external wallet builds and signs every transaction

BB never builds or signs a transaction. An external wallet does — Electrum for the inventory wallet, a Lightning node that holds its own macaroon, or another wallet of that kind — and the phone process holds no seed ([ADR-0001](0001-keep-custody-with-p2.md)). Lightning settlement stays out of scope ([ADR-0004](0004-settle-on-chain.md)). This supersedes [ADR-0006](0006-build-payout-transactions-in-rust.md).
