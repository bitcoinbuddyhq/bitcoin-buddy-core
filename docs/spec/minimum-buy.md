# Default minimum buy

## Set the default minimum buy

P2 sets the default minimum buy. It is one fiat amount for the desk ([ADR-0018](../adr/0018-record-premium-and-default-trade-amount-on-add.md)). A P1's default trade amount is not part of this. Opening a sale is not part of this.

P2 confirms a fiat amount. That amount is the default minimum buy. A later confirm replaces it.

Seeded: P2 confirms `1000`. The default minimum buy is `1000`. P2 confirms `2500`. The default minimum buy is `2500`.

## Seams

### `set_default_minimum_buy`

`bitcoin_buddy::application::minimum_buy::set_default_minimum_buy`

The test waits until Specify is done ([roadmap](../roadmap.md)).

P2 confirms `1000`. The default minimum buy is `1000`. P2 confirms `2500`. The default minimum buy is `2500`.
