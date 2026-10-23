# Tests

## Project check

Run from the repo root:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

One check. A Code-item slice is finished when this check passes, the pull request includes each new test's failing output and this passing output, and the pull request quotes each new assertion beside the spec sentence it pins. `cargo test` with no tests exits 0. That pass is not a finished slice. `cargo test` runs every test that is not ignored. Stress tests are `#[ignore]` and run only with `cargo test -- --ignored`.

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

## What a finished slice shows

For a Code-item slice, the pull request includes each new test's failing output, the passing project check, and each new assertion quoted beside the spec sentence it pins. The slice includes every seam case that names that Code item. `cargo test` with no tests exits 0, and that output is not this proof. Any change that alters seam behavior or an expected literal, including one that is not the Code item under **Next**, updates the spec in that pull request, quotes each changed assertion beside the spec sentence, and includes the failing output of each changed test. Calling that behavior ordinary does not skip this evidence. A change carries no seam-test output only when it alters no seam behavior and no expected literal.
