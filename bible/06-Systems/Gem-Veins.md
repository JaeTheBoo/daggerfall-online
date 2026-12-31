# Gem Veins and Amber Trees

Gems come from the ground and the woods. A **gem vein** holds one of seven gems, and an **Amber Tree** holds Amber. Each
is Sparse, Plentiful or Bountiful. A richer one asks a higher rank, and the rank and the quality set the gem's grade. Now and then one
also gives an **Unknown Gem**. Daggerfall Unity has none of these: its gems come from loot and counters.

## How it works

**The gem table** (`src/net/gemTables.js`). It stands beside the ore table, so no ore or tree is lost to a gem. It holds
how many gem veins a square of each climate stands on average, the chance of a dungeon's own vein, and each region's
gems and Amber. A main region holds a gem at twice the weight of a lesser one. A region with no gem of its own has no
gem veins. The homes follow lore:

| Gem | Main region | Lesser regions |
|---|---|---|
| Ruby | the Dragontail Mountains | Hammerfell, Skyrim |
| Emerald | the Glenumbra Moors | High Rock, the Wrothgarian Mountains |
| Sapphire | Skyrim | High Rock, the Wrothgarian Mountains |
| Diamond | Morrowind | Skyrim, and one dungeon in 32 a day anywhere |
| Jade | Valenwood | Black Marsh, the Bay's rainforests |
| Turquoise | Skyrim | Hammerfell, Elsweyr, the Alik'r Desert, Dak'fron |
| Malachite | Morrowind | Skyrim, Hammerfell, Black Marsh |
| Amber, in trees | Cyrodiil, one tree beside every 8 | High Rock, Valenwood, the Bay, one beside every 16 |

**Where they stand** (`src/net/gemNodes.js`). The nodes come from the roll that stands a character's ore and trees, so
each vein is personal. A square holds about one gem vein for every 16 ore veins of its climate, and a Prospector finds
twice as many. A gem vein, a dungeon's vein and an Amber Tree have node kinds of their own (`gemvein`, `dgemvein`,
`ambertree`). They stand only on ground the game server's judge has read. The service refuses a harvest of one anywhere
else.

**What one gives** (`src/net/gemVeins.js`). Of a hundred, 70 are Sparse, 24 Plentiful and 6 Bountiful. One roll sets the
gem's grade by the odds of the quality at rank 0, 50 and 100, in a straight line between them. Low gems, always Chipped
or Flawed, come beside it. Every vein gives one, a Plentiful one another, and a Bountiful one two others. An Amber Tree
gives none of the first, only those of its quality.

A Sparse one is open to every rank, a Plentiful one asks rank 25 and a Bountiful one 55, the ranks of an ore of tier 3
and tier 5 (`TIER_RANKS`). A gatherer below that rank sees it and is told the rank. It pays experience at the gatherer's
own best tier. A gem vein is Mining and an Amber Tree is Logging, which gives its Pine logs too. A March, a Tide and the
Firmament move those logs, never a gem.

**Unknown Gems** (`src/net/unknownGemLaw.js`). There are four types, each as likely: Weapon, Technique, Armour and
Accessory. A Sparse find has a 2.5% chance of one, a Plentiful 5% and a Bountiful 10%. Each find without one adds a
tenth of a percent to the next, until one is found: about one in 20 finds. An Unknown Gem goes into the pack. It weighs nothing, has no price, and no shop
trades it. Elites and champions hold some too, and a jeweler opens one into a special gem (`Special-Gems.md`).

**Its record.** The service writes one row for each Unknown Gem it gives (`gem_records`, `gemRecords.js`). A save that
holds one with no row, of another type, spent, or a second time is found out by the save's own check, as a forged
crafted piece is. A new gem may wait a short time for its row, and cannot leave the character until it has one
(`Special-Gems.md`).

**The rock** (`src/scenes/gemHost.js`). The seven gems share one 3D rock, its stones in the gem's colour. A richer vein is
a larger rock. It stands clear of the ore, at the foot of a rock piece or on stone, and a dungeon's stands on a wall. It
goes when it is mined.

**An Amber Tree** (`src/scenes/amberTrees.js`) is a tree of the forest that no other node holds, with drops of amber on
its bark. A richer tree carries more. On a 3D tree the drops sit on that tree's own mesh (`src/world/treeBark.js`).

**The switches** (`src/net/jewelParts.js`, on the staff page's Settings). `gemVeins` stands the veins and the trees, and
while it is on an ore vein gives no gem. `unknownGems` gives what they hide. `enemyGems` is the share of the odds at
which enemies, piles and searches give gems: 33% of what they were. It never touches a world boss.

**Staff** change the table on the Gathering tab (`11-Multiplayer/Staff-Page.md`). It is saved with the regional tables,
as one version. A version saved with no gem table draws by the code's own.

**Pictures** (`src/systems/loot/gemPicture.js`). Each grade of each gem has its own, in `public/art/gems/`, made from free
photographs, and each type of Unknown Gem has one. A Perfect gem's star is drawn from the player's own game files
(`src/systems/gemArt.js`), so none of it ships.

## Rules

- **Gem veins have a table of their own, apart from ores** (the owner).
- **Amber comes from trees** (the owner), and the rest from one 3D rock.
- **Enemies never give a Perfect gem.** One comes only from a gem vein, an Amber Tree or a world boss.
- **No art is made by AI** (the owner): a picture or a model is found free or bought, then edited simply.

## Daggerfall Unity

DFU finds its eight gems in loot and sells them at counters, and those stay. The veins, the trees, the grades and the
Unknown Gems are the game's own.

## Code and tests

- `src/net/gemTables.js`, `gemVeins.js`, `gemNodes.js`, `unknownGemLaw.js`, `enemyGemShare.js` - the law
- `server-account/src/gemHarvest.js`, `gemRecords.js` - the harvest, the records and the save's check
- `game-server/src/gemWordPull.js` - the enemies' share and the switches for the judge's threads
- `src/scenes/gemHost.js`, `amberTrees.js`, `src/world/gemNodeArt.js`, `treeBark.js` - what the player sees
- `staff/app/gatherGemModel.js`, `gatherGemEdit.js` - the staff page's gem table
- `test/net/gemlaw.test.js`, `test/server/gemharvest.test.js`, `test/scenes/gemhost.test.js`,
  `test/systems/unknowngems.test.js`, `gemart.test.js`, `test/world/gemnodeart.test.js`, `treebark.test.js`,
  `test/staff/gathergems.test.js`; mutant record `tools/mutants/gem_veins.json`

## Open

Nothing is open.
