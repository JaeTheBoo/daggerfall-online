# Potion Mixing

Alchemy mixes potions by Morrowind's rules. Two to four ingredients make each effect two of them share, as strong and
as long as the mixer and the apparatus allow. `src/net/mixLaw.js` is the law, and the Potion Maker and the service
read the same one. `src/net/mixTables.js` holds its effects, ingredients and apparatus. This page says what a mix makes, how
strong it is, what it is worth, what it teaches, what a mixed potion carries, how the Potion Maker mixes one, and how a
player drinks one.

## How it works

**The effects.** The table has 76 effects. A potion can carry 74 of them. Damage Intelligence and Vampirism are each
on one ingredient only, so no mix makes them. Each effect has Morrowind's base cost and, where Morrowind's cost breaks
the game's balance, the game's own cost: the Fortifies of an attribute, a vital or the attack, Restore Fatigue and
Restore Magicka, Fortify Maximum Magicka and Invisibility. An effect lands at once with a magnitude (a Restore), at
once with none (a Cure), with a magnitude for a time (a Fortify), or for a time alone (Levitate). Some stop at a
ceiling: 75 for the Resists but Common Disease, 50 for the elemental Shields, Reflect, Spell Absorption and Blind,
100 for Resist Common Disease and Swift Swim.

**The ingredients.** The table has 179 ingredients on their own item templates: Daggerfall Unity's 78, eight of the
game's goods (its hides, its ores and Forestry's Resin), 59 from Morrowind, the seven signatures and 27 natives of
Tamriel, the new ones on templates 720 to 813. Morrowind's Resin is Forestry's (template 653), so no second Resin
exists. Each carries three or four effects, in the order a rising Alchemy shows them, and a tier from 1 to 5. An
ingredient shows its first effect from Alchemy 0, its second from 50, its third from 75 and its fourth from 90.

**The apparatus.** Templates 700 to 715 are the Mortar and Pestle, the Alembic, the Retort and the Calcinator, each at
Apprentice (quality 0.5), Journeyman (1), Master (1.2) and Grandmaster (1.5). The best of each kind in the mixer's pack
counts. A mix needs a Mortar and Pestle, and a station lends an Apprentice one to a mixer without one. Away from a
station, a Mortar and Pestle in the pack mixes anywhere, at no fee. Each is named for its tier, such as the Apprentice
Mortar and Pestle. None is named only "Mortar": that is the mason's.

**The items.** `src/systems/professions/alchemyTemplates.js` registers the apparatus and the 93 new ingredients as item
templates, so the save, the item law and the account service know them. A new ingredient's price and weight are the
median of Daggerfall Unity's own ingredients at its tier: 4, 16, 40, 200 and 400 gold, and 0.25 kg (0.5 kg at tier 5).
It carries the ingredient flag, so it stacks and sits on the Ingredients page. An apparatus is one to a slot, at the
design's price and weight. Online an Alchemist's counter sells the Apprentice set, and a dungeon pile may hold a
Grandmaster piece (A dungeon's finds, below). Online, foes give their own parts (A foe's own part, below).

**The pictures.** The Alembic, Retort and Calcinator are Daggerfall's flask on a burner (TEXTURE.208 record 2), its
flask with a bent neck (TEXTURE.253 record 41) and its covered pot (TEXTURE.205 record 41). Each new ingredient and the
Mortar and Pestle has a found picture from Wikimedia Commons in `public/art/alchemy/`. Each was cleared, scaled to at
most 24 pixels and set to Daggerfall's palette. It stands on an archive of its template's number, which exists only as
its picture (`alchemyArt.js`). `alchemyPictures.json` names each picture's source, author, license and edits, and the
About screen's Pictures group credits each author.

**A foe's own part.** Online, each foe's body carries its own parts (`src/systems/loot/foeParts.js` `FOE_PARTS`): a
rat its meat, a ghost its ectoplasm, a Daedroth its skin and heart. Each part rolls on its own after the body's loot, at
its tier's chance: 40, 25, 15, 10 or 5 in 100. A boss doubles it, to at most 50. Gravetar is found on Skyrim's ground
alone. The body's random plants and creature parts mint nothing, but their dice still roll. A plain foe's loot cap grows
by what its parts add, so the cap never takes one. Offline, foes keep Daggerfall Unity's loot.

**A foe's herb.** A spirit of the wild carries a herb 25 times in 100, the folk of the wild 10, and other people, Orcs
and Goblins 2. No beast, dead, Daedra or construct carries one. The herb is drawn from the herb table of the ground
where the body lies, by rarity and weight, in or out of season. A dungeon's ground is the ground above it. Online, a
dungeon pile's plants are that ground's herbs too. The game server and the page read the same ground, by the tables
in force when the container was minted (`game-server/src/lootGround.js`, `src/scenes/roomBaseRoll.js`).

**Raw Stalhrim.** It is Skyrim's rarest vein, a tier 5 ore on Alchemy's own template (`src/net/professionLaw.js`
`STALHRIM`). Only Skyrim's mountains hold it, at a main source's chance of 1 in 20 (`src/net/regionalNodes.js`). The
Stores keep it as `ore:stalhrim`, and its vein wears a pale blue wash.

**An ingredient's homes.** Each ingredient has homes (`src/net/ingredientHomes.js`). A herb's are its land's. Every
other ingredient's are its lore homes, and one with none is at home everywhere. A Bay region is at home for the Bay's
own and for its side's province.

**An Alchemist's stock.** Online the game server rolls an Alchemist's shelf in its building's region
(`src/systems/alchemistStock.js`). At its homes an ingredient is stocked by Daggerfall Unity's law. Away from them it
is stocked at a quarter of its chance, at twice its price. Its dice roll either way, so the rest of the shelf is the
same. After those draws the shelf rolls Sload Soap, Powdered Mother of Pearl and Jarrin Root by the same law. The
counter holds the four Apprentice apparatus, from no roll. A Journeyman seller's adds the Journeyman set, and an
Expert's the Master set too (`counterApparatus`). Offline the shelf is Daggerfall Unity's.

**A dungeon's finds.** Online, after its list, each pile rolls its dungeon's own finds on the room's ground
(`src/systems/loot/dungeonFinds.js`). A Crypt or a Cemetery holds Bonemeal and Gravedust. Daggerfall has no Dwemer ruin,
so a Mine in Scrap Metal's homes stands for one. A Ruined Castle in High Rock holds Crimson Moonflower. Each comes at
its tier's chance, as a body's part does. A pile in Morrowind, Summerset, Cyrodiil or Black Marsh holds that province's
Grandmaster apparatus 5 times in 1,000.

**The found ingredients in the Stores.** Every mixing ingredient has a Stores key, so a mix may name it. The 27 found
ones no other row held are `ingredient:` and their template, in the Essences at their mixing tier
(`FOUND_INGREDIENTS`). The Daedra's Heart mixes by its own row, which stays the loose door's. They come by chance,
not by a craft, so a writ never prices a potion by them (`FOUND_KEYS`, `src/net/craftWritLaw.js`).

**A potion's grade.** A potion no player made is brewed at a grade (`src/net/potionGrades.js`). Each grade mixes as a
mixer of its rank, Intelligence and Luck at its apparatus, by the law below. A Novice brews at rank 10 with the
Apprentice Mortar and Pestle alone. An Apprentice brews at rank 30, a Journeyman at 50 and an Expert at 75, each with a
full set of the Apprentice, Journeyman or Master apparatus. Their Restore Health is 13, 57, 141 and 211, and their
potions are worth 10, 20, 61 and 104 gold. A player Master brews Restore Health at 409.

**A seller's grade.** Online a potion seller brews at a grade too (`src/net/potionShelfLaw.js`). Its score is its
building's quality, 1 to 20, plus a point for every 4 of its town's blocks, at most 16. A Novice scores up to 11, an
Apprentice 12 to 19, a Journeyman 20 to 27 and an Expert 28 or more. The game server reads the quality the town's draw
gives the building, and the town's blocks, as the page stands the town (`game-server/src/sellerPlaces.js`). A seat
the files do not name sells as an Apprentice. Of the Bay's 1,065 Alchemists, 211 are Novices, 305 Apprentices, 395
Journeymen and 154 Experts. The grade never moves with the town's Prosperity.

**The potion shelves.** The staples are Restore Health, Restore Magicka, Restore Fatigue, Cure Poison and Cure Common
Disease (`src/systems/potionShelves.js`). An Alchemist's counter holds Restore Health 2 + Prosperity/20 bottles,
Restore Magicka and Restore Fatigue 1 + Prosperity/34 each, and one of each cure. It also holds 2 + Prosperity/34 of
its province's own, one bottle each, drawn on the day's dice. Those are the helpful effects, staples aside, that two
of the province's ingredients share: 33 to 43 a province. A general store's counter holds Restore Health, 1 +
quality/10 bottles. Every hall's Buy Potions sells the staples at the Alchemist's counts. Prosperity is the town's
size and its market's cycle on the real day, and 50 where a place has no economy. Offline the shelves stay as they were.

**Selling a potion.** Online an Alchemist buys any potion, a mixed bottle or another (`src/systems/shopStock.js`
`shopBuysItem`). It pays at most half the least it asks anyone for that bottle, as every counter online pays
(`ONLINE_SALE_SHARE`). No other counter buys one, and offline none does.

**A caster's potions.** Online only a spellcaster's body holds a potion (`src/systems/loot/casterPotions.js`). The
wizards, Nightblades, necromancers, Healers, wise folk and liches each draw by their own weights. A plain caster holds
one 30 times in 100, an elite 45, and a champion or a boss two potions 60 times in 100. The foe's level sets the
grade: Novice below 10, Apprentice below 20, Journeyman below 30, then Expert. An elite steps up one grade and a
champion two, never past Expert. The Ancient Lich always rolls as a champion. The potions come with the body's own
finds (`carryFoeFinds`), so the game server rolls them.

**The other potion drops, closed.** Online no other loot door gives a potion. That closes Daggerfall Unity's random
potion on a foe and a pile (`src/systems/loot/loot.js` `foundPotion`), the Healing and Restore Power extras
(`src/systems/healingSupply.js`), a party's bonus supplies and a wreck's potion. Each still draws its dice, so the
draws after it are the same. A searched container draws its slot again as another good. A quest's potion, the
Lockpicking kit's and Daggerfall Unity's recipes stay.

**What a mix makes.** A mix makes each effect two or more of its ingredients carry, in the table's order whatever
order the slots hold them. One set of ingredients always makes the same potion, with the same name and the same
stack. A mix refuses, and spends nothing, when it has fewer than two or more than four ingredients, one twice, an item
that is no ingredient, no shared effect, no Mortar and Pestle, or only effects too weak to count.

**Strength.** The mixer's factor is the Alchemy rank + Intelligence / 10 + Luck / 10, at most 140. The strength is
the factor x the Mortar's quality x 0.5. The Distiller makes it 15% more, and the Master Alchemist 25% more. A
magnitude is strength / 1.5 / cost, and a duration is strength / 0.5 / cost in Morrowind's seconds. An effect that
lands at once lands 20 times Morrowind's magnitude. A duration is twice Morrowind's seconds, run in rounds of 5
seconds, rounded up. A magnitude reads the game's cost, and a duration the lower of the two costs. An effect whose
magnitude or duration rounds below 1 drops out of the potion. Online a round is 5 real seconds of the world's clock,
whatever the drinker's own clock does (`Potion-Effects.md`).

**The apparatus' share**, as OpenMW's `applyTools`. A helpful effect gains the Retort's quality; with a Calcinator too,
twice the Retort's and the Calcinator's. A harmful effect is divided by 1 + the Alembic's quality; with a Calcinator
too, by twice the Alembic's and three times the Calcinator's. A Calcinator alone adds its quality to either. An effect
with no magnitude takes the quality + 0.5 from one tool, or two thirds of both + 0.5 from the pair.

**Success, worth and XP.** A potion comes out at 25% + the factor, at most 100%. It is worth the factor x the
Mortar's quality in gold, never past twice its ingredients' worth. A potion of the Apothecaries' reagents alone is
worth what they cost. A potion gives 10 XP an effect and 5 a tier of its rarest ingredient. Past rank 40, a potion of
tier-1 ingredients alone gives a quarter. Each effect the mixer never made before is a discovery: half the XP from the
mixer's rank to the next, at most 100 XP (`alchemyDiscoveryXp`), so an effect held back for a high rank gains nothing.
The Brewer's potion comes out twice at 15%. Frugal keeps each ingredient at 20%. A potion of
the reagents alone gives a quarter of its XP, no discovery, no second potion and no kept ingredient.

**A mixed potion's record.** A mixed potion carries its effects as rows of id, magnitude and rounds, and its name if
its maker gave one. A record passes its check when it has one to eight effects, each a potion's effect, once, in the
table's order, with whole numbers. Each has a magnitude where its kind has one and rounds where it lasts. None is past
the most a mix reaches: rank 100, Intelligence and Luck at 200, both quality choices and Grandmaster apparatus in its
best setup for that effect. A row may add the rank it is read from: 50, 75 or 90, and only above its effect's floor.

**Reading a potion.** Each effect of a potion is read from an Alchemy rank. A mix's effect reads from the rank where
two of its own ingredients show it, as the Potion Maker needs two (`mixReadFromOf`). A seller's or a caster's bottle has no
ingredients. Its effect reads from its floor, the lowest rank where any two ingredients show it (`mixReadFloor`).
Restore Health, Fatigue and Magicka read from 0. The record carries a rank only where it is above the floor. Below an
effect's rank the reader sees "?" for it, never marked harmful (`mixRowRead`). A potion with any "?" is an Unknown
Potion, unless its maker named it. The pack, the shops and a mix's words all say that name. Online, before the rank is
read, nothing is read.

**Its name, picture and drink.** A maker's name is 1 to 31 characters, the spell maker's limit, with no control
character and no space at either end. A potion with none is "Potion of" its first effect, once its reader reads every
effect. Its picture is Daggerfall
Unity's bottle for its first effect, else the default bottle. `mixBundle` gives the effect engine a record in
`potionBundle`'s shape. Each effect lands at its own magnitude and rounds whatever the drinker's level, at a chance of
100%, so a Cure or Paralyze always lands.

**A mix at the service.** The account service decides a mix (`/v1/prof/mix`, `server-account/src/mixing.js`), through
the station's door as a brew does. A mix names each ingredient by its Stores key, and 1 to 20 tries. Every key must hold
the tries' units at the station's origins. The mixer's Intelligence, Luck and apparatus are its realm record's: the best
of each kind its pack holds (`mixApparatusOf`). A character with no record mixes with none. The station lends its
Apprentice Mortar and Pestle. A mix sent `away` has only the pack's, and without a Mortar and Pestle it is refused
(`mix-mortar`). It names no station (`src/net/stationLaw.js` `workStation`), so it needs no voucher. The service cannot see where the mixer stands, so a station mix is the client's word, as every station's
work is. The word filter reads a maker's name, and a name it catches is refused with the word.

**The dice and the decision.** Each try is rolled for success, then each potion made for the Brewer's second, then
each ingredient of each try for Frugal. A failed try spends its ingredients too, but for the ones Frugal keeps. One
statement decides the mix. It holds every key's units, spends what the dice spent, loose units first, and credits the
XP under the crafter's limit. A Brewer's second potion gives no XP. A discovery counts only when a potion came out, and
each effect is found once a character. A mix that spends a loose unit is not witnessed.

**The made word and the bottle.** A mix's made word is `['mix', effects, name, count, worth]`. Each effect is named by
its row in the table, so the word fits its 512 characters. Where a row has its own read rank, a sixth number packs the
ranks: one base-4 digit a row, the rank's place in 0, 50, 75 and 90, and 0 for the floor. The game server mints it with `mixedPotionOf`: Daggerfall
Unity's potion item (`createPotion`) with the record, its name, its worth and its picture. Its `potionRecipeKey` is
`mixKeyOf`, a 31-bit hash of the effects and the name, never 0 and never one of Daggerfall Unity's recipe keys.
Bottles of one record stack, and the vitals wire and the bottle count read the key as they read a recipe's.

**The drink.** On the page, `bottleBundle` gives a key's bundle: Daggerfall Unity's recipe, else the record's
`mixBundle`. `itemPotionBundle` reads a bottle, and the drink, a fight's potion and the Spire's flight check read it.
The game server's judge (`game-server/src/seatMagic.js`) takes a mixed bottle from the seat's sheet when its record
passes the check and its key is the record's hash. It keeps the bundle for the seat, so the last bottle is still judged
after the next sheet shows it gone. A forged record or a borrowed key lands nothing.

**The Potion Maker.** Online, every potion maker is the Potion Maker (`src/ui/professions/potionMixer.js`). The alchemy
table, a guild's Make Potions and the Open the Potion Maker button in Alchemy's window open it
(`src/scenes/potionMixerHost.js`). Away from a station it needs a Mortar and Pestle in the pack. Its grid shows the
ingredients the mixer holds in the Stores, the bag or the pack. A hover shows an ingredient's own card. Two to four go
in the cauldron, each once.

**The search.** A box above the grid finds ingredients by effect. Each word typed must begin a word of the effect's
name, in order and in any case (`effectMatches`). "For" finds every Fortify effect, and "Fortify At" finds Fortify
Attack. An ingredient answers only by the effects the mixer can read at its rank (`ingredientMatches`).

**The potion.** Under the cauldron a box takes the potion's name. Empty, it shows the name the potion will have:
"Potion of" its first effect, or Unknown Potion. Under it is the bottle's picture, then each effect two ingredients
share, with its magnitude and duration, each in a box as an ingredient's card shows them. A helpful effect is green and
a harmful one red. An effect the mixer cannot read yet is a "?" box, under those it can read. The notes say the chance
to come out, the worth and the XP. The tries start at one. The most is what the scarcest ingredient allows, up to 20.

**The apparatus.** Four boxes above the cauldron show the apparatus of each kind the mix uses. By default each is the
best of its kind in the pack. A box opens its choices: each grade the pack holds, "None" for an Alembic, Retort or
Calcinator, and at a station the station's Apprentice Mortar and Pestle. The mix asks for the ones chosen (`use`). The
service refuses one the pack no longer holds (`mix-tools`, `mixToolsChosen`). Away from a station there is no fee
and no lent Mortar and Pestle.

**The name and the press.** The maker may name the potion, up to 31 characters. The word filter reads it before Mix
(`mixNameRefusal`), and the service reads it again. Mix asks the service through the station's door (`profBook.mix`),
as a craft is asked. What the Stores lack moves in from the bag and the pack first, and the fee is paid. Where the
record lacks an apparatus chosen, a checkpoint lands first (`createRecordLacks`), so the service mixes with what the
window shows. The ask is kept until it is answered, and its potions are minted once, on the answer (`potionsMadeOf`,
`src/systems/alchemyItems.js`). Just above Mix the window says the potions, the XP and the effects found, and the
cauldron stays.

**The potions shown.** The mixed potions also show in the window of finished pieces, which can mix the same again
(`Professions-Arc.md`). No window opens once the maker is shut.

**The cards.** A mixed bottle's card (`src/ui/alchemyCard.js`) gives its name, then each effect in a box with its
magnitude and duration, a helpful one green and a harmful one red. A "?" box for each effect its reader cannot read
yet comes under them (`mixedPotionLines`). A named bottle adds "Named by its maker",
and its name is starred as any player's name is. A bottle with no name is "Potion of" its first effect, or an Unknown
Potion, in the player's language (`src/systems/mixShown.js`). An
apparatus' card gives its quality. An ingredient's card lists its effects one under another: the first from Alchemy 0,
the second from 50, the third from 75, the fourth from 90, and "?" before. A helpful effect shows green, a harmful one
red. Offline it shows none. A herb node's plaque boxes the same effects (`06-Systems/Professions-Arc.md`).

**The market's card.** A piece looked at on the market shows a bottle's effects in the same boxes, read at the
reader's rank, and an ingredient's and an apparatus' lines (`src/ui/packPicker.js` `packCardNode`).

**Firsts and choices.** Each effect is one of Alchemy's first-time bonuses (`src/net/recipeLaw.js` `firstMakesOf`), and
the service tells the Potion Maker the effects a character found beside its crafts. The rank-50 and rank-100 choices describe
the mix: the Brewer's second potion, the Distiller's and the Master Alchemist's strength, and Frugal.

**Potion writs.** A crafting writ asks for potions with one helpful effect that two gathered ingredients share
(`src/net/craftWritLaw.js` `WRIT_EFFECTS`, 55 effects). A gathered ingredient is one a craft gathers, neither the
Apothecaries' goods nor a found one. The writ's cost is those two ingredients at their lowest values, and its tier the
higher of theirs. The Temple of Stendarr asks for the remedies, the Fighters Guild for Strength and
Fatigue, and the Mages Guild for the rest. Each potion with the effect that the character mixed counts, whatever else
it carries. A mix of the Apothecaries' goods alone counts for nothing (`server-account/src/craftWrits.js`
`mixedLeftSql`). The bottles leave the pack, those with the fewest effects first.

**The brew, retired.** The station no longer brews Daggerfall Unity's 20 recipes. The service answers a brew it decided
before, so one whose answer was lost still mints its potions, and refuses a new one (`prof-brew-retired`). Offline the
potion maker is Daggerfall Unity's (`src/scenes/potionMakerHost.js`). Potions already made, Potent ones too, keep
working.

## Daggerfall Unity

Daggerfall Unity brews fixed recipes: a recipe's ingredients make its one potion (`DaggerfallPotionMakerWindow`,
`PotionRecipe`), and the potion grows with the drinker's level through its effect settings. Online, Alchemy mixes by
Morrowind's rules instead, and a mixed potion is as strong as its maker made it. This is a departure. So are the
changes to Morrowind's own rules: the x20 of an effect that lands at once, the doubled durations in 5-second rounds,
the 25% floor on success, the factor's cap of 140, and the game's costs.

Daggerfall Unity's foes and piles draw any plant or creature part of a fixed pool (`LootTables.GenerateRandomLoot`).
Online, a foe carries its own parts and its ground's herb instead, and a pile's plants are its ground's herbs. This is
a departure too.

Daggerfall Unity stocks an Alchemist by rarity alone, the same in every region (`DaggerfallLoot.StockShopShelf`). Its
piles hold nothing by their dungeon's kind or province. Online an ingredient is stocked by its homes, an Alchemist sells
Alchemy's own goods, and a pile holds its dungeon's finds. These are departures as well.

Daggerfall Unity's looting foes and piles hold a random potion (`DaggerfallLoot.RandomlyAddPotion`). Online only a
caster carries one, brewed at its grade. This is a departure.

Daggerfall Unity's potion maker lists the carried ingredients and its known recipes (`DaggerfallPotionMakerWindow`).
Online the Potion Maker replaces it: a search by effect, the apparatus chosen, and no recipes. This is a departure.

Daggerfall Unity names every potion to every reader (`PotionRecipe.DisplayName`). Online a potion's effects are read by
Alchemy rank, as an ingredient's are, and an unread one is an Unknown Potion. This is a departure.

Daggerfall Unity's temples sell random potions (`DaggerfallGuildServicePopupWindow` `GetMerchantPotions`), and
Roleplay & Realism: Items adds random ones to an Alchemist's shelf. Online every seller's potions are brewed at its
grade instead. This is a departure too.

Daggerfall Unity's shops buy no potion (`DaggerfallTradeWindow.storeBuysItemType`). Online an Alchemist buys them.
This is a departure.

## Code and tests

- `src/net/mixLaw.js` - what a mix makes, its strength, success, worth, XP and choices; a mixed potion's record, its
  check, name, picture and bundle
- `src/net/mixTables.js` - the effects, the ingredients and the apparatus
- `src/systems/loot/foeParts.js` - each foe's own parts, its herb's chance, the rolls and the bare finds;
  `src/systems/loot/loot.js` `generateRandomLoot` `ownParts` and `plantDraw`, the random plants and parts closed
- `game-server/src/lootGround.js` - the ground a room's container lies on, and the tables the server reads;
  `src/scenes/dungeonIdentity.js` `dungeonWhere` and `src/net/regionalBook.js` `pageTablesAt` - a page's same two;
  `src/net/gsGatherTablesLaw.js`, `server-account/src/gatherTables.js` `gsGatherTables` - the ask and its door
- `src/net/ingredientHomes.js` - each ingredient's homes, and the lands a region stands in
- `src/systems/alchemistStock.js` - an Alchemist's stock by place, its own goods and the far price;
  `src/systems/shopStock.js` `stockShopShelf` `region`, and `game-server/src/stockRolls.js`, which hands it
- `src/systems/loot/dungeonFinds.js` - a pile's finds by its dungeon's kind and ground; `src/scenes/roomBaseRoll.js`
  `rollPileLoot`, which rolls them
- `src/net/professionLaw.js` `STALHRIM`, `FOUND_INGREDIENTS` - Raw Stalhrim's row and the found ingredients' rows
- `src/net/potionGrades.js` - the four grades and a graded potion's record and worth
- `src/net/potionShelfLaw.js` - a seller's score and grade, the staples' counts, a general store's bottles and a
  province's own
- `src/systems/potionShelves.js` - a seller's potions at its grade; `src/systems/shopStock.js` `stockShopShelf`
  `seller`, and `src/systems/alchemistStock.js` `counterApparatus`
- `game-server/src/sellerPlaces.js` - a seller's building and town as its page stands them, and its town's
  Prosperity; `game-server/src/stockRolls.js`, which hands the seller to a counter and to Buy Potions
- `src/systems/loot/casterPotions.js` - the casters, their families' weights, chances and grades;
  `src/systems/loot/foeParts.js` `carryFoeFinds`, which carries them
- `src/systems/loot/loot.js` `foundPotion`, `src/systems/healingSupply.js` `lootHealingPotion` - the closed drops
- `src/systems/professions/alchemyTemplates.js` - the apparatus' and the new ingredients' item rows
- `src/systems/professions/alchemyArt.js`, `alchemyPictures.json` - the found pictures and their credits;
  `src/ui/credits.js` `pictureCredits`, their rows on the About screen
- `src/systems/alchemyItems.js` - `mixedPotionOf`, a made word's bottle; `potionsMadeOf`, an answer's bottles, and its words
- `src/systems/mixShown.js` - an effect's name, a mixed potion's name and lines, an ingredient's seen effects
- `src/systems/mixEffectNames.js` - each effect's name in the text tables
- `src/net/craftWritLaw.js`, `server-account/src/craftWrits.js` - the potion writs' effects, bottles and count
- `src/ui/professions/potionMixer.js` - the Potion Maker; `src/scenes/potionMixerHost.js` - its door;
  `src/ui/alchemyCard.js` - a bottle's, an apparatus' and an ingredient's card
- `src/systems/professions/mixApparatus.js` - the apparatus a mixer may choose, and the record check
- `src/systems/potions.js` - `bottleBundle` and `itemPotionBundle`, a bottle's bundle on the page
- `server-account/src/mixing.js`, `migrations/0246_alchemy_mixes.sql` - the service's mix and the effects found
- `game-server/src/seatMagic.js` - `mixedBundlesOf`, the judge's mixed bottles
- `test/net/mixlaw.test.js` - the tables, the numbers at three mixers, the apparatus, the record's check and the drink
- `test/net/mixstation.test.js` - the service's mix: the stats, the apparatus, the dice, the counter's goods, the
  refusals, the word
- `test/server/gameserver_mixdrink.test.js` - the judge's mixed bottle, a forged one, and the page's readers
- `test/ui/professions/mixpage.test.js` - the Potion Maker, its search, cauldron and press, the apparatus chosen, the
  minted bottles, the cards, the read ranks and Unknown Potions, the made word's length, and the retired brew
- `test/systems/potiondoor.test.js` - the Potion Maker's door online and the classic maker offline
- `test/ui/professions/alchemy_kit_market.test.js` - the Alchemy tile with the pack's Mortar and Pestle, the market's
  card and an Alchemist's purchase of a potion
- `test/net/craftwrits_law.test.js`, `test/net/craftwrits_service.test.js` - the potion writs
- `test/systems/alchemyitems.test.js` - the item rows, the pictures, their licenses and their credits
- `test/systems/mixapparatus.test.js` - the pack's apparatus, the choices of a kind, the record check and the card
- `test/systems/foeparts.test.js` - each foe's parts and chances, the herb's chance, Gravetar's ground, the dice
- `test/scenes/foeparts_room.test.js` - a body's and a pile's finds online through the room's roll, and offline
- `test/server/gsgathertables.test.js` - the ask, the door, the server's reader and a container's ground
- `test/net/ingredienthomes.test.js` - the homes and a region's lands
- `test/systems/alchemiststock.test.js`, `test/server/stock_alchemistplace.test.js` - the place's chance and price,
  the dice, the own goods, and the game server's region
- `test/systems/dungeonfinds.test.js` - the finds by kind, home and chance, and through the room's roll
- `test/net/stalhrimvein.test.js`, `test/net/foundingredients.test.js` - Raw Stalhrim's vein and the found rows
- `test/net/potiongrades.test.js` - the grades' numbers and the Master above them
- `test/systems/casterpotions.test.js` - the casters, chances, grades, weights and a room's bodies
- `test/systems/potiondoors.test.js` - each closed drop, its dice, and offline
- `test/net/potionshelflaw.test.js` - the score, the grades, the counts and each province's own
- `test/systems/potionshelves.test.js` - the potions at a grade, the day's draw, the counter's apparatus, offline
- `test/server/stock_potionsellers.test.js`, `test/server/stock_potionsellers_made.test.js` - every Bay Alchemist's
  grade, the rolled shelves, the fallback, Prosperity, and a capital past the Bay

## Open

- A seller's Prosperity reads its town's size and market alone, not its seat, a raid, its players, its sea lanes or
  its region.
- The classic skin's info box names a mixed bottle but lists none of its effects.
- An Apothecaries' hall gives Alchemy no step. Its step gave a brew a Potent chance, and a mix has none.
- The service still counts unbruised herbs, but no mix reads the count.
- An eight-effect mix named in 31 Chinese, Japanese or Korean letters makes a word past 512 characters. The service
  then sends no word, so its bottles are never granted.
