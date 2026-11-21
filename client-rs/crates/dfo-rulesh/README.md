# dfo-rulesh

The sea's and the deep's rules the drawing trace left. `conformance/dfo-rulesh.fixture.mjs` runs each
`conformance/dfo-rulesh/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesh/<part>.json` as
`[name, args, answer]` cases (a host's calls and the die's rolls recorded on a tape where the rule drives a host);
`cargo test -p dfo-rulesh` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `sail_deck` | scenes/comeSailAway/comeSailAwayPool.js `deckOf` (the deck's bake off a hull's colliders) | `a_sail_deck` |
| `deep_loot` | scenes/deepWater/deepWatersLoot.js `createUnderwaterLoot` (the loot pulse) | `b_deep_loot` |
| `transients` | world/deepWater/deepWaterTransients.js `TransientObjectTracker` | `b_deep_loot`, `c_deep_fish` |
| `deep_fish` | scenes/deepWater/deepWatersFish.js `createDeepWatersFish`, `fishBoxDepth`; deepWatersEncounters.js (the spawners, the pulse, `trySpawnTreasureGuards`, `clampMaxLiveFish`, `nearestEdgeDistanceSq`) | `c_deep_fish` |
| `fish_swim` | world/passiveFish.js `PassiveFishSchool`, `PassiveFish` | `c_deep_fish` |
| `deep_columns` | scenes/deepWater/deepWatersHost.js `waterColumn`, `swimmableSeafloorY`, `rawWaterColumn` | `d_deep_columns` |
| `world_lanes` | scenes/naval/worldLanes.js (all but the book), systems/naval/seaLanes.js `holdsLine`, `straighten`, world/worldWide/worldLanes.js `worldLaneMapId`, `isWorldLaneMapId` | `e_world_lanes` |
| `crew_deal` | scenes/naval/crewDeal.js `crewDealOf` | `f_crew_cache` |
| `cache_haul` | scenes/naval/cacheHaul.js `cacheHauled` | `f_crew_cache` |
| `water_grid` | systems/naval/shipLife.js `createWaterGrid` (path, clear, open, run, room, expansions) | `g_harbour` |
| `harbour_find` | systems/naval/shipLife.js `findHarbour`, `offsetHarbour` | `g_harbour` |
| `harbour_book` | systems/naval/harbourBook.js `createHarbourBook`, `builtGround`, `dryPixel`, `harbourKnown` | `g_harbour` |

## Every file of the item

- `src/scenes/comeSailAway/comeSailAwayPool.js`: DONE for `deckOf` (`sail_deck`). The rest of the file is DRAWING
  (the pool of boat pictures, lanterns, the night remap, fades).
- `src/scenes/deepWater/deepWatersLoot.js`: DONE (`deep_loot`).
- `src/world/underwater/underwaterLoot.js`, `src/world/underwater/underwaterEnemies.js`: PORTED ELSEWHERE, dfo-worldrules
  `underwater::loot` and `underwater::enemies` (every export, with tests).
- `src/scenes/deepWater/deepWatersFish.js`: DONE for `createDeepWatersFish` and `fishBoxDepth` (`deep_fish`).
  `createFishPictures` and the draw groups are DRAWING (dfo-hosts `sea::deep_decor`); the loot targets' click box is
  dfo-hosts `sea::deep`; the loot hooks are WIRING.
- `src/scenes/deepWater/deepWatersEncounters.js`: DONE (`deep_fish`).
- `src/world/deepWater/deepWaterTransients.js`: DONE (`transients`). No crate had it.
- `src/scenes/deepWater/deepWatersHost.js`: DONE for the water-column queries (`deep_columns`). `standsTheDeep`,
  `DEEP_SHARE_RADIUS`, `DEEP_SHARE_HYSTERESIS` and `deepWatersEnemySettingsNear` are PORTED ELSEWHERE (dfo-scenerules
  `scenes::deep_water`); `SYNC_BUILD_CHEBYSHEV_RADIUS`, `wallColliderIndices` and `createDeepWatersHost` are dfo-hosts
  `sea::deep` and `sea::deep_host`. The settings readers (`deepWaters*Settings`, `deepWatersSettingsSnapshot`) are
  WIRING: they read the mod's settings into the structs the modules here take (`FishSettings`, `EnemySettings`,
  `LootSettings`).
- `src/world/passiveFish.js`: DONE for the swim (`fish_swim`). The species, their pick, the placement and
  `fishBillboardSize`, `schoolRadius` and `rayUprightCapsule` are PORTED ELSEWHERE (dfo-worldrules `fish`);
  `restoreIconAspect` is DRAWING.
- `src/scenes/naval/worldLanes.js`: DONE (`world_lanes`) but the book. `createWorldLanes` is WIRING: it keeps the lanes
  and their ways, made again when the ports or the picture move, and its Bay lanes walk seaLanes.js `laneWay`, which no
  crate ports. `bayLanePorts` is WIRING (the map directory's read).
- `src/world/worldWide/worldLanes.js`: DONE (`world_lanes`); `worldLaneOf` and `worldLanePixel` are PORTED ELSEWHERE
  (dfo-scenerules `scenes::top::dungeon_identity`).
- `src/world/water/kernelSea.js`: `kernelLine` is PORTED ELSEWHERE (dfo-worldrules `kernel_line`). `createKernelSea` is
  NOT REACHED: it samples terrainSampler.js `sampleKernel` with landforms.js `createLandforms` and `groundTopOf`, and
  rumareWaters.js `rumareSeaPixel`, none of which a crate ports. The lanes here take the kernel's sea as a closure.
- `src/world/ketch/ketchStates.js`: PORTED ELSEWHERE (dfo-worldrules `ketch`).
- `src/scenes/naval/crewDeal.js`: DONE (`crew_deal`).
- `src/scenes/naval/cacheHaul.js`: DONE (`cache_haul`).
- `src/scenes/sailingCabin.js`: WIRING. `sailingCabinEntry` builds the interior transition's entry from the blocks;
  `createSailingCabinAccess` gates the door with systems/sailingCabin.js, whose rules are dfo-sysb `sw::sailing_cabin`
  (`cabin_entry_refusal`, `read_sailing_cabin`, `saved_cabin_boat`).
- `src/world/deepWater/deepWatersClient.js`: WIRING. The worker, the bake's cache and the location rects handed to the
  bake (dfo-hosts `sea::deep_host` builds the pixels).
- `src/systems/naval/shipLife.js`: DONE for `findHarbour`, `offsetHarbour` (`harbour_find`), `createWaterGrid` and its
  `SPOKE_STEP_M`, `COARSE_K`, `PATH_BUDGET_K`, `COARSE_GREED`, `LEG_MARGIN`, `LEG_END_M`, `CLEAR_STEP` (`water_grid`)
  and `MOUTH_AGREE`. A berth's geometry (`hullSize`, `berthSize`, `draftOf`, `deepestBerther`, `gridClearOf`,
  `alongside`, `footprintClear`, `quayBox`, `waterplaneHalf`, `berthStands`, `boxesMeet`), `ringOver`, `errandRng`,
  `dwellOf` and the constants are PORTED ELSEWHERE (dfo-sysb `naval::ship_life`). `courseVia`, `waterOf`, `errandFor`,
  `stepErrand`, `offsetErrand` and the errand constants are NOT REACHED: they steer the sea's own ships through their
  errands (the naval host's AI), outside this item; `courseVia` and the errands sail on `water_grid` when ported.
- `src/systems/naval/harbourBook.js`: DONE for `createHarbourBook` (`HarbourBook`: step, offsetAll, clear, list, get,
  values), `builtGround`, `dryPixel`, `harbourKnown` and the near sounding's record (`groundRead`, `groundHeld`,
  `widenBox`) (`harbour_book`). `portRingReach`, `HARBOUR_TOWN_ORDER`, `HARBOUR_RETRY_S`, `EDGE_IN`, `KEEP_ASKS` and
  `harbourOf`'s `ready` are PORTED ELSEWHERE (dfo-rulesd `systems::naval::harbour_book`). `harbourOf` is WIRING: the
  location's rect through the floating origin, its `ready` that crate's `harbour_ready` over `harbour_known`. The JS's
  object identities (`groundIdOf`) are the host's `GroundWord` names; `buildsStamp` never changes under the Rust client.

## CLIENT-DECIDES

- `src/scenes/deepWater/deepWatersLoot.js:317` `tryRunLootPulse`: whether a wreck and how many stray items stand, and
  what each holds.
- `src/scenes/deepWater/deepWatersEncounters.js:190` `tickPopulate`: which fish species, where and how many (the species
  is the item the player takes); `:532` `trySpawnTreasureGuards`: a wreck's guards.
- `src/scenes/naval/crewDeal.js:20` `crewDealOf`: the client signs men on and off its own boat at the exchange.
- `src/scenes/naval/cacheHaul.js:17` `cacheHauled`: with no home, the client rolls the cache's lots and gold.
