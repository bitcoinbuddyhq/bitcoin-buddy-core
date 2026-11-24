---
status: amended by ADR-0067
---

# P2 enters the on-chain fee only when Electrum is off

With the Electrum plugin off, P2 sends every payout by hand and enters its on-chain fee, including a self-custody payout, without calling Electrum. With the plugin on, BB tells the local Electrum daemon to send the payout, records the on-chain fee Electrum reports without asking P2 for a fee, and P2 still acknowledges the broadcast.

## Considered options

- Always ask P2 for the fee. Electrum would already have paid it.
- Always take the fee from Electrum. With the plugin off there is no daemon to ask.
