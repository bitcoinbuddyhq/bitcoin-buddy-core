# P2 enters the mining fee only when Electrum is off

With the Electrum plugin off, P2 sends every payout by hand and enters its on-chain fee, including a self-custody payout. Those payouts do not call Electrum. With the plugin on, BB tells the local Electrum daemon to send the payout, the on-chain fee is the one Electrum reports, and BB does not ask P2 for that fee. P2 still acknowledges the broadcast.

## Considered options

- Always ask P2 for the fee. Electrum would already have paid it.
- Always take the fee from Electrum. With the plugin off there is no daemon to ask.
