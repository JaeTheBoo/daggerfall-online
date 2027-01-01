# Sigil Sets

Armour, shields and weapons whose sigil names a set. Worn together, 2, 4 and 6 pieces of one set wake its three named
abilities. Sets work online only, never in a duel. Four sets of the world, each answering to a Prince, drop from any
online win. Each world event has its own **Aetheric** set, a rarity above Legendary. The Sigil Broker at each breach
sells the day's stock for Deadlands Embers. Players meet sets on loot, on the item card, in the inventory's set panel
and at the Broker.

## How it works

**A set piece** (`src/systems/sigil/sigil.js`). The weapon sigil's record `{ power, party, xp }` gains a `set` id
(`SIGIL_SET_IDS`). A Magic-or-better armour piece, shield or weapon may carry one, never jewellery, clothing, an
artifact or a quest item. A set has nine places (`SET_PLACES`): helm, two pauldrons, cuirass, gauntlets, greaves,
boots, shield and weapon. A set weapon's blow and its set share one `xp`.

**Counting and tiers** (`src/systems/sigil/sigilSets.js`). Worn pieces are counted per set; a pack piece counts for
nothing, and two weapons of one set in the two hands are one piece. Tiers wake at `SET_TIERS` (2, 4, 6); lower tiers
stay awake under higher ones.

**The stage.** A piece's stage is the lower of its rank by `xp` and the stage the wearer's Renown opens
(`SIGIL_STAGES`: Faint 0 / Renown 1, Kindled 5,000 / 10, Bright 12,500 / 20, Radiant 22,500 / 30, Ascendant 37,500 /
40). **A set's stage is its lowest worn piece's**, and the card names the piece holding it back. Every number is given
at Faint and at Ascendant, and a stage between takes its place on the line.

**Growth.** Every worn set piece drinks the Renown XP of every online kill and quest, with the party's bonus, up to
`SIGIL_XP_MAX`. A rise is said once for the set. A set's reach is the highest stage it has stood at for this character
(`src/systems/sigil/setReach.js`); a piece below it drinks `CATCH_UP_MULT` (3x) XP until it gets there. A character's
home keeps each rise within the account's Renown bounds (`Server-Character.md`).

**Asleep.** Offline, before the page knows its Renown, and in a duel or a live arena bout between players
(`setSetsDueling`), every set sleeps: no tier, no growth. The card still shows what it would do.

**The sets of the world** (`WORLD_SET_IDS`, any material, any online win):

| Set | Role | 2 / 4 / 6 |
|---|---|---|
| Malacath's Bulwark | tank | Orc-Hide / Spite of the Spurned / Unbroken |
| Dagon's Brand | melee | Ravager / Bloodfury / Rampage |
| Nocturnal's Shroud | stealth, archery | Shadow's Grace / Nightfall Strike / Eventide |
| Mora's Mantle | magic | Forbidden Lore / Waters of Oblivion / Eye of Mora |

When a list is won online, every Magic-or-better armour piece and shield rolls a set sigil by the weapon sigil's chance
law (`SIGIL_CHANCE_BASE` per mille, `SIGIL_CHANCE_PER` more a fighter past the first), one of the four at even odds. A
weapon's sigil joins a set one time in `SET_WEAPON_JOIN_IN`. A piece never gains or loses a sigil after it is won.

**Aetheric** (`src/systems/aetheric.js`). The top rung under Artifact, with its own colour, pip, frame and worth
(`AETHERIC_WORTH`). Nothing rolls it: each Aetheric set is fixed records (`AETHERIC_RECORDS`) from one source, nine to
a set but the Realm Defender's.

| Set | Source |
|---|---|
| Ruhn's Regalia | a breach's spoils, `REGALIA_CHANCE` (1/6); the Broker |
| The Broken Oath, The Thief-Taker's Garb, Orcsbane Harness | the raiding parties, `RAID_SET_CHANCE` (1/4) |
| Sethrakul's Coilscale | the sea serpent, `SERPENT_SET_CHANCE` |
| The Brass of Numidium | the Brass Remnant, `NUMIDIUM_SET_CHANCE` (1/3) |
| The Battlemage's Panoply | the Elite Gates' Spire; the Broker once a week |
| The Wyrd's Raiment | the Witches' Festival |
| The Starspun Weave | the Starfall, `STARSPUN_SET_CHANCE` |
| The Tidemail | the deep sea's legends, vaults and hoards (`ELTHERIC_CHANCE`) |
| The Realm Defender | an invasion boss's reward, 16.7 rolls in 100 (`INVASION_REWARD_TABLE`) |

Each is rolled after everything its event's spoils already roll, so earlier rolls never move.

**Enchantments, and no sockets.** A rolled piece with a world set's sigil goes in the item maker as any other piece of
its rarity. Aetheric armour and shields go in once they are identified, for the piece's own enchantment points
(`src/systems/enchanting.js` `recordKeeps`). The affixes, the sigil and the name stay the record's, and the maker's are
the only enchantments the piece may have (`src/systems/item/itemLaw.js` `aethericFindings`).

The item maker takes no Aetheric weapon. One of the Regalia's or the raid sets' that it enchanted before keeps those
enchantments (`ONCE_MAKER_WEAPONS`), and takes no more. No socket can be made in an Aetheric piece
(`src/systems/loot/socketGear.js`).

**The Realm Defender** (`DEFENDER_SET_PIECES`). The invasion boss's own set has a record for every Daedric piece a set
is worn as: seven body pieces, four shields and every weapon but the arrow. Each is named "The Realm Defender's" and the
piece's own name, such as the Cuirass or the Dai-Katana. Every number is the Legendary band's top. No piece carries a
magic, fire or shock resistance. Its tiers hold the same numbers at every stage:

| Pieces | Tier | What it does |
|---|---|---|
| 2 | Talos's Principle | +20 magic, fire and shock resistance |
| 4 | Azura's Prophecy | each weapon hit +5 magic damage; each landed hit +3 magicka |
| 6 | Meridia's Preservation | each landed hit heals 5% of health; each hit +5 fire damage; +20% maximum health |

The maximum health rides the folds' `healthPct` channel on Daggerfall's own maximum, and a save takes it off. A foe
that resists magic or fire takes half of that damage.

**The Sigil Broker** (`src/systems/sigil/sigilBroker.js`, `src/ui/brokerWindow.js`). A Daedra trader held caged at each
breach's rite circle, freed when its faithful fall, standing until the Wrath. Her stock is the UTC day's, minted from the
day alone from fixed tables, so everyone sees the same pieces. Each character buys each offer once a day; the record
rides the save. Prices (`BROKER_PRICES`) in Deadlands Embers: a world-set piece 4 (Legendary 6), a set weapon 6, a
Regalia piece 12. Every piece is known, of a finer make, fresh at Faint. Once an account an arena week she sells a
Panoply piece for 20 embers, recorded by the account service (`server-account/src/egEconomy.js`). Embers and her wares
are bound: never traded, dropped or sold to a counter. A ware can be dismantled in the pack for `BROKER_DISMANTLE_SHARE`
of its price. A character's home proves her wares, her Panoply piece and a dismantle's embers (`Server-Character.md`).

**Destroy** (`src/systems/item/itemDiscard.js` `discardRefusal`). A bound piece that Dismantle does not pay for can be
destroyed: the Wyrd's Raiment, an unpriced ware, or a copy the realm locked, which the Broker refuses. Both packs offer
**Destroy** and ask first. The classic pack offers it when the piece is put on the ground, in DFU's own Yes/No box. A
worn, locked or quest piece is refused. The game's tokens are kept: the Embers, Shards and Portal Stones, the Wallet,
the Card Binder, the Dwarven Dragon, the Portal Book and a Weir Key. The festival's Soul Cakes and Hearth Offerings are
the account service's counts and go through it (`bible/06-Systems/Witches-Festival.md`).

## Rules

- Sets come from any source, like weapons; boss kills may drop a boss-themed Aetheric set; the Broker trades embers for
  a daily stock (Mac).
- Tiers at 2 / 4 / 6 pieces (Mac).
- The pieces grow together: the set's stage is its lowest worn piece's (Mac).
- Sets work online, never in duels (Mac).
- Aetheric sits between Legendary and Artifact; a set's weapon counts as a piece; the Broker stands at each breach only
  while it stands, the same stock for everyone, one of each a player a day (Mac).
- The Broker's prices were doubled at Mac's word; embers and her wares are bound.
- The breach's Warden is outside every set power's reach: no reflect, cleave, nova or kill-trigger touches him.
- Where a game server rolls a blow, every set tier and sigil counts in it as on the page: the two-piece stats are on
  the seat's sheet, and each damage tier rides the roll, from the record's pieces at the seat's own Renown and the same
  code (`wearRenown`, `setBlow`, `sigilBlow`; `bible/11-Multiplayer/Server-Combat.md`, A seat's items and sets). It
  also rolls Ruhn's Cleave on a seat's melee blow and Spite of the Spurned on a foe's blow at the seat (`setCleave`,
  `setSpite`). The Realm Defender's magicka and health and the Discipline's return come
  to the player at the server's verdict on the blow (`setStrikeGifts`, `giveServedStrikeGifts`).

## Daggerfall Unity

DFU has no sets, no Aetheric rarity, no Broker and no bound piece, so Destroy is Daggerfall Online's own. Set pieces are built on
DFU's own item templates and materials, and Eventide casts DFU's own Chameleon effect. Departure: the Broker's stock
reads fixed tables, never the player's level or registered custom items, so every player sees the same shop.

## Code and tests

- `src/systems/sigil/sigil.js` - the sigil record, stages, chance law
- `src/systems/sigil/sigilSets.js`, `src/systems/sigil/setReach.js` - every set's tiers and numbers, counting, catch-up
- `src/systems/aetheric.js` - Aetheric records and each event set's roll
- `src/systems/sigil/sigilBroker.js`, `src/ui/brokerWindow.js` - the Broker's stock, sales and dismantling
- `src/systems/item/itemDiscard.js` - Destroy for a bound piece nothing else takes
- `test/systems/sigil/set1_law.test.js`, `test/systems/set3_powers.test.js` - the law, the powers
- `test/systems/set4_drops_growth.test.js`, `test/systems/sigil/setcatchup.test.js` - drops, growth, catch-up
- `test/systems/set6_aetheric.test.js`, `test/systems/item/set7_broker.test.js` - Aetheric, the Broker
- `test/systems/auditsetsonline.test.js` - sets online, asleep in duels
- `test/server/gameserver_setdamage.test.js` - every set's damage and stats, the same on the page and the game server
- `test/systems/item/bound_destroy.test.js`, `test/server/bound_destroy_service.test.js` - Destroy, in the pack and at
  the service

## Open

- No server checks a set piece, as none checks a sigil: a forged save can carry one.
