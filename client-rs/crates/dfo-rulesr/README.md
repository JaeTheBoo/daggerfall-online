# dfo-rulesr

The rules the earlier rounds left as too large for their items: a region's roads past the Bay (and the road builder
under them), a town's meet across a pixel's edge, the jungle's storeys and roadside pairs, a front door's lock ladder,
and a Hollow's find over the world's scan. `conformance/dfo-rulesr.fixture.mjs` runs each
`conformance/dfo-rulesr/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesr/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesr` holds every case to it. Every part has cases past the Bay.

| Module | Ports | Conformance part |
|---|---|---|
| `road_network` | src/world/road/roadNetwork.js whole: `ROAD_DIALS`, `ROAD_TYPES`, `TRACK_TYPES`, `buildRoadNetwork`, `landComponents`, `nearestWithin`, `primEdges`, `stamp`, `route` | `a_roads` |
| `tamriel_roads` | src/world/tamrielRoads.js `tamrielRegionSteps` (`buildTamrielRegion`), `regionLattice`, `regionOf`, `regionAt`, `inCore`, `regionHasLand`, `regionLand`, `regionWanted`, `regionsByNearness`, `LAKE_MARGIN`, `REGION_APRON`, `REGION_CORE_W`, `REGION_CORE_H`, `LAND_LOOK` | `a_roads` |
| `town_meet` | src/world/terrain/townMeet.js `townMeetOf`, `applyTownMeets`, `meetLiftAt`, `townMeetsAbout` (`MeetsKept`), `MEET_REACH`, `MEET_MIN_M`, `MEET_SIDES` | `b_town_meet` |
| `jungle_roadside` | src/world/jungle/jungleRoadside.js `JUNGLE_PAIRS`, `pairRecord`, `turnXZ`, `JUNGLE_PAIR_MEASURES`, `PAIR_MEASURE_STEP`, `UNDER_TOP`, `UNDER_CELL`, `JUNGLE_ROADSIDE`, `EDGE_MIN`, `lowestDrawn`, `highestDrawn`, `standPairs` | `c_roadside` |
| `jungle_layout` | src/world/terrain/jungleNature.js `jungleLayout` past its tile pass (the graht-oaks, the pairs, the canopy, the understorey, the floor) | `d_jungle` |
| `static_door` | src/scenes/worldModes.js `activateStaticDoor`; src/scenes/doorBash.js `doorBash` | `e_door` |
| `hollow` | src/scenes/superDungeon/sdHost.js `createSdHost`'s `hollowOf` | `f_hollow` |

## Each JS file's end

DONE
- src/world/road/roadNetwork.js: the whole builder (`road_network`). dfo-terrain's cyrodiil_roads keeps its own pared
  router for Cyrodiil's trunks; this one is the full builder `tamrielRegionSteps` runs. PORTED ELSEWHERE: `DIR`,
  `DIR_DELTA` (dfo-terrain `arena_roads`). WIRING: `drainSteps` runs a step generator to its end; the Rust builder is
  one call.
- src/world/tamrielRoads.js: `tamrielRegionSteps` as one call (`build_tamriel_region`) and the region lattice.
  WIRING: the generator's yields (every `REGION_STEP_ROWS` rows, the builder's steps) are the page's budget when no
  worker builds; the Rust builds a region whole on its own thread. WIRING: `TAMRIEL_ROADS_VERSION`,
  `GROUND_ROLL_VERSION`, `regionKey`, `regionPrefix`, `inputsPrint`, `LEGACY_REGION_KEYS` key the browser's cache of
  built regions. NOT REACHED: `rollSpec`, `rollTypeAt` (the worker's spawn-type roll over the country and lair
  tables): not this item's, and no crate ports them yet.
- src/world/terrain/townMeet.js: whole (`town_meet`). The samples a town's pixel reads come in as a closure.
- src/world/jungle/jungleRoadside.js: the table and `standPairs` (`jungle_roadside`). DRAWING: `pairFiles`,
  `readPair`, `measurePair` read the pairs' meshes; their answers are the `JUNGLE_PAIR_MEASURES` table.
- src/world/terrain/jungleNature.js: `jungleLayout` past its tile pass (`jungle_layout`), over dfo-rulesg's
  `jungle_tiles`. `withJungle` is `jungleLayout(...).flats`. PORTED ELSEWHERE: `JUNGLE`, `JUNGLE_PALMS`,
  `JUNGLE_COVER`, `jungleStandNoise`, `canopySite`, `jungleWhole`, `canopySpecies`, `GLADE_LATTICE`, `gladeField`,
  `pairTile`: dfo-rulesg `jungle_nature`.
- src/scenes/worldModes.js: `activateStaticDoor`'s ladder (`static_door`). The host's answers come in through
  `DoorWorld`; the steps it takes come out in order. WIRING: the windows the steps open (the rent, the vote menu, the
  sale, the transfer, the offer, the owner's and the hall's menus), the lock's tumblers (`lockHost.frontDoor`), the
  doors' entries and the decor list's ask. The rest of the host is not this item's.
- src/scenes/doorBash.js: the page's roll (`door_bash`), the served lock (`bash_served_lock`) and the served answer's
  crime (`bash_served_crime`). WIRING: `askBash` (the server's word) and `bashServed`.
- src/scenes/superDungeon/sdHost.js: `hollowOf`'s memo (`hollow`). PORTED ELSEWHERE: `findSdSite`,
  `findSdTheatreSite`, `pickSdTemplate` (dfo-events `super_dungeon::site`). WIRING: `sdHollowLocation` builds a
  dungeon through src/world/spawnedDungeons.js, which is the world's builder; it comes in as a closure. The rest of
  the host (the record, the stand, the cast-out, the readouts) is not this item's.

## CLIENT-DECIDES

- `static_door::DoorWorld::roll_open` (src/scenes/worldModes.js:"const r = triggerExteriorOpen(lockValue"): the client
  rolls whether its Open spell opens a building's front door. Server: roll it where the law is held, as the bash is.
- `static_door::door_bash` (src/scenes/doorBash.js:"const r = bashRolled(lock, opened, deferred, rand);"): the client
  rolls its bash and the crime noticed where the server does not run the street. Server: `askBash` wherever the law is
  held (the served arm already does).
