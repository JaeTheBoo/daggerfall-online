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
