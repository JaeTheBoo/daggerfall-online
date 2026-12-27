# Dungeons far from a city

Online, the dungeons far from any city are harder for a strong character. The farther out one stands, the likelier each
of its foes is a strong or a high-end creature, the more champions and elites it holds, the tougher its strong foes are,
and the more its loot pays. A sign of one to three skulls says it. Near a city nothing changes, and nothing changes for a character under level 20.
Offline no dungeon is graded.

## The grade

`dungeonFarGrade` (`src/systems/dungeon/farDungeon.js`) gives a dungeon a grade from 0 to 3 by the distance to the
nearest city, in map pixels (`src/world/cityDistance.js`). In the Bay a city is a place of MAPS.BSA of the type
TownCity, 410 of them. Past the Bay it is a city of the port's own places, the seven capitals among them, 78 in all, and
a Bay city counts there where it is nearest. A Bay dungeon is measured to the Bay's cities alone.

Cities are far rarer past the Bay, so each ground has its own distances (`FAR_GRADE_PIXELS`):

| Grade | Sign | Skulls | In the Bay | Past the Bay |
| --- | --- | --- | --- | --- |
| 0 | none | none | nearer than 20 | nearer than 100 |
| 1 | Outlying | 1 | from 20 | from 100 |
| 2 | Remote | 2 | from 30 | from 150 |
| 3 | Forsaken | 3 | from 40 | from 200 |

About a quarter of the Bay's dungeons are graded, one in 25 at grade 3, and just over half of the spawned dungeons past
it, one in nine at grade 3.

A dungeon that sets its own difficulty has grade 0: a main quest's, an Abyss Dungeon, a hall of Cyrodiil's tiers, a
capital's castle, an isle's, the arena's undercroft, an Ocean Hole's abyss, and every place the port makes on no map.
An Elite dungeon is graded as any other, so an Elite dungeon far out is the hardest of them.

## The sign

The word stands after the tier and the size (`src/systems/dungeon/dungeonTier.js` `DUNGEON_FAR_TEXT`). Under all the
words stands a row of skulls, one for each grade (`src/ui/dungeonSkulls.js`):

- **At the door** the word has a line of its own under the size, and the skulls stand under it, in the middle.
- **On the held map** the skulls stand under the label at the pointer, from its left edge.
- **On the overworld** they stand under the plate's second line, in the middle.
- **In the line on entering** and the map's box the word stands alone.

The sign is the place's, so every player reads the same, whatever their level. A dungeon of grade 0 has no word and no
skull. The skulls are hidden from a screen reader, which reads the word.

The picture is `vendor/riarey-skulls/dungeon-skull.png`, one of Tanya Riarey's Skull Game Icons, painted by hand and
free under CC0. `tools/dungeonSkull.mjs` makes it: the bone charcoal with a green light, the eyes red, shrunk to 15 by
16 and drawn at that size.

## The chance table

The dungeon's own tables roll its foes and its groups are mixed over their kin, as anywhere. Then each foe draws once
from the table of the dungeon's grade (`src/characters/farFoes.js` `FAR_CHANCES`):

| Grade | Turned strong | Turned high-end | Champions in 1,000 | Elites past its own |
| --- | --- | --- | --- | --- |
| 0 | 0 | 0 | 70 | 0 |
| 1 | 20% | 6% | 100 | 0 |
| 2 | 25% | 14% | 140 | 1 |
| 3 | 30% | 25% | 200 | 2 |

A strong creature is of level 13 to 18, such as a Wraith, a Gargoyle or a Fire Daedra. A high-end one is of level 19 or
more, such as a Lich, an Ancient Vampire, an Orc Warlord or a Daedra Lord. The chances start at level 20 with a small
share, grow by an even step each level, and are whole at level 30 (`farShareAt`). The level is the one the roster is
drawn at, the first player's in the room.

- **What it becomes** (`farPoolOf`). A creature of the rank drawn, from the foe's own family or from the dungeon type's
  list (`FAR_FOES`): liches and vampires in a crypt, Daedra in a coven, ogres, minotaurs and warlords in a cave. A foe
  already of that rank keeps its kind. A swimmer stays a swimmer.
- **No kind twice in a room.** A foe never becomes a kind that already stands by it. With every high-end kind standing,
  it draws a strong one.
- **Who never changes.** A foe a block's maker placed, and a passive one.
- **The count never changes.** The table changes kinds alone, so the page and the server list the same foes in the same
  order at any level.

## What makes a strong foe tougher

A strong or high-end foe of a graded dungeon stands at the row of its kind (`src/characters/farFoeStats.js`
`FAR_STATS`). Each kind has what its fight lacks. One that dies before it strikes takes more hits, one that hardly
hurts strikes harder, and one with little health has more. A row holds three values, whole at grade 3 and level 30:

| Kinds | Fewest hits | Health | Blows |
| --- | --- | --- | --- |
| Heavy hitters: vampires, liches, wraiths, the Orc Warlord, the Daedra Lord, the Ogre | 5 to 8 | x1 to 1.5 | x1 |
| Walls: the Mummy, the atronachs, the Gargoyle | 7 to 8 | x1 to 1.5 | x2 to 2.5 |
| Casters: the Frost and Fire Daedra, the Daedra Seducer, mages, druids | 5 to 7 | x1 to 1.5 | x1 to 2.5 |
| Fighters: the Knight, the Warrior, the Barbarian, the Archer | 6 to 8 | x1 | x1 to 1.75 |
| Skirmishers: the Thief, the Assassin, the Monk, the Dire Ghoul | 5 to 6 | x1 to 1.5 | x1.25 to 2.5 |

A value grows by thirds with the grade, and with the level by the share the chances grow by. A common creature has no
row, so it still falls to one good hit.

- **The fewest hits** (`hitTaken`). One hit takes at most the foe's full health divided by them. A hit is a blow, a
  shot, a spell, a round of one, or what a power adds to one. It holds for a sneak attack and a critical hit too. A bow
  and a two-handed weapon strike about half as often, so a hit of theirs counts as two. Under level 30 the raise is
  smaller, so one arrow can still fell a strong foe there. A champion or an elite takes half as many hits again. A kill
  that is no blow, such as a Disintegrate, and a fall are not held.
- **Health and blows.** A champion's or an elite's own raise counts toward the row: the larger of the two stands, never
  both. A foe's spells do not grow with its blows.
- **What it teaches** does not change. The raise answers the place and the player, as the hero's threat does, so a
  skill gains from the foe what it gained before (`src/systems/foeStrength.js`).
- **Who keeps its own strength.** A foe whose record names its level, and an ally of the player's.

The page and the game server stand a foe by the same rule (`src/systems/dungeon/dungeonFoeStand.js` `standInDungeon`).
Online the server's landing holds the hit, and the page holds its own number to it.

A foe in any dungeon, near a city or far, also has a limit on what one of its hits takes from a strong player
(`05-Combat/Balance-Arc.md`, A dungeon foe's hit has a limit).

## Who reads it

- The page (`src/scenes/dungeonContext.js`) and the game server (`game-server/src/foes.js` `_stand`) turn the same
  foes, by dice named for the roster's seed (`src/systems/dungeon/foeRoster.js`) and the foe's place in the list. In a
  player's own copy of a dungeon the seed is that player's for the day, so each player meets other strong foes. The
  server's kinds and marks are the ones that stand.
- The waves of a delve's encounters turn too (`farWavePickers`, `src/scenes/delve/delveHost.js`), and so does the foe
  that wakes a rest (`game-server/src/restEncounters.js` `_species`).
- The balance log's `room` line says the grade (`far`), so deaths and kills can be read by it. A foe's own line says its
  fewest hits.

## The loot

A far dungeon pays more in two ways. Its stronger foes, champions and elites carry their own kinds' better loot. And
its grade multiplies what its foes, piles and vaults hold (`src/systems/loot/farLoot.js` `FAR_LOOT`):

| Grade | Whole multiplier |
| --- | --- |
| 0 | 1 |
| 1 | 1.15 |
| 2 | 1.3 |
| 3 | 1.5 |

The multiplier starts at level 20 and is whole at 30, by the share the far foes stand by, at the level the loot is
rolled at. In a player's own copy of a dungeon that level is no more than the one its foes stand at, so weak foes
never pay a strong player's loot. It is of three things: the chance each item drops, the odds of a better rarity, and
the gold.

- **A foe and a pile** (`src/scenes/roomBaseRoll.js` `eliteLootOptions`, `rollPileLoot`). It goes over an Elite
  dungeon's own factors and a day's richness. The page and the server roll one list by it.
- **A delve's vault** (`src/systems/delve/delveVault.js` `vaultSource`). Its gold is multiplied. Its known piece is
  drawn once more when it comes up Magic, as often as the vault's quality is over 1. So an Elite dungeon's vault holds a
  better piece too.

With the foes and the multiplier together, a whole dungeon at level 30 is worth about 1.2, 1.5 and 2 times what it is
near a city, by grade.

This is a departure: a DFU dungeon is as hard in every place and pays the same, and only the player's level moves it. In
DFU one hit takes all it rolls.

## Where it lives

- `src/world/cityDistance.js` - the distance to the nearest city; `setCityMaps` hands it the game's maps
- `src/systems/dungeon/farDungeon.js` - the grade
- `src/characters/farFoes.js` - the chance table, the lists by dungeon type, the turn
- `src/characters/farFoeStats.js` - each strong kind's row, and the most a hit takes from it
- `src/systems/dungeon/dungeonFoeStand.js` - what a foe wears for the dungeon it stands in
- `src/systems/loot/farLoot.js` - the loot's multiplier
- `src/ui/dungeonSkulls.js`, `tools/dungeonSkull.mjs`, `vendor/riarey-skulls/` - the skulls
- `test/world/citydistance.test.js`, `test/systems/fardungeon.test.js`, `test/characters/farfoes.test.js`,
  `test/systems/loot/farloot.test.js`, `test/ui/dungeonskulls.test.js`, `test/server/gameserver_fardungeon.test.js`,
  `test/server/gameserver_loot.test.js`; `tools/mutants/fardungeons.json`
- `test/characters/farfoestats.test.js`, `test/scenes/farfoes_page.test.js`, `test/server/gameserver_farstats.test.js`;
  `tools/mutants/farfoestats.json`

## Owner's decisions

- Dungeons farther from a city are harder, with higher-end foes and harder fights.
- It is for high-level characters.
- The foes come off a chance table: the harder the dungeon, the likelier a very strong foe.
- One to three skulls say how hard a dungeon is, one the easiest and three the hardest: a dark skull with a green light
  and red eyes, from free art no AI made.
- The loot grows with the dungeon's difficulty.
- Each strong kind has its own raises, by what its fight needs: more hits to fell, more health or harder blows.
- In a dungeon with skulls, a sneak attack or an arrow does not kill a strong foe in one hit. It still kills a common
  one.
