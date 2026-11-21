# dfo-rulesv

The rule gaps parity audit (d) (`/mnt/project-files/rust-client/parity-20261121d.md`) left after the rules8..16
crates. `conformance/rulesv.fixture.mjs` runs each `conformance/rulesv/<part>.mjs` against the real JS and writes
`fixtures/rulesv/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesv` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `market_goods` | src/systems/tradePack.js: the pack's wire, take, restore, give; goodItemOf; createMarketGoods (goods, good, goodName, receive) | `a_market_goods` |
| `death_screen` | src/ui/deathScreen.js: fallCurve, riseHint, DeathScreen (drop, tiltView, tick, restoreView, holdSeconds, canRise, respawnIn, input, the classic hint) | `b_death_screen` |
| `aurora_sky` | src/world/tamriel/skyrimAurora.js: auroraRoll, auroraNight, auroraNightBase, auroraNightStrength, auroraDark, auroraClear, skyrimRows, skyTheatreAt (the sea scan), auroraLatitude, auroraSky, auroraTarget | `c_aurora` |
| `gate_blows` | src/scenes/gate/gateHost.js frame's blow lines: standing, each body's wind-up cue, landing cue and verdict on my feet | `d_gate_blows` |
| `ambient_world` | src/scenes/ambientLifeHost.js: streamedWorld and benchWorld (ground, wet, roof, boxes), colliderRoof, builtBoxes; terrainSurface.js isOutdoorWaterTile | `e_ambient_world` |

## DONE

- src/systems/tradePack.js: `market_goods` (with `dfo_economy::trade_modes`, which already held tradeRefusal,
  packTradeRefusal, wagonLoadedHeld, wholeLot, unwire, offerWeight and fits). `take` lifts whole stacks only (shortcut:
  splitStack's fresh mint is not ported; the market always takes whole stacks).
- src/world/tamriel/skyrimAurora.js: `aurora_sky` (the land through `AuroraLand`; cases on the Bay, in Skyrim, at sea
  past it and off the grid).
- src/scenes/gate/gateHost.js: the blows' verdicts on my feet, `gate_blows` (proved by driving the real
  createGateHost). The rest of the host (looks, acts, shapes, lights, the gone's words) is DRAWING or dfo-hosts'.
- src/scenes/ambientLifeHost.js: the worlds the creatures read (water tiles, roofs, built boxes), `ambient_world`.
  wildlifeWord, the cast and the density are dfo-hosts `ambient`; createAmbientLifeHost's GL is DRAWING.
- src/ui/deathScreen.js: `death_screen`. Its `draw` is DRAWING (the enhanced face is dfo-ui-enhanced `talk::death`).

## PORTED ELSEWHERE

Rows audit (d) lists as "unported rule" that a crate already holds (each read):

- src/scenes/portHost.js stairRefusal, stairFeetY, folkOf, peopleOf, feetInPort, guardFor, nearFade, beamPuffs:
  dfo-hosts `sea::port`. Its `sites` and `lit` are the host's feed, not a rule (WIRING).
- src/systems/roomLoot.js judgeRoomClaim, composeRoomView, mergeRoomWord: dfo-rulesi `room_claims`; the dice:
  dfo-rulese `scenes::room_loot`.
- src/systems/bulletinBoard.js bulletinBoardRows: dfo-sysa `bulletin_board`.
- src/net/homeListingLaw.js homeListingsUnplaced: dfo-seats `home_listing`.
- src/world/ethericSea.js islesNear, isleByKey: dfo-arena `wild::ether`. src/systems/naval/tradeGoods.js mintGood:
  dfo-sea `cargo`. src/systems/naval/navalShips.js batteriesOf: dfo-sysb `naval::ship_knowledge`.
- src/systems/naval/harbourBook.js createHarbourBook: dfo-rulesh `harbour_book`.
- src/systems/smithItems.js craftedText: dfo-rulesd `systems::smith_items`. craftXpWords.js craftXpText: dfo-scenerules
  `ui::top::craft_xp_words`. src/net/chainLaw.js: dfo-rulesc `net::chain_law`. cookItems.js shareFeastWith: dfo-sysa
  `cook_items`.
- src/scenes/townWalkHost.js townPace: dfo-rulesj `town_walk_host`. src/systems/travel/townWalk.js carveNav,
  gatePassage: dfo-rulesc `systems::travel::town_walk`.
- src/world/spawnGroundPlace.js createSpawnGroundPlace: dfo-rulesj `spawn_ground`, dfo-rulesl `ground_place`.
  spawnStandHost.js spawnPastBayAt: dfo-rulesj `spawn_stand`. spawnedDungeons.js spawnsDungeon: dfo-worldrules
  `spawned`.
- src/systems/travel/travelLairs.js: dfo-rulesc `systems::travel::lairs`.
- src/systems/smithItems.js mintMarketPiece, asMinted (audit (d) names a marketMint.js, which no longer exists): dfo-rulesd
  `systems::smith_mint`.
- src/systems/item/itemIds.js lockedPiecesOf: dfo-rulesc `systems::item::item_ids`.
- src/world/atlas/atlasServed.js servedBlockOf: dfo-assets `atlas_served`.
- src/systems/lockpick/lockpickSounds.js createLockEar: dfo-audio `ears`.
- src/systems/horse/horseCart.js adoptYeet (its save half): dfo-trades `horse::cart`.
- src/systems/comeSailAway/comeSailAwayMap.js travelMapPicture, tamrielMapPicture, mapOverlay: DRAWING (dfo-rulesc
  `systems::come_sail_away::map` says so).
- src/scenes/ketch/ketchDeckHost.js resolveKetchArt: dfo-scene `ketch::art`.
- src/net/motherlodeBook.js: dfo-netrest `laws::books`.
- src/ui/revenantStarsWindow.js every rule export (rvnStarName ... rvnArtNote): dfo-scenerules
  `ui::top::revenant_stars_window`; its mount (the sky's DOM) is DRAWING.
- src/scenes/groundFrameHost.js groundFrameHeight: dfo-hosts `land::ground_frame`.
- src/world/capitalLane.js isCapitalPlaceId: dfo-society `lw_living_town`.
- src/ui/collections/wardrobeCatalogue.js and src/ui/workTab.js writs: the render track's dfo-app panels
  (`panels::netfeed_acct_wardrobe`, `panels::trade_rules::work`, on the rust-client-render-pkg branches).

Rows rules8..16 own (skipped here): guardSeesPlayer, captainLedger, navalOffice pages, harbourKeep's raster, ketch
palette (rules8 dfo-rulesn); homesGoneFrom, bayGuardOf, soundWeather, the WIRING rows (rules9 dfo-ruleso); legacy,
townEconBook, marketArrivals, mentor, bossTraits, craftDoor, gameStartQuests, keptWord, marks lines, localized book
lines (rules10 dfo-rulesp); fish, gather, hunt, foe traits, hitHand, pvpFightLeft, firmActMult (rules11); roads,
town meets, jungle storeys, static doors, hollowOf (rules12); chargen (rules13); hostCombat (rules14); tamrielPlaces
(rules15); guild powers, raid defenders, startWindow, capital skyline, Eltheric bakes, fog column (rules16).

## WIRING, DRAWING, SERVER-ONLY

The other audit (d) "unported rule" rows hold no rule of their own:

- src/scenes/shipyardHost.js's fleet, refits and crew pages: WIRING over the naval host's ledger (fleet.js is
  rules8's dfo-rulesn).
- src/scenes/treesHost.js's jungle door, src/scenes/landPropsHost.js's per-frame LOD and sway,
  src/scenes/oceanHolesHost.js's unlit discs, src/scenes/csaMapHost.js's pictures, the winter seafloor of
  src/scenes/deepWater/deepWatersHost.js: DRAWING. The road net and tracks landProps waits on are rules12's
  dfo-rulesr `road_network`.
- src/scenes/portHost.js `sites`, `lit`; src/scenes/poiHost.js's 4 ms stand budget; src/scenes/realmHomeHost.js
  openRealmBoot, createRealmSession; src/scenes/instanceDoor.js atDoor; src/scenes/rocketHost.js anchor;
  src/scenes/regionChaseHost.js bandHear, seaRaidHear: WIRING (rules9's dfo-ruleso README reads each).
- src/scenes/quest/questFoeHost.js bindQuestFoeHost, placeFoeEnv: SERVER-ONLY (the server places quest foes).

## CLIENT-DECIDES

- `gate_blows::BlowMarks::step`: src/scenes/gate/gateHost.js:253, a host blow judged on my machine lands on me.
