# Announce

P2 sends one message to every P1 who is not deactivated, from Friends, then Announce: the message, an optional file, then a confirm with the count. The copies leave one at a time, 15 seconds apart. When the last one is done, P2 gets the result.

## Sub-features

- `announce-steps`: the message, the file menu, and the confirm with `Recipients:`.
- `announce-send`: each P1 who is not deactivated receives the message, onboarded or not.
- `announce-result`: how many P1s it was sent to, once the last copy is done.
- `announce-file`: the file prompt. Not reachable in dev: it needs a file.

## How to get to it (user POV)

- P2: `menu`, `4` (Friends), `3` (Announce).

## Driving it with bb.sh

Preconditions:

- [baselines/p1-asha.txt](../baselines/p1-asha.txt) played, plus a second P1 who is added and not yet onboarded, such as Ravi from [add-p1c.md](./add-p1c.md) before his first `trade`.
- Both P1 terminals are open (`listen`).

- **Message.** As P2: `menu`, `4`, `3`. P2 gets `1/3 Enter the announcement.` and `0. Go back`. `Desk opens at 10.` gets `2/3 Add a file? You can skip it.`, `1. Enter`, `2. Skip`, `0. Go back`.
- **Confirm (`announce-steps`).** `2` gets `3/3 Confirm this announcement.`, `Announcement: Desk opens at 10.`, `No file`, `Recipients: 2`, `1. Confirm`, `0. Go back`.
- **Send (`announce-send`).** `1` gets `Sending to 2 friends. The result comes when the last one is done.` and the Friends menu. Asha receives `Desk opens at 10.` at once.
- **The next copy.** `$B db "select recipient, body from outbound;"` shows `+910000000003|Desk opens at 10.`. Wait 15 seconds, then `$B show +910000000003` ends with `Desk opens at 10.`, and the query above prints nothing.
- **Result (`announce-result`).** `$B show +910000000000` then ends with `Announcement sent to 2 friends.`. `$B db "select * from announcement_copy;"` prints nothing.
- **File step (`announce-file`).** Run Announce again. On the file menu, `1` gets `2/3 Send the file.` and `0. Go back`. Report the rest as skipped (file). `0` and then `2` get past it.

## Gotchas

- `say` returns before the later copies arrive. Wait 15 seconds per extra P1, then use `show`.
- A deactivated P1 is not counted and gets nothing.
- The announcement doesn't change any P1's screen.
