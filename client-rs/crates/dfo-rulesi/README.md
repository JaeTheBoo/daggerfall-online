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
| src/world/gate/gateArena.js | DONE | `gate_court` (`f_gate`): isGateArena, GATE_BLOCK_SIDE. PORTED ELSEWHERE: dfo-worldrules `made` (the location and block records, court text, planOfDay, portalFade, wayInStep, portalDoor, courtDoorAabb, courtArena's clamp `court_clamp`, gateLandingFor; courtRing is gateBrain's COURT_CENTRE and COURT_R in dfo-events `gate::brain`). WIRING: gateArenaBlocks (the blocks file answering one name more: `made_block_index`), courtArenaAt (refills the host's arena). DRAWING: COURT_FOG, courtLights, courtLightsNear, withCourtLights, the meshes (dfo-scene `gate::arena`) |
| src/world/gate/gateClearance.js | PORTED ELSEWHERE | dfo-worldrules `gate::clearance`; every export there (checked by name) |
| src/world/gate/gateSpew.js | PORTED ELSEWHERE | dfo-worldrules `gate::spew` (the rolls and flight) and dfo-scene `gate::spew` (its drawing) |
| src/world/superDungeon/sdHall.js | PORTED ELSEWHERE | dfo-worldrules `sd::hall` (beforeStone, handleBox, plaqueBox, SD_HALL_FLOORS, SD_ORRERY_MODE_B and the rest); ringPoseInto is src/world/superDungeon/sdOrreryModel.js's, ported as dfo-scene `sd::orrery` ring_pose |
| src/world/eliteGates/egRoomModel.js | PORTED ELSEWHERE | dfo-netrest `elite::hall` (egRoomsOf, egClimbZones, egClimbKeep) and dfo-scene `elite::room` |
| src/world/dungeon/delveSites.js | PORTED ELSEWHERE | dfo-worldrules `delve` (DSITE and DSITE_SMALL are `dsite()`, `dsite_small()`) |
| src/world/dungeon/dungeonEnd.js | PORTED ELSEWHERE | dfo-worldrules `dungeon_end` |
| src/world/dungeon/dungeonLabel.js | PORTED ELSEWHERE | dfo-worldrules `dungeon_label` (dungeonSizeOnline is `dungeon_tier_label`'s size over the host's built block count) |
| src/world/dungeon/curatedRecords.js | PORTED ELSEWHERE | dfo-worldrules `curated_records` and dfo-scene `curated`; setCuratedDraft and curatedRecordsLive are the lab's draft (TOOL) |
| src/world/dungeon/curatedInstall.js | WIRING | registers each curated record on the world-data door (the host's block reader) |
| src/world/dungeon/curatedLab.js | NOT REACHED | the lab's editor law (delve.html's bench: drafts in browser storage, a record's export); a design tool, no game rule |
| src/scenes/delve/delveLab.js | NOT REACHED | the lab bench's page (a design tool) |
| src/scenes/delve/delveBench.js | NOT REACHED | the bench's own places (`?dungeon=` asks: a spawn or the lab draft); a design tool. Its clone is synthesizeDungeonLocation (`spawned_location`) |
| src/systems/questlines/qlActions.js QL_PLACE_ROWS laid | DONE | `ql_places` (`e_ql`): the rows laid on Quests-Places unless their key is there. The rows are dfo-rulesf `systems::questlines::ql_law`, the six actions dfo-quest `action`. questlineActionTemplates is WIRING (the bridge's template list) |
| src/world/card/cardHand.js, cardTables.js, cardRegulars.js | PORTED ELSEWHERE | dfo-worldrules `cards` (dragBet, leavesSeat, regularBark and the rest) and dfo-scene `cards` (hand, tables, regulars: REGULAR_CLOTHES is `MALE_CHEST` and its kin) |
| src/world/arena/arenaFloor.js | PORTED ELSEWHERE | dfo-worldrules `arena` (the location record, the stands' rail) and dfo-scene `arena::floor` (cityFloorCentre is `floor_centre`, WAYS_OUT is `arena_exit_doors`' table). arenaFloorBlocks is WIRING (gateArenaBlocks' law) |
| src/world/arena/arenaUndercroft.js | PORTED ELSEWHERE | dfo-worldrules `arena` (the population at the markers, the deep cellars, the pit's ring, the chain tag) |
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
- src/systems/wild/wildDungeons.js wildHallPicks: already ported, `dfo_arena::wild::halls::wild_hall_picks`.
- src/systems/bossTraits.js giveBossTraits: already ported, `dfo_rulesf::systems::boss_traits::give_boss_traits`.
- src/world/actionSystem.js lockpicked: already ported, `dfo_trades::lockpick::host::lockpicked` (the host swings
  the door on its true, as toggleDoor does).
- src/systems/item/itemBound.js setRealmLocked: a module-state setter; the locked keys are a list the readers take,
  `dfo_rulesc::systems::item::marks::Binds::is_realm_locked` (its `realm_locked`) and
  `dfo_economy::trade_modes::is_realm_locked`. The host keeps the list where the JS keeps `_realmLocked`.

## What stays the host's

- The item law: `interior_shelf::ItemLaw` takes `peerHanded(validLootList(r))` and `neverPeerHanded` as closures.
- A record's action restore (`restoreSaveData`) and the act path (`send`): `apply_interior_shared` answers the projected
  action records, `publish_whole` the frame to send.
