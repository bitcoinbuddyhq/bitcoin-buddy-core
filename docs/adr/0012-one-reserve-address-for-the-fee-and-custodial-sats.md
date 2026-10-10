# Move custodial sats and the withheld fee to one reserve address

At lock, a lot's custodial sats and its withheld acquisition fee both leave the inventory wallet. They move together to one fresh external reserve address that P2 maintains. A separate address for the fee would split that payout, and the reserve is the address P2 already keeps; the fee is still P2's.
