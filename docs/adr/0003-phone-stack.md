# 0003 — Run BB on one phone

Each P2 instance stays on one Android phone with no BB server. A hosted or container runtime, lock files, package-only Electrum, remote wallet RPC, and automated Lightning add moving parts the phone PoC already proved unnecessary. Persistence is one local SQLite file in WAL mode, spot comes from an HTTP price oracle, and the loop runs on tokio, because a database server, a bundled exchange, or another runtime would be one more moving part; the language choice is [ADR-0006](0006-build-payout-transactions-in-rust.md).
