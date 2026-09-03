# Lessons from v1

Distilled from a read-only pass over the predecessor. Nothing copied. Treat as a pitfalls checklist, not a mandate.

## Worked — consider keeping

- **Hexagonal layout.** Domain has zero I/O imports. Ports and thin adapters make Signal, the price oracle, and persistence swappable and keep trade math testable without a phone.
- **Black-box e2e.** A local dev hub speaks the same message protocol the bot uses in production. Tests drive flows over that socket instead of wiring handlers in-process, so the suite catches dispatcher and session bugs the unit tests miss.
- **Seeded oracle.** Deterministic tests pin the BTC/fiat rate. A live fetch is an opt-in that breaks replay.
- **Agent privacy rule.** Real user databases, contacts, and phone paths stay off-limits. Agents use seeded fixtures and, if analytics exist, a pseudonymous export.
- **Versioned commits.** App version and DB schema stamp in the subject make "which migration is this?" a one-line lookup.
- **Phone topology.** Python in Termux, signal-cli in a Debian proot (Java), Lightning paid by hand in a wallet app. Validated 24×7 on a real Android device.

## Hurt — avoid

- **One giant spec.** A 50k-line-of-thought functional doc became the source of truth for menus, pricing, states, and copy. Split behavior by capability; keep each file loadable in one sitting.
- **AGENTS.md as a QA runbook.** The agent entrypoint grew into pytest tables and expected pass counts. Keep AGENTS.md a router; put run commands next to the harness they describe.
- **Drifting vocabulary.** P1/P2/P1C and Operator/Buyer/Circle coexisted with no glossary to pick a winner. Agents (and humans) mixed them. Settle terms in `CONTEXT.md` before writing code.
- **Decisions as footnotes.** Custody, settlement order, and "no NLP" lived as footnote markers inside the idea doc. A later reader cannot tell settled from open. Hard-to-reverse choices belong in `docs/adr/`.
