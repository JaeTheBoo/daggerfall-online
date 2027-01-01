# Core systems

The role-playing systems ported from Daggerfall Unity: items and inventory, character creation and advancement, the
magic effect library and casting, diseases and poisons, saves, shops and trade, factions and guilds, the calendar and
holidays, fast travel, random encounters, curses, artifacts, region conditions and faction powers. Each is read off
DFU's C# and restated as the port's own module; departures are named. Around them stand the port's own additions to
the open world: wilderness camps and packs, spawned dungeons and elite foes. The map of `src/systems/` is
`06-Systems/Systems.md`.

## How it works

**Items and inventory.** Items are DFU's templates (`src/systems/item/itemTemplates.js`, `createItem.js`), with the
port's own rows registered above DFU's range. The pack (`src/systems/inventory.js`) is DFU's `ItemCollection`, with
exact weights and stacks; containers and treasure piles (`containers.js`, `containerLoot.js`) hold their own lists;
equip (`equip.js`) follows DFU's slots and the career's equip restrictions. Using an item goes through one door
(`useItem.js`). Dungeon treasure and enemy loot come from DFU's loot tables (`src/systems/loot/loot.js`), with the
rarity ladder on top (`06-Systems/Loot-Rarity.md`).

**Character.** Creation (`chargen.js`, `chargenSession.js` `finishChargen`) is the one construction seam every new
character passes, so derived health, magicka, fatigue, tallies and the level-up anchor are always minted fresh. Skills
advance by use (`skills.js`, `advancement.js` `skillUsesForAdvancement`) and level the character on DFU's skill sum,
or on the Oblivion-style bar when chosen (`06-Systems/Oblivion-Remaster-Leveling.md`). A character is an id, not a name
(`characterId.js`), so a new character never overwrites an old one's save.

**Online level-ups** (`src/systems/levelUpAct.js`). Online the server decides a character's level, attributes and
maximum health. Each level-up is an act the page asks of its home with the spread points and the next level, and the
game server's judge runs the page's own rule on its copy (`11-Multiplayer/Server-Character.md`). A level must be owed
on the skill sum, and the spread must spend the online pool of 5 with no attribute past 100 (`statSpread.js`
`spreadRefusal`). Health comes from dice seeded by the level and the character's id, which the judge takes from the
home (`seededRolls.js`). So the screens show the health the level lands at, with the online floor read for the
Endurance placed (`levelHealthPreview`). With no home, the rule runs on the page.

The Oghma Infinium is an act too. The book must be in the pack, its 30 points pass the same check, and a character
reads one once (`oghmaRead`). A refused act, or a realm that does not answer, lets the player leave with the level owed
and the book kept. An answer the page lost lands with its next checkpoint: the home tells the page the server's
fields, the latches are worked out again from the sums, and a counted read takes the book out of the pack
(`settleTold`).

**Magic.** The effect library (`effects.js`, `effectBroker.js`) restates DFU's effects family by family: damage and
heal, the attribute and Fortify layer (`statMods.js`), drains and transfers, the SpellPoints family, Mysticism
(`mysticism.js`: Silence, Dispel, Soul Trap and the rest), concealment (`concealment.js`), Free Action, Paralyze,
absorption (`absorption.js`) and Recall (`teleportAnchor.js`). Casting (`spellcast.js`, `playerCasts.js`) covers
touch, target, area and caster ranges in every host, above ground and below; costs are DFU's formula (`spellcost.js`)
with its saving throws, but Fortify Attribute's magnitude is priced at the casting level (`04-Characters/Attributes.md`),
and online worn plate and chain add to a player's own cost (`05-Combat/Armour-Spell-Cost.md`). Enemies cast from DFU's
spell lists (`enemySpells.js`).

**Magic items and the makers.** Magic items carry DFU's enchantment catalogue (`enchantments.js`,
`enchantmentCatalogue.js`), cast when used, held or struck, and wear by condition. The item maker and the spell maker
are DFU's. With the rarity ladder on, the item maker also takes a Rare, a Legendary and a Gilded piece, and Aetheric
armour and shields, once it is identified (`enchanting.js` `keptEnchantments`). DFU's potion maker mixes its recipes
(`potions.js`, `potionRecipes.js`); online, Alchemy mixes by Morrowind's rules (`Potion-Mixing.md`).

**Paralysis.** A hold needs the spell's chance made and the target's save failed. A cast on a player already held renews
the hold only through the same two gates, to as long as a fresh one. This is a departure from DFU, whose `AddState`
renews a hold before either gate: a pack of casters held a player with no save to make. A foe's hold keeps DFU's rule.

**Diseases and poisons** (`diseases.js`, `poisons.js`). DFU's diseases are caught from foes' hit riders and progress by
day; poisons ride weapons and foes; the Cure family and temples cure them.

**Saves** (`src/systems/save/save.js`). The player snapshot and the world snapshot (the scene cache's permanent set,
`sceneCache.js`) save and restore together; a load is the saved truth, never a merge. A quicksave works above ground.
A classic Daggerfall save can be imported (`classicSave.js`). Online characters are the realm's
(`06-Systems/Realm-Arc.md`).

**Shops and trade** (`shopStock.js`, `tradeModes.js`). DFU's shop templates and stock by building quality, browse and buy
from the shelf, sell at the counter with DFU's haggle (online the half-price ceiling, `06-Systems/Realm-Arc.md`). A
building greets the player with its kind and its people (`buildingGreeting.js`). Repairs, banking and loans are DFU's
(`repairService.js`, `banking.js`).

**Factions and guilds.** The faction store (`src/systems/faction/factionRep.js`) is DFU's `PersistentFactionData` over
FACTION.TXT, with the relation mutators and ally/enemy spread (`factionRelations.js`). Past the Bay, each province has
its own Province, ruler, Court and People factions (`provinceFactions.js`), added through DFU's custom-faction door,
and the faction powers walk them too. Guilds (`src/systems/guild/`) are DFU's: membership and rank, variant-keyed
guilds, services by rank (training, spells, item making, teleport, the guild store), knightly gifts
(`knightlyGifts.js`) and the crime guilds' invitations (`crimeGuilds.js`). Promotion reveals guild halls on the map.
Law and standing are `06-Systems/Standing-Arc.md`.

**Time.** The calendar (`gameDate.js`) is DFU's; holidays (`holidays.js`, `holidayTables.js`) bring their effects and
festival notices; the day change has one home in the world tick (`worldTick.js`). A holiday's notice opens once a day,
at the first town entered (DFU opens it at every town). On a journey or under the Overworld's view it waits, and opens
where the traveller stops. Online, Sun's Rest opens none: its text says that the shops are closed, and online they stay
open.

**Travel and encounters.** Fast travel is DFU's travel map (`src/systems/travel/travel.js`): time, cost, inns, guild
discounts and skills raised on arrival. Online the instant land journey is refused (a ship's passage stays), and
carriages, the Portal Stone and the Overworld take its place (`06-Systems/Travel-Options.md`,
`06-Systems/Portal-Stone.md`, `06-Systems/Travel-View.md`). Random
encounters (`encounters.js`) are DFU's climate tables: a wandering foe in the wild or a dungeon, a resting encounter,
placed where DFU places one. Transport (`transport.js`) is DFU's horse, cart and ship.

**Curses.** Vampirism (`vampirism.js`) and lycanthropy (`lycanthropy.js`) are DFU's: the infection's three days
(`infection.js`), the racial override, passive specials (`passiveSpecials.js`), sunlight, the transformed form's laws,
the curse quests and their cures. A vampire burns in the sun and may travel by day with a hood up. Its stats move by
a quarter of each: up out of the sun, past 100 on the stat's curve if need be, and down in it.

**Artifacts and Daedra.** DFU's artifact payloads (`artifactEffects.js`) and Daedra summoning on their holy days, with
the summoning videos (`daedraSummoning.js`).

**Region conditions and faction powers** (`src/systems/region/regionConditions.js`, `regionPower.js`). DFU's per-region
records (famine, plague, crime waves, persecution, the war flags) for every region of Tamriel, and the faction powers'
moves between them.

**Wilderness camps and packs** (`campEncounters.js`, the port's own). When the single encounter roll comes back empty, a
second roll may stand a camp (`CAMP_SIZE` 3-5 close together) or a pack (`PACK_SIZE` 2-4 loose) from the same climate
table, `MIN_CAMP_SPAWN_DISTANCE` to `MAX_CAMP_SPAWN_DISTANCE` (100-150 m) away, never landed on. Both grow with the
player's level, to twice their size from level 30 (`05-Combat/Harder-Enemies.md`). A member that notices
a target hands it to every campmate in reach.

**Spawned dungeons** (`src/world/spawnedDungeons.js`, the port's own). A pixel of wilderness may hold a spawned dungeon
(`SPAWN_CHANCE`) or an Elite one (`ELITE_CHANCE`, more foes, tougher, better loot), thinned by `SPAWN_KEEP`, never on a
road, the same on every machine by hash. A cleared one rests `CLEARED_TTL_DAYS`, any other `GENERAL_TTL_DAYS`, then may
stand again. The ground it levels is the roll's, so every player stands on the same ground. Past the Bay they stand on
the world's pixels too, never in a carved lake or within half a pixel of one or of a river's channel
(`carvedWaterNear`).

**Elite foes** (`eliteFoes.js`). One foe in twenty in the open world (`ELITE_FOE_OVERWORLD_CHANCE`), three or four in an
Elite Dungeon, and at most one, one time in five, in any other dungeon: five times the health (`ELITE_FOE_HEALTH_MULT`), three times the blows,
a quarter larger, glowing blue, with a gear drop of its own. Never under level 3, never the watch or an ally. A
dungeon far from a city holds one or two more (`03-World/Far-Dungeons.md`).

**No instant death for hard foes** (`refusesInstantDeath`, `eliteFoes.js`). An instant-death spell (a Disintegrate,
a stat drained to zero) does nothing to an elite, a champion, a foe with a boss's traits (`05-Combat/Boss-Traits.md`)
or a Greater Giant. The player is told so, once a cast. An ordinary foe still dies, as in DFU. A weapon's whole-health
strike is no spell and still lands. Every page's damage door and the game server refuse it. A departure from DFU's
`Disintegrate.MagicRound` and `EntityEffectManager.UpdateEntityMods`, which kill any foe: its foes never had the
health this game's hard foes have. A relay boss never took one: its referee caps every blow.

**A weaker Disintegrate on strong foes of hard ground** (`src/systems/spell/instantDeath.js` `spellOnFoe`). Hard ground is
Cyrodiil's tiers (`03-World/Cyrodiil-Tiers.md`) and a dungeon with skulls (`03-World/Far-Dungeons.md`). A strong foe is a
class foe, or a creature of level 13 or more (`src/characters/foeRank.js`). There a Disintegrate keeps
`STRONG_FOE_DEATH_SHARE` (a quarter) of its chance, before the foe's saving throw. A spell with more than one rolls its
best one, once, so stacking them does not win the chance back. Its other effects land as they were. A stat drained to
zero rolls no chance, so it does not kill such a foe (`killDrainedFoe`). The page and the game server share the rule.
A quarter is where a character who lives by Disintegrate needs about as many hits or casts for such a foe as one of the
same level without it. In DFU both kill any foe.

**Lore names** (`foeLoreNames.js`, drawn by `src/scenes/specialFoeLook.js`). A foe with the Unquiet mark and a
champion are named once, at the first frame, by kind and place. The body's seed makes the name, so every machine names
it alike. Only an Unquiet foe glows yellow (`glowsYellow`), as a mini boss does. A champion glows blue, as an elite
does, and a plain elite stays "Elite". A champion keeps its trait's word ("Swift Burak gro-Lurbash"). A revenant, a raid
leader, a mini boss and a feature's named foe keep their own names. A foe that rises as a revenant keeps its name. The
mark is not sent to other players, so only the player whose foe it is sees an Unquiet foe's name and yellow glow.

A person takes a name of the place's people and a title of its calling ("Burak gro-Lurbash of the Alik'r Desert"). An
undead foe takes the name it had in life, and a vampire its region's bloodline ("Zerik, Blood of the Haarvenu"). A
Daedra, a dragon, a Dwemer construct or a beast takes words of its own lore. Past the Bay the place is its land (the
Reach, the Ashlands).

**The Test Room** (`testRoom.js`): a room for trying items, foes and effects; asked for online, it boots offline.

## Rules

- DFU is the reference: every ported system cites its C# member, and every departure is named (SCOPE1).
- The one construction seam: a character is made only through `finishChargen`.
- A load is the saved truth, not a merge.
- Fewer spawned dungeons: a quarter thinned (the owner).
- Wilderness camps and packs keep the world from feeling empty (Mac).
- Unquiet foes and champions are named by kind and place, lore-accurate; only Unquiet foes glow yellow, champions
  blue (the owner).
- Elites, champions, foes with a boss's traits and Greater Giants take no instant death. Nor do strong foes in Cyrodiil
  and in dungeons with skulls. An ordinary foe still does (the owner).
- TAMRIEL-WIDE: region conditions, faction powers and spawned dungeons cover the provinces past the Bay.

## Daggerfall Unity

Each system above restates its DFU counterpart (`ItemCollection`, `PlayerEntity`, `EntityEffectBroker`,
`FormulaHelper`, `PersistentFactionData`, `Guild`, `DaggerfallDateTime`, `RandomEncounters`, `RacialOverrideEffect`,
`DaggerfallTradeWindow`, `SaveLoadManager`). Port-wide departures: camps and packs, spawned dungeons and elite foes are
the port's own; online characters are held by the account service; online fast travel is by carriage, portal or the
Overworld. Online level-ups depart from `PlayerEntity`'s in three ways. The health roll uses seeded dice over DFU's
range, not Unity's random, so the page can show it before the player confirms. The Oghma Infinium leaves the pack at
the server's yes, not at its use, so a read the realm refuses keeps the book. And a character reads the book once,
where DFU reads every copy: the pack is still the page's word, and a copied book would give 30 points at every read.

## Code and tests

- `src/systems/` - the modules named above
- `test/systems/effects.test.js`, `test/systems/effectcoverage.test.js`, `test/systems/enemyspells.test.js`,
  `test/systems/concealment.test.js`, `test/systems/dispelmagic.test.js` - the effect library and casting
- `test/systems/enchantments.test.js`, `test/systems/enchanting.test.js`, `test/systems/artifacts.test.js` - magic items
  and artifacts
- `test/systems/chargen.test.js`, `test/systems/chargenseam.test.js`, `test/systems/advancement.test.js`,
  `test/systems/charid1.test.js` - character creation, advancement, ids
- `test/systems/levelUpAct.test.js`, `test/systems/statSpread.test.js` - the level-up and Oghma acts' rules and the
  spread's law
- `test/server/levelup_flows.test.js` - each online level flow walked to its end through a home: both skins, the
  font-less escapes, a realm away, the Oghma, the swap and a virtue record at the boot
- `test/systems/diseases.test.js`, `test/systems/classicsave.test.js` - diseases, classic saves
- `test/systems/faction.test.js`, `test/systems/factionrep.test.js`, `test/systems/guild/guilds.test.js`,
  `test/systems/guild/guildservices.test.js` - factions and guilds
- `test/systems/encounters.test.js`, `test/systems/daedrasummoning.test.js`, `test/systems/disc10_vampire.test.js`,
  `test/systems/disc10_lycan.test.js` - encounters, Daedra, curses
- `test/systems/camp1_groups.test.js`, `test/systems/elite_spawn_audit.test.js`, `test/systems/testroom.test.js` -
  camps, elites, the Test Room
