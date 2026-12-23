# BB verification map

This folder is the maintained source for verifying what P2 and P1s see in BB's Signal menus. Read this index before driving the bot, then use the matching feature file as the recipe. The copy each step expects is the copy in `docs/spec/`. When the two differ, the spec wins and the map is updated.

## Baseline preconditions

- Launch with `bb.sh launch --spot 9000000`, unless a recipe names other flags. Each run starts from an empty dev database.
- P2 then picks the desk currency: `menu`, then `2` for Indian rupees, then `menu` again, which leaves the default minimum buy and the base premium range unset ([desk.md](./desk.md)). Each baseline starts with those three. The recipes are for a rupee desk.
- `bb.sh doctor` exits 0.
- P2 is `+910000000000`. P1s are `+910000000001` upward. Use only these seeded fixture numbers.
- Never drive a `bitcoin-buddy dev` that this run did not launch.
- [`../baselines/`](../baselines/) holds `play` scripts for the common starting states: `p1-asha.txt` (an onboarded self-custody P1) and `lot-1.txt` (an open lot). Each `expect` line checks a reply, so a baseline that plays to the end is itself proof.

## Driving conventions

- Run each recipe from the baseline, or from the end of the recipes it names as preconditions.
- `B=.agents/skills/verify-bb/bb.sh`. Every step is `$B say <number> <text>`, sent as written.
- Run `$B listen <number>` for each person a step will message, before that step.
- Wait for each reply before the next step. `say` does this.
- Fixture values: fiat account `p2@upi`, mainnet addresses `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` and `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, reserve addresses `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` and `bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3` (all from `docs/spec/`), and the age key pair in [backups.md](./backups.md) and [system.md](./system.md).
- In dev a sale ends only by a cancel or by P2's Confirm fiat, and nicknames and numbers are unique. Cancel the open sale before a step that opens another for that P1, or use a new P1.

## Proof and skip reporting

- Proof is `session.log` from the run, which holds each line sent and each reply, plus a `$B db` read of each stored change.
- A message to another person is proven by that person's transcript, not by the sender's screen.
- Name the feature file and the sub-feature IDs with the run folder.
- A step that answers `To be implemented.` is reported as not built, with the step. It is not a pass.
- A step that dev can't reach is reported as skipped, with the reason from the list below. Don't prove it through another path.

## Not reachable in dev

- **Files.** The terminal sends and prints text only, and the fake passes on no attachment. So these can't be driven: an offered lot's screenshot and everything after it (offers to P1s, accepting an offer), an announcement's file, the backup file, `rate.png`, and a successful `restore`.
- **Time.** The clock is the system clock. Sale expiry, offer expiry, and the seven-day backup can't be reached. The one-hour backup reminder needs a run kept alive an hour, and the automatic payout batch needs one kept alive 168 hours.
- **The Electrum daemon's side.** The fixture daemon in dev signs each payout with a fee of 2,000 sats and keeps a log that dev does not show, so what BB told it, a held answer, broadcast-again, and the retry an hour later can't be seen. The seam tests cover them.
- **Signal conditions only tests set.** A number off Signal, a network failure, disappearing messages, a Signal group chat, P2's messages to other numbers from the phone, and a digit sent while BB waits for signal-cli's answer. [`verify-shown-screen`](../../verify-shown-screen/SKILL.md) checks that last one.
- **Not built yet.** Each of these answers `To be implemented.`, or has no row yet: Purchases' Add from CSV and Export to CSV, More's Refer a friend, Payouts' Referral payout and Broadcast with Electrum, a payout batch's Mark one paid and Payment failed, Reports, Wallet, Phone's Analytics export, Update signal-cli, and Info, SIP, Referral share, and a lot's Edit the base price, Remove an external sale, and Remove lot. [`docs/STATUS.md`](../../../../docs/STATUS.md) names the next Code item.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph describing what the person sees. It then has exactly four H2 sections, in this order:

1. `Sub-features`: short IDs, one line each.
2. `How to get to it (user POV)`: every entry point, as the person types it.
3. `Driving it with bb.sh`: starts with `Preconditions:`, then labeled steps, each with the exact command and the reply it must get.
4. `Gotchas`: traps that waste or invalidate a run.

Keep implementation details out of the map: only what people type and see, the stored rows, and the commands.

## Features

P2, Friends:

- [Add a P1 and onboard them](./add-p1.md): Friends, then Add, in 8 steps, the invitation, and the 5 onboarding disclaimers.
- [Add a P1C, in custody mode](./add-p1c.md): an introduction, a referral share, and the custody disclaimer.
- [Open a friend](./friends.md): the friend list, a friend's screen, new amount and premium, deactivation, and no reply afterward.
- [Announce](./announce.md): one message to every P1 who is not deactivated, 15 seconds apart.

P2, Inventory and sales:

- [Record a lot](./record-lot.md): 7 steps, split fiat accounts, caps, and payment slots, a comment, the deposit address with the plugin on, and the offered step.
- [Inventory and a lot's screen](./inventory.md): the list, a lot's screen, Lot sales, Pay now, Archive, and the rows not built yet.
- [External sale](./external-sale.md): send now and send later, the fiat account or payment slot, refusals, and the closing, settlement pending, and closed-at-a-loss states.

P1:

- [P1 menu](./p1-menu.md): wake words, FAQ, More, Purchases, Back to chat, and the no-reply rules.
- [Buy](./buy.md): a buy from an open lot, I've paid, P2's Open sales, Confirm fiat, and the P1's Purchases.
- [Buy variants](./buy-variants.md): other amounts, Change amount, custody, and each reply for an amount that opens no sale.
- [Check bitcoin price](./check-price.md): spot, the P1's price, their base premium, and their premium now, or that there is no price.

P2, Desk and system:

- [Desk, Reports, and Payouts](./desk.md): the setup of a fresh desk, Status, payout batches, the custody-reserve payout, the rows not built yet, and Open sales with no sale.
- [Backups](./backups.md): the backup key and holder, Back up now, reminders, and the holder's `Backup` message.
- [Restart, the data-folder lock, and restore](./system.md): screens and sales across a restart, the lock, and restore's refusals.
