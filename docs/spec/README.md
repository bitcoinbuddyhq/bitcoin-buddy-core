# Spec

What the product does — behavior, flows, copy. One file per capability. The minimum that states it.

P2 chooses who may participate, sets the sale terms, confirms fiat receipts, and fulfills purchases.

Write the spec for a change before the code. `GLOSSARY.md` supplies the words; this directory supplies the behavior.

Each file includes a `## Seams` section. Tests are written only at seams listed there. A file with a case file in [`cases/`](cases/) keeps its worked figures and each block's cases there. Every seam enters BB through one of two entry points, so a block names a message or a command, never a module or a function ([ADR-0064](../adr/0064-seams-name-a-message-or-a-command.md)):

- **Message.** A Signal message from a sender goes in. What comes out is the messages BB sends: the reply to that sender, and any send to another number.
- **Command.** A command from a P1, P2, or the clock goes in. What comes out is its effects: what it records or returns, the messages it sends, and the calls BB makes at a boundary port, which that port's fake records. Read queries give the figures a case checks.

A block's heading starts with Message or Command, then its name. The line under it says who sends what. A block may pin one effect across several commands. Its heading names that effect, and the line under it names each command. A read query is named by the figure or state it returns, in the words the spec uses for it, such as reserved fiat, saleable sats, or the lot's state. Each clock command does one job: offer expiry, sale expiry, a payout batch falling due, a backup falling due, the outbound queue releasing its next send, the due payouts not yet returned or sent being retried ([payouts](payouts.md)), or the recorded payout transactions with no confirmation being broadcast again ([electrum plugin](electrum-plugin.md)). The clock driver sends each one when it is due ([clock](clock.md)). A clock in a case is what the clock port reads, and where that clock expires offers or a sale, makes a payout batch or a backup due, or releases a queued send, the case sends only that clock command. In the clock driver's own seam, the driver sends it. The lot ledger's seams send one more command, which appends one lot event ([ADR-0060](../adr/0060-the-lot-ledger-seams-take-lot-events-as-input.md)). No screen and no other seam sends it. P2 sends one command from the phone's shell, `bitcoin-buddy restore`, and its seam runs that binary as P2 does ([ADR-0065](../adr/0065-send-backups-to-a-backup-holder.md)). A case may also act on a boundary directly, as a given or a check: a statement run on the database file, a fault at the persistence port before or right after a write completes, a fixture that stands in for signal-cli or the Electrum daemon, or BB stopping and starting again on the same database file. That act is not a third entry point. Each block names the Code item or items its cases run with, by the item's name in the [roadmap](../roadmap.md#code).

## Capability map

| File | Owns |
| --- | --- |
| [p1](p1.md) | P1 and P1C records, default trade amounts, deactivation, listing, announcements, and replies |
| [inventory](inventory.md) | Recording an inventory lot and its stored inventory fields |
| [fiat account](fiat-account.md) | Split lots, slot lots, and which fiat account a sale or an external sale is on |
| [lot](lot.md) | The lot ledger, inventory-lot states, accounting, cancellation, sale expiry, fiat confirmation, and lifecycle transitions |
| [sale](sale.md) | P1 sale pricing, capacity, and opening |
| [offer](offer.md) | Sending, accepting, and expiring offers on an offered lot |
| [external sale](external-sale.md) | External sales, send now, send later, and final sales |
| [payouts](payouts.md) | Payout batches, custody-reserve payouts, acknowledgements, and payout fees |
| [electrum plugin](electrum-plugin.md) | Electrum-specific integration and plugin-on behavior |
| [referral](referral.md) | Referral commission allocation |
| [minimum buy](minimum-buy.md) | The desk-wide default minimum buy |
| [desk currency](currency.md) | Rupees or US dollars, the figures that differ on a dollar desk, and the phone's calendar |
| [messaging](messaging.md) | Signal transport: the signal-cli loopback seam and the fake signal-cli seam |
| [clock](clock.md) | When each clock command is sent, in what order, and once across a restart |
| [backup](backup.md) | Backups, the backup key, the backup holder, and restore |
| [menu](menu.md) | Numbered P1 and P2 Signal menus |
