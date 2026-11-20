# Worker b: underwater, fish, interior, delve, town look

Fixtures: `node client-rs/conformance/wrules/<part>.mjs` from the worktree root writes
`client-rs/conformance/fixtures/wrules/<part>.json`. Rolling cases record their roll stream (a seeded mulberry32)
as the first argument and the Rust replays it. Cases past the Bay: negative coordinates, x past 999, y past 499
(underwater, fish, delve's `far` layout, town look's pixels).

## Already ported elsewhere, copied here (no new dependency)

This crate depends only on dfo-motor, dfo-intent and dfo-events, so these small helpers are copied, not imported:

- `rangeInt`, `rangeFloat` (systems/unleveledLoot.js): ported in `dfo-sysb::swb::unleveled_loot`; copied to
  `fish::range_int`, `fish::range_float` (rangeFloat written step by step as the JS rounds it).
- `roundToInt` (systems/mathf.js): `dfo-terrain` has a private one; copied to `fish::round_to_int`.
- `Math.acos` (V8's fdlibm): `dfo-actors::shared::acos`; copied to `fish::acos`.
- `WATER_BIOME`, `climateToBiome` (underwaterDecorations.js): ported in `dfo-terrain::underwater::decorations`;
  copied to `fish::water_biome`, `fish::climate_to_biome`.
- `RDB_SIDE` (`dfo-ui::automap`), `isBorderBlock`, `blockWaterY`, `isPalaceLayout`, `dungeonStart`, `enemyMarks`,
  `itemMarks` (dungeonFires.js, not ported anywhere): copied into `delve.rs`.
- `DELVE_KINDS`, `DELVE_FAMILIES`, `DELVE_HEART_VAULTS`, `LITANY_RING_M`, `litanyCount` (net/delve/delveLaw.js):
  copied into `delve.rs`.

If dfo-worldrules ever takes a dependency on dfo-sysb or dfo-terrain, the copies can go.

## src/world/underwater/underwaterLoot.js -> src/underwater/loot.rs

Ported: every const, `TREASURE_PILE_RECORDS`, `RUBBLE_RECORDS`, `RUBBLE_ARCHIVES`, `worldCellKey`,
`depthSpawnMultiplier`, `shouldSpawnTreasureCluster`, `rollStrayLootCount`, `pickSpawnAngle`,
`tryPickFogAheadPoint`, `resolveSeafloorAt`, `isDeepEnoughForWreck`, `isFarEnoughFromClusterLoot`,
`pickClusterLootSpot`, `pickClusterDebrisPoint`, `pickLooseDebrisPoint`, `clusterDebrisCount`,
`rollClusterTreasureCount`, `rollClusterItemCount`, `rollLooseDebrisCount`, `pickTreasurePileRecord`,
`pickRubbleRecord`, `pickRubbleRecordExcept` (the used set as indices), `pickRandomItemKind`,
`pruneLiveClusters`, `centroidLocal` (takes the local points).

Skipped: nothing in the file. The host half (scenes/deepWater/deepWatersLoot.js) is not in scope.

## src/world/underwater/underwaterEnemies.js -> src/underwater/enemies.rs

Ported: `DEPTH_AQUATIC_TABLE`, `RARE_TYPES`, `BOSS_TYPES`, every const, the MOBILE ids it uses (from
characters/mobile/mobileTypes.js, as consts in `enemies::mobile`), `enemyRoster`, `depthBandWeight`,
`pickAquaticForDepth`, `pickBoss`, `pickRare`, `pickEnemyForDepth`, `pickTreasureGuardType`, `mustSpawnOnFloor`,
`resolveSpawnColumn` (the frame as the `fish::WaterColumns` trait), `pickEnemyPosition`, `alignFloorEnemyY`,
`scaledEnemyAttemptsPerPixel`, `rollCount`, `rollTreasureGuardCount`, `pickRingDistance`,
`isBehindPlayerHeading`, `spawnRevealDistance`, `isOutsideImmediateView` (the camera as `View`).

## src/world/passiveFish.js -> src/fish.rs

Ported: the species table (`catalog()`), `passiveFishSpecies` (with its clamps), `speciesOfTemplate`,
`isFishTemplateIndex`, `depthWeight01`, `effectiveWeight`, `pickSpecies`, `pickSpeciesByWeight`,
`insideUnitCircle`, `vector3Slerp`, `reflect3`, `scaledAttemptsPerPixel`, `schoolRadius`, `fishBillboardSize`,
`resolveColumnRange`, `pickFishY`, `resolveFishPosition`, `pickSchoolmatePosition`, `rayUprightCapsule`, the
placement consts.

Skipped:
- `PassiveFishSchool` and `PassiveFish` (the steering): left to the drawing host. They are per-frame animation of a
  drawn billboard that keep Unity object state (visible, destroyed, the loot's item list) and call the engine
  (raycast, water column) every frame. Their vector helpers (`vector3Slerp`, `reflect3`, `normalized`) are ported.
- `restoreIconAspect`: a picture.
- `insideUnitSphere` is re-exported from scenes/magicCandle.js and already ported as `dfo-hosts::marks`.

## src/world/interior/interiorShared.js, interiorRoomLoot.js -> src/interior.rs

Ported: `interiorLocationKey`, `layoutRoomKey`, `LAYOUT_ROOM_MODS`, `interiorLootKeyOf`, `withoutCarried`; the
record rules of `interiorLootRecords` and `applyInteriorLoot` (`loot_list_fits`, `record_day`,
`record_day_lands`, `landed_stocked_date`); from interiorRoomLoot.js `isSeat`, `hostWord`, `BIRTH_SAYS_MAX`,
`birthCrossMs`, and the word counts of `stateRecords` and `claimRecords`.

Skipped (network glue over laws this crate does not have): `mintInteriorShared`, `interiorLootTarget`, the record
lists themselves (`interiorLootRecords` needs systems/peerWord.js and systems/stolenGoods.js), `applyInteriorLoot`
(also `validLootList`, `stockServed`), `composeInteriorShared`, `applyInteriorShared`, `interiorActionRecords`,
the doors the host calls (`interiorLootOpen`, `interiorLootFrame`, `interiorLootUnborn`, `interiorLootRoll`,
`interiorLootBirth`, `interiorLootAside`, `interiorLootLeave`), and `createInteriorRoomLoot`'s state machine. Its
judging is systems/roomLoot.js `judgeRoomClaim`, `composeRoomView`, `mergeRoomWord`, not ported in any crate; port
roomLoot.js first, then the machine.

## src/world/dungeon/delveSites.js -> src/delve.rs

Ported: `DSITE`, `DSITE_SMALL`, `boxMeetsDisc`, `delveSiteCount`, `siteCandidates`, `landDelveSites` (the collider
as the `SiteProbe` trait), `chooseSites`, `siteKinds`, `vaultSpot`, `tooNearTaken`, `delveSitePlan` (anchors handed
in).

Skipped:
- `colliderSiteProbe`: asks the scene's collider (raycasts, bucket boxes, penetration); the host implements
  `SiteProbe`. `boxMeetsDisc`, its pure part, is ported.
- The census `tally` of `landDelveSites` and `delveSitePlan` (the tools' count of refused spots).
- The default `anchors` (`curatedAnchors(blocks, curatedRecordsLive())`, curatedBlocks.js and curatedRecords.js):
  the caller hands the anchors in.

## src/world/dungeon/curatedLab.js: skipped (a designer's bench)

Reached only through the Delve bench (`?dungeon=lab`: scenes/dungeon.js imports scenes/delve/delveBench.js, which
with scenes/delve/delveLab.js and src/tools/delveLabPage.js are its only readers). It keeps drafts in browser
storage and checks them with curatedBlocks.js `curatedRecordError`, which is not ported. Nothing of it is a rule
the game client shows or predicts.

## src/world/urban/townLook.js -> src/town_look.rs

Ported: `TOWN_LOOK`, `TOWN_LOOK_ZONES`, `townLookBase`, `withTownLook`, `townClimateAt` (the province and the zone
under the pixel handed in: world/tamriel/tamrielLand.js `provinceKeyBeyondBay` and tamrielBiomes.js
`tamrielBiomeAt` are not ported here; the fixture records what they answered).

Known difference: `townLookBase` with a zone named like an Object.prototype member ("constructor") answers
`undefined` in JS; the Rust looks it up as an unknown zone. `withTownLook` on settings that are not an object
returns them unchanged in Rust (the JS spreads them).

## CLIENT-DECIDES

- src/world/underwater/underwaterLoot.js:125 `shouldSpawnTreasureCluster` and :140 `rollStrayLootCount`: the
  client rolls whether a wreck and how many stray piles. Server: roll the pulse itself per player and position.
- src/world/underwater/underwaterLoot.js:250 `rollClusterTreasureCount`, :252 `rollClusterItemCount`, :284
  `pickRandomItemKind`: how many piles and items a wreck holds and each item's kind. Server: roll the contents
  and hand them on open.
- src/world/underwater/underwaterEnemies.js:117 `pickEnemyForDepth` (and :97, :112, :114): which foe, boss
  included, the deep stands. Server: pick the type from the depth it knows for the spot.
- src/world/underwater/underwaterEnemies.js:123 `pickTreasureGuardType` and :183 `rollTreasureGuardCount`: a
  wreck's guards and their number. Server: roll them with the wreck.
- src/world/passiveFish.js:273 `pickSpecies`: the fish species, which is the item (templates 9001 to 9007) the
  player takes. Server: pick the species, or check the taken template against the pixel's climate and depth.
- src/world/interior/interiorRoomLoot.js:120 `isSeat` and :296 `judge`: the building room's seat (a client)
  judges every cupboard take and put. Server: judge claims itself, or the relay checks verdicts.
- src/world/dungeon/delveSites.js:336 `siteKinds` and :382 `delveSitePlan`: the Delve sites and their kinds come
  from the client's layout and collider. Server: compute the plan from the layout (needs a collider of its own),
  or check a reported site against the layout.

## DEAD?

None. All eight files are live: clientonly.txt lists underwaterLoot.js, delveSites.js and curatedLab.js;
shared.txt lists underwaterEnemies.js, passiveFish.js, interiorShared.js, interiorRoomLoot.js and townLook.js.
