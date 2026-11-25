# Name a P1 in a lot event by BB's own id

A sale in a lot ledger names its P1, its row is never rewritten ([ADR-0059](0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)), and the sats P2 owes a P1 are read from those rows. BB names the P1 by an id it gives each P1 in the order P2 adds them, and the P1 record holds the Signal number, so a changed Signal number changes one record and no lot event.

## Considered options

- The Signal number. A P1 who changes it is a new P1, and the sats P2 owes stay under the old one.
- Signal's UUID. BB does not have it when P2 adds a P1 by Signal number, and it names a Signal account, not a person.
