# Loot: powers, the chase and the loop

The Loot arc builds on the rarity ladder (`bible/06-Systems/Loot-Rarity.md`) and gives found gear depth, a chase and a
use. Players meet it as affixes that do things, Legendaries with powers, champion foes, a line of light over a good
find, salvage into Welkynd Shards, the Reforge and the Legendary codex. Everything here hangs off the `loot-rarity`
setting; with it off, loot is Daggerfall Unity's. Later loot work is in `bible/06-Systems/Loot-II-Arc.md`.

## How it works

### Depth

- **Affixes lean to the item.** A skill affix favours the item's own skills (`SKILL_OWN_SHARE`, `SKILL_KIN_SHARE` in
  `src/systems/loot/lootRarity.js`).
- **Affixes that do things.** Beyond stat lines, `AFFIX_KINDS` includes elemental (a sear), leech, thorns, focus and
  slayer, capped in `src/systems/loot/lootPowers.js` (`LEECH_CAP`, `FOCUS_CAP`). What their points pay, and the most
  thorns and wellspring give, is one table (`src/systems/loot/lineWorth.js`, `05-Combat/Balance-Arc.md`). The card, the
  market's filter and the powers all read it.
  All the life steal of one strike heals at most 5% of maximum health (`05-Combat/Balance-Arc.md`).
- **Armour affixes cut damage.** An armour line's points take points / (points + 100) off a blow on the piece's own part
  (`05-Combat/Balance-Arc.md`).
- **Legendaries.** `LEGENDARIES` holds thirty records, each with a power (`lootPowers.js`). A Legendary rolls Exalted
  `EXALTED_PER_MILLE` in a thousand: a variant with every affix at its range's top, its record's among them, and not a
  new tier. A Legendary found before five affixes were the rule keeps what it has, and so does an Exalted.
- **The roll seen.** The item card shows each line's band and marks a perfect roll.

### The chase

- **Signature drops.** A source's family weighs its own signature Legendaries `SIGNATURE_WEIGHT` to one. It steers
  which Legendary drops, never whether.
- **Champions** (`src/systems/champions.js`). From level `CHAMPION_MIN_LEVEL`, a foe is a champion
  `CHAMPION_PER_MILLE` in a thousand: a trait, a lore name, a blue glow, `CHAMPION_HEALTH` times the health and
  `CHAMPION_DAMAGE` the damage. A champion rolls its own loot as a source.
- **The drought** (`src/systems/loot/lootDrought.js`). Every `DROUGHT_STEP` pieces taken below Legendary raise the
  source's own Legendary chance by `DROUGHT_STEP_MULT`, up to `DROUGHT_MAX_MULT` times. A Legendary resets it. It rides
  the save.
- **A plain foe's loot.** A foe with no title (not an elite, champion, revenant, named foe or boss) drops at most
  `PLAIN_FOE_LOOT_CAP` items, gold included, and an Elite Dungeon's ordinary foe at most `ELITE_DUNGEON_FOE_LOOT_CAP`
  (`src/systems/foeLootCap.js`). `spawnEnemyLoot` in `src/scenes/hostCombat.js` keeps a share of a plain foe's pieces.
  In a pack that grew, only that part of the plain bodies carries loot which the pack's share says
  (`05-Combat/Harder-Enemies.md`).
- **Renown.** Online, the plain-foe buff (pieces kept, the ladder's chances, rest supplies) scales with the roller's own Renown in the sigils' five stages: half, three quarters, all, five quarters,
  half again (`src/systems/renownLoot.js` `RENOWN_LOOT_QUARTERS`). Offline it is the whole buff, with the healing and
  Restore Power potions.
- **Potions.** Online only a caster's body holds a potion, at its grade. Sellers brew theirs at their own grade
  (`bible/06-Systems/Potion-Mixing.md`).
- **The level gate.** A young character finds Rare and Legendary gear less often, and more as they grow
  (`src/systems/loot/lootLevelGate.js`).
- **A Legendary counts once.** A second worn copy of the same Legendary record adds nothing (`countedPieces`).

### The loop

- **Salvage** (`src/systems/reforge.js`). A graded Magic or better piece breaks into Welkynd Shards
  (`SALVAGE_SHARDS`). Never an artifact, a quest item, a bound, worn or locked piece, or a piece the ladder did not
  grade. The shard is bound.
- **The Reforge**, at the Mages Guild: one line of a Magic or Rare piece, or an Exalted's last line, replaced by a
  line of another kind for shards and gold. An Exalted's new line stands at its top. A found trade-off is replaced by a
  special affix, and none ever comes of a reforge. The price doubles with each reforge on the piece. The hone and
  sockets share the window (`src/ui/reforgeWindow.js`).
- **The Imbue**, at the same window: a piece raised one tier for a flat price at any level, plain to Magic or Magic
  to Rare, never to Legendary (`IMBUE_PRICE`). The piece is marked `imbued` and sells as the piece it was (Dudey).
- **The codex** (`src/systems/loot/lootCodex.js`) records each Legendary found.
- **Gain Imprint**, on the Reforge's Imprint page, destroys a known Legendary for one imprint of its power. It asks
  first. Imprints stack, one for each Legendary destroyed, and belong to the character (`imprintCharges`). The page
  lists the imprints held, and each says what it does in a hover card (`10-UI/Menu-Order.md`).
- **The imprint**: a Rare of the same group spends one imprint, 20 Welkynd Shards and 5,000 gold to take that power.
  It stays Rare. A save with no count starts with one imprint of each Legendary its codex found.
- **A line of light** stands over a body or pile holding Rare or better, in its tier's colour
  (`src/scenes/lootLines.js` `createLootLines`, drawn in every mode).
- **Online, the server rolls them.** Where acts go through a home, a salvage, a reforge, a hone, an Imbue and a
  curse lifted are realm acts: the judge rolls them on the home's seed and the home lays the pieces at once
  (`11-Multiplayer/Server-Character.md`, Crafts). Gain Imprint and the imprint are acts too. The imprint count is a
  server field that only those two acts move.

## Rules

- Shops and quest rewards do not roll. The Reforge works on a piece the player owns; nothing is rolled for sale (Mac).
- An imprinted Rare stays Rare (`06-Systems/Professions-Arc.md`).
- Loot never enters the Stores; the shard is a bound pack item (Mac).
- A set works online only, never in a duel. Affixes and Legendary powers work offline and online, and never on a player
  (Mac; `bible/11-Multiplayer/Sigil-Sets.md`).
- Where a game server rolls a blow, it rolls the follow-ups that ride it (Many Endings, Open Hand, Chain Lightning,
  Earthshaker, Dragonfire, Hammerfall) and the thorns a foe's blow it rolled pays back, from the record's pieces
  and the same code (`lootFollowUps`, `lootThorns`; `bible/11-Multiplayer/Server-Combat.md`). A leech line's health
  and the Arcane Conduit's magicka come to the player at the server's verdict on the blow (`lootStrikeGifts`,
  `giveServedStrikeGifts`).
- Off is DFU exactly: with `loot-rarity` off no field is written, no champion stands, no tier line is drawn, no shard is
  minted (Mac).
- The Aetheric is never rolled; the Exalted is a Legendary's variant, and the ladder keeps its six tiers (Mac).
- A plain foe drops at most three items, gold included; an Elite Dungeon's at most five; champions are not plain (Mac).
- Renown-scaled loot: half, then all, then half again; the roller's own Renown; offline keeps the whole buff (Mac).
- Fortune's Favour counts once and multiplies by 1.25 (the owner).
- LOOT-GATE: the level gate's numbers are never published (Dudey).

## Daggerfall Unity

DFU rolls loot from its tables (`LootTables`, `DaggerfallLoot`) with no rarity, affixes, champions or caps. Every rule
above is a departure, and each is off when `loot-rarity` is off. The plain-foe cap reads DFU's own ladder output and
keeps a share of what it made.

## Code and tests

- `src/systems/loot/lootRarity.js` - affixes, Legendaries, the Exalted, signatures, Luck, the imprint line
- `src/systems/loot/lootPowers.js` - Legendary powers and the doing affixes
- `src/systems/loot/lineWorth.js` - what a line's points pay
- `src/systems/loot/supportAffixes.js` - the affixes that add no damage (`Support-Affixes.md`)
- `src/systems/loot/damageAffixes.js` - the newer affixes that add damage (`Damage-Affixes.md`)
- `src/systems/loot/lootDrought.js` - the drought
- `src/systems/loot/lootLevelGate.js` - the level gate
- `src/systems/loot/lootCodex.js` - the codex and imprint
- `src/systems/loot/lootImprint.js` - Gain Imprint, the imprint and the imprint count, shared by the page and the judge
- `src/systems/champions.js` - champion foes
- `src/systems/foeLootCap.js` - the plain-foe cap and the corpse kit
- `src/systems/renownLoot.js` - Renown scaling
- `src/systems/reforge.js` - salvage, the Reforge, the hone
- `src/scenes/hostCombat.js` `spawnEnemyLoot` - the body's loot chain
- `src/scenes/lootLines.js` - the lines of light
- `test/systems/rf2_spawnloot.test.js` - the plain-foe keep
- `test/systems/loot/foxstack.test.js` - a Legendary counts once
