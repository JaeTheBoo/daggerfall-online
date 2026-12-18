# Stone's Throw

Stone's Throw (effect 47, sub-type 255) is a Destruction effect of the game's own. It tears 1 to 10 stones out of
the ground in front of the caster, lifts them to eye height, and throws them one after another at the point under
the crosshair. Each stone lands the whole spell on the first foe it strikes. Daggerfall and Daggerfall Unity have no
such effect: the whole effect is the departure. Its landing is Daggerfall Unity's Damage Health (`DamageHealth.cs`),
unchanged.

## How it works

**Making it.** A player makes it in the Spell Maker, as a Destruction effect with a magnitude, a number of stones
and no duration or chance (`src/systems/spell/spellEffects.js`, its `stones` flag). The stones are a setting no
other effect has (`stoneCount`, `src/systems/spell/stoneEffect.js`): 1 to 10, and 1 for an effect made without it.
The classic window shows a Stones spinner on the duration row (`spellMakerWindow.js`), and the enhanced window a
Stones group (`enhancedPorts.js`). Its one target is Single Target at Range (`TARGET_FLAGS_THROWN`, `spellMaker.js`
`allowedTargetsOf`). Its element is Magic alone (`MAGIC_ONLY_KEYS`, `src/systems/effects.js`): a stone has no element
to resist. No shop or guild sells it.

**One a spell.** A spell holds one Stone's Throw at most, since one sets the cast's whole volley (`spellMaker.js`
`effectJoins`). Once a spell has one, the Spell Maker's effect list leaves it out (`groupsOfferedBeside`), the filter
Daggerfall Unity's own note at that list asks for (`DaggerfallSpellMakerWindow.cs`, AddEffectButton_OnMouseClick).
The `spellMake` act refuses a spell with two (`madeSpell.js` `madeByMaker`), and a saved spell with two keeps the
first (`madeSpellHeld`). Any other effect may still repeat, as in Daggerfall Unity.

**The price.** One stone costs what Damage Health costs (`spellcost.js`, row `47,255`). Each stone carries the whole
spell, so `calculateCastCost` multiplies the spell's gold and spell points by its stones. The effect editor's own
label does the same (`editedEffectCost`). A made spell carries its stones on the `spellMake` act as a fourteenth
number, in its cast key (`gsWire.js` `spellKey`) and in the game server's copy (`madeSpell.js` `madeSpellHeld`).

**The damage.** Each stone lands as Damage Health (`isDamageHealth` in `effects.js`, `isDamageHealthEffect` in
`spellcast.js`). Its magnitude, the target's saving throw, resistance to Magic and Destruction's potency all count as
they count for Damage Health. A duel and PvP take it as they take Damage Health (`DUEL_SPELL_TYPES`,
`PVP_SPELL_TYPES`).

**The size** (`stoneThrow.js` `stoneSizeOf`, `stoneVolleyOf`). A stone is as wide as the magnitude it deals on
average at the caster's level: 0.2 m, and 0.08 m more for each unit of the magnitude's square root. It is held
between `STONE_SIZE_MIN_M` and `STONE_SIZE_MAX_M` and kept to whole centimetres, so a magnitude of 14 throws a stone
0.5 m wide and one of 100 a stone 1 m wide. A bigger stone throws more and bigger chips and sounds deeper. Its hit
radius stays the spell missile's.

**The volley** (`src/systems/spell/stoneThrow.js` `stoneVolley`). The page and the game server both fly the stones
by this one law. The stones rise together at eye height, three stone widths in front of the caster and at least
1.2 m. The first rises 20° right of the aim, so it does not hide the crosshair, and the second 20° left. The rest
step outward, right and left in turn, a stone and a quarter apart. A volley too wide for 75° either side stands
further out. A wall or slope nearer than a stone's place brings it back, half its width and 0.1 m short of the wall.

**The throw.** The stones rise for `STONE_RISE_S` and meet nothing while they rise. They are thrown in turn,
`STONE_THROW_GAP_S` apart, at the spell missile's speed. Each flies toward the point under the crosshair: the first
body, wall or ground along the aim, or the point `STONE_AIM_MAX_M` along it (`stoneAimPoint`). The page names its
foes as the bodies and the game server names the room's live foes, so a volley meets at the foe aimed at. A stone's
life counts from its throw.

**The look** (`src/scenes/stoneThrowFx.js`). The stone is Poly Haven's Moon Rock 02 (CC0), shipped in
`public/art/stone-throw/` with its credit in `SOURCES.md`. The POI glTF importer reads it, and the game draws each
stone at its own width with its colour map alone. It comes up from the ground under its risen point, at most 3 m
below, so on a bridge it does not come from the river bed. Chips of rock fly where it comes up and where it breaks.
It spins as it flies.

**The sound** (`src/scenes/stoneThrowFx.js`). The sounds are Freesound's, in `public/sfx`: one rise for a volley, a
throw for each stone, and a crack and a crumble where each breaks. They play when Enhanced Sounds is on. The rise and
the crack are two cuts of Artninja's rock hits and the throw is newagesoup's whoosh, all CC BY 4.0, so the About screen
credits both authors (`src/ui/credits.js`). The crumble is CC0. `public/sfx/SOURCES.md` names each source and cut.

**Online.** In a dungeon the game server flies the seat's volley, each stone with a `hold` on its flight
(`11-Multiplayer/Server-Combat.md`, A spell in flight). In a cell and a building the page flies the stones. It tells
the cast as the volley leaves, and the server charges it once. Each stone that reaches a held foe then sends a
`stone` frame (Server-Combat.md, A Stone's Throw at a held foe). A peer's pose carries `cs`, the stones a cast threw,
and `cz`, their width in centimetres (`src/net/wire.js`). The peer's page draws that volley rising and thrown.

## Rules

- A stone meets nothing while it rises.
- Each stone's damage is Damage Health's, from the magnitude set in the Spell Maker.
- Each stone costs the whole spell.
- The page and the game server fly the stones by one law, `stoneVolley`.

## Code and tests

- `src/systems/spell/stoneEffect.js` - what a Stone's Throw is, and how many stones it throws
- `src/systems/spell/stoneThrow.js` - the stones' size, where they rise, their holds and their throws
- `src/scenes/stoneThrowFx.js` - the stones' mesh, chips and sounds
- `src/scenes/hostMagic.js` - the cast engine flies each stone as a missile that waits while it rises
- `game-server/src/missiles.js` `hold`, `game-server/src/spellFlight.js` - the server's flight
- `game-server/src/spells.js` `stone` - a stone the page flew, landed on a held foe
- `test/systems/stonethrow.test.js`, `test/server/gameserver_field.test.js`
