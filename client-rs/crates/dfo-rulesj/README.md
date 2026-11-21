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
| `town_yards_law` | src/world/merchantYards/merchantYardSites.js, the half dfo-worldrules `yards` left to the host: townGroundOf (`town_ground`: the enhanced-water navgrid carve of src/world/city/cityNavigation.js, WATER_RECORDS_ENHANCED and tileWeight's enhanced arm, then yardGround), yardLaw (`yard_law`, EDGE_LAND_CELLS, FABRIC.yard and yardTouch), yardSitesOf, keptTownSitesSteps (`kept_town_sites`; `now.gained` and `measures.now` are the host's), yardMeasuresOf (`yard_measures` over `MeasureHost`, run once per layout), placedModelBox. Everything else in the file but YARD_FOOT is PORTED ELSEWHERE: dfo-worldrules `yards` (yardGround, frontStrip, exitField, yardSite, the law's steps, closeSite, yardSitesOn, siteFits, keptSitesSteps, craftYardSitesOn, fieldRect, carveYards); YARD_FOOT is dfo-scene `merchant::models`. src/world/merchantYards/merchantYardMap.js is PORTED ELSEWHERE (dfo-hosts `land::yard_map`), townYards.js too (dfo-hosts `land::town_yards`) | `g_yards` |
| `decor_strays` | src/systems/decor/decorPack.js returnUnstood (`return_unstood` over `StrayRoom`): the strays taken, given and said. Its pick and line are dfo-rulesc `systems::decor::pack` (unstood_ids, unstood_back_line, decorHome); createDecorPack's decorPackTake and decorPackGive are dfo-rulesd `systems::decor::pack` (PORTED ELSEWHERE) | `h_decor` |
| `location_key` | src/world/locationKey.js: DIVINE_KEY_BITS, TEMPLE_ORDER_DIVINE, BUILDING_KEY_BITS, GUILD_KEY_BITS, locationKeyOf | `i_small` |
| `imperial_fabric_sites` | src/world/imperialFabricSites.js (FABRIC_DONOR_MARKED, FABRIC_SITE_SETS, FABRIC_SLICE_SETS) and src/world/imperialFabricBuildings.js fabricSliceSites | `i_small` |
| `travel_gates` | src/world/immersiveTravelGates.js: IT_GATE_FILE, hasCarriageGate, IT_GATE_FRAMES, gateAppends, layGateRecords. installImmersiveTravelGates and carriageRecordsOf are WIRING (the world-data layer's registration and its live table) | `i_small` |
| `billboard_xml` | src/world/billboardXml.js: the registry as a value (register, unregister, its generation, scaleOf, scale, apply) | `i_small` |
| `tamriel_atlas` | src/world/tamrielAtlas.js: ATLAS_TILE, ATLAS_TILES_KEPT, createTamrielAtlas (`TamrielAtlas`: placesIn, tilesKept); atlasStamp's versions are the caller's | `i_small` |
| `staff_tp` | src/scenes/staffTp.js: parseStaffLine, staffHelpLines, staffTpPlaces | `i_small` |
| `broker_insignia` | src/scenes/brokerInsignia.js insigniaRowOf (the vocabularies come in as `name_of`). insigniaEquip is WIRING | `i_small` |
| `capital_walks` | src/world/capitalWalks.js: capitalWalkShut, carveCapitalWalks (the capitals' anchors as `CAPITAL_ANCHORS`) | `j_more` |
| `spawn_ground` | src/world/spawnGroundPlace.js: createSpawnGroundPlace (`SpawnGround` over `SpawnGroundHost`: spawnAt, groundLocationAt) | `j_more` |
| `dry_ground` | src/world/dryGround.js: createDryGround (`DryGround` over a `HeightSource`) | `j_more` |
| `caravan_scene` | src/scenes/caravanRoom.js, the rule half: parkedCaravanAt, caravanStandsAt, caravanTurnOf, caravanDescriptorAt, the access's canRestore. readCaravanRoom is dfo-sysa `caravan_room` (PORTED ELSEWHERE) | `j_more` |

## Render-track flag-backs classified

- src/systems/portalStone.js portalStonePlace: PORTED ELSEWHERE, dfo-sysb `nr::portal_stone::portal_stone_place`.
- src/scenes/corpseMarker.js createCorpsePrefabs: WIRING. A registry that hands a dead foe to the prefab its corpse
  texture names and passes the host's reach on; the fates (`told`, `settle`, `forget`) only set the foe record's
  `corpseDestroyed` the host keeps. The prefabs' own rules are their files'.

## CLIENT-DECIDES

The client writes these on its own word; the port matches it.

- `living_roads::{talked, caught, slain, toned}`: src/scenes/livingWorld/livingRoads.js:717, :724, :736, :748 note the
  deed in the character's own relations, unchecked.
- `road_fights::RoadFights::frame`: src/scenes/roadFights.js:206 (won), :213 ('saved' / 'helped'), :220 (lost), :176
  (fallen) write the fight's turns and regards.
- `road_stands::RoadStands::frame`: src/scenes/roadStands.js:150 notes 'slain' in the struck-down's party.
- src/combat/twoHands/handsLaw.js (PORTED ELSEWHERE, dfo-combat `hands`): strikeHandOf :144, DUAL :235, offHandToHit
  :253, offHandBurden :261, offHandHold :273, offHandDamage :281. The page lands the off hand's hit.

## Every file's end

- DONE (here): src/world/tamriel/redMountain.js, src/world/tamriel/ghostfence.js, src/world/jungle/grahtOakMesh.js (rule
  half), src/scenes/livingWorld/livingRoads.js (talked, caught, slain, toned, regardCard, refuses),
  src/scenes/roadFights.js, src/scenes/roadStands.js, src/world/road/roadTeams.js (rule half), src/world/windmills.js
  (rule half), src/world/curatedPeople.js, src/world/familyBodies.js (rule half), src/world/wagonModels.js (rule half),
  src/world/merchantYards/merchantYardSites.js, src/systems/decor/decorPack.js returnUnstood,
  src/world/spawnGroundPlace.js, src/world/locationKey.js, src/world/dryGround.js, src/world/capitalWalks.js,
  src/world/immersiveTravelGates.js, src/world/imperialFabricSites.js, src/world/imperialFabricBuildings.js
  fabricSliceSites, src/world/tamrielAtlas.js, src/world/atlas/atlas.js, src/world/billboardXml.js,
  src/scenes/caravanRoom.js (rule half), src/scenes/townWalkHost.js, src/scenes/brokerInsignia.js insigniaRowOf,
  src/scenes/staffTp.js, src/scenes/wagon/wagonWardenHost.js wardenTownIn, src/scenes/spawnStandHost.js
  spawnPastBayAt, src/scenes/bootStartHost.js farPixelOf.
- PORTED ELSEWHERE: src/characters/nameGen.json (dfo-tail `revenant::data` NAME_BANKS and dfo-items data/names.json;
  the generators are dfo-items `painting::full_name` and dfo-tail `revenant::record`); src/combat/twoHands/handsLaw.js
  (dfo-combat `hands`); src/world/merchantYards/merchantYardMap.js (dfo-hosts `land::yard_map`);
  src/world/merchantYards/townYards.js (dfo-hosts `land::town_yards`); src/systems/travel/townWalk.js carveNav
  (dfo-rulesc); src/systems/portalStone.js portalStonePlace (dfo-sysb); decorPack.js take and give (dfo-rulesd).
- DRAWING: the meshes and draws named in the table (graht oak vertices, road teams' and windmills' meshes, family
  bodies' sprites, wagon parts); handsLaw.js's run and pump are dfo-fpview's.
- WIRING: src/world/outdoors.js (a settings lane), src/world/pixelKeys.js (a string cache), src/scenes/deckPlanDoor.js,
  src/scenes/marketPiecesHost.js, brokerInsignia.js insigniaEquip, immersiveTravelGates.js
  installImmersiveTravelGates and carriageRecordsOf, the caravan room's entry and access doors,
  src/scenes/corpseMarker.js createCorpsePrefabs. Caches and worker plumbing: src/world/roadsCache.js,
  src/world/tamriel/tamrielBootCache.js, src/world/portSitesKept.js, src/world/ships/standInsKept.js,
  src/world/tamriel/bayFitKept.js, src/world/terrain/groundTilesKept.js, src/world/imperialPrebuildClient.js,
  src/world/imperialPrebuildWorker.js, src/world/tamrielRoadsClient.js, src/world/tamrielRoadsWorker.js,
  src/world/deepWater/deepWatersClient.js, src/world/deepWater/deepWatersWorker.js,
  src/world/eliteGates/egCircleWorker.js, src/world/tamriel/groundDressClient.js,
  src/world/tamriel/groundDressWorker.js, src/world/terrain/terrainGenClient.js,
  src/world/terrain/terrainGenWorker.js.
- NOT REACHED: caravanRoom.js caravanStepOut (it reads the street's collider through enterExit.js openGroundNear, not
  ported). marketPiecesHost.js's commission pick needs writLaw commissionFilledBy, not ported.
