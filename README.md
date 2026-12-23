# Bitcoin Buddy

Bitcoin Buddy (BB) is a Signal-native, friend-mediated bitcoin desk. One bitcoin-knowledgeable friend (**P2**) runs their own instance for a trusted circle of about 20 friends (**P1s**), with no company or server in the middle.

P1s trade inside their existing Signal chat with P2 using numbered menus, either in **self-custody** (paid on-chain to the P1's own mainnet address) or in **custody** as a bridge until they are ready to hold their own keys. P2 records inventory lots, confirms fiat receipts, sends circle announcements, and settles payouts from an external inventory wallet.

## Architecture

BB runs as a single Rust binary on P2's Android phone (Termux) with no hosted backend ([ADR-0003](docs/adr/0003-phone-stack.md)):

- **`domain/` (`bitcoin-buddy-domain`)** — Pure Rust crate with no I/O for inventory lots, append-only lot ledgers, pricing, custody accounting, and mainnet address checks.
- **`src/` (`bitcoin-buddy`)** — Async runtime (`tokio`), local SQLite persistence in WAL mode, Signal transport via `signal-cli` JSON-RPC linked to P2's own Signal account ([ADR-0072](docs/adr/0072-the-bot-runs-as-p2s-own-signal-account.md)), HTTP price oracle, encrypted backups (`age`/X25519) sent to a backup holder, and an optional local Electrum plugin alongside manual payouts.
- **`tests/`** — Seam tests against the public interface and a loopback fake `signal-cli`, driven by the behavioral specs in [`docs/spec/`](docs/spec/).

## Install on a phone

Use a phone and a Signal number that you keep for testing. While BB runs, any app on that phone can read and send messages on the linked account ([ISSUE.md](ISSUE.md), 13).

Install Termux from [F-Droid](https://f-droid.org/packages/com.termux/), open it, and run:

```sh
curl -fsSL https://raw.githubusercontent.com/bitcoinbuddyhq/bitcoin-buddy-core/main/scripts/install.sh | bash
```

[`scripts/install.sh`](scripts/install.sh) asks for your Signal number and your name, installs signal-cli, builds BB, links Signal, and starts both. You need a second screen to scan the link code. Run the command again to upgrade. Until BB is published as a binary, an upgrade may need a fresh `~/.bitcoin-buddy`, which starts the desk again. `bb start`, `bb stop`, and `bb log` control BB after that.

## Rebuild the Termux binary

Two builds of one commit give the same SHA-256, on any machine that can run linux/amd64 programs ([ADR-0079](docs/adr/0079-publish-a-termux-binary-anyone-can-rebuild.md)). An ARM64 Linux host needs emulation for them. With Docker Engine 28.5 or later, and the full hash of a commit in place of `<commit>`, run:

```sh
docker build --output out "https://github.com/bitcoinbuddyhq/bitcoin-buddy-core.git#<commit>" && sha256sum out/bitcoin-buddy
```

The [`Dockerfile`](Dockerfile) pins the compiler and the Android NDK. No binary is published yet, so compare your SHA-256 with another build of that commit.

## Development & checks

Requires the Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml). Run the full project check from the repo root:

```sh
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

See [`tests/README.md`](tests/README.md) for test layout and conventions.

## Documentation

| Path | Purpose |
|------|---------|
| [`VISION.md`](VISION.md) | Product vision, principles, and non-goals |
| [`GLOSSARY.md`](GLOSSARY.md) | Domain vocabulary |
| [`docs/STATUS.md`](docs/STATUS.md) | Current implementation phase and next slice |
| [`docs/roadmap.md`](docs/roadmap.md) | Ordered list of Code slices |
| [`docs/spec/`](docs/spec/) | Behavioral specs, flows, copy, and seams |
| [`docs/adr/`](docs/adr/) | Architecture Decision Records |
| [`AGENTS.md`](AGENTS.md) | Development loop and contributor/agent rules |

## License

[MIT](LICENSE)
