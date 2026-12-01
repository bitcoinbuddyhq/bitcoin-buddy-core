# The bot runs as P2's own Signal account

BB could reach P1s from a Signal number of its own. The bot runs as P2's own Signal account instead, and signal-cli is a linked device of that account, with P2's Signal app as its primary device ([messaging](../spec/messaging.md)). A P1 trades in the chat that is already the friendship with P2 ([ADR-0038](0038-numbered-signal-menus.md)), no P2 keeps a second number, and P2 commands BB in Note to Self with no login and no setting for P2's number.

## Considered options

- A separate Signal number for the bot. BB would receive only the messages sent to it, and a fault or a block would leave P2's own account alone. Each P1 would get a second chat apart from the friendship, each P2 would get, register, and keep a second number, and BB would need a login or a setting to know P2.
- signal-cli as the primary device. Its `register` command unregisters P2's Signal app, so P2 would type in Note to Self from another linked device.

## Consequences

What it costs P2:

- signal-cli receives every message P2 sends or receives, including from Signal groups and from people who are not P1s. BB drops what it does not answer.
- BB replies as P2, so a fault in BB speaks in P2's name. signal-cli's loopback port asks for no login, so any app on the phone that reaches it can read every message signal-cli receives and send as P2.
- Signal's terms list auto-messaging as impermissible. A block or a rate limit on BB's sends falls on P2's own account.
- An alert BB sends in Note to Self, such as I've paid, reaches P2's Signal app as a message P2 sent, with no notification, unless the send sets signal-cli's `notifySelf`. No spec sets it yet, so P2 sees an alert only by opening Note to Self.
- P2 links signal-cli from the Signal app, and links it again whenever Signal or P2 unlinks it.
- Whoever can send from P2's account is P2 to BB.

What it costs a P1:

- Nothing in the chat tells BB's words from P2's.
- While a screen is open, a message meant for P2 can be read as its answer, such as a digit on the pay screen or a prompt's field ([menu](../spec/menu.md)).
- What a P1 writes to P2 as a friend reaches BB too.

## Rate limits

BB drops a rate-limited send and does not send it again ([messaging](../spec/messaging.md)). A P2 serves 20 to 30 P1s. P2's largest burst is an offer to every P1, then a reply to each P1 who answers, so it sends one P1 at most 2 messages.

As of December 2026, [Signal-Server](https://github.com/signalapp/Signal-Server)'s code puts one count limit on a one-to-one send, `MESSAGES`. It lets one account send 60 messages to one recipient and regains one each second. Those are the code's defaults, and Signal does not publish the values it runs. A sealed-sender send, which needs the recipient's profile key, skips that limit. Since [signal-cli 0.14.3](https://github.com/AsamK/signal-cli/blob/v0.14.5/CHANGELOG.md#0143---2026-04-22), a send such a limit refuses gets `RATE_LIMIT_FAILURE` with a `retryAfterSeconds` and no `token`.

Signal's spam check is not in that code, so what triggers it is unknown. When it refuses a send, signal-cli reports a captcha challenge with a `token`. In one [report](https://github.com/bbernhard/signal-cli-rest-api/issues/536), it refused a one-to-one send after two or three tries and offered a wait of 86400 seconds instead of the captcha. A timed retry cannot answer a captcha, and a 24-hour wait outlasts an offer, which expires 24 hours after its lot is offered ([offer](../spec/offer.md)).
