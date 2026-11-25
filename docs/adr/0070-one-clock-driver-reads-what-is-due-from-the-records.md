# One clock driver reads what is due from the records

A clock command that fell due while BB was stopped still has to be sent, and has to record its effect once. One clock driver sends every clock command, and reads what is due from BB's records when it starts and after that. The record a clock command writes is what shows it is done, so a stop leaves no timer to lose and no second record to disagree. Each clock command keeps its one job ([ADR-0064](0064-seams-name-a-message-or-a-command.md)).

## Considered options

- A stored job for each deadline. It repeats what the lot ledger already says ([ADR-0059](0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)), and the two can disagree.
- A timer in memory for each deadline. A restart loses it.
- Send due clock commands in the order they fell due. One command handles everything due at its time, so that order would take a command that acts at a past time. The driver uses a fixed order instead, so a backup holds what the commands before it recorded.
- Send every due clock command before BB answers a message. A sale would expire although its P1 sent I've paid in time, which is what [ADR-0054](0054-ive-paid-holds-the-open-sale-until-p2-responds.md) guards against.
- Answer every waiting message before any clock command. An acceptance sent after the offer expired would open a sale.

## Consequences

Sale expiry alone waits for the messages that waited at Signal. signal-cli does not tell its client when those have all arrived, so the wait is a fixed time, which [clock](../spec/clock.md) states. An acceptance that waited at Signal past the offer's end is refused, even one sent in time.
