# Status

Phase 1 scaffold, the first domain-modeling slice, and the stack decision are done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

P2/P1/P1C, P2-held custody, exact-cost inventory-lot locking, and the phone-local Bitcoin Buddy stack are settled in [`CONTEXT.md`](../CONTEXT.md), [`ADR-0001`](adr/0001-keep-custody-with-p2.md), [`ADR-0002`](adr/0002-lock-lots-at-exact-cost-recovery.md), and [`ADR-0003`](adr/0003-phone-stack.md).

Project check: `pip install -e ".[dev]"` then `ruff check src tests && pytest tests/unit/ -q`.

**Next:** implement from the Electrum-plugin and messaging specs when ready. Plugin-on Electrum RPC, Signal/dev-hub transport, and on-device Termux verification are later slices.
