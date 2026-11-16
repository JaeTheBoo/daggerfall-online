# Dungeon Traps

Daggerfall's dungeons wire traps to plates, levers and doors: objects that hurt, cast a spell, drain magicka or poison
when they fire. A forged dungeon lays the Forge's own: a pressure plate in a passage that hurts, drains magicka or
poisons by the dungeon's type (`src/world/forge/forgeScenery.js`). Both keep their bite. What changes is that a player
can see one coming and disarm it. The Features row is `dungeon-traps`, on by default and forced on online, since a room
plays one rule.

## Which objects are traps

`src/systems/dungeon/trapLaw.js` `trapKindOf` reads an action object's flag. An effect or door object whose flag is one of
the action system's effect flags (`EFFECT_ACTION_FLAGS`) is a trap: `spell` for CastSpell, `drain` for DrainMagicka,
`poison` for Poison, and `hurt` for the rest.

## Noticing a trap

A trap is noticed in two ways, and only while it stands in plain sight of the player's eye:

- **In passing.** Within 3 m (`TRAP_NOTICE_M`), on one roll a trap a visit: the same answer however often the player
  passes. The chance is 50%, plus a point for each point of Luck over 50 (less under it), plus a quarter of the
  Lockpicking skill, held between 25% and 95% (`trapNoticeChance`).
- **On a look round.** Switching to Info mode reveals every trap in plain sight within the look round's reach
  (`SENSE_M`), with no roll.

A noticed trap says what it would do ("You notice a trap ahead: it would hurt you.") and glows a warning red-orange, in
a form apart from the look round's four kinds, while it stands within the look round's reach.

## Disarming a trap

In Steal mode a noticed trap can be activated, and the lock window opens on it (`src/scenes/dungeon/trapsPart.js`). The
pick is the lockpick host's own for a lock underground (`src/scenes/lockpickHost.js` `inside`, the door's and the
chest's): DFU's interior lockpicking chance (`interiorLockpickingChance`) at the trap's lock
(`trapLock`): a spell 12, poison 10, a drain 8, and a hurting trap twice its bite, from 2 to 18. Every trap stays under
the magically held tier, so a hand can always try. A disarmed trap never fires again this visit; the save keeps it.

## Poison traps poison

A poison trap gives one of the eight weapon poisons, picked by the trap's own number (`trapPoisonType`), through the
same law a poisoned blade uses (`inflictPoison`).

## Daggerfall Unity

DFU's `DaggerfallAction` runs the same effect flags and has no notice, glow or disarm. Its poison arm is empty, so a
poison trap did nothing. Daggerfall Online gives it its bite: a named departure (SCOPE1), written beside the poison branch in
`src/world/actionSystem.js`.

## Code and tests

- `src/systems/dungeon/trapLaw.js` - the law
- `src/scenes/dungeon/trapsPart.js` - the engine's part: the notice, the glow, the disarm, the save
- `src/world/actionSystem.js` - `effectGate` (a disarmed trap fires nothing) and `poisonPlayer`
- `src/world/forge/forgeScenery.js` - the Forge's own traps, by type
- `test/systems/dungeon/traps.test.js`, `test/world/forge/forge.test.js`, `tools/mutants/dungeon_traps_landmarks.json`
