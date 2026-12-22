# Add a P1 and onboard them

P2 adds a P1 through Friends, then Add, in 8 steps. Confirm records the P1 and sends them an invitation. The P1 types `trade` or `buy` and answers 5 disclaimers, each with its typed reply. After that, `trade` or `buy` opens the P1 menu.

## Sub-features

- `add-steps`: the 8 Add steps, each with its `n/8` prompt.
- `add-confirm`: Confirm records the P1 and replies `<nickname> added.`.
- `add-invite`: the new P1 receives the invitation.
- `onboarding`: the 5 disclaimers and `You're set.`.
- `p1-menu`: `trade` opens the P1 menu after onboarding.

## How to get to it (user POV)

- P2: `menu`, then `4` (Friends), then `1` (Add).
- P1: the invitation, then `trade` or `buy`.
- P1, after onboarding: `trade` or `buy`.

## Driving it with bb.sh

Preconditions:

- A fresh launch. `+910000000001` is not a P1.

- **Listen as the P1.** Run `$B listen +910000000001`. It prints `listening as +910000000001`.
- **Open Add.** Run `$B say +910000000000 menu`, then `4`, then `1`. P2 gets `1/8 Enter the Signal number, with the country code, like +91 00000 00000.` and `0. Go back`.
- **Fill the steps.** Send each value as P2 and check P2's reply:
  - `+91 00000 00001`: `2/8 Enter the display name. They see this name.`
  - `Asha`: `3/8 Enter the nickname. Only you see this name.`
  - `Asha`: `4/8 Enter the base premium as a number from 1 to 5, like 3.`
  - `2`: `5/8 Did anyone refer Asha?`, then `1. Yes`, `2. No`, `0. Go back`.
  - `2`: `6/8 Enter the default trade amount, like 10,000.`
  - `10000`: `7/8 Choose the custody mode.`, then `1. Custody (You hold sats on their behalf)`, `2. Self-custody (You send to their wallet)`, `0. Go back`.
  - `2`: `8/8 Confirm this friend.`, then `Signal number: +910000000001`, `Display name: Asha`, `Nickname: Asha`, `Base premium: 2%`, `No introduction`, `Default trade amount: Rs. 10,000`, `Custody mode: self-custody`, `1. Confirm`, `0. Go back`.
- **Confirm.** Run `$B say +910000000000 1`. P2 gets `Asha added.`, `Total friends: 1`, and the Friends rows. `+910000000001` receives `Hi Asha,`, `You can now buy bitcoin from me, right here in Signal.`, `Your base premium is 2%. Your premium drops as you buy more over 30 days.`, `Reply with the menu numbers, pay in fiat, and your sats go to your wallet. Anything else you type stays a normal chat with me.`, and `Type 'trade' or 'buy' to begin your bitcoin journey.`, with a blank line between each.
- **Check the record.** Run `$B db "select signal_number, display_name, nickname, base_premium, default_trade_amount, custody_mode, deactivated from p1;"`. It prints one row: `+910000000001|Asha|Asha|200|10000|self-custody|0`.
- **Onboard.** Run `$B say +910000000001 trade`. The P1 gets `Asha, welcome to bitcoin.`, a blank line, and `1/5 ...` ending `Reply: SIP`. `trade` or `buy` on a later step shows that step again. Then send as the P1:
  - `SIP`: `2/5 ...`, `Reply: 4 years`
  - `4 years`: `3/5 ...`, `Reply: Bitcoin only`
  - `Bitcoin only`: `4/5 ...`, `Reply: Signal only`
  - `Signal only`: `5/5 You hold your bitcoin. Lose the key, lose the bitcoin.`, `Reply: I hold it`
  - `I hold it`: `You're set. trade or buy opens the menu. Anything else stays a chat with me.`
- **Check onboarding.** Run `$B db "select * from onboarding;"`. It prints `1|5`.
- **Open the P1 menu.** Run `$B say +910000000001 trade`. The P1 gets `1. Buy`, `2. Check bitcoin price`, `3. Purchases`, `4. FAQ`, `5. More`, `0. Back to chat`.

## Gotchas

- Run `listen` before Confirm, or the invitation reaches no terminal and is lost.
- The Signal number prompt ignores spaces, hyphens, and parentheses, and the confirm shows the number without them.
- The base premium prompt takes a bare number. `2%` repeats the prompt.
- The fifth disclaimer depends on custody mode. Custody is `I hold your bitcoin until you ask for it.` with `Reply: You hold it`.
- P2's transcript also shows the P1's `trade` and each reply, because the bot is P2's account. Read the P1's section of `say` output for the P1's screens.
- A number that is not a P1 gets no reply: `say` ends with `(no reply to <number>)`, and P2's section shows the text it sent.
- [baselines/p1-asha.txt](../baselines/p1-asha.txt) plays this recipe through onboarding: `$B play .agents/skills/verify-bb/baselines/p1-asha.txt`.
- Nicknames are unique, ignoring case. A second run of this recipe on the same launch needs another nickname and another number.
