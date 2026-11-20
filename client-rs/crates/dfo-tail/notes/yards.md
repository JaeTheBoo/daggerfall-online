# yards

`crates/dfo-tail/src/yards.rs` and `src/yards/*.rs`. Held to the JS by `conformance/tail/yards.mjs` and
`tests/yards.rs` (7 tests). The fixture is about 150 KB.

## Ported

- `src/net/yardCellLaw.js`: `yards/cell.rs` (cell of a key, cell ok, cell keys, the ask's reader).
- `src/net/yardRange.js`: `yards/cell.rs` (tiers, `yard_range_of`).
- `src/scenes/yardCellSync.js`: the timings and `yardRetryMs`, in `yards/cell.rs`.
- `src/net/yardPush.js`: `yards/push.rs`. The `YardPush` struct holds the module state. The caller does the socket
  and the timer (`armed`, `fired`). `token_gate` is a copy of `wire.js` tokenGate.
- `src/systems/merchantYards.js`: `yards/merchant.rs`. This covers the kinds, `mix3`, the stall seed, the town and
  yard seeds, the keeper's gender and outfit, named after, the yard name, the counter (without `accepts`, which is
  `yard_buys_item`), the rows, the building key, the talk groups and the directory rows.
- `src/systems/shipyards.js`: `yards/shipyard.rs`. This covers the hulls, the ship's spec, the refit gold, her
  worth, the counter's buy and sale prices (offline and online), the sale refusal and the texts. The spec uses
  dfo-sea's builds, batteries, crew count, names and prices.
- `src/systems/yardActs.js`: the record readers (ships, cargo, a ship, crew, the record as the counter reads it),
  `hullCrew`, `keyPixel`, `cellOfRoom` and `portNear` (`seatNear`), in `yards/acts.rs`.
- `src/scenes/yardHeld.js`: the intents' arguments (`shipyardBuy`, `shipyardSell`, `shipRefit`, `cargoBuy`,
  `cargoSell`, `crewBuy`, `crewSell`), in `yards/acts.rs`.
- `src/scenes/homeYards.js`: the refusal texts, the constants and `yardLampSlot`, in `yards/home.rs`.
- TAMRIEL-WIDE: the port and place tests include pixels past the Bay ("1200,600", "1214,593").

## CLIENT-DECIDES

- `src/scenes/homeYards.js:649` yardWhyNot, and the lot geometry with it (yardLot, the foot, the roads): the page
  decides whether a yard piece may stand there. The service checks only the cap and the height.
- `src/systems/shipyards.js:112` and `:118` shipBuyPrice and shipSalePrice: offline, the page's counter prices the
  deal. Online, YARD_RULES (`src/systems/yardActs.js:156`) reprices it on the server's copy.
- `src/systems/shipyards.js:130` saleRefusal: the page refuses a sale before it asks.

## DEAD?

None. Every file has importers.

## Skipped

- `merchantYards.js` stableHorses and yardStock: there is no port of the horses' birth (horseCoats) or of
  steedValue.
- `merchantYards.js` townKeeper's name and race, and yardKeeper: there is no port of the name banks or the region
  folk. The gender and outfit are ported.
- `yardActs.js` YARD_RULES: the judge's rules, which run on the server.
- `yardActs.js` portOfPlace and goodRange: they need isleAt, crownOf and exchangeOf.
- `yardPush.js` hear's frame check (`validYardFrame`): it is in `yardWordLaw.js`, which is out of scope.
  `YardPush::hear` takes words that are already checked.
- `homeYards.js` lot geometry and lamps' rows (yardLot, yardWhyNot, footRects, edges, quads, yardLampOf,
  yardLampRows): the host reads the town's built models for it.
- `yardCellSync.js` createYardCellSync and `yardHeld.js`'s act calls: host code over the network.

## RULES-FOUND rows

- `homeYards.js`: the texts, the constants and the lamp slot are ported. The lot geometry is skipped (see above).
- `yardCellSync.js`: the timings and the retry wait are ported. The sync loop is host code.
- `yardHeld.js`: the intents' shapes are ported. The rest is act calls over the network.
- `shipyardHost.js`: SHIPYARD_PAGES and AT_HAND are ported. The rest is the window's host.

## Outside these files

- `token_gate` copies `wire.js` tokenGate. If dfo-wire becomes a dependency of dfo-tail, use its copy instead.
