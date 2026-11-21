# dfo-rulesk

The net, realm and trade rules the scene hosts handed back. `conformance/dfo-rulesk.fixture.mjs` runs each
`conformance/dfo-rulesk/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesk/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesk` holds every case to it.

## DONE

| Module | Ports | Conformance part |
|---|---|---|
| `hit_spell` | src/net/wire.js hitSpellFields, and castSpellOf with the hit's five range types (dfo-wire's copy is private and holds the cast frame's two) | `a_net` |
| `commission` | src/net/writLaw.js commissionFilledBy | `a_net` |
| `realm_deeds` | src/systems/online/onlineHomes.js realmDeedAt, realmDeedsOf, holdRealmDeeds, homeClaimLayout (the deed and layout halves are dfo-seats' and dfo-sysa's) | `b_realm` |
| `stowed` | src/scenes/realmHoldHost.js stowedKeysOf (possessedItemLists and ledgerKeyOf are dfo-rulesc's) | `b_realm` |
| `realm_refusal` | src/systems/realmSaves.js realmRefusalText (accountRefusalText is dfo-net's) | `b_realm` |
| `starts_begin` | src/scenes/startsHost.js createStartsHost: the rule inside `begin` (startNow, open, zoneShut, bayQuest, the quest handed over, the no-site line, the commission after a refused start) | `c_starts` |
| `wild_hides` | src/scenes/world.js wildHidesPlayer (the host's `wildHides`) | unit tests only: a closure inside world.js, not importable |

## PORTED ELSEWHERE

- src/net/gsSheet.js gsSheetOf: `dfo_sheet::gs_sheet::gs_sheet_of`.
- src/net/homeListingLaw.js homeListingsUnplaced: `dfo_seats::home_listing::home_listings_unplaced`.
- src/systems/region/marketHubs.js createMarketHubs: `dfo_realm::region::market` (`MarketHubs::get`, `market_hubs_of`).
- mintMarketPiece (src/systems/smithItems.js): `dfo_rulesd::systems::smith_mint` (`mint_market_piece`).
- src/systems/tradeModes.js tradeRefusal: `dfo_economy::trade_modes::trade_refusal`.
- src/scenes/pvpFlagHost.js pvpFightLeft: `dfo_arena::pvp::flag` (`fight_left` on the flag host's state; the module
  wrapper's 0 for no host is the caller's `Option`).

## NOT REACHED

- src/systems/wild/wildZone.js has no `wildHides`: the rule is world.js's closure, ported as `wild_hides`.
- The rest of src/systems/realmSaves.js, src/systems/online/onlineHomes.js, src/net/writLaw.js and
  src/scenes/startsHost.js lies outside this item (the flag-backs named single functions).

## CLIENT-DECIDES

None: every rule here shows or predicts; the service holds the deeds, and the host's machine starts the quests.

## What stays the host's

- The waits on the land's trace and the world, the move into the start dungeon and the quest machine (startsHost.js).
- The homes service's `holdDeed` call (`hold_realm_deeds` takes it as a closure), and the layout world (`LayoutWorld`).
