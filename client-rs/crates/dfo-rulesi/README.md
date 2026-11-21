# dfo-rulesi

The dungeon, gate and event rules the drawing trace left. `conformance/dfo-rulesi.fixture.mjs` runs each
`conformance/dfo-rulesi/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesi/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesi` holds every case to it.

## Files

Every JS file of the item, and where it ended.

| JS file | Section | Module, or why |
|---|---|---|
| src/systems/roomLoot.js (the claim law: roomState, carriedBase, answerRoomClaim, mergeRoomWord, roomClaimOrder, judgeRoomClaim, composeRoomView, roomWord, claimWord, recentAnswers) | DONE | `room_claims` (`a_room`). The dice, terms and signature are dfo-rulese `scenes::room_loot`; validRoomWord is dfo-wire `gs::room` |
| src/world/interior/interiorShared.js | DONE | `interior_shelf` (`a_room`): interiorLootTarget, interiorLootRecords, applyInteriorLoot, composeInteriorShared, applyInteriorShared, interiorActionRecords, publishWhole. The keys and withoutCarried are dfo-worldrules `interior`. mintInteriorShared, interiorLootOpen/Frame/Unborn/Roll/Birth/Aside/Leave are WIRING (the bag and the doors the interior mode calls, handing to the two modules) |
| src/world/actionSystem.js sharedRecord, validActionRecord | DONE | `interior_shelf` (`a_room`) |
| src/world/spawnedDungeons.js synthesizeDungeonLocation | DONE | `spawned_location` (`b_spawn`). The rest of the file is dfo-worldrules `spawned` |
| src/world/superDungeon/sdDungeon.js | PORTED ELSEWHERE | dfo-worldrules `sd::dungeon` (superFoeLevel, scaleSuperFoe, SUPER_*, SUPER_LOOT_OPTS, the end's words, sdRiftWord, sdRiftCount, sdReturnStands, sdThroughStands) and dfo-scene `sd::dungeon` (the Rift's, Return's, landing's and Way Through's places, riftLook, inSdPortal); read, every export there |
| src/world/superDungeon/sdSteps.js | PORTED ELSEWHERE | dfo-worldrules `sd::steps` (cast back, crumbleAfter, spanAt, inBreath, inVoid, castBackTo, breathSeen) and dfo-scene `sd::steps_law` (the course, gustAt); the platform clock is dfo-events `elite::span`. SD_STEPS_COURSE is the course spec dfo-scene lays |
| src/scenes/superDungeon/sdSteps.js | DONE | `sd_steps_ride` (`c_steps`): createSdSteps's ride and pose (each step's collider place and solidity, the Crumble's touch, the carry, the breath's push, the last span, the cast-back), sdBreathBand, sdStepKey, SD_CHECKS_KEY, SD_STEP_GONE_Y. DRAWING: the meshes, looks, ghosts, sounds, SD_STEPS_TEXT/SOUNDS, SD_CRUMBLE_SHAKE, SD_BEAT_*, SD_CHUNK, sdChunkWays, sdChunkMatrix, ensureSdStepsArt, drawPass |
| src/systems/realmCustoms.js crossLeveling, crossDeeds, reclaimCustomsDeeds | DONE | `realm_level` (`d_realm`). Its words are dfo-sysb `nr::realm_customs`. reclaimFromDevice is WIRING (finds the device's newest restorable save, then reclaimCustomsDeeds). applyCustoms and cardCustoms: NOT REACHED (they read realmGoldLaw.js's and cardWorthLaw.js's books, which no crate ports; the server settles customs) |
| src/systems/levelClimb.js onlineLevelConvert, onlineLevelAnchor | DONE | `realm_level` (`d_realm`); the rest of levelClimb.js is dfo-sheet `level` |
| src/systems/levelUpAct.js realmLevelAtLoad | DONE | `realm_level` (`d_realm`); the rest is dfo-sheet `level` and dfo-rulesf `systems::level_up_act` |
| src/world/interior/interiorRoomLoot.js | WIRING | createInteriorRoomLoot is the cupboards' state machine over `room_claims` (merge, judge, compose, the words) and the claim ledger: the host's clocks, act path and the player's hands (liftPiece, givePiece). Its own small decisions are dfo-worldrules `interior` (isSeat, hostWord, word counts, birthCrossMs). The host implements `interior_shelf::CupboardRoom` over it |

## CLIENT-DECIDES

- `room_claims::judge_room_claim` (src/systems/roomLoot.js:468): the room's seat, a client, grants every take and put of a
  shared container (a dungeon's piles and bodies, a building's cupboards). Server: judge claims itself, or have the
  relay check the verdicts.

- `realm_level::realm_level_at_load` (src/systems/levelUpAct.js:181) and `realm_level::cross_leveling`
  (src/systems/realmCustoms.js:334): the page rewrites a joining character's level, sums and latch. Server: cross the
  record itself at the join.

## Flag-backs landed

- src/systems/roomLoot.js composeRoomView, mergeRoomWord, judgeRoomClaim: `dfo_rulesi::room_claims::compose_room_view`,
  `dfo_rulesi::room_claims::merge_room_word`, `dfo_rulesi::room_claims::judge_room_claim`.
- src/world/spawnedDungeons.js spawnsDungeon: already ported, `dfo_worldrules::spawned::spawns_dungeon` (read, checked).
  synthesizeDungeonLocation: `dfo_rulesi::spawned_location::synthesize_dungeon_location`.
- src/systems/save/save.js dungeonPixelFor: already ported, `dfo_realm::save::dungeon_pixel_for` (read, checked
  against the JS: the `dungeon:<id>` key, hasDungeon, the header's locationId, mapTableData, then toPixel).

## What stays the host's

- The item law: `interior_shelf::ItemLaw` takes `peerHanded(validLootList(r))` and `neverPeerHanded` as closures.
- A record's action restore (`restoreSaveData`) and the act path (`send`): `apply_interior_shared` answers the projected
  action records, `publish_whole` the frame to send.
