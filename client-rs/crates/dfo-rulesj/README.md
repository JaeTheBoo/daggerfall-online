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
| `living_roads` | src/scenes/livingWorld/livingRoads.js talked, caught, slain (the notes; the slay is the host's), toned, regardCard, refuses, over `RoadRelations` (RelationsFull implements it). The parties' walk and marks are dfo-scenerules `scenes::living_world` and dfo-hosts `foes::roads` | `d_roads` |
| `road_fights` | src/scenes/roadFights.js: LIVE_M, LIVE_KEEP_M, FOE_STAND_M, LIVE_GRACE_MIN, ENDED_MAX, the foes' ring (`foe_stand`), the allies' (`ally_stand`), createRoadFights (`RoadFights` over `FightHost`: frame, judge, stood, alliesOf, peerStands, clear) | `d_roads` |
| `road_stands` | src/scenes/roadStands.js: DRAW_M, HELP_M, KEEP_M, CALM_S, FIGHT_NEAR_M, `stand_kind`, `stand_line`, createRoadStands (`RoadStands` over `StandHost`) | `d_roads` |
| `road_teams` | src/world/road/roadTeams.js, the rule half: ROAD_WAGON_KIND, WAGONS_DRAWN, wagonBucket, the drawn wagons, the capped horses, the wagons' pose, the halted wagons' boxes (`RoadTeamBoxes`), hitchN. The horses' and wagons' draw is DRAWING | `d_roads` |
| `windmills` | src/world/windmills.js, the rule half: ROTOR_AXIS, ROTOR_SIGN, ROTOR_HUB, MILL_SOUND, CALM_ROTOR_DEG_PER_SEC, STALL_WIND, FURL_DEG_PER_SEC, ROTOR_GAIN, windSpeed, rotorRate, rotorPhase, advanceRotor, millSoundPosition, mountRotor, rotorMatrix, mountMachineryChild, machineryChildPos, advanceMachinery, skinnedBody (the pictures); MACHINERY_CHILDREN's law (src/world/windmillMesh.js). The meshes are dfo-scene `windmill`'s (DRAWING); windmillsOn is the settings' (WIRING) | `e_world` |
| `curated_people` | src/world/curatedPeople.js: TEMPLE_SUMMONER_VENDOR, SUMMONER_FACTIONS, CURATED_TEMPLE_SUMMONERS, curatedSummonersOf, curateBlockPeople (over `CuratedBlock`) | `e_world` |
| `family_bodies` | src/world/familyBodies.js, the rule half: familyPeerId, familyShown, who stands in a body (`family_stands`), the seat's talk seed. createFamilyBodies and familyRoomSprites' sync, batches and draw are DRAWING | `e_world` |
| `wagon_models` | src/world/wagonModels.js, the rules beside the geometry: LIFT, MEASURED, TEAM, teamSidesOf, driverSeatFor, DRIVER_HANDS_TOP, SHELL_CLEAR_M, traceRootsOf, cargoFor, seatsFor, doorFor, RIG_READ_M, rigLengthOf, rigGrowOf, pitchedPoint. CART_REST_PITCH_DEG, cartLevel, caravanSideU, steerLimitOf, wagonGeometry and wagonIconModel are PORTED ELSEWHERE (dfo-scene `wagons::model`); buildBakedWagonParts, rendererModelOf and wagonFaceSkin are DRAWING; WAGON_MODEL_URLS, wagonPoolDeps and wagonIconSource are WIRING | `f_wagons` |

## Render-track flag-backs classified

- src/systems/portalStone.js portalStonePlace: PORTED ELSEWHERE, dfo-sysb `nr::portal_stone::portal_stone_place`.
- src/scenes/corpseMarker.js createCorpsePrefabs: WIRING. A registry that hands a dead foe to the prefab its corpse
  texture names and passes the host's reach on; the fates (`told`, `settle`, `forget`) only set the foe record's
  `corpseDestroyed` the host keeps. The prefabs' own rules are their files'.
