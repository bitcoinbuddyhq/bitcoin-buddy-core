# Tests

## Project check

Run from the repo root:

```sh
.venv/bin/ruff check src tests && .venv/bin/pytest -q
```

One check, for Red and Green alike. It runs `unit/` and `e2e/`; `stress` tests are deselected by default and run only with `.venv/bin/pytest -m stress`. The paths are explicit because nothing puts `.venv/bin` on `PATH` on a cold Cloud pod.

This file owns the command. [`tdd.mdc`](../.cursor/rules/tdd.mdc) repeats it because the rule is always loaded and this README is not; change both together.

`.cursor/environment.json` creates the venv on Cursor Cloud. Locally:

```sh
python3 -m venv .venv && .venv/bin/pip install -e ".[dev]"
```

## Layout

| Path | Holds |
|------|-------|
| `unit/` | Tests at spec seams with no I/O. |
| `e2e/` | Black-box scenarios through the dev hub over loopback TCP, marked `e2e`. Created by the first messaging slice. |
| `conftest.py` | Shared fixtures and seeded data, added when the first slice needs them. |

Test directories are packages (`__init__.py`) so `unit/` and `e2e/` may reuse a file name and shared helpers import as `tests.…`.

## Conventions

- Fakes exist only for the boundaries named in [`tdd.mdc`](../.cursor/rules/tdd.mdc): Signal transport, price oracle, clock, persistence, Electrum RPC. Everything else runs real. Ports live in `bitcoin-buddy.ports` ([ADR-0003](../docs/adr/0003-phone-stack.md)).
- Seeded data only. No live phone numbers, tokens, or live paths; seeded fixture numbers only ([`safety-privacy.mdc`](../.cursor/rules/safety-privacy.mdc)).
- Expected values are literals from the spec, never recomputed.
- `e2e/` fixtures bind the dev hub to an ephemeral port (port `0`, then read the bound port) and wait for replies with a timeout, so the suite neither collides nor hangs. `8765` is the dev default only.

## What a red run looks like

A red test fails at the seam. Either the public symbol is missing (`ModuleNotFoundError` or `ImportError` during collection, pytest exit code 2) or an assertion fails (exit code 1). `ruff` runs first and passes on a red test because `bitcoin-buddy` is pinned as first-party in `pyproject.toml`. With no tests yet, pytest exits 5 (no tests ran); that is only the starting state.
