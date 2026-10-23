# Tests

## Project check

Run from the repo root:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

One check. `cargo test` runs every test that is not ignored. Stress tests are `#[ignore]` and run only with `cargo test -- --ignored`. `cargo test` with no tests exits 0. That pass is not a finished slice. What the pull request includes is the Check step in [`AGENTS.md`](../AGENTS.md).

`.cursor/environment.json` installs the Rust toolchain on Cursor Cloud. Locally, `rust-toolchain.toml` selects the same compiler, and `rustup show` installs it.

## Layout

| Path | Holds |
|------|-------|
| `tests/*.rs` | Seam tests. Cargo builds each file as its own crate, so the test sees only the public interface. |
| `src/` | The library. `bitcoin_buddy::domain` has no I/O. |

`e2e` scenarios are seam tests that drive the dev hub over loopback TCP. The first messaging slice adds them. There is no separate tree for them.

## Conventions

- Fakes exist only for the boundaries named in [`tdd.mdc`](../.cursor/rules/tdd.mdc): Signal transport, price oracle, clock, persistence, Electrum RPC. Everything else runs real. Ports live in `bitcoin_buddy::ports`.
- Seeded data only. No live phone numbers, tokens, or live paths; seeded fixture numbers only ([`safety-privacy.mdc`](../.cursor/rules/safety-privacy.mdc)).
- Expected values are literals from the spec, never recomputed.
- Dev-hub tests bind to an ephemeral port (port `0`, then read the bound port) and wait for replies with a timeout, so the suite neither collides nor hangs. `8765` is the dev default only.
