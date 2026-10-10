# Keep referral commission in the inventory wallet at lock

Paying the referring P1 is outside lot lock, so lock does not send those sats. Referral commission sats stay in the inventory wallet as their own part of gross profit sats, separate from P2 profit sats. [ADR-0002](0002-lock-lots-at-exact-cost-recovery.md) had counted them as zero while the calculation was deferred; the calculation and the pay rule are still unsettled, and that does not make the commission zero.
