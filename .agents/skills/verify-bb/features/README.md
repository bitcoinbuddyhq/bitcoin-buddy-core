# BB verification map

This folder is the maintained source for verifying what P2 and P1s see in BB's Signal menus. Read this index before driving the bot, then use the matching feature file as the recipe. The copy each step expects is the copy in `docs/spec/`. When the two differ, the spec wins and the map is updated.

## Baseline preconditions

- Launch with `bb.sh launch --spot 9000000`, unless a recipe names other flags. Each run starts from an empty dev database.
- `bb.sh doctor` exits 0.
- P2 is `+910000000000`. P1s are `+910000000001` upward. Use only these seeded fixture numbers.
- Never drive a `bitcoin-buddy dev` that this run did not launch.

## Driving conventions

- Run each recipe from the baseline, or from the end of the recipes it names as preconditions.
- `B=.agents/skills/verify-bb/bb.sh`. Every step is `$B say <number> <text>`, sent as written.
- Run `$B listen <number>` for each person a step will message, before that step.
- Wait for each reply before the next step. `say` does this.
- Fixture values: fiat account `p2@upi`, mainnet address `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` (from `docs/spec/menu.md`).

## Proof and skip reporting

- Proof is `session.log` from the run, which holds each line sent and each reply, plus a `$B db` read of each stored change.
- A message to another person is proven by that person's transcript, not by the sender's screen.
- Name the feature file and the sub-feature IDs with the run folder.
- A step that answers `To be implemented.` is reported as not built, with the step. It is not a pass.
- A step that dev can't reach (a file, the clock, the phone) is reported as skipped, with the reason. Don't prove it through another path.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph describing what the person sees. It then has exactly four H2 sections, in this order:

1. `Sub-features`: short IDs, one line each.
2. `How to get to it (user POV)`: every entry point, as the person types it.
3. `Driving it with bb.sh`: starts with `Preconditions:`, then labeled steps, each with the exact command and the reply it must get.
4. `Gotchas`: traps that waste or invalidate a run.

Keep implementation details out of the map: only what people type and see, the stored rows, and the commands.

## Features

- [Add a P1 and onboard them](./add-p1.md): Friends, then Add, takes 8 steps, the P1 gets an invitation, and answers the 5 onboarding disclaimers.
- [Record a lot](./record-lot.md): Inventory, then Record a lot, takes 7 steps and stores a `lot recorded` lot event.
- [Buy](./buy.md): a P1 buys from an open lot, marks I've paid, and P2 sees the sale in Open sales.
- [Check bitcoin price](./check-price.md): a P1 sees spot, their price, and their premium, or that there is no price.
