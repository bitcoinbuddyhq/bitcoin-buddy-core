# Net sats depend on whether the Electrum plugin is on

With the plugin off, P2 settles by hand, so the net sats are sats that have already arrived in an external wallet. With the plugin on, they are the amount P2 will send to a deposit address, an unused inventory-wallet address, and BB does not wait for those sats to arrive. Recording only arrived sats would make the plugin-on add wait on the chain. Entering the acquisition fee later does not change the figure ([ADR-0008](0008-a-later-fee-entry-does-not-change-net-sats.md)).
