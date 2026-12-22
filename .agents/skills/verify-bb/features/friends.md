# Open a friend

P2 opens a P1 from Friends, then Open a friend. The friend's screen shows that P1's record and rows to change the default trade amount and the base premium, to deactivate them, and SIP. A P1 with an open sale can't be deactivated. A deactivated P1 gets no reply to anything.

## Sub-features

- `friend-count`: the count of friends who are not deactivated, on the P2 main menu's Friends row and on Friends.
- `friend-list`: the list, in the order P2 added them, with each base premium, referral share, and deactivated mark.
- `friend-amount`: Default trade amount sets a new amount.
- `friend-premium`: Base premium sets a new base premium, inside the base premium range, with no `%`.
- `friend-sip`: SIP. Not built: `To be implemented.`.
- `friend-deactivate`: Deactivate, its confirm, and the refusal while the P1 has an open sale.
- `friend-deactivated`: the deactivated P1's screen and rows, and no reply to their messages.
- `friend-queued`: deactivation removes what is still queued to that P1.

## How to get to it (user POV)

- P2: `menu`, `4` (Friends), `2` (Open a friend), then the friend's row.

## Driving it with bb.sh

Preconditions:

- [baselines/p1-asha.txt](../baselines/p1-asha.txt) played.

- **Count (`friend-count`).** As P2: `menu` shows `4. Friends (1)`. `4` gets `Total friends: 1`, a blank line, and the Friends rows.
- **List (`friend-list`).** `2` gets `Choose the friend to open.`, `1. Asha, base premium 2%`, `0. Go back`.
- **Friend's screen.** `1` gets `Nickname: Asha`, `Display name: Asha`, `Signal number: +910000000001`, `Base premium: 2%`, `Default trade amount: Rs. 10,000`, `Custody mode: self-custody`, a blank line, `1. Default trade amount`, `2. Deactivate`, `3. SIP`, `4. Base premium`, `0. Go back`.
- **Amount (`friend-amount`).** `1` gets `Enter the default trade amount, like 10,000.`. `abc` gets `That was not accepted.` above it. `15000` gets `Default trade amount set.` and the screen with `Default trade amount: Rs. 15,000`.
- **Premium (`friend-premium`).** `4` gets `Enter the base premium as a number from 1 to 5, like 3.`. `6` and `3%` each get `That was not accepted.` above it. `3` gets `Base premium set.` and the screen with `Base premium: 3%`.
- **SIP (`friend-sip`).** `3` gets `To be implemented.` above the screen.
- **Check the record.** `$B db "select nickname, base_premium, default_trade_amount, deactivated from p1;"` shows `Asha|300|15000|0`.
- **Refused deactivation (`friend-deactivate`).** Give Asha an open sale. As P2, play [baselines/lot-1.txt](../baselines/lot-1.txt), which ends on the main menu. As Asha: `trade`, `1`, `3`. With her base premium now 3%, she gets `Amount: Rs. 10,000`, `You receive: 107,874 sats`, `Spot: Rs. 90,00,000 per bitcoin`, `Your price: Rs. 92,70,000 per bitcoin`, and `Your premium: 3%`. `1`, then `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` gets `Pay Rs. 10,000 to p2@upi.`. As P2: `4`, `2`, `1` opens her screen again. `2` gets `Deactivate Asha?`, `1. Confirm`, `0. Go back`, and `1` gets `Asha has an open sale and stays active.` above the screen. Her row still has `deactivated` `0`.
- **Deactivation (`friend-deactivate`).** Add `+910000000004` Mira as in [add-p1.md](./add-p1.md), with `listen +910000000004` first. Open her screen and send `2`, then `1`. P2 gets `Mira deactivated.` and the screen with `Status: deactivated` under `Custody mode: self-custody`.
- **Deactivated screen (`friend-deactivated`).** `2` gets `Mira is already deactivated.` above the screen. `1` gets `Mira is deactivated.` above the screen, with no prompt. `0` shows the list with `Mira, base premium 2%, deactivated`, and `0` there shows `Total friends: 1`.
- **No reply (`friend-deactivated`).** As Mira: `trade` and `buy` each end with `(no reply to +910000000004)`. `$B db "select nickname, deactivated from p1;"` shows `Mira|1`.
- **Nothing queued arrives (`friend-queued`).** Add `+910000000005` Tara as in [add-p1.md](./add-p1.md), with `listen +910000000005` first. As P2, announce `Desk opens at 10.` with no file, as in [announce.md](./announce.md). Within 15 seconds of `Sending to 2 friends. The result comes when the last one is done.`, open Tara's screen and deactivate her: `2`, her row, `2`, `1`. P2 also gets `Announcement sent to 1 friend.`. `$B db "select recipient, body from outbound;"` prints nothing. Wait 15 seconds. `$B show +910000000005` has no `Desk opens at 10.`, and Asha's transcript has it.

## Gotchas

- There is no row to reactivate a P1, and no row to change custody mode. Use a new number and nickname for each deactivation run.
- The SIP row is on every friend's screen. A P1C's screen also has `5. Referral share`, which answers `To be implemented.`.
