# dfo-worldrules: worker A's ports

Each part has a fixture written by `node client-rs/conformance/wrules/<part>.mjs` and checked by `tests/<part>.rs`.

## world/gate/gateClearance.js -> src/gate/clearance.rs (fixture gate.json)
- Ported: gateClearFor, gatePointIn, ritePointIn, boxNearGate (with the cell index for sets), pointNearGate,
  gateClearSet, wodSiteOffGate, gateSiteTest (as `gate_site_check`, one site per call), reachNearGate,
  createGateClearSweep (`GateClearSweep`), plus all of the file's constants.
- I copied these helpers in (this crate does not depend on dfo-events): `rite_local_of`, gateSpotLocal, gateYaw, and
  roadClearance.js's `wodPiecewise` and `WOD_SITE_OBJECT_RADIUS_M`.
- Skipped: gateClearMemo. It is an identity cache, and in Rust the caller keeps the set itself.
- Decision: membersFrom ids are typed `String`. The JS sorts mixed or non-string ids with a comparator that is not
  consistent, and Rust cannot copy that order.
- `js_num_str` (JS `String(number)`) and `is_safe_integer` are in src/gate/mod.rs. They belong in js.rs, which I may
  not edit.

## world/gate/gateSpew.js -> src/gate/spew.rs (fixture gate.json)
- Ported: spewLaunches, spewPiece, stepSpew, flySpew, floorRayAt, restOf, keepLaunch, plus the constants (and
  PROJECTILE's dt, gravity and rest fraction).
- Decision: a roll outside [0, 1) picks the nearest slot. The JS would write past the list. This has a `shortcut:`
  comment.

## world/ketch/ketchStates.js -> src/ketch.rs (fixture ketch.json)
- Ported: ketchStatesOf (record `KetchStates`; Float32 fields are fround-ed), pvsViewOf, pvsGroupsAt, KT_PVS,
  KT_PVS_DOORS and the other constants. I copied liftYAt, hammerPhase and hazardState (ketchPose.js) in.
- deckZoneAt comes in as a closure (it is in dfo-events, which this crate does not depend on). The fixture records the
  zones it asks for.
- Skipped: the record's `voyage` (ketchVoyageOf(n) is in dfo-events `ketch::law`; the caller reads it).
- KT_GANGWAY's bx and bz are written in as the JS computes them. The `doors` case checks them.
- If dfo-events becomes a dependency: wire deck_zone_at and ketch_voyage_of in directly.

## world/arena/arenaUndercroft.js + arenaFloor.js -> src/arena.rs (fixture arena.json)
- Ported: undercroftPopulation, deepFoesOf, undercroftFoes (it returns the beasts and the deep foes separately),
  inPitRing, undercroftHallNear, chainTag (without its hooks, which are the host's callbacks), and the constants.
- From arenaFloor.js: arenaFloorLocation (returns the JSON record), isArenaFloor, arenaRing, standsRail plus clamp,
  ARENA_FLOOR_LOCATION_ID.
- Skipped: the block, ground, banners, exit doors and seats. They are already in dfo-scene `arena::floor`.

## world/superDungeon/* -> src/sd/{dungeon,steps,hall}.rs (fixture sd.json)
- From sdDungeon.js: superFoeLevel, scaleSuperFoe, the SUPER_* constants, SUPER_LOOT_OPTS, SD_END_TEXT, SD_NO_MARK,
  the border-block test, sdRiftWord, sdRiftCount (with a copy of timerText), sdReturnStands, sdThroughStands,
  SD_THROUGH_TEXT (the English fallbacks), and the storage keys.
- From sdSteps.js: crumbleAfter, breathSeen, spanAt, inBreath, inVoid, castBackTo, SD_STEPS_FLOORS, and the
  checkpoints and course end as the JS lays them.
- From sdHall.js: beforeStone, handleBox, plaqueBox, SD_HALL_FLOORS. Also SD_ORRERY_MODE_B (sdOrreryModel.js).
- Skipped because they already exist elsewhere:
  - In dfo-scene: Rift placement and look (`sd::dungeon`), the hall's meshes (`sd::hall`), gustAt and the course
    (`sd::steps_law`), ringPoseInto (`sd::orrery::ring_pose`).
  - In dfo-events: egSpanLaw's stepAt and beat functions (`elite::span`).

## cards and witches (finished by the lead worker, `src/cards.rs`, `src/witches.rs`, conformance/wrules/cards.mjs)
- cards: dragBet (`drag_bet`: the bet a drag sends, an intent), leavesSeat, regularBark, gambitPile, gambitPileStep and
  KG_COLS/KG_ROWS. Skipped: monsterClip (a sound pick, the audio crate's) and createGambitMotion (animation).
- witches: witchCulture, witchStepSide, WYRD_SISTER_FLAT. Skipped: offeringSpot, doorFront, colliderBlocked, dryGround
  and witchesDressing: they ask the pixel's collider, door frames (siegeField.js doorFace) and ground tiles - the
  drawing host's decoration placement.
