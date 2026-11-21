# dfo-rulesq

The dungeon's action graph, the gathering, hunting and fishing rules the hosts ask, a foe's strike traits and the PvP
fight's clock. `conformance/dfo-rulesq.fixture.mjs` runs each `conformance/dfo-rulesq/<part>.mjs` against the real JS
and writes `fixtures/dfo-rulesq/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesq` holds every
case to it.

| JS file | End | Module | Conformance part |
|---|---|---|---|
| src/world/actionSystem.js `ActionSystem` (movers, flats, effects, relays, doors, the chain cascade, `update`, save records, a peer's records, bashes and picks) | DONE | `action_graph` | `a_action` |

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
