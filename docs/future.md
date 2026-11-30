# Future

Later behavior. Not in the Specify or Code lists in [roadmap](roadmap.md). No tests and no implementation until a spec here is scheduled.

## 1. Not tied to on-chain

BB settles on-chain now ([ADR-0004](adr/0004-settle-on-chain.md)). It is not tied to on-chain. Later it caters to Lightning, Liquid, Ark, Cashu mints, and others. Specifying those now would replace the on-chain payout specs before any of them is scheduled. The current specs stay on-chain until one of those is scheduled.

## 2. More lot kinds

A lot is a split lot or a slot lot now ([fiat account](spec/fiat-account.md)). Later lot kinds may route payment other ways. Each sale and external sale already names its fiat account ([ADR-0078](adr/0078-a-sale-names-the-fiat-account-it-pays.md)), so a new kind adds rules for picking that account.

## Seams

No seam for spec 1 or spec 2. They are not under test.
