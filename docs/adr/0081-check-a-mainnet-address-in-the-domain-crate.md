# Check a mainnet address in the domain crate, with bech32 and sha2

A P1's purchase, a send-now external sale, and the custody-reserve payout each go to an address, and sats sent to a mistyped one are lost. The lot ledger takes an address only as a type whose one constructor checks that it is a mainnet address ([GLOSSARY](../../GLOSSARY.md)), so no screen or command can skip the check. The domain crate, which had no dependencies, takes `bech32` for `bc1` addresses and `sha2` for the checksum of `1` and `3` addresses. Both were already in the binary.

## Considered options

- Checksums written by hand in the domain crate. The crate keeps no dependencies, but a mistake there sends sats to an address nobody holds, and the two crates are maintained and tested.
- A check at each prompt, with the lot ledger taking text. A screen added later can leave it out.
- `bc1` addresses only. P2 chose to accept `1` and `3` addresses too, because some exchanges still give a P1 one of those to deposit to.
