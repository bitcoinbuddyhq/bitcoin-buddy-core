# 0003 — Run BB on one phone

Each P2 instance must stay on one Android phone with no BB server. We rejected a hosted or container runtime, lock files, package-only Electrum, remote wallet RPC, and automated Lightning because they add moving parts the phone PoC already proved unnecessary.

[ADR-0006](0006-build-payout-transactions-in-rust.md) replaces the Python toolchain this list originally named. The one-phone constraint stands.

- Rust ([ADR-0006](0006-build-payout-transactions-in-rust.md)). In-process payout transactions are later, not in the current roadmap.
- tokio, rusqlite, reqwest, rust-bitcoin
- cargo fmt, clippy, cargo test
- SQLite WAL
- ports and adapters: `bitcoin_buddy::domain` (pure; no I/O), `bitcoin_buddy::application` (use cases), `bitcoin_buddy::ports` (traits for the boundaries: Signal transport, price oracle, clock, persistence, Electrum RPC), `bitcoin_buddy::adapters` (signal-cli, HTTP oracle, SQLite, Electrum JSON-RPC), `bitcoin_buddy::dev` (TCP dev hub)
- Termux plus Debian proot, OpenJDK 21, signal-cli ≥ 0.14.5
- Electrum plugin off by default; signed upstream 4.8.1 tarball; local JSON-RPC

The project check and its setup live in [`tests/README.md`](../../tests/README.md).
