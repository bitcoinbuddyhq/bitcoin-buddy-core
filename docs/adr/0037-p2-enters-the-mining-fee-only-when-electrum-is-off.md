# P2 enters the mining fee only when Electrum is off

With the Electrum plugin off, P2 sends every payout by hand and enters its on-chain fee, including a self-custody payout. The specified payouts do not call Electrum. With the plugin on, the on-chain fee is the one Electrum reports, and BB does not ask P2. Directing Electrum to build and send that transaction stays under Not scheduled ([ADR-0006](0006-build-payout-transactions-in-rust.md)).

## Considered options

- Always ask P2 for the fee. Electrum would already have paid it.
- Always take the fee from Electrum. With the plugin off there is no daemon to ask.
