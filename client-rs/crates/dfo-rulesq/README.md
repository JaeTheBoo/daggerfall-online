# dfo-rulesq

The dungeon's action graph, the gathering, hunting and fishing rules the hosts ask, a foe's strike traits and the PvP
fight's clock. `conformance/dfo-rulesq.fixture.mjs` runs each `conformance/dfo-rulesq/<part>.mjs` against the real JS
and writes `fixtures/dfo-rulesq/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesq` holds every
case to it.

| JS file | End | Module | Conformance part |
|---|---|---|---|
| src/world/actionSystem.js `ActionSystem` (movers, flats, effects, relays, doors, the chain cascade, `update`, save records, a peer's records, bashes and picks) | DONE | `action_graph` | `a_action` |
| src/scenes/fishHost.js `fishKind` `looseNodesOf` (HELM-NET's `busy`, SHORE-CAST's `waterAt`, HIGH-CAST's `waterY`, the cast's key) and `answered` | DONE | `fish_cast` | `b_fish` |
| src/systems/questlines/qlActs.js `noteAct`, `setActSink`, the hearers | DONE | `acts` | `c_acts` |
| src/scenes/foeTraitsHost.js `strikeTraits`, `traitsFrame` | DONE | `foe_traits` | `d_traits` |
| src/scenes/huntHost.js `createBodyStamps`, `bodiesOf`, `bodiesHere`, `huntKind`'s rows (the search by its loot's key) and `answered` | DONE | `hunt_bodies` | `e_hunt` |
| src/net/peer/peerGather.js `createGatherPose` | DONE | `gather_pose` | `f_pose` |
| src/scenes/treeHost.js `treeKind` `felled`, `frame`, `refused`, `dropped` | DONE | `tree_fall` | `g_tree` |
| src/scenes/gatherHost.js `press` (`deps.choose`), `pressRow`, `pressable`, `rowLabel`, `finish`'s end, `blowLanded`, `fallNow`, `fell`, `answered`'s fall and refusal | DONE | `gather_press` | `h_gather` |
| src/systems/hunt/gatheredLog.js `noteGathered` | PORTED ELSEWHERE | dfo-trades `hunt::trophies::GatheredLog::note` (also run by `b_fish`) | - |
| src/systems/firmamentLive.js `firmActMult` | PORTED ELSEWHERE | dfo-powers `firmament::live` `act_mult` | - |
| src/scenes/pvpFlagHost.js `pvpFightLeft` | PORTED ELSEWHERE | dfo-arena `pvp::flag` `fight_left`, `pvp_aggro_left` | - |
| src/net/gsWire.js `hitHand` | PORTED ELSEWHERE | dfo-rulesg `gs_foe_casts::hit_hand` | - |
| src/scenes/gsFoeCasts.js `ownCompanion` | PORTED ELSEWHERE | dfo-rulesg `gs_foe_casts::own_companion` | - |
| src/scenes/gsToldHost.js the ally branch | PORTED ELSEWHERE | dfo-rulesg `gs_foe_casts::ally_frame` | - |

## How a host wires the action graph

- Build it with `ActionGraph::new(Seams { .. })`: the player's level and Lockpicking, the rolls, the castle flag, the
  foyer doors' context and `resolve_position` (the layout's position index). Set `lockpick_host` where a tumblers'
  host takes the lock, `on_changed` where the room shares the doors.
- Every call that touches the collider takes it as `&mut dyn Buckets`; `dfo_motor::collider::Collider` is one. With a
  motor's collider and a body, `update` carries the body on a mover (dfo-motor `Mover::stand`).
- Drain `take_events()` after each call: sounds, texts, a riddle (`ShowTextInput`, answered through
  `answer_text_input`), a teleport and its portal, damage, a door's swing, the shared records (`Changed`).
- automapSheet's moved bucket and the echoes (dfo-realm `dungeon::echo`): `ActObj::echo_view` is the object as
  dungeonEcho.js reads it, `next_of` its chain link, `chain_targets` what only a chain moves.

## How a host wires the gathering rules

- `gather_press::press` takes the node's rows (each with its `needLine` words) and `deps.choose`; the host opens the
  row's loot or starts its act as `Pressed` says, and keeps `offered` for the list's later `pick`.
- Keep one `ActFall` per finished act. Call `finish`, `blow_landed` and `answered` with the node as the book and the
  stood pixel read it now, then do each `FallEvent` in order.
- `tree_fall::TreeFalls` makes no batches: the host makes them in the `make` callbacks, destroys every id it hands
  back as gone, and calls `logs_arrived` when the Logs texture is in.
- `fish_cast::FishCast` and `hunt_bodies` answer what the kinds stand; the host checks the tools and the water, and
  passes `answered`'s act to `acts::ActHub::note_act`.

## Departures (both where the JS throws)

- A chain that loops back on itself recurses without end in the JS; the cascade stops at `CASCADE_MAX` deep here.
- An effect's or a relay's record left mid-tween (a peer's word) throws in the JS `update`: it has no translation.
  Here it is not stepped. `toggleDoor` and `lockpicked` on an object that is not a door start a swing on it in the
  JS; the hosts call them on doors alone, and the fixture does too.

## CLIENT-DECIDES

- `action_graph::ActionGraph::run_effect`: src/world/actionSystem.js:662 - a Hurt21 trap's damage roll and the
  CastSpell cooldown.
- `action_graph::ActionGraph::attempt_bash`: src/world/actionSystem.js:1321 - the d100 that bursts a door.
- `action_graph::ActionGraph::attempt_lockpicking`: src/world/actionSystem.js:1404 - the pick's d100.
- `hunt_bodies::BodyStamps::stamp`: src/scenes/huntHost.js:84 - a body's key is minted on this page at the player's
  own kill.
