# Saleable sats exclude every sale allocation

Closed at loss on an open or offered lot asks whether any sats remain that a sale or an external sale on that lot could take. Saleable sats are the lot's net sats with no sale allocation, so an open sale's allocation is not saleable. While an open sale remains, the lot is not closed at loss: a cancellation returns the allocation to saleable sats, and a confirmation recovers the sale's fiat.

## Considered options

- Count an open sale's sats as saleable. A second sale could take the same sats.
- Close at loss once saleable sats hit zero, whatever open sales remain. That ignores cancellation, which already returns a closing lot to open.
