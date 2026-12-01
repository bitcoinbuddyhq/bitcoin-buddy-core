# Fetch spot inside the message's write

Check bitcoin price is the first screen that needs a fact from outside BB, and [ADR-0075](0075-a-messages-screen-reply-and-lot-events-share-one-write.md) puts a message's screen and reply in one SQLite write. BB asks the price oracle for spot through a sync port, inside that write, and keeps the spot it gets in the same write. BB is its database's only connection and answers one message at a time, so the held lock delays no other writer, and an async fetch would answer nothing sooner.

## Considered options

- An async port, with the write dropped when a screen needs a fetch, and the message answered again once the fetch returns. `Bb` and every test that calls it would turn async, and each message could run twice, for no reply sooner while BB answers one message at a time.
- An async fetch before the write, for the messages a list says need spot. That list would repeat the menu's routing.

The HTTP price oracle in [ADR-0003](0003-phone-stack.md) bounds its fetch with a timeout, because BB answers no message while a fetch runs.
