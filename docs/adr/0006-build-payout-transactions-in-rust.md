# 0006 — Use Rust now; build payout transactions later

BB will build each on-chain payout transaction itself, which is why the phone process is a Rust binary rather than the Python toolchain [ADR-0003](0003-phone-stack.md) originally named. That construction is not in the current roadmap: rust-bitcoin is the library when it is scheduled, and tokio, rusqlite, and reqwest cover the loop, SQLite WAL, and the price oracle. The inventory-wallet seed stays out of BB ([ADR-0001](0001-keep-custody-with-p2.md)); an external wallet signs.

## Consequences

The specify and code order in the roadmap does not include building a payout transaction. Manual payout and the custody-reserve payout stay as those items already state them. The project check is `cargo fmt`, `cargo clippy`, and `cargo test`. Holding the seed inside BB would reverse ADR-0001.
