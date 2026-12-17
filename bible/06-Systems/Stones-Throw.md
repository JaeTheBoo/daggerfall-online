# Stone's Throw

Stone's Throw (effect 47, sub-type 255) is a Destruction effect of the game's own. It tears a stone out of the ground
beside the caster, lifts it to eye height, and throws it at the point under the crosshair. The first foe it strikes
takes damage. Daggerfall and Daggerfall Unity have no such effect: the whole effect is the departure. Its landing is
Daggerfall Unity's Damage Health (`DamageHealth.cs`), unchanged.

## How it works

**Making it.** A player makes it in the Spell Maker, as a Destruction effect with a magnitude and no duration or
chance (`src/systems/spell/spellEffects.js`). Its one target is Single Target at Range (`TARGET_FLAGS_THROWN`,
`spellMaker.js` `allowedTargetsOf`). Its element is Magic alone (`MAGIC_ONLY_KEYS`, `src/systems/effects.js`): a stone
has no element to resist. It costs what Damage Health costs (`spellcost.js`, row `47,255`). No shop or guild sells it.

**The damage.** The stone lands as Damage Health (`isDamageHealth` in `effects.js`, `isDamageHealthEffect` in
`spellcast.js`). Its magnitude, the target's saving throw, resistance to Magic and Destruction's potency all count as
they count for Damage Health. A duel and PvP take it as they take Damage Health (`DUEL_SPELL_TYPES`,
`PVP_SPELL_TYPES`).

**The flight** (`src/systems/spell/stoneThrow.js` `stoneLaunch`). The page and the game server both fly the stone by
this one law. The stone rises at eye height, `STONE_AHEAD_M` in front of the caster and `STONE_SIDE_M` right of the
aim, so it does not hide the crosshair. A wall or slope nearer than that brings it back, `STONE_WALL_GAP_M` short of
the wall. It rises for `STONE_RISE_S` and meets nothing while it rises. Then it flies at the spell missile's speed
toward the first wall or ground along the aim, or the point `STONE_AIM_MAX_M` along it. Its life counts from the
throw. The aim's point reads walls and ground only, because the game server sees no picture of the foes.

**The look and the sound** (`src/scenes/stoneThrowFx.js`). The stone is Poly Haven's Moon Rock 02 (CC0), shipped in
`public/art/stone-throw/` with its credit in `SOURCES.md`. The POI glTF importer reads it, and the game draws it
`STONE_SIZE_M` wide with its colour map alone. It comes up from the ground under its risen point, at most 3 m below,
so on a bridge it does not come from the river bed. Chips of rock fly where it comes up and where it breaks. It spins
as it flies. Its sounds are the game's own rubble, whoosh, pick and crumble clips, played when Enhanced Sounds is on.

**Online.** The game server flies a seat's stone with a `hold` on its flight (`11-Multiplayer/Server-Combat.md`, A
spell in flight). A peer's pose carries `cs` 1 for a cast that threw a stone (`src/net/wire.js`), and the peer's page
draws that stone rising and thrown, as it draws any peer's missile.

## Rules

- A stone meets nothing while it rises.
- The stone's damage is Damage Health's, from the magnitude set in the Spell Maker.
- The page and the game server fly the stone by one law, `stoneLaunch`.

## Code and tests

- `src/systems/spell/stoneThrow.js` - where the stone rises, its hold and its throw
- `src/scenes/stoneThrowFx.js` - the stone's mesh, chips and sounds
- `src/scenes/hostMagic.js` - the cast engine flies the stone as a missile that waits while it rises
- `game-server/src/missiles.js` `hold`, `game-server/src/spellFlight.js` - the server's flight
- `test/systems/stonethrow.test.js`
