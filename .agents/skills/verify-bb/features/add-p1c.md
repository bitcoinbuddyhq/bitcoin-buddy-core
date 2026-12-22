# Add a P1C, in custody mode

P2 adds a P1 who was introduced by another P1. Add's step 5 picks the introducer from a friend list and asks for a referral share. The confirm names both. In custody mode, the fifth onboarding disclaimer is the custody one.

## Sub-features

- `p1c-list`: 5/8 `Enter` shows the friend list.
- `p1c-share`: the referral share prompt, then the default trade amount.
- `p1c-confirm`: the confirm shows `Introduced by:` and `Referral share:`, and the row records both.
- `p1c-custody`: custody mode's confirm line and its fifth disclaimer.

## How to get to it (user POV)

- P2: `menu`, `4` (Friends), `1` (Add), then at 5/8 `1` (Enter).

## Driving it with bb.sh

Preconditions:

- [baselines/p1-asha.txt](../baselines/p1-asha.txt) played, so Asha exists.
- `+910000000003` is not a P1. Run `$B listen +910000000003`.

- **Steps 1 to 4.** As P2: `menu`, `4`, `1`, `+910000000003`, `Ravi`, `Ravi`, `3`. P2 gets `5/8 Add the friend who introduced them? You can skip it.`.
- **Friend list (`p1c-list`).** `1` gets `5/8 Choose the friend who introduced them.`, `1. Asha`, `0. Go back`.
- **Referral share (`p1c-share`).** `1` gets `5/8 Enter the referral share, from 0% to 100%, like 50%.` and `0. Go back`. `2.5` gets `6/8 Enter the default trade amount, like 10,000.`.
- **Custody (`p1c-custody`).** `5000`, then `1` gets `8/8 Confirm this friend.`, `Signal number: +910000000003`, `Display name: Ravi`, `Nickname: Ravi`, `Base premium: 3%`, `Introduced by: Asha`, `Referral share: 2.5%`, `Default trade amount: Rs. 5,000`, `Custody mode: custody`, `1. Confirm`, `0. Go back`.
- **Confirm (`p1c-confirm`).** `1` gets `Ravi added.`, `Total friends: 2`, and the Friends rows. Ravi receives the invitation in [add-p1.md](./add-p1.md) with `Hi Ravi,`, `Your base premium is 3%. It drops as you buy more over 30 days.`, and `Reply with the menu numbers, pay in fiat, and I hold your sats until you ask for them. Anything else you type stays a normal chat with me.`.
- **Check the record.** `$B db "select nickname, referring_p1, referral_share, custody_mode from p1;"` shows `Ravi|1|250|custody`.
- **Onboard.** As Ravi: `trade`, `SIP`, `4 years`, `Bitcoin only`, `Signal only`. The fifth disclaimer ends `Reply: You hold it`. `You hold it` gets `You're set. trade or buy opens the menu. Anything else stays a chat with me.`.

## Gotchas

- Add's friend list is sorted by nickname. Open a friend's list is in the order P2 added them. Row numbers can differ between the two.
- A lone `0` on the share prompt is Back, not 0%.
- The introducer gets no message.
