# Tests

## Project check

Run from the repo root:

```sh
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

One check. `cargo test --workspace` runs every test that is not ignored. Stress tests are `#[ignore]` and run only with `cargo test --workspace -- --ignored`. `cargo test` with no tests exits 0. That pass is not a finished slice. What finishes a slice is the Check step in [`AGENTS.md`](../AGENTS.md).

CI runs this block, as written here, on every pull request and every push to `main` ([`ci.yml`](../.github/workflows/ci.yml)). A scheduled run adds the stress tests ([`stress.yml`](../.github/workflows/stress.yml)).

`.cursor/environment.json` installs the Rust toolchain on Cursor Cloud. Locally, `rust-toolchain.toml` selects the same compiler, and `rustup show` installs it.

## Layout

| Path | Holds |
|------|-------|
| `tests/*.rs` | Seam tests. Cargo builds each file as its own crate, so the test sees only the public interface. |
| `tests/seam_cases.rs` | Checks the case data in [`docs/spec/cases/`](../docs/spec/cases/) against its spec. It runs no case. The slice that builds a case runs it from that data. |
| `tests/support/` | A new folder for a seam test's database file, removed when the test ends. A `bitcoin-buddy` binary that a test runs gets one as its home folder. |
| `tests/sends/` | For a seam test that calls `Bb` with no bot. It answers each queued send with a timestamp, as signal-cli would. |
| `tests/onboarded/` | For a seam test that starts from a P1 who has finished onboarding. It adds that P1 and answers the five steps. |
| `tests/rupee_desk/` | For a seam test that starts from a desk where P2 picked rupees. It opens that desk's database file and sets the desk currency to rupees. |
| `tests/wren/` | For a seam test that plays Wren, the worked self-custody P1. |
| `tests/worked_lot/` | For a seam test that records the worked lot. |
| `tests/per_bitcoin/` | For a seam test that states a fiat-per-bitcoin rate as a whole number. |
| `tests/rate_png/` | For a seam test that sends the screenshot file `rate.png`. |
| `tests/case_desk/` | For a seam test that runs cases from [`docs/spec/cases/`](../docs/spec/cases/) on `Bb`. It records the acts of a `given`, and reads the figures that `given` names. |
| `tests/electrum_on/` | For a seam test that turns the Electrum plugin on for a `Bb`, with the daemon that it asks. |
| `tests/fake_electrum/` | For a seam test that runs the Electrum adapter. It is a fake Electrum daemon on a Unix socket in a home folder of its own, removed when the test ends. That folder is in the system's temporary folder, because a socket's path is at most 104 bytes on macOS. |
| `src/` | The library. |
| `domain/` | The `bitcoin_buddy::domain` crate. It has no I/O. |

`e2e` scenarios are seam tests that run the bot against the fake signal-cli over loopback TCP, through `bitcoin_buddy::adapters::signal_cli`. The `signal-cli` Code item adds them. There is no separate tree for them.

## Conventions

- Fakes exist only for the boundaries named in [`tdd.mdc`](../.cursor/rules/tdd.mdc): Signal transport, price oracle, clock, persistence, Electrum RPC. Everything else runs real. Ports live in `bitcoin_buddy::ports`. The Signal transport fake is the fake signal-cli in `bitcoin_buddy::dev`. It stands at the wire, so the signal-cli adapter runs real. In `price_oracle.rs`, the fake CoinDCX and the fake Zebpay stand at the wire too, so the HTTP price oracle runs real. In `electrum_rpc.rs` and `phone_menu.rs`, the fake Electrum daemon does too, so the Electrum adapter runs real.
- Seeded data only. No live phone numbers, tokens, or live paths; seeded fixture numbers only ([`safety-privacy.mdc`](../.cursor/rules/safety-privacy.mdc)).
- Expected values are literals from the spec, or read from its case file, never recomputed.
- A property test runs next to the literals, replaces none, and does not recompute a figure the way the code does ([`tdd.mdc`](../.cursor/rules/tdd.mdc)). The project check runs it from fixed seeds. A stress test runs it from new seeds.
- Fake signal-cli tests bind `tcp://127.0.0.1:0`, read the bound port, and wait for replies with a timeout, so the suite neither collides nor hangs. The two `signal_cli_loopback` cases that pin `7583` and `7584`, and the `electrum_rpc` case that pins `7777`, retry a busy port for 10 seconds, and fail if another process keeps it. `8765` is the dev default only.
