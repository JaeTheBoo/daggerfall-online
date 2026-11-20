# dfo-rulesc

The client rules still left outside the scenes, the UI, the world and the drawing. The triage of the 489 files this
crate was given is `/mnt/project-files/rust-client/rulesc-triage.md`: RULE files are ported here, DRAW and SOUND files
belong to the drawing thread, DATA files are read where a rule needs them.

`conformance/rulesc.fixture.mjs` runs each `conformance/rulesc/<part>.mjs` against the real JS and writes
`fixtures/rulesc/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesc` holds every case to it.

## net (src/net)

## systems A (quest, questlines, travel, map, item, spell, card, bounty, settings, roleplayRealismItems)

`src/systems/{travel,map,item,spell,quest,settings}`, each module tested against the JS by a `tests/sys_a_*.rs` over
`conformance/fixtures/rulesc/a_*.json` (written by `conformance/rulesc/a_*.mjs`).

Ported:

- travel: townWalk (not its sliced runners), travelBands, landPieces (with tamrielLandPieces' labelLand), travelViewFilters,
  travelPaths, travelDungeons, travelFarPlaces, travelGovernor, travelPorts, travelMapState, travelPathMode, travelLairs,
  seaMark, regionChase, freePull, pastBayTravel (not portalLandAt), journeyLine, seaAsk.
- map: mapWaypoints. settings: settingsText.
- item: possessedItems, itemIds (not tradeHeldNotice, setStowedKeys, carriedPieces), itemLock, itemJunk, itemBound,
  itemKinds, itemDiscard (a counted face's service ask is the host's), knownItemsOnly.
- spell: spellActs (the book's edit, the made index and rows, the curse's book), identifyRefund.
- quest: onlineGuard, castMarkers (not layMadeBuildingMarkers), questGuidance, questPatches, localizedQuest (its parse).

Skipped, already in a crate: questResource, qlState, qlFamilies, qlEliteFoe, symbol, questStamps (dfo-quest);
itemTemplatesData, lawLeafRows (dfo-items); chaseYields (dfo-sysb); pickNearPlaceMiddle (dfo-travel).

Skipped, DRAW or host: rriIndex (the paper-doll sprite table), itemDye (icon dye colours), planSlices (a frame
scheduler), landPiecesKept (an IndexedDB cache), videoQueue, craftDoor, heldOut, bookActs, curseBookAsk, cardPackAsk
(async act wiring and timers).

CLIENT-DECIDES (ported; the server should own them):

- `src/systems/spell/spellActs.js:212` editSpell and `:263` curseSpells: the judge reruns them on its copy.
- `src/systems/item/itemDiscard.js:53` discardItem: the pack loses the piece; the realm needs the destroy as an act.
- `src/systems/item/itemIds.js:118` stampItemIds: the page mints piece ids; the realm should mint or check them.
- `src/systems/travel/travelBands.js:125`, `:139`, `:151`: a band's size, level and mates from its seed; the server
  needs the same seeds to judge a fight.

## systems B and the rest (src/systems, characters, combat, player, ai, formats)

Under `src/systems`, each module names its JS file. Tests are `tests/sys_b_*.rs`; parts are `conformance/rulesc/b_*.mjs`.

**Ported** (33 files):

| Rust | JS |
|---|---|
| `tamriel_fauna` (+ `tamriel_fauna.json`) | tamrielFauna.js |
| `physical_items` | physicalItems.js |
| `discovery` | discovery.js |
| `season_book`, `port_books`, `books_data` | seasonBook.js, portBooks.js, booksData.js |
| `decor::rooms` | decor/decorRooms.js |
| `come_sail_away::{map, boat_menu, pixel, actions, load_wind}` | comeSailAwayMap.js, csaBoatMenu.js, csaPixel.js, comeSailAwayActions.js, csaLoadWind.js |
| `naval::{ether_ships, naval_law, plunder, boarding}` | etherShips.js, navalLaw.js, navalPlunder.js, navalBoarding.js |
| `sea::{events, vaults, spoils}` | seaEvents.js, seaVaults.js, seaSpoils.js |
| `survival::{status, switch, loot, env}` | survival/status.js, switch.js, loot.js, env.js |
| `town::watch` | town/townWatch.js |
| `deep_water::player`, `revenant::voice` | deepWater/deepWaterPlayer.js, revenant/revenantVoice.js |
| `absorption`, `clothing_standing`, `potions` | absorption.js, clothingStanding.js, potions.js |
| `unload_guard`, `shell_updates`, `standing_pieces`, `rarity_tier` | the files of the same names |

**Parts the host keeps.** The land reads behind fauna bands past the Bay. The isles of the Eltheric Ocean are handed
in by closure: dfo-terrain has them, but it pulls in wgpu. A ship's captain name comes from the name banks. Each
spell's cost and school come from dfo-magic. Layout stamps and quest names are traits. Ship damage, festival dates
and item templates are the host's too.

**Skipped, already in another crate.** revenantCompanions.js is in dfo-tail. `MOBILE`, `MUSTERS` and `musterOf` are
in dfo-sea crew. `dressClassOf` is in dfo-loot.

**Skipped, wiring or platform.** appStorage.js, ownGlyphs.js, realmActRules.js, containerLoot.js, tongueDoor.js and
courtRulesDoor.js. portalActs.js and stationFeeActs.js are realm act rules over pieces not yet in Rust. harbourBook.js
samples the streamed terrain.

**DRAW and SOUND, not ported.** shipBuildsKept.js (a mesh cache) and playerDeath.js (the death camera and cry). From
physicalItems.js: the texel crops and the rarity rim's colour. From comeSailAwayMap.js: the map pictures, the
overlay's quads and the colours.

**Not yet ported** (29 files): topicTree, smithItems, chargenSession, thunderlock, packWatch, testRoom,
foraging/foragingInstall, campEncounters, serviceActs, serverFields, pistolet, decor/decorItems,
comeSailAway/comeSailAwayItems, town/townSeats, spoilHome, wild/wildRemainsWaypoint, deepWater/deepWatersFishItems,
courtActs, town/townEcon, ayleidStones, decor/homeStranded, trainAct, eliteGates/spireKit, revenant/errandServed,
comeSailAway/peaceWay, eliteGates/egLordArms, decor/decorFavourites, decor/homeDecorCap, deepWater/deepWatersFishRows.

**CLIENT-DECIDES.** These are ported, but the server should own the outcome:

- `src/systems/discovery.js:345` discoverRandomLocation: which place a roll reveals.
- `src/systems/town/townWatch.js:157` (the countdown roll): when the guards come.
- `src/systems/survival/loot.js:77` corpseFood: the food a corpse carries.
- `src/systems/naval/navalLaw.js:98` lawOf: the crimes, notoriety and rewards an act at sea brings.
- `src/systems/naval/navalPlunder.js:82` holdKeys and drawHold: a taken ship's hold.
- `src/systems/naval/navalPlunder.js:141` choiceEffect: what a deck choice gives.
- `src/systems/sea/seaEvents.js:126` stormStrikeOf: whether a storm strikes a ship.
- `src/systems/absorption.js:92` tryAbsorption: whether a target drinks a spell.
