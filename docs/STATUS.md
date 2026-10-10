# Status

Phase 1 scaffold, the first domain-modeling slice, and the stack decision are done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

P2/P1/P1C, P2-held custody, exact-cost inventory-lot locking, the phone-local Rust stack, and sale pricing at spot plus one premium are settled in [`CONTEXT.md`](../CONTEXT.md), [`ADR-0001`](adr/0001-keep-custody-with-p2.md), [`ADR-0002`](adr/0002-lock-lots-at-exact-cost-recovery.md), [`ADR-0003`](adr/0003-phone-stack.md), [`ADR-0005`](adr/0005-price-at-spot-plus-premium.md), and [`ADR-0006`](adr/0006-build-payout-transactions-in-rust.md). In-process payout transactions are later, not in the current roadmap. On-chain settlement is [`ADR-0004`](adr/0004-settle-on-chain.md), proposed until P2 confirms its reason.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** settle the missing inventory words in [`CONTEXT.md`](../CONTEXT.md). Specs follow. Code starts only after those specs exist. The order is [`roadmap.md`](roadmap.md).
