# Professions

Online play has twelve life skills: five that gather (Mining, Logging, Herbalism, Hunting, Fishing) and seven that craft
(Smithing, Jewelcrafting, Building, Outfitting, Provisioning, Alchemy, Enchanting). The player gathers at nodes in the
world with Foraging's tools, refines and crafts at stations in town shops, homes and guild halls, and trades on the Notice Board's market in
Marks, the server's own currency (shown to the player as silver). Offline play has none of it.

## How it works

**Tracks and ranks.** Each track runs rank 0 to 100 (Novice 0, Apprentice 25, Journeyman 50, Expert 75, Master 100).
Every track but Alchemy climbs 10 x rank squared XP. Alchemy climbs 2 x rank squared XP to rank 78, then a table like
Old School RuneScape's levels, to 100,000 XP at Master (`src/net/alchemyRanks.js`). Its rank 50 takes about 160
potions, and its Master about 2,300. Seven material tiers open at ranks 0, 10, 25, 40, 55, 70 and 90. A craft stops at
rank 50 until its player specializes in it, three crafts at most (below). There is no daily cap on gathering; each node
is worked once a character a UTC day.

**XP.** A harvest gives 15 XP a tier, half again for a clean act, a quarter for a node more than two tiers below the
rank's top. Most crafts give 20 XP a tier on the same quarter rule. An accessory's tier is its metal's, so Silver pays
20, Gold 60 and Platinum 100. The first make of each pattern at each tier pays the track's own first-make share
(`FIRST_MAKE_SHARE`, `src/net/recipeLaw.js`). Jewelcrafting's 18 firsts pay 2,000 each. Alchemy has no share: its first
potion of each effect is a discovery, half the XP from the mixer's rank to the next and at most 100 XP.

**Disciplines.** The seven crafts hold eight disciplines: Smithing, Jewelcrafting, Building (carpentry, masonry),
Outfitting, Provisioning (cooking), Alchemy and Enchanting. A recipe raises its craft's track. Every character starts
Alchemy and Jewelcrafting at 0: no Provisioning XP counts toward Alchemy, and the XP that Smithing earned at the
jeweller's bench stays in Smithing.

**First makes across the split.** Jewelry made while the bench raised Smithing pays its first make again, on the
Jewelcrafting track. The service marks those rows of `prof_crafts` as `old_track`, and reads past them when it asks
whether a pattern is a first (`server-account/src/professions.js`).

**Specialisations.** At rank 50 and rank 100 a track takes one choice (Building offers its two disciplines' four, and
Alchemy three at 100).
A new choice is free and immediate for a day after it is made; after that a change costs 1,000 Marks, takes effect at
once and locks the track's next paid change for seven days. Two choices (Couturier, Saddler) are shown but cannot be
chosen yet.

**Mining's choices** (`src/net/miningPerks.js`) are one for ore and one for gems at each rank. At 50 an Ore Prospector
finds twice as many ore veins and a Gem Prospector twice as many gem veins, on the land and in dungeons. At 100 an Ore
Surveyor's veins on the land roll each rare ore twice as often, and a Gem Surveyor's gem veins give Flawless and Perfect
gems twice as often, beside the pick's own Gem Quality. The veins every other miner finds are among a Prospector's, so
the page and the service both count them by the miner's choice. The ids are older than the names. Migration 0258 gave
each miner one free change of each choice they held.

**Jewelcrafting's choices.** A Gemcutter (50) rolls a gem's Minor result again, once an accessory. A Goldsmith's Silver
accessory has the enchantment points and the worth of Gold, and still holds one gem. A Master Jeweler's (100) accessories
have 5% more chance to be a Masterwork. A Lapidary's (100) failed socket try keeps its gem, by hand or with a kit the
Lapidary made (`Gem-Sockets.md`).

**Specializing past rank 50.** A craft stops one XP short of rank 51 until its player specializes in it. A craft holds
one of three places past rank 50 when its player specialized in it (`prof_places`) or it stands past rank 50. At rank
50, while a place is free, the Professions page shows a **Specialize** press that asks twice
(`src/ui/professions/craftSpecializePress.js`). The service writes the place and counts the places taken in one
statement (`server-account/src/craftSpecialize.js`, `POST /v1/prof/specialize`). Every act's credit reads the same rule
in its own batch (`craftCapSql`, `professionLaw.js` `craftXpCap`). A craft also stops at rank 50 while three other
crafts stand past it. A Profession Scroll gives a place up (`Respec-Scrolls.md`). The choice at rank 50 is apart from this,
and gathering tracks are never held.

**Nodes.** Which nodes stand on a map pixel today is a hash of the pixel and the UTC day, so every client sees the same
herb patches, veins, boulders, trees, fishing schools and bodies, unless a character's home rolled them (below). The
service rolls every yield. It holds no map. At each harvest of a node on a map pixel it asks the game server's judge
for the pixel's climate, region and jungle zone, and refuses a client that claims other ground
(`server-account/src/pixelGround.js`). Ground the judge read stands its whole law. Without the judge's answer the
claim is taken at its least worth: herbs of the climate's list up to Uncommon, trees at tier 2, veins at tier 3, and no
rare material, gem, Heartwood, pearl, province richness, March or Tide.

**A character's own nodes.** A realm character's home rolls the 3x3 map pixels around it (`src/net/realm/spawnLaw.js`,
`server/src/homeSpawns.js`). A pixel keeps its roll for half an hour, and after that until the character leaves it.
The page stands herb patches, veins, boulders and trees only from these rolls, at the day's counts, out to 2 pixels.
A harvest of such a node carries the home's voucher for its roll. The service checks it and works out the roll's seed
itself (`server-account/src/harvestSpawns.js`). `GATHER_SPAWNS` says what the service does with a node of the day's,
which no home rolled: `off` takes it, `measure` takes it and logs it, `on` refuses it and logs it. Fishing schools,
bodies and dungeon veins stay the day's.

**Dungeons.** A dungeon vein's ground is the judge's too. The service asks it for the climate and region of the place
the dungeon's id names (`server-account/src/pixelGround.js` `judgedDungeon`), and the page asks the same through
`/v1/prof/pixels` before it stands the veins. A dungeon the judge reads, where the claim agrees, draws its climate's
whole deep table, a woodland dungeon's Moonstone with the rest. Any other dungeon vein is not refused. It draws the
table without its climate's own ore, and counts toward an account's four such veins a day (`DEEP_UNCONFIRMED_PER_DAY`).

**Rates.** Each climate's common table holds its tier 1-4 materials everywhere, drawn by the tier weights 40 : 25 :
15 : 10. Inside a tier each entry draws by its weight: Gold, at 0.5, draws half as often as an ore at 1
(`src/net/commonNodes.js`, `commonDraws.js`). The rare ores and woods are regional
(`src/net/regionalNodes.js`). The tables list each region's resources, each with its own chance and climates. A node
rolls its region's first, highest tier first, each on its own roll. By default a main source holds a material at 1 in
10 for tier 4, 1 in 20 for tier 5 and 1 in 40 for tier 6, and a lesser one at half that. A node that misses takes the
common table.

The homes follow lore: Ebony in Morrowind, Orichalcum at Wayrest, Mithril in the Dragontail Mountains, Raw Stalhrim on
Skyrim's mountains, Moonstone in Sumurset Isle and Elsweyr. A region that holds an ore at its tier's full chance or more is its main source, where a
Motherlode of it rises. An Ore Surveyor's own veins roll them twice as often. A province rich in a node kind stands more of
it; Cyrodiil stands its climate's counts (`src/net/provinceNodes.js`).

**Gems.** Gem veins stand beside the ore veins and Amber Trees beside the trees, by a gem table of their own. An ore
vein gives no gem while they are on (`Gem-Veins.md`). A crafter puts them in gear (`Gem-Crafting.md`).

**Herbs.** A herb patch draws one herb from its climate's list and its region's own (`src/net/herbLands.js`). Each
weighs its rarity's weight times its own: Common 40, Uncommon 20, Rare 8, Very rare 3 and Fabled 1 (`commonDraws.js`
`drawHerb`). A region's row of a herb stands in for the climate's row of it. A Bay region holds the Bay's plants and
the herbs of its side, High Rock's or Hammerfell's, at weight 1. A province holds its own herbs at weight 3. Unread
ground draws only the climate's list, up to Uncommon.

**A herb's season and worth.** Winter bares the flowers, petals and berries. Spring's blooms and autumn's fruit yield
half again. A bare first draw draws again among what is in season, but a Seasonal Eye keeps it. A herb is worth 40
over its rarity's weight: 1, 2, 5, 13 or 40. Daggerfall's plants keep their group's key (`p1:19`), a new herb has its
own (`herb:745`), Resin is the woods' (`wood:resin`), and a food is the Stores' food (`food:apple`).

**A herb's rank.** Herbalism opens the rarities at ranks 0, 10, 25, 40 and 55, Common to Fabled (`TIER_RANKS`). The
Professions page's Unlocks lists all five (`profPages.js` `unlocksOf`).

**A herb node.** A node has one harvest, its herbs. Every herb needs a Basket in the pack, and an Uncommon or rarer one
a Sickle too (`src/scenes/herbHost.js` `patchPlan`). The act wears the Basket, and the Sickle where it cut. Foraging's
four foods grow at nodes of their own, Common and all year: the Apple, the Mushroom and the Egg on their climates
everywhere, the Orange in Cyrodiil alone (`src/net/herbLands.js`). A herb that grows on trees stands at the forest's
nearest free tree, never one Logging stands that day (`TREE_HERBS`). With no tree free, it stands nowhere. A node's
plaque boxes its ingredient's effects as its card does, "?" for one Alchemy cannot read yet (`patchEffects`).

**One plant, north and south.** Nine plants are in both of Daggerfall's plant groups, such as Twigs and Red Berries
(`itemTemplatesData.js` `SHARED_PLANTS`). Each is one ingredient with one name and one Stores row, the northern
group's (`p1:16`), wherever it is picked. A mint or a save's load gives such a plant the northern group
(`plantItemGroup`). So the Arrows, the three herb dishes and the loom's Linen are one recipe each. A craft kept under a
retired southern id reads as the one recipe (`recipeLaw.js` `recipeById`, `professionLaw.js` `smeltRecipe`).
Migration 0247 added each southern row to its northern twin, up to the row's cap, and renamed what named one.

**The regional tables' versions.** Staff save other regional tables on the staff page's Gathering tab: the Ore
Surveyor's raise, in each region each material's chance and climates and each herb's rarity, weight and climates, each climate's
common table, and the gem table
(`server-account/src/gatherTables.js`, table `gather_tables`). Each save is a numbered version and a row of the change
log. It comes in force at the first half hour that starts 5 minutes or more after the save
(`src/net/regionalVersions.js`). A roll draws by the version in force when its half hour began, so a change reaches a
pixel at its next roll. A node of the day's, a region's Court writs and the day's Motherlodes draw by the version in
force at the day's start. With no version saved, the code's own tables stand. The page asks for the versions at
`/v1/prof/tables` and stands its pixels again when they change (`src/net/regionalBook.js`).

**The game server's read.** The game server reads the versions too, for a body's herb and a pile's
(`game-server/src/lootGround.js`). A page's room loot reads its own book's (`pageTablesAt`), so the two draw alike.

**The acts.** Every harvest is played, and a clean act yields and pays more within a fixed bound:

| Profession | Tool | Act |
|---|---|---|
| Herbalism | Basket; a Sickle past Common | a Common herb by hand; the rest held steady in a window |
| Mining, quarrying | Pick-Axe | strike glinting points on the vein; the vein cracks in stages |
| Logging | Wood-Axe | swing as a closing ring meets its band |
| Hunting | Skinning Knife | trace the cut along a body the player's own blow felled |
| Fishing | Fishing-Net | throw, wait, pull in the tug window |

**Enemies near.** An act starts whoever stands by, and an attack on the player ends it (`src/scenes/gatherHost.js`).
Any attack counts, harm or none: a blow, a shaft or a spell that hits, misses, is dodged, is blocked or is resisted, from
a foe, a watchman, a boss or another player. Nothing is taken, the tool does not wear, the node stays and the act can be
started again. Poison, bleeding, a spell's later rounds, traps and falls are no attack and end nothing. The code that
lands each attack tells it (`src/combat/enemyAttackNotice.js`). The relay tells a player of another player's blow only
when it lands or is evaded, so a plain miss in the open zone or a duel ends no act.

The tools are equipment: each has a slot, and its affixes help the harvest from there (`Gathering-Tools.md`).

Each station has its own act too: heat at the anvil, plane at the workbench, stitch at the loom, chisel at the mason's
bench, grind each gem at the jeweller's wheel, the pan at a fire.

**The Professions page.** The pause window's Stats tab holds it (`src/ui/professions/professionsPage.js`). Every
profession is a tile with its picture and its rank out of 100, the five that gather apart from the seven crafts. One
click shows a profession under the tiles: its bar and experience, whether the character specializes in it, how it
works, what raises it, what each rank unlocks, and its perks. That part scrolls by itself, and the tiles stand. A second
click on a craft opens its window, and so does the page's **Open** button, for a key, a pad or a finger. The second
click counts for 500 ms (`src/ui/clickPairs.js`). Where the screen is too short for both, the page of the profession is
brought up once a second click can no longer come.

**A craft's window.** Each craft is worked in a window of its own (`src/ui/professions/craftWindow.js`), with its rank
and bar at the top. A craft with more than one station has a tab for each: Smithing's are Forge, Anvil and Temper. The
station the player stands at opens first, and a station that is away says where one stands. It opens over the
Professions or Stores page, or straight over the game when a station is pressed (`craftOverlay.js`). The Professions
key opens it where exactly one craft is worked, else the Professions page (`profPages.js` `professionsKeyAt`). Escape
sets down the work under way first, then closes the window.

**A press at the Enchanting Station.** The station lists each piece of the pack that comes apart, and under them each
that a Reforge with Essence takes. A pack of hundreds makes a long page, so a press changes only its own part and the
rank over it (`profPages.js` `drawEnchantingStation`). The cards to take apart draw those near what is on screen. The
Reforge draws the rows that say another thing, and every other row stays as it is (`src/ui/keptRows.js` `updateRows`).
The page is drawn again whole only when another stands in its place, or the station is behind the player.

**Refining.** Ingots, Charcoal, planks, leathers, cloth, Cut Stone, Mortar and transmuted metals are cards as a
station's gear is: a picture, a name, whether it can be made now, and the first-time bonus where the work has one
(`profPages.js` `drawRefinery`). The mason's works alone have one. The loom and the workbench keep theirs under
**Refining**, the first of their lists. The box of the good picked shows what it can be made from, what the count takes
and gives, and its experience. At its foot stand a number box (`src/ui/numberBox.js`) and **Refine**
(`refineBox.js`). The number box also says how many at Craft x N and in the Stores.

**From a good to the page that makes it.** A double click on a good that a craft takes turns the window to the page
where a station makes it (`goodsMade.js` `makersOf`, `profPages.js` `showGood`). The good is picked there, with the source
that goes furthest, and the count is what the craft is short of. A good it is short of has a **Make** button too, for a
key, a pad or a finger. The goods of that page turn the window in the same way. **Back to** and Escape lead back a page
at a time, and a tab chosen by hand ends the way back. A good is plain where no work makes it, where the player cannot do
that work, and while a small game runs.

**Craft x N.** Each craft is its own request. The first one plans the refining of the whole run (`profBook.js` `craft`,
`run`), so a good the run wants is one work and one station fee. The run is as long as the goods and the purse allow, with
the refining's fees counted where the realm's home takes them (`profPages.js` `craftsHeld`, `refiningFee`). The home takes
30 acts a minute from a character, station fees among them. A fee it has no room for is asked again for up to 65 seconds,
and the page says that the work waits (`stationFeeHost.js`).

**Motherlodes.** Three tier-6 veins rise each UTC day on the world's mountains and deserts, one in each third of the
day and each in its own region. Every region that holds such land is as likely as another, so most rise in the Bay's
many regions. The game server's judge picks them off the map (`game-server/src/landJudge.js`). Each is of the tier-6
ore its region is a main source of, else one of the three by the day's roll. Each stands two hours or until 20
characters have struck it; each striker gets ore and 10 Marks, once an account a day. Warnings come 10 minutes ahead.

**Where materials go.** A harvest lands in the Materials Bag, else the pack, as an ordinary item. A skinned body's meat
goes to the Stores, for a client that asks it so (`butcheryStores`, `server-account/src/professions.js` `harvestNode`).
The service counts what it handed out, and only counted units can go into the **Stores**, a per-character inventory the
account service keeps (5,000 of a material at most). A craft's window has Put everything in and Your Stores over each
station's page. A station draws from the Stores, the bag and the pack. A unit the service never counted is **loose**.

**Origins.** A station takes a material of any origin: gathered, bought with silver, bought with gold or loose
(`src/net/bagLaw.js` `STATION_ORIGINS`). It spends the most walled first, so gathered and silver-bought units stay for
writs and seats. What it makes takes the most walled origin it used: a smelt's ingot of gold-bought ore is gold's, and a
piece crafted or tempered with loose or gold-bought goods is walled to gold. A writ, a seat writ, a gift to a town, the
guild Stores and a Drakes listing take only counted own and silver-bought units (`WRIT_ORIGINS`), never walled goods.

**Two pearls.** A net hauled at sea may bring a **Black Pearl** (`src/net/professionLaw.js` `PEARL`, key `gem:pearl`).
It is Fishing's own item, with its own card under Gems in the Stores. Its picture is `public/art/black-pearl.png`, DFU's
Pearl recoloured black, on archive 679 (`src/systems/professions/blackPearlArt.js`). It is the doctrine's one game-data
raster, shipped by the owner's choice and listed in `test/tooling/doctrine.test.js`. It also comes back from a
Revenant's errand to Sumurset or Black Marsh (`revenantErrands.js` `ERRAND_PLACES`). No counter, spoil, shelf or loot
pile gives one, and players sell it to each other. A Master's work and a fort ask for it, and no accessory is set with
it any more. DFU's **Pearl** is another item: the Apothecaries' counter sells it with the other reagents
(`reagent:pearl`, 30 Marks), it has its own card under Essences, and Cure Poison takes it. The two never stack, and
neither stands in for the other.

**Stations.** A station is a shop counter (paid in gold), a station placed in the player's home or guild hall (free),
or a caravan's station for its visitor:

| Station | Shop | Work |
|---|---|---|
| Forge, anvil | Weaponsmith, Armorer | smelt, burn charcoal, smith, temper |
| Jeweller's bench | Pawn Shop, Gem Store | accessories, combining gems |
| Workbench | Furniture Store | saw planks, staves, bows, arrows, furniture |
| Loom | Clothing Store | cure, sew, weave, spin, leather, Brigandine, garments, temper |
| Mason's bench | General Store | cut, mortar, stone decor |
| Alchemy | Alchemist, Mages Guild hall | mix, transmute |
| Enchanting | Mages Guild hall | disenchant, reforge |
| Fire | any hearth or campfire | dishes |

**A shop station's fee through the home.** While a home holds a realm character, the page asks the home for the fee
before the work (`stationFee`, `src/scenes/stationFeeHost.js`). The home takes it from the coin first, then from the
pack's letters of credit. It answers a voucher signed for that one work (`src/net/stationLaw.js`). The work carries
the voucher, and the account service spends it in the work's own batch (`server-account/src/stationVouchers.js`). So
one fee makes one work, and an ask again by its id pays nothing more. The service checks the voucher on the craft,
mix, disenchant, temper, reforge, smelt and Master's work. Under claims `on` the home refuses a fee asked from a
dungeon, or from a street at any station but the joinery's workbench (`server/src/homeStationSeat.js`).

**A disenchant's fee comes first.** A realm character's disenchant takes its pieces out of the record while the home
has lent its lease, and the home answers no act until it has the lease back. So the page pays the fee before that
hold (`payDisenchantFee`, `src/net/profBook.js`). It is one payment, a fee for each piece (`stationFee`'s `n`), and
only a voucher of that whole sum pays for the disenchant. A press after a lost answer pays nothing again.

**Many pieces at once.** The Enchanting Station lists the pack's crafted pieces as cards: picture, stats, affixes, and
the Essence and experience each gives (`src/ui/professions/disenchant/`). Pieces under one Essence stand last, greyed
with the reason. Worn, locked, bound and market-held pieces are left out, and so is loot. The player chooses any number
of cards, and "Choose all shown" takes what the search leaves but Legendary pieces and pieces with a gem set in them
(`sweepSpares`, as the pack's salvage sweeps do). Two presses start the run, the second no sooner than a double click.

**One request.** The chosen pieces go to the service together, at most `DISENCHANT_MOST` in a request
(`src/net/stationLaw.js`). All of them are taken apart in one batch or none is, and they give what they would give one
at a time (`disenchant`, `server-account/src/disenchant.js`). Where some cannot go, the service refuses the request and
names each of them with its reason (`refused`). The page then gets the fee back and asks again with the rest
(`src/scenes/disenchantHost.js`), and names at the end what stayed. A refusal of the press itself leaves every piece
chosen. A larger pack goes in several requests (`disenchantRun.js`). A page that names one `provenance` is answered as
for that piece alone.

**A disenchant with full Stores.** A disenchant never waits for room. The Stores keep the Arcane Essence that fits
under the 5,000, every origin counted, and the rest is lost (`lotBatch`, `server-account/src/disenchant.js`; the
row's `kept`). The Enchanting XP comes whole. Disenchanting is Enchanting's only XP, and Essence is spent only from
Enchanting 50, so a refusal would stop an enchanter below 50 whose Stores hold Essence no market takes. The station
says before the press how much will be lost, and the answer says how much was. The Stores page says how much
Essence can be sold: everything but the loose units, which only stations take.

**A refused work's fee.** A work the service does not make answers its signed refusal. The page asks the fee back
with it (`stationRefund`), and the home gives it back once. A voucher a refused work held pays for no later work. A
free station's work names its room, and the service makes it free only where its records hold that room
(`11-Multiplayer/Server-Character.md`). A held character's work with neither word comes from an older page: the
service answers `reload`, and nothing is made or paid. Offline, or against a service from before vouchers (its state
has no `stations`), the page pays the fee itself on the work's answer.

**What a work puts in the pack is the service's.** A mix, a withdrawal, a carried harvest, a temper and a reforge
answer a word the service signs over what it made (`mw`, `server-account/src/madeWords.js`); a crafted piece's
record is its word. The page sends the word to the home with the goods (`src/systems/madeWords.js`), and the home
takes in only what it names, once (`11-Multiplayer/Server-Character.md`). A work asked again answers the same word.

**Crafting.** The station lists patterns (Longsword, Cuirass, Ring...). The player picks the material from what is held,
then up to three gems, each of which gives the piece an affix (`Gem-Crafting.md`). If an input is missing, the station
plans the refining chain from what is held and runs those works first (`chainPlan`), never down a tier. A craft rolls a
quality (Crude, Standard, Fine, Superior, Masterwork) by the margin of rank over recipe (`qualityMargin`); an Orc's
smithing adds 5 to that margin. A clean act, a matching rank-50 choice, and Warforged, Heartwood or Hardened Leather
each add a step. Quality changes a piece's condition, weight and worth, and a Masterwork's weakest affix comes one
strength higher. Its affixes make a piece Magic or Rare. A crafted piece carries a provenance id the service signed.

**The finished pieces.** When a craft, a work or a mix comes out, a window in the middle of the screen shows what was
made (`src/ui/professions/madeBox.js`). Its cards are the pack's own item cards, three across and then down, or one
column on a phone. Goods that stack share a card with their number, and so do servings of one dish
(`src/ui/professions/madeItems.js`). A Ram Kit goes to the Stores, so its card is a picture and a name. Under the cards
stands the station's word. A press for several crafts says the experience of all of them, and where it stopped, how many
were made and why. No window opens once the player has left the page.

**Closing it.** The pieces are the player's before the window opens, so closing it loses nothing. Escape, Close or a
press beside it closes it, but none does in its first 0.4 seconds, so the last strike of a station's act cannot. Its
other button presses the page's own button again. A Master's work, one a day, has none.

**The anvil's weapons.** The anvil makes every DFU melee weapon but the Staff (a carpenter's), and Roleplay &
Realism: Items' Light Flail and Archer's Axe, in every metal (`src/net/recipeLaw.js` `WEAPON_PRODUCTS`). The Light
Flail takes the Flail's 3 ingots, Copper and Cured Leather. The Archer's Axe takes 2 ingots, Copper and an Oak Plank.
The anvil lists the two only while the mod's `newWeapons` class is registered (`src/ui/professions/profPages.js`
`classStands`), and online play always registers it (`src/systems/online/onlineLane.js`).

**Mail and Brigandine.** Both are made in the ten metals from Iron to Daedric, at the metal's rank as plate is, and
take gems as every armour does (`src/net/recipeLaw.js` `MAIL`, `BRIGANDINE`). Neither is made Warforged. A mail piece
is Smithing's and takes about three quarters of the plate piece's ingots, 18 for the seven. A Brigandine piece is
Outfitting's and takes half of the plate's ingots and as much leather, 10 and 10 for the seven. Either takes Brass for
its rivets and buckles: two for a Hauberk or a Jerkin and one for every other piece. The Armoursmith's step counts for
mail and the Leatherworker's for Brigandine. The old chain, made in Steel alone, is no longer made. A piece
of it keeps its name, its numbers and its temper.

**The leather of a metal.** Brigandine of a better metal needs a better leather: Cured for Iron to Silver, Hardened for
Elven to Mithril, Reinforced for Adamantium to Orcish and Dragonscale for Daedric. The loom sews two Hardened Leather
and a Spider Silk as one Reinforced, and three Reinforced and a Dragonling Scale as three Dragonscale
(`src/net/professionLaw.js` `LEATHER_RECIPES`). Neither work asks a rank or gives experience. Hardened Leather's quality
step is for leather armour alone.

**Their switch.** `chainArmour` on the staff page's Settings (`src/net/jewelParts.js`). While it is off, the service
makes no mail, no Brigandine and neither leather (`prof-chain-closed`), and the stations do not list them. Pieces already
made keep their temper, repair and disenchant.

**Brass and Zinc.** The forge makes a Brass from a Copper and a Zinc, at any rank (`SMELT_RECIPES`). Socket tries, Socket
Kits, mail and Brigandine use it, and an Alchemist can mix it. Zinc is the game's own metal (`src/net/professionLaw.js`
`ZINC`), since Daggerfall has none. Only Brass takes it (the owner). Its veins stand in the Mountain Woods, the Haunted Woodlands
and the Rainforest at tier 1, coloured rose (`src/scenes/mineHost.js` `ORE_WASH`). Vein tables that staff saved before
there was Zinc are read with it added there (`src/net/commonNodes.js` `withZinc`). Tin is the metal of daggers and short
blades.

**The goods' pictures.** Each ingot, stone, hide, leather and cloth has a picture of its own in a list, and so do Mortar,
Charcoal, Zinc, Lodestone, Lead, Copper, Brass and Platinum (`src/systems/professions/goodsArt.js`). They are free
photographs and old plates from Wikimedia Commons, edited to match Daggerfall's. `goodsPictures.json` beside it names each
source, author, licence and edit, and the About screen credits them. An ore is Lodestone's lump in its metal's dye. The
other metals keep Daggerfall's pictures, which no other good shares.

**Temper and reforge.** Tempering raises a piece of Rare or below one quality step, up to Superior, for half its
recipe's materials. It leaves the affixes alone. Reforging (Enchanting 50) replaces one affix of a Magic or Rare piece
for 2 or 5 Arcane Essence, doubled for each earlier reforge of that piece. An affix a gem gave is replaced by another of
the same gem's list, at the same strength.

**A Master's work.** A Master may choose the affixes of one piece a UTC day, of a material that holds three gems. It
takes three Perfect gems. The crafter chooses one affix of each gem's list (at most one spell affix, and no
enchantment), and no gem rolls chaos. In all else it is the Rare Masterwork any craft with gems makes. The service rolls
each value inside the Rare band and raises the weakest affix one strength. A weapon may have a technique. It takes a
reroll and a hone as any Rare does.

It spends the recipe's goods, the gems, 2 Heartwood, 3 Black Pearls and 1,000 Arcane Essence (`src/net/masterLaw.js`).
They are spent as the goods are, of any origin: gathered, bought with silver or gold, traded or looted, loose first, then
gold's, then bought, own last.

A Master's work is never walled: it sells on the market for gold or silver, whatever its goods and catalysts were
(`server-account/src/masterWork.js`). A craft's piece is walled as before: loose or gold-bought goods wall it to gold.

An older Master's work is a Legendary with no Legendary power. Its record signs three lines in the Legendary band, and the
piece keeps them. It takes no reroll and no hone, and the item maker keeps its name. Both kinds take an imprint gem
(`Imprint-Gems.md`).

**Marks.** Only the account service holds Marks, and it mints them only for acts a server witnessed: Court writs,
crafting writs, gate, raid, serpent, Elite Breach and fallen-star receipts (together at most 150 a day), Siege
Honours, guild deeds, Motherlodes. Two small faucets are capped by the day instead of witnessed: a find while gathering
and a find in loot. A Bank of the Empire counter buys Marks at 8 gold each, 300 a day; gold never buys Marks. For a
realm character the service pays the gold into the record's Empire account in the same write as the burn
(`server-account/src/marks.js` `exchangeMarks`), so a sale whose answer was lost is paid once.

**The Notice Board.** Every rumour board in a town is one board for that town. It holds up to 30 player notes and 20
server notices. An account may have three notes pinned (1, 3 or 7 days); three reports from established accounts hide
a note until a moderator decides. A note a moderator removes is kept 30 days for staff to read. The game names a
town's board to the service once a page, by its name and map pixel, so the staff page can find it (`Staff-Page.md`,
The Settlements tab). The board also opens the Work tab and the Market.

**Writs.** Court writs ask a region's materials from the Stores and pay Marks (units x value x 1.2), XP and Renown,
three an account a day. A region's writs ask what its land holds, as the game server's judge reads it off the map
(`server-account/src/judgedLand.js`). A writ asks a herb up to Rare. Crafting writs ask potions, dishes, Repair Kits or
accessories the character made, from the guild that would want them, three an account a day. The Temple of Dibella asks
for the accessories, and takes none that was enchanted, given a gem or made with one. A potion writ asks for one effect,
and any potion with it that the character mixed counts (Potion-Mixing.md). A potion's writ raises Alchemy, a dish's
Provisioning, a kit's Smithing and an accessory's Jewelcrafting.

**Guild writs and commissions** move Marks a guild or player already holds, standing seven days. A commission may name a
gem for each place of its piece, and a better grade of that gem answers it.

**The Market.** A listing is a Stores material or a crafted piece, in Marks (or a realm character's gold, walled off
from anything that earns Marks), for 72 hours on every board. A buyer in the listing's region takes it at once;
elsewhere the courier's fee is paid by the road between region hubs. Buy orders stand seven days. A sale pays 5% tax.
Masterworks may go to a 24-hour auction (5% least raise; a bid in the last two minutes adds two). Every province past
the Bay has a market hub: its capital, else its largest city (`src/systems/region/marketHubs.js`). The service
witnesses a province's hub only from a page on today's land (`src/net/landWitnessLaw.js`).

**The Market's filters.** Every view of pieces takes a family, and the service puts each filter in its query, so a page
holds only matches. The Jewellery family adds two in Crafted and Auctions: the accessory, and its metal. Loose graded
gems in Goods take a kind and a grade, and the Stores' plain gems in Materials take a kind, both beside the gem icon
(`src/net/marketJewelLaw.js`). A list there picks the kind of gem: ordinary, Unknown by its type, special by its effect
or rarity, or imprint by its power (`src/ui/marketGemFilters.js`). A read carries the pick itself, not the recipes it stands for, since a list of every
ring would pass the service's 4 KiB body.

**Seeing nodes.** Nodes near the player show on the compass in their profession's colour. In the world they glint, show
an outline, or both, by the Resource highlights setting. On the Overworld each profession's nearest 4 nodes (veins and
boulders, trees, herb patches) show as marks of their own, named as their menu names them ("Silver Vein", "Oak Tree",
"Bittergreen Petals"). Every other node
shows in its profession's count over its pixel, and Fishing's schools show only there
(`src/scenes/gatherHost.js` `overworldGroups`).

**Gem nodes wear violet.** A gem vein and an Amber Tree have one colour of their own (`src/ui/nodeMarks.js` `GEM_MARK`):
on the compass, in the light round them, and on the Overworld, where they show a cut gem and not Mining's pick or
Logging's pine (`src/ui/travel/travelViewHud.js` `gatherGlyph`). There they are among Mining's and Logging's nearest 4
and in their counts, so the view shows as few of them as the ground holds.

**A patch's picture** is its herb's world picture, as its item names it (`src/scenes/herbHost.js`). Daggerfall's plants
and Resin draw their item flats, and a food Foraging's. A new herb draws its found picture, the one its item shows in
the bag (`src/systems/professions/alchemyArt.js`), cropped to the plant so the patch stands on the ground. A herb on a
tree draws none: the forest's tree is its node, outlined as Logging's are.

## Rules

- **Online only; DFU's makers kept** (Mac). The spellmaker and item maker stay Daggerfall's. Online every potion maker
  is the Potion Maker (`06-Systems/Potion-Mixing.md`), and offline it is Daggerfall's. Offline play earns nothing toward
  a profession. Where acts go through a home, the item maker's enchant and the potion
  maker's classic mix are realm acts, run by the judge as the windows run them (`11-Multiplayer/Server-Character.md`,
  Crafts).
- **Daggerfall's items first** (Mac). A material or product is DFU's own template wherever DFU has one; new templates
  only in the reserved range 600-699, registered by `src/systems/professions/profTemplates.js`. The tools are
  Foraging's; the Skinning Knife (603) is the one tool added. One material departs from DFU's template: Fishing's
  Black Pearl (679), kept apart from DFU's Pearl so a haul never stacks with the Pearl an Alchemist sells, and drawn with
  its own picture.
- **The Stores are the server's.** Only the service's own harvests, crafts, purchases, writ returns, counters and
  spoils enter them; a pack item the service never counted never does (`src/net/bagLaw.js`).
- **The nodes are the clock's; yields are the service's** (`src/net/nodeLaw.js` `NODE_SALT`).
- **The hands do the work** (Mac): every harvest and craft is an act the player plays.
- **Crafting does not retire loot** (Mac): a craft reaches Rare, a Master's work too, with three affixes where found
  gear may have more. Aetheric, Artifact and Sigil pieces are never craftable (`src/net/masterLaw.js`).
- **Marks, not gold** (Mac): everything priced between players is in Marks, and gold never buys Marks
  (`src/net/marksLaw.js` `MARKS_BANK`).
- **No day's cap on life skills** (Mac). Two bounds stand against a modified client: four unconfirmed dungeon veins an
  account a day (`DEEP_UNCONFIRMED_PER_DAY`) and Hunting's rare hides (`HIGH_HIDES_PER_DAY`).
- **A perk is tried before it is kept** (the owner): the day's free trial and the seven-day lock (`RESPEC`,
  `SPEC_TRIAL_S`).
- **Three crafts past rank 50, each one chosen** (the owner): a craft passes rank 50 only once its player specializes
  in it, and three crafts at most of seven (`CRAFTS_ABOVE_JOURNEYMAN`).
- **Resource highlights are the player's choice** (the owner): Glint, Outline or Both (`src/systems/features.js`
  `resource-highlights`).
- The switch is `PROFESSIONS_OPEN` in `server-account/wrangler.toml` (`off`, `dev`, `on`); it is `on`.
- `GATHER_SPAWNS` in the same file (`off`, `measure`, `on`) is `off`, and the staff page's Settings tab changes it on
  a box (`server-account/src/restartSettings.js`). Under `on` the service refuses every node of the day's, so a
  character with no home gathers nothing on the land.
- A box goes to `on` through `measure`. Under `measure` each node of the day's logs `spawns: <player> took a day's
  <kind>`, and under `on` it logs `spawns: <player> refused a day's <kind>`. Under any mode a refused voucher logs
  `spawns: <player> voucher refused (<cause>) for a <kind> at <x>,<y>`, the cause `none`, `unsigned`, `another roll`
  or `stale`. When the testers' harvests log none of these lines, the box goes to `on`.

## Daggerfall Unity

DFU has no crafting skill, no gathering and no player market. Its three makers (`DaggerfallPotionMakerWindow`,
`DaggerfallSpellMakerWindow`, `DaggerfallItemMakerWindow`) are kept as they are, and Alchemy and Enchanting are layers
beside them online. The professions are this game's own: online play needed a skill path the service can witness.

The Foraging mod's Basket searches the land for food. Online the Basket carries every herb picked, and the foods grow
at Herbalism's nodes. This is a departure.

DFU keeps a plant of both groups as two items and names them "(northern)" and "(southern)" (`ItemHelper.cs`, its
`differentiatePlantIngredients` switch). Here they are one ingredient with the plain name. This is a departure.

DFU's `PlayerEntity.DeductGoldAmount` spends the purse alone when it covers the sum, else the letters of credit first. A station's
fee through the home takes coin first, then letters (`feeSplit`), so a letter is broken only when the coin falls short.
This is a departure.

## Code and tests

- `src/net/professionLaw.js` - tracks, ranks, tiers, specialisations, materials, works, Court writs
- `src/net/recipeLaw.js` - every recipe, quality, craft XP, first makes, station acts
- `src/net/alchemyRanks.js` - Alchemy's rank table and what a discovery pays
- `src/net/mixLaw.js`, `src/net/mixTables.js` - potion mixing (`Potion-Mixing.md`)
- `src/net/herbLands.js`, `src/net/commonNodes.js`, `src/net/commonDraws.js` - where each herb grows, the climates'
  lists and the draws
- `src/net/nodeLaw.js`, `src/net/regionalNodes.js`, `src/net/provinceNodes.js` - nodes, yields, and the witnesses' law for halls and towns
  other systems share, the regions' rare materials, province richness
- `src/net/chainLaw.js`, `src/net/temperLaw.js`, `src/net/masterLaw.js` - the chain, temper and reforge, a Master's work
- `src/net/gemCraftLaw.js` and the crafting screen's modules - crafting with gems (`Gem-Crafting.md`)
- `src/net/marksLaw.js`, `src/net/boardLaw.js`, `src/net/marketLaw.js` - Marks, the board, the market and auctions
- `src/net/marketJewelLaw.js`, `test/net/market_jewel.test.js`, `test/ui/market_jewel_filters.test.js` - the Market's
  jewellery, gem and Socket Kit filters
- `src/net/writLaw.js`, `src/net/craftWritLaw.js` - guild writs and commissions, crafting writs
- `src/net/motherlodeLaw.js`, `src/net/trophyLaw.js`, `src/net/bagLaw.js` - Motherlodes, trophies, carried counts
- `src/net/realm/landLaw.js`, `game-server/src/landJudge.js`, `server-account/src/judgedLand.js` - the land the judge
  reads for the writs and the day's Motherlodes
- `src/systems/herbAct.js`, `src/systems/mineAct.js`, `src/systems/chopAct.js`, `src/systems/traceAct.js`,
  `src/systems/fishAct.js` - the gathering acts
- `src/scenes/gatherHost.js`, `src/ui/professions/profPages.js`, `src/ui/professions/craftHall.js` - gathering in the
  world, the Stores and the station pages, what raises a track
- `src/combat/enemyAttackNotice.js`, `test/scenes/gatherattack.test.js` - an enemy's attack on the player told, and the
  act it ends
- `src/ui/professions/professionsPage.js`, `src/ui/professions/craftWindow.js`, `src/ui/professions/craftOverlay.js`,
  `src/ui/clickPairs.js`, `test/ui/professions/professionspage.test.js`, `test/ui/professions/craftwindow.test.js` -
  the Professions page, a craft's window over a page and over the game, the double click
- `src/ui/professions/goodsMade.js`, `test/ui/professions/goodsmade.test.js`, `test/ui/professions/crafttimes.test.js` -
  the station that makes a good and the chip that opens its page, a run of crafts
- `src/ui/professions/refineBox.js`, `src/ui/numberBox.js`, `test/ui/professions/refining.test.js`,
  `test/ui/numberbox.test.js` - the goods a station refines, and the box that says how many
- `src/ui/keptRows.js`, `test/ui/keptrows.test.js`, `test/ui/professions/enchantingrows.test.js` - a long list brought up
  to date a row at a time, and the Enchanting Station's page as its presses leave it
- `src/ui/professions/madeItems.js`, `src/ui/professions/madeShow.js`, `src/ui/professions/madeBox.js`,
  `src/ui/professions/stationPresses.js`, `test/ui/professions/madebox.test.js` - the window of finished pieces: what
  shares a card and its words, the cards, the window, the press made again
- `src/ui/nodeMarks.js`, `src/render/nodeGlint.js` - compass marks and the glint
- `src/net/realm/groundLaw.js`, `game-server/src/groundJudge.js`, `game-server/src/judgePlaces.js`,
  `server-account/src/pixelGround.js` - the ground the judge reads for a harvest, a pixel's and a dungeon's
- `src/net/realm/spawnLaw.js`, `server/src/homeSpawns.js`, `src/systems/spawnHome.js`,
  `server-account/src/harvestSpawns.js` - a character's own nodes: the home's rolls, the page's list, the voucher
- `src/net/regionalVersions.js`, `src/net/regionalBook.js`, `server-account/src/gatherTables.js` - the regional tables'
  versions: when each is in force, the page's copy, the service's store
- `server-account/src/professions.js`, `server-account/src/market.js`, `server-account/src/marks.js` - the service
- `server-account/src/craftSpecialize.js`, `src/ui/professions/craftSpecializePress.js` - specializing in a craft
- `test/net/fb1018f_craftlimit.test.js`, `test/server/prof_specialize_service.test.js`,
  `test/ui/professions/craftspecializepress.test.js` - the limit's law and words, the service, the press
- `src/net/stationLaw.js`, `server/src/stationActs.js`, `server-account/src/stationVouchers.js`,
  `src/scenes/stationFeeHost.js` - a station's fee, its voucher and its refund
- `server-account/src/disenchant.js`, `server-account/src/heldPieces.js`, `src/scenes/disenchantHost.js` - a disenchant
  of many pieces: the service's batch, which pieces a record may not give, and the page's side
- `server-account/src/madeWords.js`, `src/net/realm/madeGrant.js`, `server/src/homeMade.js`,
  `src/systems/madeWords.js`, `test/server/charhome_made.test.js`, `test/server/charhome_trophies.test.js` - the
  service's word on what a work made, a harvest's trophy among it
- `test/net/stationlaw.test.js`, `test/server/charhome_stations.test.js`, `test/server/pr7b_stations_service.test.js`,
  `test/scenes/stationfees.test.js` - the fee law, the home's fee, the service's voucher, the page
- `test/net/prof1_service.test.js` .. `test/net/prof12_service.test.js` - each profession's law and service
- `test/net/alchemy_split.test.js`, `test/net/alchemy_ranks.test.js` - Alchemy as its own craft, its curve, the
  migrations that split it from Provisioning
- `test/net/jewelcrafting_split.test.js` - Jewelcrafting as its own craft, and the migration that split it from Smithing
- `src/net/jewelParts.js`, `server-account/src/jewelParts.js` - the Jewelcrafting release's switches
  (`11-Multiplayer/Staff-Page.md`)
- `test/net/craft1_chain.test.js` .. `test/net/craft5_consumables.test.js` - the chain, patterns, the crafts, temper,
  consumables
- `test/net/masterart_law.test.js`, `test/net/perktrial.test.js`, `test/net/craftwrits_law.test.js`,
  `test/net/prof2b_motherlode.test.js`, `test/net/marks1.test.js`, `test/net/notice1.test.js`
- `test/scenes/nodemarks.test.js`, `test/scenes/nodeglint.test.js`, `test/ui/professions/crafthall.test.js`
- `test/scenes/herbnodes.test.js` - the foods' homes, the trees' herbs, the plaque's effects
- `test/net/smithrri.test.js`, `test/net/butcherstores.test.js`, `test/ui/professions/fb1029_benchstores.test.js` - the
  anvil's mod weapons, the meat to the Stores, the bench's Stores bar
- `test/server/harvest_judgedground.test.js`, `test/server/harvest_judgeddungeon.test.js`,
  `test/server/gameserver_dungeonground.test.js` - the judge's ground at a harvest, a pixel's and a dungeon's
- `test/net/spawnlaw.test.js`, `test/server/home_spawns.test.js`, `test/server/harvest_spawns.test.js` - the rolls'
  law, the home's rolls and vouchers, the service's check
- `test/net/regionalversions.test.js`, `test/net/regionalbook.test.js`, `test/server/gather_tables.test.js` - the saved
  tables and their versions, the page's book, the service's store and what draws by it

## Open

- Couturier (two-colour dyes) and Saddler (a wagon upgrade) wait for their systems and cannot be chosen.
- Frugal (a chance to keep each ingredient) waits for potion mixing and cannot be chosen.
- A fee paid for a work that never reaches the service, and is never asked again, stays paid.
