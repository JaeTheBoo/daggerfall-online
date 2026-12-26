# Daggerfall Enemy Expansion (DEX)

Kamer & Kab's mod Daggerfall Enemy Expansion 1.3.4, ported from its own source: fifty new enemies (goblins, trolls,
minotaurs, golems, mounted knights, necromancers, witches and more), sixteen classic ones restatted, new encounter
tables for every dungeon type and climate, four spells, the mod's on-hit effects, and a Troll that gets back up. The
player meets it as new foes everywhere. It is on by default and listed in Settings with the other mods. The vendored
record (provenance, files, art) is `vendor/daggerfall-enemy-expansion/README.md`.

## How it works

- **Install.** `installEnemyExpansion` (`src/systems/enemyExpansion/dexInstall.js`) does what the mod's
  `BestiaryMod.Start` does, once at game load: it reads the mod's tables (`src/systems/enemyExpansion/dexTables.js`,
  through the mod's own CSV helpers in `dexCsv.js`) and registers careers, enemy rows, names and quest foes. The tables
  are the bundle's files verbatim (`dexTableText.js`).
- **Enemy doors.** The port's enemy code has DFU's mod doors: `src/characters/enemy/customEnemies.js` (custom careers
  and names), `registerEnemyRows` in `src/characters/enemy/enemyBasics.js` (new rows and edits of classic rows) and
  `loadEnemyCareer` in `src/characters/enemy/enemyEntity.js`. New monsters are ids 256-290; new classes 384-398.
- **Sprites.** A mod archive draws from the texture door as DFU imports it (`src/systems/enemyExpansion/dexSprites.js`,
  `dexArt.js`): real frame counts, the xml scales, emission maps, NoShadow and the ghost shader.
- **Encounters.** `src/systems/enemyExpansion/dexEncounters.js` picks a dungeon's table on entry, seeded so every visit
  and every machine gets the same pick, and the climate's day, night and city-night tables on DFU's PlayerGPS events
  (`src/world/playerGps.js`).
- **Combat.** `src/systems/enemyExpansion/dexCombat.js`: DFU's on-hit arms plus the mod's four (Blood Leech, Silence,
  Daemon Touch, Wrack), the skeletal rule, groups and languages, and forced gender. Spells and spellbooks are
  `dexSpells.js`.
- **Equipment.** `src/systems/enemyExpansion/dexEquipment.js` kits the new classes by their tables while Roleplay &
  Realism: Items' realistic enemy equipment is on.
- **The Troll.** `src/systems/enemyExpansion/dexTroll.js`: a dead troll's body has no loot and rises as a new troll
  after 10 seconds of game time. Only a spell's missile can burn it to ash for good. Bodies still down are saved
  with the game. The mod's `Cheat.DisableTrollRespawn` setting stops the rise.
- **A Troll's kill.** A fall the Troll gets up from is no kill: it pays no Renown, no Tribute and nothing else that
  answers a kill. The kill counts once, when the body burns, by the blow that felled the Troll
  (`src/scenes/foeKill.js`). A body keeps the kill it owes through a save. A bounty's pack follows a Troll that rose and counts it
  when it burns. With the rise turned off, and for a Troll a quest or a world event stood, the kill counts at the
  fall. A line tells the player how to end a Troll, once a minute at most (`BURN_HINT_EVERY_MS`).
- **Hides.** Hunting skins the mod's animals for their family's hide (`src/net/professionLaw.js`).
- **Morrowind bodies.** `src/systems/enemyExpansion/dexBodies.js` matches each new monster to the Morrowind creature
  that is it and moves as it does, or declares a miss and keeps the sprite. Lizard men are people (Argonians). Classes
  are people, except riders, which keep their sprite.
- **MUDEX.** With DEX loaded and Meaner Monsters on, the port loads MUDEX (Ralzar's form of Meaner Monsters for DEX)
  instead: its two tables read after DEX's, and Meaner Monsters' own rows and scales stand aside
  (`src/systems/enemyExpansion/dexSwitches.js` `mudexLoaded`, `meanerMonstersAlone`).
- **Unknown creatures.** An encounter table may name a creature no mod has. `replaceUnknownCreatures` (`dexTables.js`)
  gives each such place a creature the game can stand, once at load, on the page and the game server alike. So a
  dungeon stands as many foes at every level. MUDEX's two Animals tables end on 334, a misprint of 34, the Dragonling
  (`MISPRINTED_CREATURES`). Any other unknown takes its nearest neighbour in the table.

## Rules

- The mod is ported 1:1 from its own source, and its new enemies get Morrowind bodies where Morrowind has the
  creature (Mac).
- Permission recorded (Mac). The art follows Port-Doctrine: pictures that are Daggerfall's own records are rebuilt
  from the player's ARENA2, never carried; the authors' repaints of Daggerfall sprites ship under Port-Doctrine's
  fourth exception (Mac).
- Every mod is made compatible: Meaner Monsters beside DEX is MUDEX, with no switch of its own (the owner).
- The mod's switch is `Enabled` (on), read once at load; a change waits for the next load.
- Online, the room takes the mod whole. A troll's body belongs to its foe's runner: only the runner counts, rises and
  burns it. A copy's missile is sent to the runner. The game server burns the body of a Troll it holds and tells its
  kill (`11-Multiplayer/Server-Combat.md`, A Troll's body). A Troll a served dungeon runs never rises, so its kill
  counts at the fall.
- A game server that runs a dungeon's foes installs the mod as an online client does, at the lane's switches
  (`game-server/src/mods.js`, `11-Multiplayer/Server-Combat.md`), and sizes its enemies by their pictures' headers.
- New enemies show their names in the player's language (`src/systems/enemyExpansion/dexNames.js`); the mod shows its
  English names in every language.
- A soul the trap takes from one of the mod's monsters binds at the Item Maker as a classic monster of its kind, the
  nearest in level (`src/systems/enemyExpansion/dexSouls.js`, the owner). The maker lists that classic soul, at its
  price and with its side effects, and the item records it. Binding spends a gem that holds a mod's soul before one
  that holds the classic soul, which a shop prices higher (`mysticism.js` `removeFilledTrap`). The mod's people are
  humanoids, whom no trap takes.

## Daggerfall Unity

The mod is a DFU mod (`BestiaryMod.cs`, `DEX_RRICompat.cs`, the troll corpse scripts). Departures: localized names;
Morrowind bodies (DFU draws only sprites); online play; MUDEX is loaded for the player where Meaner Monsters only asks
the player to switch; an unknown creature in an encounter table is replaced, where DFU stands an enemy it never sets
up (`SetupDemoEnemy.ApplyEnemySettings`); a Troll's kill counts once its body burns, where DFU raises each fall's
death; a mod monster's soul binds as a classic one, where DFU's Soul Bound (`SoulBound.cs` `EnumerateFilledTraps`)
counts only the 43 classic souls and such a gem never enchants.

## Code and tests

- `src/systems/enemyExpansion/` - the port: install, tables, encounters, combat, spells, equipment, troll, bodies,
  switches
- `src/characters/enemy/customEnemies.js`, `enemyBasics.js`, `enemyEntity.js` - DFU's enemy doors
- `src/systems/enemyExpansion/trollBody.js` - the body's numbers and what a spell does to it, the page's and the game
  server's one copy
- `src/scenes/corpsePrefabHost.js` - the hosts' door for the troll's corpse prefab
- `src/scenes/foeKill.js` - when a foe's death is a kill; `test/scenes/foekill.test.js`
- `tools/dexExtract.mjs` - splits the bundle's art and measures it against every TEXTURE record
- `test/systems/enemyExpansion/` - the port, the record against the DLL (`dex0_record.test.js`), sprites, a
  monster's soul at the Item Maker (`dexsouls_bind.test.js`)
- `test/net/world2.test.js`, `test/net/bodyloot_protocol.test.js` - the troll online
- `test/server/gameserver_mods.test.js` - the mod on the game server, against the online client's collection
