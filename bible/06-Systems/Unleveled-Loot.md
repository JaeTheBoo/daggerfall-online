# Unleveled Loot

A port of Ralzar's Unleveled Loot v1.1.2 for Daggerfall Unity (MIT; Nexus mod 135): weapon and armour materials in loot,
shops and foe loadouts follow the place and the player's Luck, not the player's level. Players meet it as Orcish gear
near Orsinium and Orc Strongholds, better metal in deadlier dungeons, and Ebony or Orcish drops from Daedra and Orcs.
It is on by default; its switches and `Enabled` are in the Mods pane. It is ported 1:1 apart from the departures below.

## How it works

`installUnleveledLoot` (`src/systems/worldTick.js`, after every mod it overrides) registers three things:

- **RandomMaterial and RandomArmorMaterial overrides.** `unleveledRandomMaterial` rolls `Range(0, 92)` plus Luck's
  tenth and picks a material by place: a shop's shelf by its quality (Orsinium may stock Orcish), a dungeon by its
  quality, the wild by a small random. Armour (`armMatSelector`) uses the same roll for plate, chain or leather. Every
  loot pile, shop shelf and enemy loadout reads them through `src/combat/enemyEquipment.js`.
- **The death handler** (`unlevelDroppedLoot`, `addDaedric`, `addOrcish`). A Daedra's or an Orc's corpse may take a
  weapon or piece of its race's metal (Ebony for a Daedra, Orcish for an Orc) at 30-75% condition. Its gold is divided by the level, then multiplied by a roll
  of `Range(1, Luck's tenth + 1)` (`unlevelCorpseGold`). It is raised through `raiseEnemyDeath` at every kill.
- **`ModifyFoundLootItems`** (`unleveledGoldLootPiles`). Registered under DFU's name, which nothing reads, so it never
  runs, as in DFU.

The place the mod asks about (an open shop, its quality, the dungeon's type, the region) is published by
`src/scenes/worldModes.js` through `setUnleveledLootWorld`. The ten material switches are the mod's MultipleChoiceKeys
in the Mods pane.

## Rules

- All mods are on by default (Mac). The mod's arms do nothing without a player in a world: DFU's own roll stands.
- **Room gold with no player.** The game server rolls every served dungeon body with no player loaded. When a room's
  base raises a death (`room`, with the room's level and Luck), the handler still divides the corpse's gold
  (`unlevelCorpseGold`). Only the gold: there, the metal drop and the materials stay DFU's (the owner's choice).
- **Daedric is made at the forge** (the owner: Daedric gear is crafted, unless it is a special piece such as a gilded
  or a set piece). Every random piece takes `randomMaterial` or `randomArmorMaterial` (`src/combat/enemyEquipment.js`),
  which make a Daedric roll Ebony (`withoutDaedric`), with this mod on or off: loot piles, bodies, foes' kit, shop
  shelves, event spoils and the Delve vault. A Daedra's drop and a Mods pane switch to Daedric are Ebony too. The
  special rewards keep the whole ladder: an Elite Gate lord's piece, a revenant's trophy and a questline's named piece
  (`randomMaterialWithDaedric`), the Knightly order's top gift and the Sigil Broker's wares. A caravan's counter takes
  no Daedric piece (`src/net/realm/roadLaw.js` `metalMost`).
- Kept bug for bug: the dungeon exit does not clear the remembered dungeon type; region and dungeon start at 0 until
  the first door; the Seducer always drops a weapon.
- **METAL-RAMP** (Mac: "Level ramp"): a Daedra's or an Orc's drop below level 20 is its race's metal only on a
  draw of `Range(0, 20)` under the killer's level, else the level's middle metal (`rampMetal`: Elven, Dwarven, Mithril,
  Adamantium, Ebony as the level rises). The level and Luck are the raiser's, so a room's clients roll alike.
- A death drop records its rolled condition as `foundCondition`, so online a mended drop sells as it fell
  (`bible/06-Systems/Economy-Arc.md`).
- A dropped armour piece's condition is never above its own maximum.

## Daggerfall Unity

The mod overrides DFU's `FormulaHelper` RandomMaterial and RandomArmorMaterial and handles `EnemyDeath`. The 1.1.2
DLL is the law where it differs from the repository's 1.1.1 source. Departures: METAL-RAMP and `foundCondition` (both
because a new character could farm Orcish gear outside), the armour condition cap, and Daedric made Ebony. That last
one also departs from DFU's own `FormulaHelper.RandomMaterial` and `RandomArmorMaterial`, which reach Daedric at high
levels.

## Code and tests

- `src/systems/unleveledLoot.js` - the overrides, the selectors, the death handler, `rampMetal`
- `vendor/unleveledLoot/` - the manifest, modsettings and README
- `test/systems/unleveledLoot.test.js` - the tables, the transitions, the corpse drops, the dead hook, the seams
- `test/systems/daedricforged.test.js` - no random piece, drop or abyss upgrade is Daedric; named rewards may be
- `test/scenes/roombase_unleveled.test.js` - a room's body with no player: its gold divided, nothing else moved

