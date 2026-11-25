# A screen survives a restart

Android stops Termux processes, so BB restarts often, and a screen held in memory drops a P1 halfway through Buy. BB keeps each sender's screen in its SQLite database ([ADR-0003](0003-phone-stack.md)), with what it showed and what the sender entered, and a restart does not change it. A sender cannot see a restart, so any other rule would read the next digit on a screen that sender is not looking at.

## Considered options

- Start every sender with no screen. A P1 halfway through Buy gets no reply, and P2 enters a lot again.
- Keep only Buy and the offer. P2's lot and P1 entries are the longest, and they would be lost.
- Send each open screen again when BB starts. Restarts are routine, so a P1's chat would fill with menus. BB sends again only a reply signal-cli had not answered, because a sender who repeats a lost digit would answer the next screen.

## Consequences

A backup holds the screens. A restore closes them, because a sender may have moved since the backup was made.
