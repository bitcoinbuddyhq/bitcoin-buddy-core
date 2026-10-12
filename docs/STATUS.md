# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

P2/P1/P1C, P2-held custody, exact-cost inventory-lot locking, the phone-local Rust stack, on-chain settlement, a sale priced at spot marked up by that P1's premium, no sale below the lot's base price, net sats, the acquisition price, the base price, saleable sats, the acquisition fee, and the payout batch are settled in [`CONTEXT.md`](../CONTEXT.md), [`ADR-0001`](adr/0001-keep-custody-with-p2.md), [`ADR-0002`](adr/0002-lock-lots-at-exact-cost-recovery.md), [`ADR-0003`](adr/0003-phone-stack.md), [`ADR-0004`](adr/0004-settle-on-chain.md), [`ADR-0006`](adr/0006-build-payout-transactions-in-rust.md), [`ADR-0009`](adr/0009-saleable-sats-exclude-sale-allocations.md), [`ADR-0010`](adr/0010-acquisition-fee-comes-out-before-referral.md), [`ADR-0011`](adr/0011-one-payout-batch-per-lot.md), [`ADR-0014`](adr/0014-net-sats-depend-on-the-electrum-plugin.md), [`ADR-0016`](adr/0016-purchase-cost-is-what-p2-paid.md) and [`ADR-0017`](adr/0017-premium-amount-is-price-minus-base-price.md). In-process payout transactions are listed under Not scheduled in [`roadmap.md`](roadmap.md). That construction is not part of the Specify or Code lists.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** specify that P2 adds a P1 and selects that P1's custody mode. That is a separate flow from recording an inventory lot. One behavior per section, in the order in [`roadmap.md`](roadmap.md). Code starts only after Specify is done.
