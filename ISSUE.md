# Issues

Open questions to settle later.

## 1. Which Signal numbers does Add reject?

Settle this before Code item `add-p1`.

`+91000000` is accepted as a Signal number. It has the shape that [messaging](docs/spec/messaging.md) states, `+`, then 1 to 15 digits, the first not `0`. It is too short for India. [P1](docs/spec/p1.md) does not say which Signal numbers Add rejects.

Proposal:

- `SignalNumber` keeps checking the shape only. The signal-cli adapter drops a message whose sender does not parse, so a country rule there could drop a P1's messages.
- The Add prompt checks the length. A number that starts with `+91` has exactly 10 more digits. Any other number gets the shape check only. A rejected value repeats the prompt, as [menu](docs/spec/menu.md) states.
- The check is length only. Every seeded number has a `0` after `+91`, so a check for real Indian mobile numbers would reject them all.

Not settled:

- Whether a P1's number can be outside India.
- Whether Add's confirm shows the whole number. No format check catches a wrong digit in a number of the right length.
