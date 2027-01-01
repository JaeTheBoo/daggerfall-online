# Gem Crafting

A crafter chooses a pattern, a material and up to three gems. Each gem gives the piece one affix from its own list, so
a player steers what a piece does by the gems in it. Smithing, Jewelcrafting, Building's bows and Staves, and
Outfitting all craft this way. Daggerfall Unity has no crafting. This builds on the professions (`Professions-Arc.md`)
and the loot ladder (`Loot-Rarity.md`).

## How it works

**The material** (`src/net/recipeLaw.js`). It sets how many gems a piece holds (`GEM_PLACES`). The lowest metals, woods
and cloths hold one, the middle ones two and the best three. The jeweller has three metals of their own:

| Metal | Opens at rank | Enchantment points | Gems |
|---|---|---|---|
| Silver | 0 | the piece's own | 1 |
| Gold | 25 | 30% more | 2 |
| Platinum | 55 | 60% more | 3 |

The jeweller makes six accessories: Ring, Mark, Bracelet, Bracer, Amulet and Torc. An accessory carries its metal's
colour, and a bow or a Staff its wood's.

**Three affixes a piece** (`src/net/gemCraftLaw.js`). Every crafted weapon, piece of armour, garment and accessory has
three. Each gem gives one of its own kind. A place without a gem gives a random Minor one. No affix comes twice, and a
piece has one spell affix at most. A Masterwork's weakest affix comes one strength higher. A piece of nothing but Minor
affixes is Magic, and any other is Rare. Arrows, furniture and Ram Kits take no gems. A gathering tool holds a gem at
rank 0, two at rank 25 and three at rank 55 (`Gathering-Tools.md`).

**What a gem gives** (`src/systems/loot/gemAffixes.js`). A gem's kind sets its category, and the piece's group sets the
list in it. A list holds Common affixes and Prized ones, and a Prized one may be an enchantment. The newer affixes are in
the lists too (`Support-Affixes.md`, `Damage-Affixes.md`), and Sworn Element's three elements share one Prized place. Each
strength is a part of the ladder's own bands, so no craft passes the Rare band's top. Where a gem has no Prized affix for
a piece, that share goes to Strong.

| Strength | Its number |
|---|---|
| Minor | the Magic band |
| Good | the lower half of the Rare band |
| Strong | the upper half of the Rare band |
| Prized | the whole Rare band |

**The odds.** A gem's grade sets how strong its affix comes, of 100:

| Grade | Minor | Good | Strong | Prized | Chaos |
|---|---|---|---|---|---|
| Chipped | 75 | 20 | 4 | 1 | 0 |
| Flawed | 60 | 30 | 8 | 2 | 0 |
| Plain | 45 | 36 | 15 | 4 | 0 |
| Flawless | 22 | 38 | 27 | 8 | 5 |
| Perfect | 8 | 32 | 40 | 15 | 5 |

**Chaos.** A Flawless or a Perfect gem may roll one of nine results in place of an affix's strength. What elites and
bosses drop has a chaos roll of its own (`Loot-Rarity.md`). A gem's:

| Result | Of 100 | What it does |
|---|---|---|
| Wild | 20 | Three Strong affixes from any gems' lists, and the player keeps one |
| Blessed | 15 | A Prized affix at its highest number |
| Overcharged | 10 | A Minor affix, 2,700 more enchantment points, and no limit of ten enchantments |
| Twinned | 10 | Two Good affixes of the gem, so the piece has four |
| Open Setting | 10 | A Good affix, and the piece starts with an open socket. Clothing never rolls it |
| Twisted | 15 | A trade-off: a big gain with a price |
| Cursed | 10 | A Strong affix, and one of the item maker's drawbacks |
| Dud | 5 | A Minor affix, and the gem comes back |
| Cracked | 5 | A Minor affix, and a quarter off the enchantment points |

Twinned, Open Setting and Cursed come once a piece. A gem that rolls one of them again rolls chaos again.

**The Wild choice** (`server-account/src/gemCraft.js`, `src/ui/professions/gemCraft/wildWindow.js`). The service rolls
the three affixes with the craft and signs the piece with the first. The page asks for the pick just before it shows the
piece, and the player cannot close that window without a choice. The service then signs the record again. The choice
stands for ten minutes. Past that, or once a save, a sale or a gift has taken the piece, it keeps the first.

**An Overcharged piece** (`src/systems/enchanting.js`). Each such gem adds the same 2,700 points to any piece
(`OVERCHARGED_POINTS`), three Enhances Skill. An accessory made before the bonus was this large has it too: its marks
set its points, not the number it stores. The piece holds as many enchantments as its points pay for, up to a technical
bound of 40. Past ten it takes one drawback or one bound soul and no more.

**The trade-offs** (`src/systems/loot/tradeoffs.js`, `tradeoffPowers.js`). Eight, each on a piece as an affix, from a
Twisted gem or a boss's drop:

| Trade-off | Gain | Price |
|---|---|---|
| Glass Edge | 15% more weapon damage | 10% more damage taken |
| Overchannel | 15% more spell damage | Spells cost 25% more |
| Heavy Set | 20% less of the part of a hit above a quarter of the maximum health | Runs 10% slower |
| Blood Price | Twice the health leech | No natural health regeneration |
| Long Fuse | 30% of each enemy hit comes over 6 seconds | Heals 20% weaker |
| Gambler | Each hit from 60% to 150% of itself | The same |
| Blood Casting | Health pays for a spell once the magicka is gone | 20% less magicka |
| Blood Oath | A sworn Revenant takes 20% of each enemy hit | Its fall takes 20% of the maximum health for 30 seconds |

One works once, however many pieces carry it, and two at most work together. The player picks which on the equipment
page (`src/ui/tradeoffStrip.js`). With no pick, the first two by the equip order work. All of them sleep in a duel and
with loot rarity off.

**The game server's count of them** (`game-server/src/seatDues.js`, `castPayment.js`). A server that counts a player's
health reads the worn trade-offs and the picks from the seat's record. It books what Long Fuse holds back and what a
spell takes from health. The page pays such a loss itself, and the server takes one left unpaid for ten seconds.

**The small games.** Each trade has its own act before the pieces come out. The jeweller grinds each gem from a rough
stone on a wheel, one stone for each gem in the piece (`src/systems/grindAct.js`). The first has 4 facets, the next 6
and the last 8, and each sinks faster with a narrower light. The smith, the carpenter and the outfitter keep theirs. A
clean act is one quality step, and no act changes what a gem gives.

**Rerolls and hones** (`src/systems/loot/lootRarity.js`). A reroll at the Enchanting Station or the Mages Guild draws
another affix of the same gem's list, at the same strength. A trade-off becomes another trade-off. The page lists what
may come, with each chance (`src/ui/professions/gemCraft/rerollOdds.js`). A hone raises an affix to the top of its own
strength at most. Tempering changes a piece's quality and leaves its affixes alone.

**Combining gems.** At the jeweller's station three gems of a kind and grade make one of the next (`COMBINE_RECIPES`).
No Perfect gem is made this way. It pays 5, 10 or 15 experience a gem made.

**A Master's work** takes three Perfect gems, and the crafter chooses the affix each one gives. It is a Rare Masterwork
like any other (`Professions-Arc.md`).

**The crafting screen** (`src/ui/professions/stationWindow.js`, `gemCraft/`). One screen serves the three trades: the
patterns, the materials, the sockets, the odds, the quality boxes and the piece as it will look. A socket opens a picker
of the gems in the Stores, the bag and the pack. At the jeweller's bench the screen has tabs beside Craft: Sockets,
Socket Kits (`Gem-Sockets.md`) and Combine Gems.

**The record** (`src/net/productRecord.js`). The service signs each affix with its gem and its strength, and what chaos
left on the piece. The judge holds a piece to them, so a reroll moves an affix only inside its own list. A piece made
before gems keeps its record, its affixes and its points.

**The switch.** `gemCrafting` on the staff page's Settings (`src/net/jewelParts.js`). While it is off, the service
refuses a craft with gems, a Master's work and the combining of gems. A piece made without gems keeps its three Minor
affixes.

## Rules

- **All three trades craft with gems** (the owner), and every crafted piece has three affixes. Found gear may have more.
- **Only Flawless and Perfect gems roll chaos** (the owner).
- **A reroll stays in the table its affix came from** (the owner), and a hone stops at the affix's own strength.
- **Two trade-offs at once** (the owner).
- **No Cloth Amulet and no Wand is made any more** (the owner). The ones players own stay as they are, and loot still
  gives them.
- **No line passes the Legendary band's top**, and none of this raises one (`05-Combat/Power-Ceiling.md`).

## Daggerfall Unity

DFU has no crafting and no trade-offs. The enchantments a Prized affix gives, the drawbacks of a Cursed piece and the
enchantment points are the item maker's own (`DaggerfallItemMakerWindow`, `ItemHelper.cs`). DFU allows ten enchantments
an item. An Overcharged piece departs from that. DFU draws one picture for each accessory, whatever its metal. Here the
page colours it from the player's own game files (`src/characters/pieceFinish.js`), so no recoloured picture ships.

## Code and tests

- `src/net/gemCraftLaw.js`, `src/systems/loot/gemAffixes.js` - the roll, the lists, the record's lines
- `src/net/recipeLaw.js`, `src/net/professionLaw.js` - the places, the metals, the stones to grind, combining
- `server-account/src/gemCraft.js` - the craft's roll and the Wild choice
- `src/systems/loot/tradeoffs.js`, `tradeoffPicks.js`, `tradeoffPowers.js`, `tradeoffMemory.js`, `tradeoffWords.js`,
  `src/systems/spell/bloodCasting.js` - the trade-offs
- `game-server/src/seatDues.js`, `castPayment.js` - the server's count of them
- `src/systems/grindAct.js`, `grindSounds.js`, `src/ui/professions/gemCraft/grindPanel.js`, `grindStage.js` - the
  grinding
- `src/ui/professions/gemCraft/`, `stationWindow.js`, `stationActs.js`, `qualityBoxes.js`, `dyeSwatch.js` - the screen
- `src/characters/pieceFinish.js`, `src/systems/professions/woodArt.js` - the colours of metals and woods
- `test/net/gemcraft_law.test.js`, `gemcraft_piece.test.js`, `gemcraft_service.test.js`, `craftwrits_jewel.test.js`,
  `test/systems/loot/tradeoff_powers.test.js`, `test/server/gameserver_tradeoffs.test.js`,
  `test/systems/grindact.test.js`, `woodart.test.js`, `test/characters/piecefinish.test.js`,
  `test/scenes/gembench.test.js`, `test/ui/rerollodds.test.js`, `tradeoffstrip.test.js`, `gemcommission.test.js`,
  `test/ui/professions/gemcraftwords.test.js`, `stationacts.test.js`, `wildwindow.test.js`,
  `tools/mutants/gem_craft.json`
