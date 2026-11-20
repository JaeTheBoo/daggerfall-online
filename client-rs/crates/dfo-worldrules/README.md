# dfo-worldrules

The src/world rules the drawing crates handed back (`/mnt/project-files/rust-client/rules-skipped-world.md`): the parts
of src/world the client shows or predicts and that build no mesh, picture or sound. Every module names the JS file it
ports. `conformance/wrules.fixture.mjs` runs each `conformance/wrules/<part>.mjs` against the real JS and writes
`fixtures/wrules/<part>.json`; `cargo test -p dfo-worldrules` holds every case to it. Fixtures past the Bay are in every
part keyed by map pixel (TAMRIEL-WIDE).

`notes/a.md` and `notes/b.md` list, file by file, what the gate, ketch, arena, Abyss, card and witch modules and the
sea floor, fish, interior, delve and town-look modules ported, skipped and leave to the client.

## Ported here (modules in `src/`)

| Module | JS | What |
|---|---|---|
| `spawned` | world/spawnedDungeons.js | the spawn roll, kind and thinning, the map id (the world's spawn lane past the Bay), the template pick and filter, the clearance, the sight line, the clocks and the ledger (`wire_row` is the `dg` word the client sends) |
| `dungeon_end` | world/dungeon/dungeonEnd.js | a dungeon's far end, and the farthest a walk reaches |
| `dungeon_label` | world/dungeon/dungeonLabel.js | the made places, the size class, the tier label |
| `entrance` | world/locationEntrance.js | the start markers, the side pick, the landing, the location-type options |
| `ground_align` | world/groundAlign.js | the two ground aligns |
| `place_ids` | world/placeIds.js, world/etherPlaces.js | a made place's id; an isle's place's id, index and cell |
| `kernel_line` | world/water/kernelSea.js | `kernelLine` over a sea test the caller hands in |
| `deep_water` | world/deepWater/deepWaterRuntime.js | the load-grace clock, as one value the host owns |
| `doors` | world/interior/doorsToNowhere.js | which doors open onto nothing, and the sealed door's line |
| `horses` | world/standingHorses.js | the horse flats, a horse's yaw and seed |
| `static_buildings` | world/staticBuildings.js | a building's box and which one a hit point falls in |
| `castle_seats` | world/capitalCastles.js | CASTLE_SEATS, castleSeatOf, the re-seated faction and flat |
| `past_bay` | world/pastBayPlaces.js | the bins of places past the Bay and the rectangle read |
| `yards` | world/merchantYards/merchantYardSites.js | the placing grid, the exits' field, one yard's place by the law, both yards and the crafts', kept sites, carving the walkers' grid |
| `made` | world/gate/gateArena.js, world/ketch/ketchShip.js | the court's lines, the way home's fade, door and landing, the way in's step, the floor clamp, the made locations and blocks |
| `gate`, `ketch`, `arena`, `sd`, `cards`, `witches` | see notes/a.md | |
| `underwater`, `fish`, `interior`, `delve`, `town_look` | see notes/b.md | |

## Skipped, and why

Already ported elsewhere: `npcFlatArchives.js`, `natureArchives.js` (dfo-tail decor/law.rs); `buildingSummaries.js`
(dfo-arena arena/moves.rs); `propBodies.js` (dfo-scene); `egRoomModel.js` egRoomsOf, egClimbZones, egClimbKeep
(dfo-netrest elite/hall.rs); YARD_FOOT (dfo-scene merchant/models.rs); the gate's night plans, courts and yaw, the
ketch's deck and words (dfo-events, reused by `made`); the dungeon tiers' words (dfo-realm); `hash32` has private
copies in dfo-scene, dfo-sysa and dfo-society (one more in `js.rs`: dedupe at merge).

Left to the hosts or the drawing crates (no rule the client shows or sends):
- spawnedDungeons.js `pathFreePixel`, `spawnPlateauFloor`, `plateauDry`, `spawnGroundDry`, `createSpawnGround`,
  `spawnedLocationCentreLocal`: they read the terrain's woods and road layers (dfo-terrain). `synthesizeDungeonLocation`:
  a location object's clone with the pixel's longitude and latitude (the scene's records).
- dungeonLabel.js `dungeonSizeOnline`: asks smallerDungeons.js's size law, which builds the dungeon; the caller hands
  the built block count to `dungeon_tier_label`.
- kernelSea.js `createKernelSea`: samples the terrain kernel and landforms (dfo-terrain).
- etherPlaces.js `etherPlaceIsle`, `etherPlaceRows`, `etherTemplates`, `etherTemplateOf`, `synthesizeEtherLocation`: the
  isles' map (dfo-terrain ether.rs) and the scene's location records.
- capitalCastles.js `castleKeeps`, `castleBlockOf`, `registerCastleBlocks`, `capitalCastleBlocks`, `capitalCastleDungeon`:
  block copies for the dungeon loader (the scene's).
- gateArena.js `withCourtLights`, `courtLights*`, `courtBraziers`, `buildCourtModel`, `courtFloorTris`, `walkSlabs`,
  `slabRise`, `slabMatrix`, `buildWalkSlabModel`, `courtSpireAxes`, `courtOpenings`: the court's drawing (dfo-scene
  gate/arena.rs). `gateArenaBlocks`/`ketchShipBlocks` are a block file wrapper: `made_block_index` answers their names.
- deepWaterTransients.js: the spawners' object list, host bookkeeping (dfo-terrain deepwaters names it).
- doorsToNowhere.js `sealDoorsToNowhere`'s object walk: the host hands in the doors (`doors_to_nowhere`).
- standingHorses.js `createStandingHorses`: the 3D rig and its budget (drawing).
- Drawing helpers the first list held: `shipRefit.js` (the ship refit's block records), `iliacCloth.js` (card poses),
  `oceanHolesMiasma.js` (particles), `familyBodies.js` (peer bodies), `billboardXml.js` (billboard scale registry),
  `imperialFabricSites.js` (the Imperial City's fabric data), `curatedPeople.js` (a temple summoner patched into a block),
  `immersiveTravelGates.js` (a world-data layer on the gate blocks), `townLook`'s drawing parts (see notes/b.md).
- Host and thread glue: `tamrielRoadsClient.js`, `tamrielRoadsWorker.js`, `imperialPrebuildClient.js` (worker pools;
  the roads are dfo-terrain's), `roadsCache.js` (IndexedDB), `natureWire.js` and pastBayPlaces.js `pack`/`unpack`
  (thread transport), `tamrielAtlas.js` (a tile cache over the host's place law), `spawnGroundPlace.js` (host glue),
  `capitalWalks.js` (carves the capital's nav grid, the city host's), `pixelKeys.js` (a string cache; Rust formats the
  key), `curatedRecords.js`/`curatedInstall.js` (curated block data for the loader).
- merchantYardSites.js `townGroundSteps`, `yardLaw`, `yardSitesOf`, `yardMeasuresSteps`, `placedModelBox`: they read
  the city nav grid (world/city/cityNavigation.js), the town's plan (world/urban/townFabric.js) and the layout's
  models; the town host fills `YardGround`'s layers from them.

## DEAD?

- `world/imperialPrebuildWorker.js`: in /mnt/project-files/rust-client/dead.txt (reached from neither src/main.js nor
  the servers). Not ported.

## CLIENT-DECIDES

- world/spawnedDungeons.js:430 `createSpawnLedger`: each client keeps its own spawn clocks and tells its cell
  (`wire_row`); the cell min-merges what players say. The server would need to own the first entry and first clear of
  each spawn (stamp them itself when a player enters or empties one) instead of taking the client's clock.
- world/locationEntrance.js:107 `pickLocationSide`: the client rolls the side it lands on. A position, not an outcome;
  listed because the roll is the client's. The server would need nothing unless arrivals are contested.

- world/superDungeon/sdDungeon.js `superFoeLevel`, `scaleSuperFoe`, `SUPER_LOOT_OPTS` (src/sd/dungeon.rs): the page
  that builds a Super dungeon sets its foes' level (scenes/dungeonContext.js:1126, :1533), health and damage
  (systems/dungeon/foeMarks.js:31) and loot odds (scenes/roomBaseRoll.js:65). The server would build those foes and
  roll their loot itself.

See notes/a.md and notes/b.md for the rest; each ported module's doc names its own.
