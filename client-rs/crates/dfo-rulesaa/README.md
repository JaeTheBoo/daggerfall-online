# dfo-rulesaa

The street watch (rules21): the whole of `src/scenes/cityGuards.js` that is a rule - the crime response's spawn law,
the town's defenders, the villain hunt's ring, the roster's walk-offs, frightened run and countdown, a blow's crime on
a watchman, and the swing at the street's walkers. `conformance/dfo-rulesaa.fixture.mjs` runs each
`conformance/dfo-rulesaa/<part>.mjs` against a real `createCityGuards` over stub seams (`rig.mjs`; CLASS18.CFG is a
zeroed record, so no ARENA2 data is read) and writes `fixtures/dfo-rulesaa/<part>.json` as `[name, args, answer]`;
`cargo test -p dfo-rulesaa` holds every case to it.

Each case that stands a watchman carries the JS's trace: every die (`rand`), every sight ask of the collider with its
answer, every stand (`stood`: his feet, yaw, defender flag, height) and every walker disabled, in order. The Rust
replays it as a `WatchHost` (`tests/common/replay.rs`) and must ask for exactly those events, in that order, and end on
the same roster. A stand's own dice (his kit, his voice) are the host's and are not in the trace.

| Module | Ports | Conformance part |
|---|---|---|
| `law` | src/scenes/cityGuards.js: the watch's constants, angleDeg, indoorWatchSpot | `a_law` |
| `spawn` | src/scenes/cityGuards.js: spawnCityGuardsNow (the indoor arm, the immediate arm, the ring fallback, the witnesses and their countdown), turnNpc's stand (`Stand::from`), ringEnv and ringSpot over dfo-rulesd's placeFoeFreely and dfo-scenerules' entityOccupancy, makeNpcGuardsIntoEnemies, summonDefendersNow, standDefender, huntGuard | `b_spawn`, `c_defenders`, `d_roster` |
| `roster` | src/scenes/cityGuards.js: activeCount, watchStands, anyWatchStanding, frighten, dismissDefenders, recallDefender, defenderCount, enlistDefender, removeGuard; update's rules (the crime enlisting the defenders, the walk-away, the surrender flag's reset, the crime's charge ending, the countdown arriving where it was called, a defender's walk off with popAllowChange, the frightened run's end, the fall's bill, the prune); handleAttackFromPlayer; damageGuard's door and death (hunterTaken, the raid's spared defender, Murder, the stripped body, `killedBy`); spawnGuardAt's ZONE-WATCH scale; ledSync's health; playerSpares, playerSparesPerson; snapshotWorld's keep; PVP-GUARDS' hunters | `c_defenders`, `d_roster`, `e_small` |
| `civil` | src/scenes/cityGuards.js: resolveCivilianHit (the walker on the ray, the wall, the spared body, Murder or Assault), resolvePlayerHit's `canSee` and its spared filter | `e_small` |

## JS files

- src/scenes/cityGuards.js: DONE (`law`, `spawn`, `roster`, `civil`). PORTED ELSEWHERE: guardSeesPlayer
  (dfo-rulesn `guard_sight`, read there), placeFoeFreely (dfo-rulesd `systems::quest::scene_mount`), entityOccupancy
  (dfo-scenerules `scenes::quest`), findLowestOuterInteriorDoor (dfo-actors `player::doors`), hunterTaken and the
  villain's mirror (dfo-arena `pvp::villain`), resolveHit's selection (dfo-combat `reach`), weaponKnockbackSpeed
  (dfo-combat `damage::rules`), spaceFoes (dfo-actors `enemy::spacing`), WatchVoice and EnemySoundSource (dfo-actors
  `enemy::sounds`), rayPersonDistance (dfo-rulesg `road_strike`), damageShieldPool (dfo-ruless `player_entity`).
  DRAWING: releaseGuardBatch, update's batch list (the billboard frame, the conceal, the hit flash and glint, the
  Morrowind bodies' lane), drawBodies, drawVeiledBodies, the corpse marker's mint, its rebuild in offsetAll and
  groundMoved, the blood splashes and every sound. WIRING (no rule): ensureCareer, inTurn (the async turn; the Rust is
  one synchronous call), spawnGuardAt's entity, AI and billboard (the class-foe recipe and its loot are the host's;
  its roster record is `roster::Watchman::stood`), _armed and _targetFeet, the AI step and the attack machine in
  update, lootTargets, hoverName, hoverContents, liveTargets, liveHoverName, takeLoot, pileBody, physicalCorpses,
  collectPixel, clearLive, offsetAll, groundMoved, restoreWorld (a `spawn::stand` with the saved level), ledLand,
  ledBlow, spawnCityGuard and standBearer (one `spawn::stand`), hurtGuard, _damage, _debug.

## CLIENT-DECIDES

- `spawn::spawn_city_guards`: CLIENT-DECIDES: src/scenes/cityGuards.js:479 - who a crime turns, how many come and where.
- `spawn::hunt_guard`: CLIENT-DECIDES: src/scenes/cityGuards.js:460 - where a villain's hunter stands.
- `spawn::summon_defenders`: CLIENT-DECIDES: src/scenes/cityGuards.js:744 - the town's defenders and where they stand.
- `spawn::stand_defender`: CLIENT-DECIDES: src/scenes/cityGuards.js:799 - a raid's defender and where he stands.
- `roster::Watch::begin_frame`: CLIENT-DECIDES: src/scenes/cityGuards.js:1197 - the witnesses' countdown arriving, the
  watch walking away when the crime clears.
- `roster::Watch::attacked_by_player`: CLIENT-DECIDES: src/scenes/cityGuards.js:918 - Assault on a defender.
- `roster::Watch::fell`: CLIENT-DECIDES: src/scenes/cityGuards.js:954 - Murder when the player's hand fells a watchman.
- `civil::civilian_hit`: CLIENT-DECIDES: src/scenes/cityGuards.js:1662 - a swing's Murder or Assault in the street.

## What stays the host's

- A watchman's entity, AI, sounds and body. The roster keeps his flags; each door answers what the host does next
  (seed a pursuit, start a flight, take a body away, levy a crime through court.js's one setter).
- The witnesses' arrival begins inside the frame (`begin_frame`'s `arrive`), before the watch is driven. In the JS
  its later ring spots are placed after its awaits; a watchman that walked off in the same frame is then no longer in
  the occupancy, where the Rust's synchronous call still counts him. Only a ring spot within a metre of him differs.
- PVP-GUARDS: pvpGuardsHost's `feed.watch` is this roster standing, and its `settled` dfo-arena's `settledAt` over the
  places index. The hunt calls `spawn::hunt_guard` for each hunter due, counts `Watch::hunters`, and on its end
  removes each with `Watch::remove`.
