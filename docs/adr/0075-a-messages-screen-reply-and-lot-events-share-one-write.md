# A message's screen, reply, and lot events share one write

[Menu](../spec/menu.md#restart) writes a sender's screen in one write with what the message did, but the append-a-lot-event command committed each lot event in a write of its own, and BB can stop between two writes. The Code item now opens the write, and each append checks its lot event against the lot's earlier ones and inserts it inside that write, with the screen and the reply. A send that [messaging](../spec/messaging.md) queues and the lot events of one [clock](../spec/clock.md) command join a write the same way.

## Considered options

- Append in a write of its own, and write the screen after it. A stop between the two leaves P2 at Record a lot's confirm with the lot recorded, and the next `1` records a second lot.
- A value that lists the changes, which one database method commits. A message cannot read its own appends before that commit, and the reply after Record a lot's confirm lists the lot it just recorded.
- Remove the append-a-lot-event command. Only the lot ledger's seams send it ([ADR-0060](0060-the-lot-ledger-seams-take-lot-events-as-input.md)), so removing it rewrites both of their test files and changes no behavior. It stays, as one append in a write of its own.
