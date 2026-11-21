# dfo-rulesab

The spawned ground: whether a spawned ruin or a country place on a map pixel stands on dry ground, and whether a
pixel is off every path. dfo-worldrules `spawned` left these to the hosts because they read the terrain; here they
read it through dfo-terrain's `Kernel` (sampleKernel's terms) and `HeightSource`, and the network through
dfo-terrain `pathdata::Paths`. `conformance/dfo-rulesab.fixture.mjs` runs each `conformance/dfo-rulesab/<part>.mjs`
against the real JS and writes `fixtures/dfo-rulesab/<part>.json` as `[name, args, answer]` cases; `cargo test -p
dfo-rulesab` holds every case to it. No fixture reads ARENA2: the height map is made off hash32, and each case
carries the windows the JS kernel read, which the Rust test hands out again.

| Module | Ports | Conformance part |
|---|---|---|
| `spawn_ground` | src/world/spawnedDungeons.js `spawnPlateauFloor`, `plateauDry`, `SPAWN_DRY_ELEVATION`, `DRY_COLUMN_STRIDE`, `DRY_MARGIN` | `a_plateau` |
| `spawn_ground` | src/world/tamrielCountry.js `createCountryGround` (`CountryGround`: the seam dfo-rulesy `CountryRoll::ground` takes, as `&\|x, y\| g.dry(x, y)`) | `a_plateau` (and a cache test) |
| `spawn_ground` | src/world/spawnedDungeons.js `spawnGroundDry`, `createSpawnGround` (`SpawnGround`; the Ghostfence and lava tests come in as closures, the test feeds dfo-rulesj's frames) | `b_ground` |
| `spawn_ground` | src/world/spawnedDungeons.js `pathFreePixel` (`path_free_pixel` over `Paths`, its `past` the road layer past the Bay) | `c_paths` |

Every part checks pixels past the Bay as well as on it: the height blocks west of it (-300, -50), east and south of it
(1200, 600) and across its corner (995, 495); the Ghostfence's and Red Mountain's lava pixels in Morrowind; and the
road layer's roads and tracks past the Bay's edges.

## Each JS file's end

DONE
- src/world/spawnedDungeons.js: `spawnPlateauFloor`, `plateauDry`, `spawnGroundDry`, `createSpawnGround`,
  `pathFreePixel` (`spawn_ground`). `spawnGroundDry`'s `kernelOf` argument only counts reads for the JS pins.

PORTED ELSEWHERE
- src/world/spawnedDungeons.js: the roll, kind, map id, template, clearance, sight line and ledger are dfo-worldrules
  `spawned`'s. `spawnedLocationCentreLocal` and `synthesizeDungeonLocation` stay with the hosts that own the location
  records (dfo-worldrules `spawned` says so).
- src/world/tamrielCountry.js: everything but `createCountryGround` is dfo-rulesy `country`'s.

## CLIENT-DECIDES

None. The dry test reads only the height map, which every client holds alike, so every client agrees where a spawn
stands; nothing here rolls a die or changes game state.
