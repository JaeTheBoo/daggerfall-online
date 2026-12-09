# Loot Rarity

The rarity ladder grades found weapons, armour, jewellery and garments into tiers with affixes a player can compare. The
player meets it as coloured names and rows, affix lines on the item card, a chime when a body holds a Rare or better,
and Unidentified pieces that the Identify spell or the Mages Guild reveals. It is the `loot-rarity` feature row (pref
`lootRarity`), on by default and forced on online. Off, no field is written and loot is Daggerfall Unity's.

## How it works

### The ladder

`RARITIES` in `src/systems/loot/lootRarity.js` holds the tiers: Common, Magic, Rare, Legendary, Aetheric, Artifact and
Gilded. Rolls reach Common to Legendary. Aetheric and Gilded come from their own systems
(`bible/11-Multiplayer/Sigil-Sets.md`, `bible/06-Systems/Gilded.md`); Artifacts are DFU's own.

- **Magic**: one or two affixes, or any enchanted item (a DFU magic item, a made or bound one).
- **Rare**: three or four affixes, a name its lines give, and one DFU catalogue enchantment (`RARE_FLAVOURS`).
- **Legendary**: a fixed record from `LEGENDARIES` with its name, affixes, enchantment and lore
  (`bible/06-Systems/Loot-Arc.md`).

There is one ladder: `rarityOf` reads a rolled item's own field, an artifact as an artifact, any enchanted item as
Magic, the rest as Common. DFU's own magic-item roll still runs; its items are Magic and never roll again.

**Eligible**: a weapon that is not an arrow, armour, jewellery or a garment, that can be worn (`src/systems/equip.js`
`wearableItem`). Never a quest item, an artifact, an enchanted item, an item that already rolled, or a foe's worn kit:
`rollCorpseLoot` rolls what a foe carries, not what it swings.

### The odds

`rollRarity` draws once in a thousand against three thresholds from `rarityChances`. Each threshold is
`base + perTier x tier` (`RARITY_WEIGHTS`), times the source's kind (`SOURCE_MULT`: a pile 1.3, a boss 2.5) and the
player's Luck (`luckMult`, from half at Luck 0 to half again at 100), never over its cap.

- A corpse's tier is the dead thing's level. A boss is any Daedra, or a monster of `BOSS_LEVEL` or more.
- A dungeon pile's tier is the dungeon kind's (`DUNGEON_RARITY_TIER`); a tavern's or guild's pile is
  `INTERIOR_RARITY_TIER`.
- The level gate scales the Rare and Legendary thresholds for a young character (The level gate, below).

### The level gate

`src/systems/loot/lootLevelGate.js` holds Rare and Legendary back for a young character. Each tier has a curve
(`GateCurve`): a floor up to one level, then a straight climb to the whole chance at a later level. A curve with a
step starts its climb at the step, on the level after its hold. Under one more level, the drought does not build
(`lootDrought.js`). Magic is never gated. A shared container rolls at the room's level (`withRollerLevel`).

**Where the rates live.** Not in the repository. The account service keeps them in one `loot_rates` row
(`server-account/src/lootRates.js`), which an Admin sets in the staff page's Loot group (`Staff-Page.md`). The game
server reads them at start and every minute, over a signed ask to `/v1/gs/loot-rates`
(`game-server/src/lootRatesPull.js`), and posts them to its room workers and judge threads. It waits on the first
read, for at most 8 seconds, before it takes a player, so a slow service costs a slower start. A failed read keeps the
rates the threads hold.

**An online page's rates.** A page still rolls some loot itself online, so it reads the rates too. It asks
`/v1/loot-rates` with its session when the world boots, then every 10 minutes (`src/net/lootRatesRead.js`). A failed
read keeps the rates it holds and is asked again in a minute. The service answers pages from one read of the table a
minute (`pageLootRates`), and a staff save is read at once on the instance that took it.

**A room's rates.** A page that mints a room container's terms names the rates it holds in them, `rs`
(`lootRatesStamp`, `-` for none). Every reader rolls that base by the named rates (`withLootRates`), so pages agree
while a change reaches them. A page keeps the last eight sets it held. A stamp it never held rolls by its own rates,
and the page reads the rates again within 30 seconds. The game server's own terms name none: it rolls them itself.

**No rates, no gate.** With none installed (`setLootRates`), every factor is 1 and the drought always builds. That is
offline play, a test, a tool, and a realm whose rates are not set. Tests install made-up rates (`test/lootRates.mjs`).

### Affixes

`AFFIX_KINDS` lists the kinds, each with the groups it lands on, its name word and a band per tier (`AFFIX_RANGES`).
The core six are damage, armour, carrying weight, attribute, resistance and skill; the Loot arcs add more. No kind
repeats on an item. The first pick leans to the group's own number; later picks are drawn over the lines still open.
Armour leans by family (`ARMOR_LEAN`): leather, chain and plate weigh different lines, at the same bands.

Affixes are folded onto the wearer by `affixFold`, one of the entity's modifier folds (`src/systems/entityMods.js`),
at every equip change and load.

### Names, identify and worth

A Magic name takes one word or two, a Rare's follows its lines (`Sentinel's Cuirass of the Bear`), a Legendary has its
record's name without the material prefix; the metal stays on the card's sub-line. A Rare or Legendary carries a DFU
enchantment, so DFU's own identify law makes it drop Unidentified; its affixes work all the same. A rolled item is worth
its base plus `AFFIX_WORTH` per affix point, plus `RARE_ENCHANT_WORTH` for an enchantment.

### Where it shows

The classic scroller tints a cell by tier; the enhanced pack, card and pile plaque colour the name by `RARITIES`. The
tooltip lists the tier, each affix and the enchantment. A body with a Rare or better rings the enchanter's chime.
`rarity`, `affixes` and `legendary` ride the item record in the save and on the wire.

## Rules

- On by default; the ladder is the game's own (Mac).
- Replace, don't layer: one ladder over DFU's magic items, never a second roll on them.
- LOOT-GATE (the owner): Rare and Legendary are held back by the roller's level. Its numbers are never published
  and never kept in the repository.
- Shops and quest rewards do not roll (Mac).
- One roll per item, ever.
- No new rung, no band above the Legendary, no line past the Legendary band's top without the owner's word
  (`bible/05-Combat/Power-Ceiling.md`).

## Daggerfall Unity

DFU has no rarity. Its magic items (`ItemBuilder`, `MAGIC.DEF`) become the Magic tier untouched; Rares and Legendaries
use its enchantment catalogue, so `IsIdentified` and `ResolveItemName` work unchanged. Affixes are read where DFU reads
the same quantity: the weapon roll in `calculateAttackDamage`, armour in the hit formula, resistances in `savingThrow`.

## Code and tests

- `src/systems/loot/lootRarity.js` - the ladder, the odds, affixes, names, worth, the fold
- `src/systems/loot/lootLevelGate.js` - the level gate, its curves and the rates installed
- `server-account/src/lootRates.js` - the `loot_rates` row, and the doors of the game server and the page to it
- `game-server/src/lootRatesPull.js` - the game server's read, posted to every thread
- `src/net/lootRatesRead.js` - an online page's read
- `src/scenes/hostCombat.js` `spawnEnemyLoot` - the one enemy-loot seam that rolls a body
- `test/systems/lr1_lootrarity.test.js` - the ladder's laws
- `test/systems/lootrates.test.js` - the gate's rates: refused whole, installed whole, none means no gate
- `test/server/lootrates_service.test.js` - the table, the signed door, the page's door, the read and the threads
- `test/net/lootratesread.test.js` - an online page's read
- `test/scenes/roombase_rates.test.js` - a room's base rolled by the rates its terms name
- `test/combat/powerceiling_walk.test.js` - every record and minted item within the ceiling
- `test/systems/fb1001_wand.test.js` - no slot, no tier
