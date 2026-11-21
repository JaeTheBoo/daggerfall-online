# dfo-rulesj

The land and road rules the drawing trace handed back (worker item rules3). `conformance/dfo-rulesj.fixture.mjs` runs
each `conformance/dfo-rulesj/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesj/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesj` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `red_mountain` | src/world/tamriel/redMountain.js: the frame (`RedMountainFrame::stand` off heartsAnchor and the fit), dirOf, coneProfile, coneGrade, the crown, redMountainGround, redMountainLand, the smooth cone (smooth, lift_at, node_lift, top_near), reaches, lavaBed, lavaIn | `a_red_mountain` |
| `ghostfence` | src/world/tamriel/ghostfence.js: ghostfenceRadius, sampleToPixel, the frame (band, open, byPixel, runsBy), inside, on, shuts, roadBlocks, pylonsIn, panel, curtainPoint, runCuts, near, beside | `a_red_mountain` |
| `graht_oak` | src/world/jungle/grahtOakMesh.js, the rule half dfo-scene lacked: GRAHT_LODS, GRAHT_SUBS, GRAHT_DETAIL, trunkAxis, grahtTrunkRadius on V8's pow and exp (`trunk_radius`), finSection whole (`fin_section_full`). grahtSeed and grahtSkeleton are dfo-scene `jungle::graht`'s, proved bit for bit here; the vertex building is dfo-scene's (DRAWING) | `b_graht` |
| `town_walk_host` | src/scenes/townWalkHost.js: paceAt (`pace_of`, the capital's key in), townPace (`town_pace`), WAY_STEPS_AN_ASK, JOURNEY_GRIDS_MAX. carveNav (src/systems/travel/townWalk.js) is PORTED ELSEWHERE: dfo-rulesc `systems::travel::town_walk::carve_nav` | `c_flagbacks` |
| `warden_town` | src/scenes/wagon/wagonWardenHost.js wardenTownIn | `c_flagbacks` |
| `spawn_stand` | src/scenes/spawnStandHost.js spawnPastBayAt (the verdict; the fixture reaches it through _locationToBuild on a stub host) | `c_flagbacks` |
| `boot_start` | src/scenes/bootStartHost.js farPixelOf | `c_flagbacks` |
| `atlas` | src/world/atlas/atlas.js: ATLAS_VERSION, PART_KINDS, blockKindOf, createAtlas (`Atlas`: add, parts, place, bundles, inRegion, usersOf, words, unused, problems, counts), fillAtlas | `c_flagbacks` |

## Render-track flag-backs classified

- src/systems/portalStone.js portalStonePlace: PORTED ELSEWHERE, dfo-sysb `nr::portal_stone::portal_stone_place`.
- src/scenes/corpseMarker.js createCorpsePrefabs: WIRING. A registry that hands a dead foe to the prefab its corpse
  texture names and passes the host's reach on; the fates (`told`, `settle`, `forget`) only set the foe record's
  `corpseDestroyed` the host keeps. The prefabs' own rules are their files'.
