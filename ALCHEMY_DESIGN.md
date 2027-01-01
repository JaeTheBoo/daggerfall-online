# Alchemy: the design

Morrowind's alchemy, built into Daggerfall Online. This is the design for review, session 1 of about 24. Nothing here is
built yet. When a part is built, its rules move to a bible page that says how it works, and this file goes.

## In short

- **Alchemy is its own craft.** Everyone starts it at rank 0. Provisioning keeps Cooking and all of its XP.
- **Ranks rise at 2 x rank² XP to rank 78, then as in Old School RuneScape:** each rank about a tenth dearer than the
  last. Master takes about 2,300 potions, about 68 hours of play gathering your own ingredients.
- **Mixing is Morrowind's.** Two to four different ingredients in a Mortar and Pestle, anywhere. Every effect that two or
  more of them share goes into the potion. Skill, Intelligence, Luck and the apparatus set its strength.
- **179 ingredients.** Daggerfall's 78, 8 items the game already has that gain effects, 59 from Morrowind, 7
  province signatures from later Elder Scrolls lore, and 27 natives of other provinces from UESP's lore.
- **74 effects reach a potion**, 28 of them new to the game. Telekinesis is left out, as you decided.
- **Ingredients live where lore puts them.** Morrowind is the heartland. Every province has some found nowhere else.
- **Every foe carries its own part,** never a random one. People seldom carry a herb, and only one that grows where
  they fall.
- **A herb patch is one herb,** drawn with its own picture, and grows only in its homes: 103 herbs across Tamriel, Common to
  Fabled.
- **The station's 20-recipe brew retires** for the Potion Maker. Online every potion maker opens it; offline DFU's
  potion maker window stays as it is, and every potion already made keeps working.
- **Potions are bought, brewed or taken from casters.** Only spellcasters carry them, as strong as the foe is hard.
  Alchemists, general stores and four temples sell them, better in better shops and bigger towns.
- **Online only, for now.** The account service decides each mix, as it decides a brew today. Offline stays DFU's.

## Your decisions this follows

- Alchemy leaves Provisioning and becomes its own craft. No XP carries over. Provisioning stays as it is.
- The limit of crafts above Journeyman rises from two to three.
- Rank 50: a 15% chance of a double brew, or +15% potion quality. Rank 100: +25% quality, a 20% chance to keep each
  ingredient, or the Transmuter (it moves here from Provisioning). Quality is the potion's strength and duration.
- Mix anywhere with a Mortar and Pestle; a station lends a basic one.
- "The same twenty recipes, and no new ones" is lifted. A new template range is approved. Online only, for now.
- Offline stays DFU's: its potion maker, loot and shops as they are. Professions' rule, online only, stands.
- Every missing effect is built except Telekinesis. Vampirism stays on one ingredient, so no potion carries it.
- Ingredients of creatures the game lacks are left out. The rest live in lore homes across Tamriel.
- The 7 province signatures are in. The numbers and their departures stand. The keep-ingredient choice is Frugal.
  Grandmaster apparatus is found, never sold.
- The 5 Transmuters keep transmuting until they reach Alchemy 100 and choose again.
- Morrowind's ingredient names and effect lists may be typed into the game's own tables.
- An ingredient's hover card shows its effects as boxes: the first from Alchemy 0, the second from 50, the third from
  75, the fourth from 90. On the XP curve that spreads them over about 910 potions.
- Alchemy ranks cost 2 x rank² XP to rank 78, then follow Old School RuneScape's curve: each rank needs about a tenth
  more XP than the last. Master stays 100,000 XP. A new effect's first potion is worth half a rank, at most 100 XP.
- A character who brewed on the first curve keeps its Alchemy rank on this one, less what its discoveries gave past
  100 XP each.
- Fortify Attack raises damage, not the chance to hit.
- Fortify has no ceiling: Health, Magicka, Fatigue and Attack rise by a percentage, and an attribute's points lift its
  100 ceiling. Potions of one Fortify never stack.
- A potion's maker may name it as it is made. Left blank, it is named from its effects.
- Potions drop only from casters, such as wizards, necromancers and liches. Theirs are more common than a foe's
  today, and as strong as the foe is hard, never past Expert. Nothing else drops a potion.
- Alchemists sell potions, as good as the shop's quality and its town's size. General
  stores and the four temples' Buy Potions are graded the same way. A quest's own potion and the Lockpicking kit's
  stay.
- No foe drops a random herb. A foe carries a herb rarely, by where it falls and what it is. Every foe drops its own
  alchemy ingredient, at a chance set by how rare the ingredient is.
- Herbalism's patches are the herbs themselves, each drawn with its own picture. A herb grows only in the regions and
  climates its lore gives it, at its rarity.
- A dungeon pile's plants are the place's herbs, as a foe's are. A beast's hide stays Hunting's.

## Mixing

- **The tools.** A Mortar and Pestle is needed; a station lends an Apprentice one. An Alembic, a Retort and a Calcinator
  are each optional and make the potion better. The best of each kind in the pack is used.
- **The ingredients.** Two to four different ones. An effect two or more of them share goes in. With no shared effect
  the Mix button says so and nothing is spent.
- **Seeing effects.** An ingredient's hover card has a box for each effect it has. Alchemy 0 to 49 shows the first,
  50 to 74 the first two, 75 to 89 three, 90 to 100 all four; a box not yet shown reads "?". The rule is yours;
  Morrowind showed none below 15. Effects you cannot see still go into the potion.
- **Reading a potion.** A potion shows each effect as "?" until its reader's Alchemy reaches the rank where two of its
  own ingredients show that effect. A bottle bought or looted reads from the lowest such rank over all ingredients.
  A potion with an unread effect is an Unknown Potion unless its maker named it. Its picture stays its first effect's.
- **How many.** As many potions as the scarcest ingredient allows, each rolled on its own. Each potion spends one of
  each ingredient.
- **Success.** 25 + the factor, as a percent, at most 100. The factor is Alchemy + Intelligence/10 + Luck/10.
  Under Morrowind's rule, the factor alone, a rank-0 alchemist here would fail nine times in ten; the 25 is a
  departure. A failure spends the ingredients and gives no XP.
- **Too weak to count.** An effect whose magnitude or duration rounds to 0 drops out of the potion, as in Morrowind.
- **Harmful effects** land on the drinker. The Alembic weakens them. A potion with only harmful effects is still a
  potion; weapon poisons are not part of this.
- **The name.** The maker may name the potion as it is made, in a box in the Potion Maker, up to 31 characters: the
  spell maker's limit (`src/net/realm/actKinds.js` SPELL_NAME_MAX). Left blank, it is "Potion of" its first effect,
  or "Unknown Potion" to a reader who cannot read every effect.
  Every potion of the mix takes the name, a Brewer's second too. A name is set once and never changed. Morrowind
  names a potion the same way; DFU's potion maker does not.
- **The filter.** A name whose words the filter catches is refused at the Mix, before anything is spent, and the
  refusal names the word, as a guild's name does (`src/net/nameFilter.js` checkName). Online the account service
  checks it again and signs it into the made word, as it does a maker's mark (`src/net/recipeLaw.js` makerMark).
  Wherever a potion is shown its name's words are starred as any player-named item's are (`src/systems/item/itemInfo.js`
  shownItemName), so a word the list learns later is hidden on potions already made.
- **A name never hides what a potion does.** The hover card shows the name, then every effect with its magnitude and
  duration, harmful ones in red. A named potion adds "Named by its maker". Bought and caster potions keep their
  effect names.
- **Stacks and value.** Potions stack only when their names and effects match. The name never changes the value.
- **The picture** is DFU's own potion picture for its first effect.
- **Mixing anywhere draws as a station does:** the Stores, the Materials Bag and the pack, under today's origin law. A
  potion of loose or gold-bought goods is walled to gold.

## The numbers

Morrowind's formulas (OpenMW's `alchemy.cpp`), with departures for Daggerfall's scale, each named below.

```
factor    = Alchemy rank + Intelligence / 10 + Luck / 10
strength  = factor x Mortar quality x 0.5 x (1 + quality perks)
magnitude = strength / 1.5 / cost  + the Retort and Calcinator   (harmful: divided by the Alembic and Calcinator)
duration  = strength / 0.5 / the lower cost  + the same, then x 2 seconds
instant   = magnitude x 20, landing at once
value     = factor x Mortar quality, in gold
```

The departures:

- **Instant effects land at once, x20.** DFU's restores heal in one go and its health pools are larger than
  Morrowind's. A Journeyman's Restore Health sits near DFU's Healing at level 10; a Master's between Healing and Heal
  True at level 30.
- **Durations x2.** DFU's magic counts in rounds of 5 seconds, and its potions last about a minute at level 10.
- **Success has a floor of 25.** See above.
- **Fortify has no ceiling and never stacks.** Health, Magicka, Fatigue and Attack rise by a percentage; an attribute
  gains points past 100. See "Fortify scales with the character" below.
- **Fortify Attack raises damage, not the chance to hit.** A percentage of each blow, so it scales with the weapon.
- **A Daggerfall Online cost never shortens a potion.** It sets the strength; the duration takes the lower of Morrowind's cost
  and Daggerfall Online's.
- **Daggerfall Online costs** where Morrowind's cost breaks DFU's balance or the effect is a percentage: Restore Fatigue 4 (not 1),
  Restore Magicka 10 (not 5), Fortify Health, Magicka and Attack 4 (not 1), Fortify Fatigue 1.75 (not 0.5), Fortify
  Maximum Magicka 1.75 (not 4), Fortify of an attribute 3 (not 1), and Invisibility 5 (not 20).

The tools follow Morrowind exactly. The Retort adds its quality to helpful effects, the Calcinator adds to both, and
with both a helpful effect gains 2 x Retort + Calcinator. The Alembic divides harmful effects by 1 + its quality; with
the Calcinator, by 2 x Alembic + 3 x Calcinator. A Calcinator alone makes harmful effects stronger, as in Morrowind.

What a potion does at three alchemists:

- **Novice:** rank 10, INT 50, LUC 50, Apprentice Mortar only. Factor 20, success 45%.
- **Journeyman:** rank 50, INT 60, LUC 50, all four Journeyman. Factor 61, success 86%.
- **Master:** rank 100, INT 80, LUC 60, all four Grandmaster, both quality perks (+40%). Factor 114, success 100%.

Fortify figures have no ceiling. The other figures are before the ceilings in the effects table.

| Effect | Novice | Journeyman | Master |
|---|---|---|---|
| Restore Health | 13 | 141 | 409 |
| Restore Magicka | 7 | 101 | 250 |
| Restore Fatigue | 17 | 162 | 489 |
| Fortify Health | +1% for 20 s | +8% for 128 s | +24% for 488 s |
| Fortify Strength | +1 for 20 s | +10 for 128 s | +31 for 488 s |
| Fortify Attack | +1% for 20 s | +8% for 128 s | +24% for 488 s |
| Resist Fire | 2 for 10 s | 13 for 67 s | 44 for 248 s |
| Fire Shield | 1 for 7 s | 10 for 47 s | 31 for 169 s |
| Reflect | 0 for 2 s | 5 for 18 s | 12 for 57 s |
| Levitate | 7 s | 44 s | 165 s |
| Water Breathing | 7 s | 44 s | 165 s |
| Invisibility | 4 s | 28 s | 101 s |
| Night Eye | 100 s | 614 s | 2399 s |
| Swift Swim | 2 for 10 s | 13 for 67 s | 44 for 248 s |
| Poison | 0 for 2 s | 0 for 3 s | 1 for 7 s |
| Damage Health | 8 | 10 | 27 |
| Drain Strength | 3 for 20 s | 4 for 24 s | 11 for 64 s |
| Paralyze | 1 s | 1 s | 2 s |

For comparison, DFU's Healing heals 5 + 9 a level (95 at level 10, 275 at 30) and Heal True 5 + 19 a level (575 at
30). Ceilings, in the effects table below, keep the other effects inside what DFU's combat can carry.

## Fortify scales with the character

Fortify has no ceiling. What a Master brews is the most it gives, and it grows with the character who drinks it.

- **Fortify Health, Magicka and Fatigue** raise the maximum and the current amount by magnitude percent of the maximum.
  On expiry the current falls back, never below 1.
- **Fortify Attack** adds magnitude percent to each blow that lands: weapons, fists and arrows, never spells.
- **Fortify Maximum Magicka** adds magnitude percent of Intelligence to the maximum.
- **Fortify of an attribute** adds magnitude points and lifts that attribute's 100 ceiling by as many. The firmament's
  stars lift it the same way (`src/systems/firmamentPowers.js`). Every attribute already runs past 100 under them,
  Speed and Willpower included, so the lift needs no new reader.

| Effect | Scales with | Daggerfall Online cost | Novice | Journeyman | Master | Master, INT and Luck 100 |
|---|---|---|---|---|---|---|
| Fortify of an attribute | points, lifting the 100 ceiling by as many | 3 | +1 for 20 s | +10 for 128 s | +31 for 488 s | +33 for 513 s |
| Fortify Health | % of max Health | 4 | +1% for 20 s | +8% for 128 s | +24% for 488 s | +25% for 513 s |
| Fortify Fatigue | % of max Fatigue | 1.75 | +2% for 40 s | +15% for 250 s | +50% for 967 s | +52% for 1017 s |
| Fortify Magicka | % of max Magicka | 4 | +1% for 20 s | +8% for 128 s | +24% for 488 s | +25% for 513 s |
| Fortify Maximum Magicka | % of Intelligence, added to max Magicka | 1.75 | +2% for 11 s | +15% for 76 s | +50% for 283 s | +52% for 297 s |
| Fortify Attack | % of blow damage | 4 | +1% for 20 s | +8% for 128 s | +24% for 488 s | +25% for 513 s |

**How long.** A Daggerfall Online cost never shortens a potion, so a Master's Fortify lasts about 8 minutes and a Journeyman's
about 2. On the live server a dungeon visit with a fight lasts 1.4 to 3.6 minutes from the first blow at the
median, and 5 to 10 at the 75th percentile. Nine overworld fights in ten end within 10 minutes.

**Why, from the live logs.** The live game server's balance lines, 5 to 18 December: 24,897 room visits with a
fight and 1,150 characters, each at its latest level.

| Levels | Characters | Median max Health | Biggest hit in a visit, median (90th percentile) | Share of max Health | At 100: STR, END, SPD, INT | Master Fortify Health (+24%) |
|---|---|---|---|---|---|---|
| 1 to 9 | 799 | 55 | 17 (67) | 19% | 2%, 2%, 1%, 2% | +13 |
| 10 to 19 | 172 | 348 | 30 (165) | 9% | 24%, 16%, 17%, 21% | +84 |
| 20 to 29 | 108 | 664 | 51 (429) | 9% | 43%, 29%, 34%, 45% | +159 |
| 30 to 39 | 66 | 968 | 135 (832) | 16% | 74%, 68%, 55%, 58% | +232 |
| 40 and up | 5 | 1,388 | 260 (499) | 21% | 100%, 100%, 100%, 100% | +333 |

- **Health grows 25 times** from the first levels to 40 and up. A flat Fortify Health was too much for a new character
  and almost nothing late. A share fits both: the Master potion gives +13 at levels 1 to 9 and +333 at 40 and up.
- **A visit's biggest hit is 9 to 21% of max Health** at the median, at every level. A Master's +24% covers one.
- **Most characters at levels 30 to 39 hold Strength, Endurance, Speed and Intelligence at 100.** A Fortify held at 100
  does nothing there, and Master alchemists will mostly be such characters.
- **Fortify Attack scales with the blow.** Before criticals a landed melee blow is 15 at levels 1 to 9 and 56 at 30 to
  39. A Master's +24% is the same share of both.
- **Magicka pools are not in the logs.** Fortify Magicka follows Health's share. Levels 40 and up are 5 characters.

**No stacking.** One potion of each Fortify is in force at a time, and each attribute counts apart.

- A stronger or equal potion replaces the one in force and runs its full duration. A weaker one is refused and stays
  in the pack.
- A potion's entry is found by its effect alone, never by its settings. Today `src/systems/effects.js` finds a Fortify
  of an attribute by its settings too, so two strengths add up.
- A potion and a spell of the same Fortify do not add up either: the stronger counts. Spells among themselves keep
  DFU's rule.
- Only a potion lifts the ceiling, by its own magnitude. The firmament's lift still adds to it, as it does today.

**Brewing on a potion.** Fortify Intelligence and Luck raise the factor by a tenth of each. A Master's +33 to both makes
the next potion +34, and it stops there. With no stacking there is no Morrowind-style climb.

## The apparatus

Morrowind's four kinds at its four tiers. Morrowind's fifth tier, SecretMaster, is left out.

| Tier | Quality | Mortar and Pestle | Alembic | Retort | Calcinator |
|---|---|---|---|---|---|
| Apprentice | 0.5 | 100 gold, 5 kg | 50 gold, 10 kg | 20 gold, 8 kg | 10 gold, 25 kg |
| Journeyman | 1 | 400 gold, 4 kg | 200 gold, 7 kg | 80 gold, 6 kg | 40 gold, 18 kg |
| Master | 1.2 | 2400 gold, 3 kg | 1200 gold, 5 kg | 480 gold, 4 kg | 240 gold, 13 kg |
| Grandmaster | 1.5 | 4000 gold, 2 kg | 4000 gold, 3 kg | 1600 gold, 3 kg | 4000 gold, 8 kg |

- **Apprentice:** every Alchemist. A station lends an Apprentice Mortar to anyone without one.
- **Journeyman:** the better Alchemists everywhere.
- **Master:** the Alchemists of Morrowind, Summerset and Cyrodiil only.
- **Grandmaster:** never sold. Each kind is found in one province's dungeons: the Mortar in Morrowind, the Alembic in
  Summerset, the Retort in Cyrodiil and the Calcinator in Black Marsh.
- **Templates** 700 to 715: Mortar 700-703, Alembic 704-707, Retort 708-711, Calcinator 712-715, each Apprentice to
  Grandmaster.
- **Pictures:** the Alembic is Daggerfall's flask on a burner (TEXTURE.208 record 2), the Retort its flask with a bent
  neck on a burner (TEXTURE.253 record 41), the Calcinator its covered pot (TEXTURE.205 record 41). No item uses
  them today. The Retort's first pick, the round flask (TEXTURE.205 record 1), is Pure Water's picture, so it moved.
  Daggerfall has no mortar: the Mortar and Pestle is a found picture, a stone mortar by Grytti on Wikimedia Commons
  (CC BY-SA 4.0), made Daggerfall's way like the new ingredients'. The tier shows in the name. Its full name is
  always "Mortar and Pestle", never "Mortar": that is the mason's Mortar, template 675.

## Choices at 50 and 100

| Rank | Choice | What it does |
|---|---|---|
| 50 | Brewer | Each potion has a 15% chance to come out twice. |
| 50 | Distiller | Potions you make are 15% stronger and last 15% longer. |
| 100 | Master Alchemist | Potions you make are 25% stronger and last 25% longer. |
| 100 | Frugal | Each ingredient has a 20% chance not to be spent. |
| 100 | Transmuter | Two of a metal and a Mercury make one of the next metal up (as today). |

- Distiller and Master Alchemist add: +40% together.
- Brewer and Frugal never act on a mix made only of counter goods (see the guards).
- The 193 characters who hold an Alchemy choice on Provisioning (Brewer 132, Distiller 54, Transmuter 5, Master
  Alchemist 2) get a free change to Provisioning's own choices: Cook or Field Cook at 50, Chef or Provisioner at 100.
- The 5 Transmuters keep transmuting until their Alchemy reaches 100 and they choose there.
- Rank 100 offers three choices; every other track's picker offers two. The picker grows a third card for Alchemy.

## XP

Alchemy ranks at 2 x rank² XP to rank 78, then the way Old School RuneScape's skills level (OSRS Wiki, "Experience").
There each rank needs about a tenth more XP than the one before, so the XP a rank needs doubles every seven ranks. The
last ranks take most of the time: rank 93 holds half of Master's XP. A departure: every other track keeps 10 x rank².

- **The curve.** Rank r needs the bigger of 2 x r² and 100,000 x OSRS's XP for level r + 1, divided by OSRS's for
  level 101 (15,889,109), rounded. OSRS gives level L a quarter of the sum, for l from 1 to L - 1, of
  floor(l + 300 x 2^(l/7)). 2 x r² is the bigger to rank 78. Master stays 100,000, so the tracks table, whose check
  stops at 100,000, needs no rebuild.
- **The low ranks.** On OSRS's curve alone, ranks 1 to 13 cost 1 XP each, so a first potion of two effects made
  rank 18. On 2 x r² it makes rank 3.
- **Discoveries capped.** Migration 0248 replays each character's mixes in order and takes back what each discovery
  gave past 100 XP, on the curve that ranked it.
- **Ranks kept.** Migration 0249 then moves each character's Alchemy XP to the rank it held, the same share of the way
  to the next rank. From rank 79 the two curves are the same, so that XP stays.

| Rank | XP | Share of Master | Share today | Potions | Potions today | Hours, own gathering |
|---|---|---|---|---|---|---|
| 10 | 200 | 0.2% | 1% | 8 | 40 | 14 min |
| 25 | 1,250 | 1.3% | 6% | 47 | 235 | 1.4 h |
| 50 | 5,000 | 5% | 25% | 164 | 818 | 4.8 h |
| 75 | 11,250 | 11% | 56% | 328 | 1,638 | 9.6 h |
| 90 | 37,150 | 37% | 81% | 911 | 2,210 | 27 h |
| 93 | 50,000 | 50% | 86% | 1,196 | 2,332 | 35 h |
| 100 | 100,000 | 100% | 100% | 2,307 | 2,632 | 68 h |

"Today" is 10 x rank², the curve every other track keeps. Potions assume two effects and a top ingredient one tier
higher each 20 ranks, without the discovery bonus. Hours use the live rates under Pace.

- **A potion made:** 10 for each of its effects + 5 x the highest tier among its ingredients (tier 1 to 5). A
  one-effect potion of common goods gives 15; a four-effect potion with a tier-5 ingredient gives 65.
- **Past rank 40,** a potion made only of tier-1 goods gives a quarter (the rule every craft has).
- **The first potion of each effect** gives half the XP from the brewer's rank to the next, rounded up, once a
  character, and at most 100 XP: 21 XP at rank 10, 99 at 49, 100 from rank 50. All 74 effects give at most 7,400 XP,
  7% of Master. Uncapped, half a rank at rank 90 is 1,934 XP: a brewer who found no effect until rank 60 and then
  one a potion reached Master in about 135 potions on the first curve and 294 on this one.
- **A failure** gives nothing. **A mix of counter goods only** gives a quarter and no first-potion bonus.
- **Pace.** Master takes about 2,300 potions. Live, the last 30 days: herb pickers gather about 86 herbs an
  hour (290 sittings, 158 hours), and brewers make about 170 brews an hour. A potion takes at least two
  ingredients, so gathering your own makes about 34 potions an hour: Master in about 68 hours of
  play, about 14 from stores already held. The busiest brewer made 1,071 potions on 3 days in the
  last 30: at that pace Master takes about a week. At two hours a day of gathering and mixing, about a month.
- **OSRS's own numbers were weighed and left out.** Master at 15.9 million XP, with Herblore's 25 to 190 XP a
  potion, takes about 87,500 potions and 175,000 ingredients: 4.6 months of every herb the
  server picks (38,217 in the last 30 days). OSRS itself takes about 72,500 potions from 3 to 99, about
  29 hours at the wiki's 2,500 an hour, because its herbs are bought.
- **The length is one number.** Halving the XP a potion gives doubles every time above. The shape stays.
- **Code.** Alchemy reads its ranks from its own table. Every other track keeps xpForRank and rankOfXp.

## Guards for the economy

- **Value.** Morrowind's value is factor x Mortar quality, whatever the effects. Here it is never more than twice the
  worth of the ingredients it spent, and a potion of counter goods only is worth what they cost.
- **Counter goods.** The Apothecaries' 17 reagents are sold without end. A mix of them only makes one potion a set (no
  Brewer, no Frugal), a quarter of the XP and no first-potion bonus, the same law that holds a brew today.
- **Stockpiles.** Across all characters each herb is held 37,000 to 88,000 times, Mummy Wrappings 174,000, Daedra's
  Heart 157,000, Dragon's Scales 118,000. Strength comes from rank and apparatus, never from the ingredient, so a
  stockpile buys only quantity. In a fight, PvP's potion cooldown bounds quantity.
- **Origins** are today's: what a mix makes takes the most walled origin it used.
- **Signatures are cheap at home and dear abroad**, by the market's existing rule.

## Effects

"Built" means the game already runs the effect; "server" means the page runs it, and the game server and a fight
with another player judge it; "new" means it is still to build. "Ingredients" counts the ingredients that carry it; two or more are needed for it
to reach a potion.

| Effect | Morrowind cost | Daggerfall Online cost | Key | Built | Lands | Ceiling | Ingredients |
|---|---|---|---|---|---|---|---|
| Restore Health | 5 |  | 10,8 | built | at once |  | 23 |
| Restore Fatigue | 1 | 4 | 10,9 | built | at once |  | 19 |
| Restore Magicka | 5 | 10 | Heal-SpellPoints | built | at once |  | 12 |
| Restore Strength | 1 |  | 10,0 | built | at once |  | 11 |
| Restore Intelligence | 1 |  | 10,1 | built | at once |  | 6 |
| Restore Willpower | 1 |  | 10,2 | built | at once |  | 7 |
| Restore Agility | 1 |  | 10,3 | built | at once |  | 6 |
| Restore Speed | 1 |  | 10,4 | built | at once |  | 7 |
| Restore Endurance | 1 |  | 10,5 | built | at once |  | 12 |
| Restore Personality | 1 |  | 10,6 | built | at once |  | 9 |
| Restore Luck | 1 |  | 10,7 | built | at once |  | 6 |
| Fortify Strength | 1 | 3 | 9,0 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 12 |
| Fortify Intelligence | 1 | 3 | 9,1 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 5 |
| Fortify Willpower | 1 | 3 | 9,2 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 9 |
| Fortify Agility | 1 | 3 | 9,3 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 9 |
| Fortify Speed | 1 | 3 | 9,4 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 8 |
| Fortify Endurance | 1 | 3 | 9,5 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 8 |
| Fortify Personality | 1 | 3 | 9,6 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 11 |
| Fortify Luck | 1 | 3 | 9,7 | built | magnitude, duration | None; scales as points, lifting the 100 ceiling by as many | 5 |
| Fortify Health | 1 | 4 | Fortify-Health | server | magnitude, duration | None; scales as % of max Health | 10 |
| Fortify Fatigue | 0.5 | 1.75 | Fortify-Fatigue | server | magnitude, duration | None; scales as % of max Fatigue | 6 |
| Fortify Magicka | 1 | 4 | Fortify-SpellPoints | server | magnitude, duration | None; scales as % of max Magicka | 5 |
| Fortify Maximum Magicka | 4 | 1.75 | Fortify-MaxSpellPoints | server | magnitude, duration | None; scales as % of Intelligence, added to max Magicka | 5 |
| Fortify Attack | 1 | 4 | Fortify-Attack | server | magnitude, duration | None; scales as % of blow damage | 4 (damage, not the chance to hit) |
| Cure Common Disease | 300 |  | 3,0 | built | at once, no magnitude |  | 18 |
| Cure Poison | 100 |  | 3,1 | built | at once, no magnitude |  | 14 |
| Cure Paralyzation | 100 |  | 3,2 | built | at once, no magnitude |  | 5 |
| Resist Fire | 2 |  | 8,0 | built | magnitude, duration | 75% | 14 |
| Resist Frost | 2 |  | 8,1 | built | magnitude, duration | 75% | 13 |
| Resist Poison | 2 |  | 8,2 | built | magnitude, duration | 75% | 12 |
| Resist Shock | 2 |  | 8,3 | built | magnitude, duration | 75% | 6 |
| Resist Magicka | 2 |  | 8,4 | built | magnitude, duration | 75% | 7 |
| Resist Common Disease | 2 |  | Resist-CommonDisease | server | magnitude, duration | 100% | 13 |
| Free Action | 0.2 |  | 26,255 | built | duration only |  | 7 (Morrowind's Resist Paralysis) |
| Water Breathing | 3 |  | 30,255 | built | duration only |  | 11 |
| Water Walking | 3 |  | 31,255 | built | duration only |  | 8 |
| Levitate | 3 |  | 14,255 | built | duration only |  | 9 |
| Invisibility | 20 | 5 | 13,0 | built | duration only |  | 8 |
| Chameleon | 1 |  | 23,0 | built | duration only |  | 5 (DFU's, no Morrowind ingredient) |
| Shadow | 1 |  | 24,0 | built | duration only |  | 5 (DFU's Shadow Form) |
| Slowfall | 3 |  | 25,255 | built | duration only |  | 4 (DFU's Slow Falling) |
| Light | 0.2 |  | 15,255 | built | duration only |  | 10 |
| Night Eye | 0.2 |  | NightEye | server | duration only |  | 8 |
| Feather | 1 |  | Feather | server | magnitude, duration | weight to 0 | 7 |
| Swift Swim | 2 |  | SwiftSwim | server | magnitude, duration | +100% swim speed | 6 |
| Fire Shield | 3 |  | ElementalShield-Fire | server | magnitude, duration | 50 | 11 |
| Frost Shield | 3 |  | ElementalShield-Frost | server | magnitude, duration | 50 | 6 |
| Lightning Shield | 3 |  | ElementalShield-Shock | server | magnitude, duration | 50 | 5 |
| Reflect | 10 |  | 21,255 | built | magnitude, duration | 50% | 6 |
| Spell Absorption | 10 |  | 20,255 | built | magnitude, duration | 50% | 8 |
| Dispel | 5 |  | 6,0 | built | at once, no magnitude |  | 8 |
| Detect Animal | 0.75 |  | 39,1 | built | duration only |  | 7 (DFU's Detect Enemy) |
| Detect Enchantment | 1 |  | 39,0 | built | duration only |  | 6 (DFU's Detect Magic) |
| Detect Key | 1 |  | 39,2 | built | duration only |  | 7 (DFU's Detect Treasure) |
| Recall | 350 |  | Recall | server | at once, no magnitude |  | 2 (DFU's Teleport anchor) |
| Drain Strength (harmful) | 1 |  | TemporaryDrain-Strength | server | magnitude, duration |  | 12 (temporary, unlike 7,0) |
| Drain Intelligence (harmful) | 1 |  | TemporaryDrain-Intelligence | server | magnitude, duration |  | 13 (temporary, unlike 7,1) |
| Drain Willpower (harmful) | 1 |  | TemporaryDrain-Willpower | server | magnitude, duration |  | 16 (temporary, unlike 7,2) |
| Drain Agility (harmful) | 1 |  | TemporaryDrain-Agility | server | magnitude, duration |  | 15 (temporary, unlike 7,3) |
| Drain Speed (harmful) | 1 |  | TemporaryDrain-Speed | server | magnitude, duration |  | 18 (temporary, unlike 7,4) |
| Drain Endurance (harmful) | 1 |  | TemporaryDrain-Endurance | server | magnitude, duration |  | 15 (temporary, unlike 7,5) |
| Drain Personality (harmful) | 1 |  | TemporaryDrain-Personality | server | magnitude, duration |  | 12 (temporary, unlike 7,6) |
| Drain Luck (harmful) | 1 |  | TemporaryDrain-Luck | server | magnitude, duration |  | 12 (temporary, unlike 7,7) |
| Drain Health (harmful) | 4 |  | TemporaryDrain-Health | server | magnitude, duration |  | 18 (temporary) |
| Drain Fatigue (harmful) | 2 |  | TemporaryDrain-Fatigue | server | magnitude, duration |  | 17 (temporary) |
| Drain Magicka (harmful) | 4 |  | TemporaryDrain-SpellPoints | server | magnitude, duration |  | 16 (temporary) |
| Damage Health (harmful) | 8 |  | 4,0 | built | at once |  | 8 |
| Damage Intelligence (harmful) | 8 |  | 7,1 | built | at once |  | 1 (Wickwheat's own, never in a potion; DFU's Drain lasts until healed, as Morrowind's Damage does) |
| Poison (harmful) | 9 |  | 1,0 | built | magnitude, duration |  | 14 (Continuous Damage Health) |
| Paralyze (harmful) | 40 |  | 0,255 | built | duration only |  | 19 |
| Burden (harmful) | 1 |  | Burden | server | magnitude, duration |  | 18 |
| Blind (harmful) | 1 |  | Blind | server | magnitude, duration | -50 to hit | 4 |
| Weakness to Fire (harmful) | 2 |  | Weakness-Fire | server | magnitude, duration |  | 5 |
| Weakness to Poison (harmful) | 2 |  | Weakness-Poison | server | magnitude, duration |  | 4 |
| Frost Damage (harmful) | 5 |  | 4,0 | built | at once |  | 3 (Damage Health as frost) |
| Vampirism | 5 |  | DFU vampire infection | built | at once, no magnitude |  | 1 (one ingredient only, never in a potion) |

**What the new effects do.** Each needs the page, and those marked * need the game server too, which judges vitals,
combat and movement online.

- **Fortify Health, Fatigue, Magicka*:** raise the maximum and the current amount by magnitude percent of the maximum.
  On expiry the current falls back, never below 1.
- **Fortify Maximum Magicka*:** adds magnitude percent of Intelligence to the maximum. Morrowind's adds magnitude/10 x
  Intelligence; Daggerfall Online counts it in percent, like the other Fortify effects.
- **Fortify Attack*:** each blow that lands deals + magnitude percent damage. It covers weapons, fists and arrows,
  never spells. One rider in `calculateAttackDamage` (`src/combat/formulas.js`) after either core, so a
  mod's core, the game server's blows and PvP all get it. **Blind*:** - magnitude to the chance to hit.
- **Fire, Frost and Lightning Shield*:** the game's Shield pool of magnitude points against blows, and resistance to
  their element by magnitude percent, each at most 50. Each half joins a Shield or a resistance in force as a recast does.
- **Weakness to Fire and to Poison*:** the saving throw against the element falls by magnitude, as worn resistance
  raises it; a race's immunity stands. This is how the game resists an element.
- **Resist Common Disease:** a ward of magnitude percent turns a disease away whole, summed with Resist Poison's.
- **Feather* and Burden*:** carried weight falls or rises by magnitude kilograms, never below 0. Every reader of the load
  follows: the carry limit, the bank, a swimmer's sinking and speed.
- **Swift Swim*:** swimming speed + magnitude percent, at most double. **Night Eye:** the ambient light lifts toward the
  default ambient, at most six times, its hue kept; the page alone.
- **Recall*:** carries you to your Teleport anchor and uses it up, as Teleport does. Without an anchor it does nothing
  and says so. It is refused where a Teleport spell is: on a battlefield, on the arena's sand and with PvP on.
- **Temporary Drain*:** Morrowind's Drain lowers an attribute, Health, Fatigue or Magicka for the duration only. DFU's
  Drain lasts until healed, which is Morrowind's Damage, so Wickwheat's Damage Intelligence uses DFU's Drain. A
  Drain takes all it says. Health past its last point goes through the damage door, and an attribute at 0 kills by
  DFU's rule. So a strong harmful potion can kill, as Morrowind's Drain Health can. Fatigue and Magicka stop at 0, and a
  death ends the Drains.

**Mapped to the game's own:** Resist Paralysis is Free Action. Cure Blight folds into Cure Disease (no Blight here).
Detect Animal, Enchantment and Key are DFU's Detect Enemy, Magic and Treasure. Poison is Continuous Damage Health.
Frost Damage is Damage Health as frost. DFU's Chameleon, Shadow and Slowfall stay, on DFU's own ingredients.

## Ingredients

The effects are in order: the first shows from Alchemy 0, the second from 50, the third from 75, the fourth from 90. Tier 1
is common, 5 rare. Kinds: **DFU** a Daggerfall ingredient given effects; **Daggerfall Online item** an item the game already has that
gains effects; **Morrowind** a new item from Morrowind; **Signature** a new item from later Elder Scrolls lore. Where
Morrowind gave a DFU or Daggerfall Online item effects, those are kept. A new item's picture is the found image named in Art, or "No art yet."

| Ingredient | Kind | Template | Tier | Effects | Sources | Homes | Lore | Picture |
|---|---|---|---|---|---|---|---|---|
| Ruby | DFU | 0 | 4 | Drain Health / Feather / Restore Intelligence / Drain Agility | vein, dungeon, Alchemist | Morrowind, Skyrim | Morrowind's own; Dwemer ruins, Solstheim geodes | Daggerfall's own |
| Emerald | DFU | 1 | 4 | Fortify Magicka / Restore Health / Drain Agility / Drain Endurance | vein, dungeon, Alchemist | Morrowind, Skyrim | Morrowind's own; Dwemer ruins | Daggerfall's own |
| Sapphire | DFU | 2 | 4 | Frost Shield / Resist Magicka / Restore Willpower / Drain Fatigue | vein, dungeon, Alchemist | Hammerfell | the sapphire nests of the Yokudan hills | Daggerfall's own |
| Diamond | DFU | 3 | 5 | Drain Agility / Invisibility / Reflect / Detect Key | vein, dungeon, Alchemist | Morrowind, Skyrim, Hammerfell | Morrowind's own; Abaelun Mine | Daggerfall's own |
| Jade | DFU | 4 | 1 | Resist Poison / Restore Endurance / Detect Key / Drain Willpower | vein, dungeon, Alchemist | Valenwood | commonplace in Black Marsh | Daggerfall's own |
| Turquoise | DFU | 5 | 2 | Resist Frost / Restore Personality / Water Walking / Drain Strength | vein, dungeon, Alchemist | Skyrim | mined in Eastmarch | Daggerfall's own |
| Malachite | DFU | 6 | 2 | Shadow / Fire Shield / Drain Strength / Drain Speed | vein, dungeon, Alchemist | Morrowind, Skyrim, Summerset | Morrowind's Raw Glass; most common on Vvardenfell | Daggerfall's own |
| Amber | DFU | 7 | 3 | Resist Fire / Light / Fortify Fatigue / Drain Intelligence | vein, dungeon, Alchemist | Skyrim, High Rock, Valenwood | the Eldergleam; the Hist of Mazzatun | Daggerfall's own |
| Twigs | DFU | 8 | 1 | Free Action / Restore Fatigue / Burden / Drain Agility | herb | everywhere | everywhere | Daggerfall's own |
| Green Leaves | DFU | 9 | 1 | Chameleon / Restore Fatigue / Detect Animal / Drain Personality | herb | everywhere | everywhere | Daggerfall's own |
| Red Flowers | DFU | 10 | 1 | Resist Fire / Restore Strength / Fire Shield / Drain Willpower | herb | everywhere | everywhere | Daggerfall's own |
| Yellow Flowers | DFU | 11 | 1 | Chameleon / Light / Restore Agility / Drain Endurance | herb | everywhere | everywhere | Daggerfall's own |
| Root Tendrils | DFU | 12 | 1 | Cure Paralyzation / Restore Endurance / Burden / Drain Speed | herb | everywhere | everywhere | Daggerfall's own |
| Root Bulb | DFU | 13 | 1 | Restore Health / Resist Common Disease / Burden / Drain Agility | herb | everywhere | everywhere | Daggerfall's own |
| Pine Branch | DFU | 14 | 1 | Resist Frost / Restore Health / Fortify Fatigue / Weakness to Fire | herb | Skyrim, High Rock | northern pines; Falkreath, the Rift | Daggerfall's own |
| Green Berries | DFU | 15 | 1 | Cure Poison / Restore Fatigue / Poison / Drain Magicka | herb | everywhere | everywhere | Daggerfall's own |
| Red Berries | DFU | 16 | 1 | Restore Health / Resist Shock / Chameleon / Drain Magicka | herb | everywhere | everywhere | Daggerfall's own |
| Yellow Berries | DFU | 17 | 1 | Restore Fatigue / Resist Poison / Light / Drain Strength | herb | everywhere | everywhere | Daggerfall's own |
| Clover | DFU | 18 | 1 | Restore Luck / Restore Fatigue / Fortify Luck / Drain Intelligence | herb | High Rock | Yellow Clover of northwest Tamriel | Daggerfall's own |
| Red Rose | DFU | 19 | 2 | Restore Personality / Restore Health / Fortify Personality / Drain Agility | herb | Hammerfell, High Rock | Ebonarm's rose at Granitsta | Daggerfall's own |
| Yellow Rose | DFU | 20 | 2 | Water Walking / Restore Personality / Light / Drain Willpower | herb | High Rock | none found; High Rock gardens | Daggerfall's own |
| Black Rose | DFU | 21 | 3 | Shadow / Night Eye / Restore Willpower / Drain Health | herb | Morrowind, the Bay | the black rose of the Ra'athim | Daggerfall's own |
| White Rose | DFU | 22 | 2 | Resist Frost / Restore Personality / Cure Common Disease / Drain Speed | herb | High Rock, Cyrodiil | none found; northern gardens | Daggerfall's own |
| Red Poppy | DFU | 23 | 2 | Restore Health / Paralyze / Fortify Willpower / Drain Fatigue | herb | Hammerfell, Cyrodiil | no habitat given | Daggerfall's own |
| Black Poppy | DFU | 24 | 3 | Slowfall / Paralyze / Night Eye / Drain Fatigue | herb | Hammerfell, Black Marsh | Hammerfell's mountains: the gliding potion | Daggerfall's own |
| Golden Poppy | DFU | 25 | 3 | Resist Poison / Restore Intelligence / Fortify Intelligence / Drain Fatigue | herb | Hammerfell, Summerset, Elsweyr | a Redguard seasoning; homed today in the crowns, Sumurset, Elsweyr | Daggerfall's own |
| White Poppy | DFU | 26 | 2 | Slowfall / Feather / Restore Willpower / Drain Fatigue | herb | Hammerfell | Hammerfell's mountains: the gliding potion | Daggerfall's own |
| Ginkgo Leaves | DFU | 27 | 2 | Restore Fatigue / Fortify Intelligence / Restore Intelligence / Drain Speed | herb | Hammerfell, Cyrodiil, Summerset | Hammerfell's riverbanks, Cyrodiil, Summerset | Daggerfall's own |
| Bamboo | DFU | 28 | 2 | Free Action / Feather / Water Breathing / Drain Endurance | herb | Black Marsh | Lilmoth, where bamboo thrives | Daggerfall's own |
| Palm | DFU | 29 | 2 | Water Walking / Restore Fatigue / Levitate / Drain Strength | herb | Hammerfell, Black Marsh | the Alik'r's Cave Palm brews levitation | Daggerfall's own |
| Aloe | DFU | 30 | 2 | Restore Fatigue / Resist Fire / Restore Health / Drain Luck | herb | Hammerfell | southern Hammerfell | Daggerfall's own |
| Fig | DFU | 31 | 2 | Cure Common Disease / Restore Endurance / Fortify Fatigue / Drain Willpower | herb | Hammerfell | Sentinel's green shore | Daggerfall's own |
| Cactus | DFU | 32 | 2 | Resist Fire / Restore Fatigue / Fortify Endurance / Drain Agility | herb | Hammerfell, Elsweyr | the Alik'r and northern Elsweyr | Daggerfall's own |
| Werewolf's Blood | DFU | 33 | 2 | Restore Magicka / Fortify Attack / Night Eye / Drain Intelligence | foe, counter (Werewolf) | High Rock | Glenumbra; the Crimson Moon | Daggerfall's own |
| Wereboar's Tusk | DFU | 34 | 2 | Fortify Health / Fortify Strength / Resist Common Disease / Drain Intelligence | foe (Wereboar) | the Bay | the Iliac Bay | Daggerfall's own |
| Fairy Dragon's Scales | DFU | 35 | 3 | Resist Fire / Spell Absorption / Fire Shield / Drain Endurance | foe, counter (Dragonling) | Hammerfell, High Rock, Skyrim | a dragonling: the Bay, the Wrothgarians | Daggerfall's own |
| Nymph Hair | DFU | 36 | 3 | Fortify Personality / Water Breathing / Swift Swim / Drain Endurance | foe (Centaur, Nymph) | Hammerfell, High Rock | a grotto off the coast of Hammerfell | Daggerfall's own |
| Unicorn Horn | DFU | 37 | 4 | Restore Health / Cure Poison / Fortify Health / Cure Common Disease | Alchemist, counter | Cyrodiil | Harcane Grove in the Great Forest | Daggerfall's own |
| Wraith Essence | DFU | 38 | 3 | Invisibility / Spell Absorption / Drain Willpower / Drain Health | foe (Wraith, Gloom Wraith, Vengeful King Lysandus) | everywhere | tombs everywhere | Daggerfall's own |
| Ectoplasm | DFU | 39 | 2 | Invisibility / Levitate / Fortify Agility / Drain Health | foe, counter (Ghost, Lich, Ancient Lich, Faded Ghost, Vengeful King Lysandus, Will-o'-wisp) | everywhere | ghosts everywhere; Morrowind gives it Fortify Agility | Daggerfall's own |
| Ghoul's Tongue | DFU | 40 | 2 | Paralyze / Cure Poison / Fortify Attack / Drain Personality | foe (Zombie, Ghoul, Dire Ghoul) | everywhere | Morrowind's Ghoul Heart; ghouls over all Tamriel | Daggerfall's own |
| Spider's Venom | DFU | 41 | 2 | Free Action / Paralyze / Poison / Blind | foe, skinning (Spider, Blood Spider) | High Rock | Rivenspire's hillmen live by it | Daggerfall's own |
| Troll's Blood | DFU | 42 | 3 | Restore Health / Fortify Health / Weakness to Fire / Restore Endurance | foe, counter (Troll) | Skyrim, Cyrodiil | Skyrim's cave trolls, Cyrodiil's river trolls | Daggerfall's own |
| Snake Venom | DFU | 43 | 1 | Resist Poison / Poison / Paralyze / Weakness to Poison | foe, counter (Lamia) | Black Marsh, Hammerfell, Elsweyr | the moon-adder of Black Marsh; the sep adder | Daggerfall's own |
| Gorgon Snake | DFU | 44 | 3 | Paralyze / Blind / Reflect / Burden | foe, Alchemist, dungeon (Medusa) | the Bay | severed gorgon snakes, found in the Iliac Bay | Daggerfall's own |
| Lich Dust | DFU | 45 | 5 | Fortify Maximum Magicka / Restore Magicka / Spell Absorption / Drain Health | foe (Lich, Ancient Lich) | everywhere | liches are made, not native | Daggerfall's own |
| Dragon's Scales | DFU | 46 | 5 | Fire Shield / Resist Fire / Fortify Endurance / Drain Speed | skinning, Alchemist (Dragonling) | Skyrim, Elsweyr | dragons of Skyrim and Elsweyr | Daggerfall's own |
| Giant Scorpion Stinger | DFU | 47 | 2 | Cure Poison / Paralyze / Poison / Resist Poison | skinning, foe (Giant Scorpion) | Hammerfell, Elsweyr | the Alik'r's dominant predator | Daggerfall's own |
| Small Scorpion Stinger | DFU | 48 | 1 | Poison / Cure Poison / Fortify Agility / Drain Endurance | Alchemist, dungeon | Hammerfell | scorpions are most common in Hammerfell | Daggerfall's own |
| Mummy Wrappings | DFU | 49 | 2 | Resist Common Disease / Cure Common Disease / Burden / Drain Speed | foe, counter (Mummy) | Hammerfell, Elsweyr, Black Marsh | the Alik'r's Yokudan tombs | Daggerfall's own |
| Giant's Blood | DFU | 50 | 3 | Fortify Strength / Restore Strength / Fortify Health / Drain Agility | foe (Giant) | Skyrim, High Rock | the wilds of Skyrim; the Wrothgarians | Daggerfall's own |
| Basilisk's Eye | DFU | 51 | 2 | Night Eye / Paralyze / Detect Enchantment / Drain Willpower | Alchemist | Valenwood | Valenwood's forests, before the Altmer | Daggerfall's own |
| Gryphon's Feather | DFU | 52 | 3 | Levitate / Feather / Fortify Speed / Drain Endurance | foe, Alchemist (Harpy) | Summerset, Elsweyr, High Rock, Hammerfell | Eton Nir and the Gryphon Aerie | Daggerfall's own |
| Daedra's Heart | DFU | 53 | 5 | Restore Magicka / Fortify Endurance / Drain Agility / Night Eye | foe, skinning (Imp, Frost Daedra, Fire Daedra, Daedroth, Daedra Seducer, Daedra Lord, Homunculus, Fire Daemon, Dremora Churl) | everywhere | Morrowind's own | Daggerfall's own |
| Saint's Hair | DFU | 54 | 4 | Restore Magicka / Fortify Maximum Magicka / Fortify Willpower / Cure Common Disease | Alchemist, counter | Cyrodiil, High Rock | none found; temple relic trade | Daggerfall's own |
| Holy Relic | DFU | 55 | 5 | Resist Magicka / Dispel / Fortify Willpower / Restore Willpower | Alchemist, dungeon | Cyrodiil, High Rock | none found; guarded by liches | Daggerfall's own |
| Big Tooth | DFU | 56 | 1 | Cure Common Disease / Fortify Strength / Drain Personality / Resist Common Disease | foe, skinning, Alchemist (Grizzly Bear, Sabretooth Tiger, Mountain Lion, Ogre) | everywhere | every fanged beast | Daggerfall's own |
| Medium Tooth | DFU | 57 | 1 | Fortify Speed / Cure Common Disease / Drain Personality / Detect Animal | foe, Alchemist, dungeon (Wolf, Snow Wolf, Dog, Boar) | everywhere | every fanged beast | Daggerfall's own |
| Small Tooth | DFU | 58 | 1 | Cure Poison / Detect Animal / Fortify Agility / Drain Personality | foe, Alchemist, counter (Giant Bat, Slaughterfish, Bat) | everywhere | every fanged beast | Daggerfall's own |
| Pure Water | DFU | 59 | 1 | Restore Fatigue / Slowfall / Water Walking / Levitate | counter, Alchemist | everywhere | none found | Daggerfall's own |
| Rain Water | DFU | 60 | 1 | Water Breathing / Chameleon / Invisibility / Restore Fatigue | counter, Alchemist | everywhere | none found | Daggerfall's own |
| Orc's Blood | DFU | 61 | 2 | Fortify Strength / Restore Strength / Fortify Endurance / Drain Intelligence | foe, counter (Orc, Orc Sergeant, Orc Shaman, Orc Warlord) | High Rock, Skyrim, Valenwood | Orsinium and the Wrothgarians | Daggerfall's own |
| Elixir Vitae | DFU | 62 | 2 | Restore Health / Cure Common Disease / Water Breathing / Restore Fatigue | counter, Alchemist | everywhere | none found | Daggerfall's own |
| Nectar | DFU | 63 | 1 | Restore Magicka / Levitate / Shadow / Fortify Personality | counter, Alchemist | everywhere | none found | Daggerfall's own |
| Ichor | DFU | 64 | 2 | Resist Fire / Resist Frost / Resist Shock / Resist Poison | foe, counter, Alchemist (Flesh Atronach) | everywhere | ESO's Ichor comes from creatures | Daggerfall's own |
| Mercury | DFU | 65 | 2 | Restore Health / Fortify Speed / Poison / Weakness to Poison | vein, Alchemist | Skyrim | quicksilver: Dawnstar, Shor's Stone | Daggerfall's own |
| Tin | DFU | 66 | 1 | Resist Frost / Restore Endurance / Burden / Drain Luck | vein, Alchemist | everywhere | everywhere | Daggerfall's own |
| Brass | DFU | 67 | 2 | Lightning Shield / Light / Burden / Drain Agility | vein, Alchemist | everywhere | smelted from Copper and Zinc | Daggerfall's own |
| Lodestone | DFU | 68 | 2 | Resist Shock / Detect Key / Recall / Burden | foe, vein, Alchemist (Gargoyle, Grotesque, Stone Golem) | everywhere | the magnet that draws you home | Daggerfall's own |
| Sulphur | DFU | 69 | 1 | Water Walking / Fire Shield / Cure Common Disease / Drain Health | vein, Alchemist | Skyrim, Morrowind | Eastmarch's sulphur pools; Red Mountain | Daggerfall's own |
| Lead | DFU | 70 | 1 | Burden / Resist Shock / Poison / Weakness to Poison | vein, Alchemist | everywhere | everywhere | Daggerfall's own |
| Iron | DFU | 71 | 1 | Fortify Strength / Restore Strength / Burden / Drain Agility | foe, vein, Alchemist (Iron Atronach, Iron Golem) | everywhere | everywhere | Daggerfall's own |
| Copper | DFU | 72 | 1 | Lightning Shield / Restore Speed / Burden / Drain Willpower | vein, Alchemist | everywhere | everywhere | Daggerfall's own |
| Silver | DFU | 73 | 3 | Restore Magicka / Dispel / Fortify Willpower / Drain Strength | vein, Alchemist | everywhere | the bane of werewolves and the dead | Daggerfall's own |
| Gold | DFU | 74 | 4 | Fortify Luck / Fortify Personality / Burden / Drain Willpower | vein, Alchemist | everywhere | everywhere | Daggerfall's own |
| Platinum | DFU | 75 | 5 | Reflect / Resist Magicka / Burden / Drain Speed | vein, Alchemist | everywhere | everywhere | Daggerfall's own |
| Ivory | DFU | 76 | 2 | Water Breathing / Restore Strength / Fortify Endurance / Drain Speed | foe, counter, Alchemist (Minotaur) | Skyrim, High Rock | mammoth tusk; Orsinium's ivory trade | Daggerfall's own |
| Pearl | DFU | 77 | 4 | Water Breathing / Dispel / Cure Poison / Drain Agility | fishing, counter, Alchemist | Morrowind, High Rock, Summerset | Azura's Coast kollops; the Sea of Pearls | Daggerfall's own |
| Ebony Ore | Daggerfall Online item | 614 | 5 | Drain Agility / Cure Poison / Frost Shield / Restore Speed | vein | Morrowind, Skyrim | Morrowind's Raw Ebony | the game's own |
| Adamantium Ore | Daggerfall Online item | 613 | 5 | Burden / Restore Magicka / Poison / Reflect | vein | Morrowind | Morrowind's Adamantium Ore (Mournhold) | the game's own |
| Wolf Pelt | Daggerfall Online item | 681 | 2 | Drain Fatigue / Fortify Speed / Resist Common Disease / Night Eye | skinning (Wolf, Snow Wolf) | Skyrim, High Rock | Solstheim's wolves | the game's own |
| Bear Hide | Daggerfall Online item | 657 | 2 | Drain Fatigue / Fortify Strength / Resist Common Disease / Night Eye | skinning (Grizzly Bear) | Skyrim, High Rock | Solstheim's bears | the game's own |
| Boar Hide | Daggerfall Online item | 682 | 2 | Blind / Frost Damage / Resist Frost / Recall | skinning (Boar) | Skyrim, High Rock | Solstheim's Bristleback | the game's own |
| Slaughterfish Scales | Daggerfall Online item | 661 | 2 | Drain Personality / Water Walking / Restore Endurance / Swift Swim | skinning, fishing (Slaughterfish) | everywhere | Morrowind's Scales | the game's own |
| Harpy Feathers | Daggerfall Online item | 662 | 3 | Drain Willpower / Levitate / Feather / Fortify Speed | skinning (Harpy) | High Rock, Hammerfell | Morrowind's Racer Plumes | the game's own |
| Resin | Daggerfall Online item | 653 | 1 | Restore Health / Restore Speed / Burden / Resist Common Disease | tree (Forestry), herb | everywhere; patches in Valenwood, Cyrodiil | Morrowind's Resin is Forestry's, which the game already has; the great trees | the game's own |
| Bonemeal | Morrowind | 720 | 1 | Restore Agility / Drain Fatigue / Drain Personality | foe, dungeon (Skeletal Warrior, Skeletal Soldier, Necromancer Acolyte, Necromancer Glaivier, Necromancer Assassin) | everywhere | skeletons and tomb urns; Telekinesis left out | art/bonemeal.png |
| Crab Meat | Morrowind | 721 | 1 | Restore Fatigue / Resist Shock / Lightning Shield / Restore Luck | foe (Mudcrab) | everywhere | Mudcrabs | art/crab-meat.png |
| Daedra Skin | Morrowind | 722 | 4 | Fortify Strength / Cure Common Disease / Paralyze / Swift Swim | foe (Daedroth) | everywhere | Daedroth hide | art/daedra-skin.png |
| Dreugh Wax | Morrowind | 723 | 4 | Fortify Strength / Restore Strength / Drain Luck / Drain Willpower | foe (Dreugh, Land Dreugh) | the Bay, Morrowind, Cyrodiil | the Dreugh of the Bay and the Inner Sea | art/dreugh-wax.png |
| Fire Salts | Morrowind | 724 | 4 | Drain Health / Fortify Agility / Resist Frost / Fire Shield | foe (Fire Daedra, Fire Atronach, Hell Hound, Fire Daemon) | everywhere | Flame Atronachs | art/fire-salts.png |
| Frost Salts | Morrowind | 725 | 4 | Drain Speed / Restore Magicka / Frost Shield / Resist Fire | foe (Frost Daedra, Ice Atronach, Ice Golem) | everywhere | Frost Atronachs | art/frost-salts.png |
| Void Salts | Morrowind | 726 | 5 | Restore Magicka / Spell Absorption / Paralyze / Drain Endurance | foe (Daedra Seducer, Daedra Lord) | everywhere | the Winged Twilight's; Daggerfall's Seducer is one | art/void-salts.png |
| Gravedust | Morrowind | 727 | 1 | Drain Intelligence / Cure Common Disease / Drain Magicka / Restore Endurance | foe, dungeon (Zombie, Mummy) | everywhere | tombs | art/gravedust.png |
| Rat Meat | Morrowind | 728 | 1 | Drain Magicka / Paralyze / Cure Poison / Resist Poison | foe (Rat) | everywhere | Rats | art/rat-meat.png |
| Scamp Skin | Morrowind | 729 | 2 | Drain Magicka / Cure Paralyzation / Restore Personality / Restore Strength | foe (Scamp) | everywhere | Scamps (DEX) | art/scamp-skin.png |
| Scrap Metal | Morrowind | 730 | 3 | Drain Health / Lightning Shield / Resist Shock / Restore Intelligence | foe, dungeon (Centurion Sphere, Steam Centurion, Dwarven Dragon) | Hammerfell, Skyrim, Morrowind | Dwemer constructs and ruins | art/scrap-metal.png |
| Vampire Dust | Morrowind | 731 | 5 | Fortify Health / Fortify Strength / Spell Absorption / Vampirism | foe (Vampire, Ancient Vampire) | everywhere | vampires; Vampirism never reaches a potion | art/vampire-dust.png |
| Raw Stalhrim | Morrowind | 732 | 5 | Resist Frost / Frost Damage / Paralyze / Restore Health | vein | Skyrim | Solstheim's barrows; Skyrim's rarest vein | art/raw-stalhrim.png |
| Sload Soap | Morrowind | 733 | 4 | Drain Personality / Fortify Agility / Fire Shield / Restore Agility | Alchemist | Summerset | Thras trade, sold on Summerset | art/sload-soap.png |
| Gravetar | Morrowind | 734 | 3 | Resist Frost / Drain Health / Fortify Fatigue / Drain Luck | foe (Skeletal Warrior, Skeletal Soldier) | Skyrim | Solstheim's Draugr: Skyrim's undead | art/gravetar.png |
| Ash Yam | Morrowind | 735 | 1 | Fortify Intelligence / Fortify Strength / Resist Common Disease / Detect Key | herb | Morrowind, Skyrim | farmed by the Dunmer, Solstheim | art/ash-yam.png |
| Ampoule Pod | Morrowind | 736 | 1 | Water Walking / Paralyze / Detect Animal / Drain Willpower | herb | Morrowind, Black Marsh | Bitter Coast swamps | art/ampoule-pod.png |
| Bittergreen Petals | Morrowind | 737 | 2 | Restore Intelligence / Invisibility / Drain Endurance / Drain Magicka | herb | Morrowind | Vvardenfell's dry vines | art/bittergreen-petals.png |
| Black Anther | Morrowind | 738 | 1 | Drain Agility / Resist Fire / Drain Endurance / Light | herb | Morrowind | the Ascadian Isles | art/black-anther.png |
| Black Lichen | Morrowind | 739 | 2 | Drain Strength / Resist Frost / Drain Speed / Cure Poison | herb | Morrowind, Skyrim | caves and cold rock | art/black-lichen.png |
| Bloat | Morrowind | 740 | 2 | Drain Magicka / Fortify Intelligence / Fortify Willpower / Detect Animal | herb | Morrowind, Black Marsh, Valenwood | Bloat Spores | art/bloat.png |
| Bungler's Bane | Morrowind | 741 | 1 | Drain Speed / Drain Endurance / Dispel / Drain Strength | herb | Morrowind, Black Marsh | Bitter Coast shelf fungus | art/bunglers-bane.png |
| Chokeweed | Morrowind | 742 | 1 | Drain Luck / Restore Fatigue / Cure Common Disease / Drain Willpower | herb | Morrowind | drier regions | art/chokeweed.png |
| Coda Flower | Morrowind | 743 | 3 | Drain Personality / Levitate / Drain Intelligence / Drain Health | herb | Morrowind, Black Marsh | swamp pools, the draggle-tail | art/coda-flower.png |
| Comberry | Morrowind | 744 | 1 | Drain Fatigue / Restore Magicka / Fire Shield / Reflect | herb | Morrowind | West Gash shrubs | art/comberry.png |
| Corkbulb Root | Morrowind | 745 | 1 | Cure Paralyzation / Restore Health / Lightning Shield / Fortify Luck | herb | Morrowind | drier regions | art/corkbulb-root.png |
| Fire Petal | Morrowind | 746 | 2 | Resist Fire / Drain Health / Spell Absorption / Paralyze | herb | Morrowind | the Ashlands and Red Mountain | art/fire-petal.png |
| Gold Kanet | Morrowind | 747 | 1 | Drain Health / Burden / Drain Luck / Restore Strength | herb | Morrowind | grassy regions | art/gold-kanet.png |
| Green Lichen | Morrowind | 748 | 1 | Fortify Personality / Cure Common Disease / Drain Strength / Drain Health | herb | Morrowind | rocks in caves | art/green-lichen.png |
| Hackle-Lo Leaf | Morrowind | 749 | 3 | Restore Fatigue / Paralyze / Water Breathing / Restore Luck | herb | Morrowind | Azura's Coast | art/hackle-lo-leaf.png |
| Heather | Morrowind | 750 | 1 | Restore Personality / Feather / Drain Speed / Drain Personality | herb | Morrowind | the greener heaths | art/heather.png |
| Hypha Facia | Morrowind | 751 | 1 | Drain Luck / Drain Agility / Drain Fatigue / Detect Enchantment | herb | Morrowind, Black Marsh | Bitter Coast shelf fungus | art/hypha-facia.png |
| Kresh Fiber | Morrowind | 752 | 1 | Restore Luck / Fortify Personality / Drain Magicka / Drain Speed | herb | Morrowind, everywhere | kreshweed: Morrowind, less often elsewhere | art/kresh-fiber.png |
| Luminous Russula | Morrowind | 753 | 1 | Water Breathing / Drain Fatigue / Poison | herb | everywhere | every zone | art/luminous-russula.png |
| Marshmerrow | Morrowind | 754 | 1 | Restore Health / Detect Enchantment / Drain Willpower / Drain Fatigue | herb | Morrowind | near water, Azura's Coast | art/marshmerrow.png |
| Moon Sugar | Morrowind | 755 | 4 | Fortify Speed / Dispel / Drain Endurance / Drain Luck | herb | Elsweyr, Valenwood | the Tenmar Forest; Reaper's March plantations | art/moon-sugar.png |
| Muck | Morrowind | 756 | 1 | Drain Intelligence / Detect Key / Drain Personality / Cure Common Disease | herb | Morrowind, Black Marsh | muckspunge near water | art/muck.png |
| Red Lichen | Morrowind | 757 | 3 | Drain Speed / Light / Cure Common Disease / Drain Magicka | herb | Morrowind | Ashlands rocks | art/red-lichen.png |
| Roobrush | Morrowind | 759 | 1 | Drain Willpower / Fortify Agility / Drain Health / Cure Poison | herb | Morrowind | hilly regions | art/roobrush.png |
| Saltrice | Morrowind | 760 | 1 | Restore Fatigue / Fortify Magicka / Drain Strength / Restore Health | herb | Morrowind, Elsweyr | Deshaan, Stonefalls; Elsweyr's paddies | art/saltrice.png |
| Scathecraw | Morrowind | 761 | 1 | Drain Strength / Cure Poison / Drain Health / Restore Willpower | herb | Morrowind, Skyrim | dry hills; Solstheim's redgrass | art/scathecraw.png |
| Spore Pod | Morrowind | 762 | 1 | Drain Strength / Drain Fatigue / Detect Key / Paralyze | herb | Morrowind, Black Marsh | Slough Ferns | art/spore-pod.png |
| Stoneflower Petals | Morrowind | 763 | 1 | Restore Strength / Fortify Magicka / Drain Luck / Fortify Personality | herb | Morrowind | West Gash and Ascadian Isles | art/stoneflower-petals.png |
| Trama Root | Morrowind | 764 | 2 | Restore Willpower / Levitate / Drain Magicka / Drain Speed | herb | Morrowind, Skyrim | dry hills; Solstheim's new ashlands | art/trama-root.png |
| Violet Coprinus | Morrowind | 765 | 1 | Water Walking / Drain Fatigue / Poison | herb | everywhere | every zone | art/violet-coprinus.png |
| Wickwheat | Morrowind | 766 | 1 | Restore Health / Fortify Willpower / Paralyze / Damage Intelligence | herb | Morrowind | the Grazelands | art/wickwheat.png |
| Willow Anther | Morrowind | 767 | 2 | Drain Personality / Frost Shield / Cure Common Disease / Cure Paralyzation | herb | Morrowind | the Ascadian Isles | art/willow-anther.png |
| Golden Sedge Flowers | Morrowind | 768 | 3 | Drain Magicka / Fortify Strength / Fortify Attack / Swift Swim | herb | Morrowind | Mournhold's planters; Hammerfell's warrior grass | art/golden-sedge-flowers.png |
| Horn Lily Bulb | Morrowind | 769 | 2 | Free Action / Drain Health / Restore Strength / Restore Endurance | herb | Morrowind | Mournhold's planters; the Nibenay | art/horn-lily-bulb.png |
| Lloramor Spines | Morrowind | 770 | 3 | Spell Absorption / Invisibility / Poison / Detect Enchantment | herb | Morrowind | Mournhold's planters only | art/lloramor-spines.png |
| Meadow Rye | Morrowind | 771 | 1 | Fortify Speed / Damage Health / Restore Speed / Drain Speed | herb | Morrowind | Mournhold's planters; the Heartlands' meadows | art/meadow-rye.png |
| Nirthfly Stalks | Morrowind | 772 | 2 | Damage Health / Fortify Speed / Restore Speed / Drain Speed | herb | Morrowind | Mournhold's planters; Valenwood's undergrowth | art/nirthfly-stalks.png |
| Noble Sedge Flowers | Morrowind | 773 | 2 | Damage Health / Restore Agility / Poison / Fortify Agility | herb | Morrowind | Mournhold's planters; Summerset's gardens | art/noble-sedge-flowers.png |
| Scrib Cabbage | Morrowind | 774 | 1 | Drain Intelligence / Damage Health / Restore Agility / Fortify Agility | herb | Morrowind | Mournhold's planters | art/scrib-cabbage.png |
| Sweetpulp | Morrowind | 775 | 2 | Paralyze / Levitate / Free Action / Restore Health | herb | Morrowind | Mournhold's planters; Elsweyr's fruit | art/sweetpulp.png |
| Timsa-Come-By Flowers | Morrowind | 776 | 2 | Dispel / Free Action / Drain Magicka / Restore Endurance | herb | Morrowind | Mournhold's planters; an Argonian name | art/timsa-come-by-flowers.png |
| Belladonna Berries | Morrowind | 777 | 2 | Resist Magicka / Restore Magicka / Fortify Magicka / Drain Magicka | herb | Skyrim | Solstheim; Reaper's March | art/belladonna-berries.png |
| Holly Berries | Morrowind | 778 | 1 | Resist Frost / Frost Shield / Frost Damage / Weakness to Fire | herb | Skyrim | all over Solstheim | art/holly-berries.png |
| Wolfsbane Petals | Morrowind | 779 | 4 | Restore Intelligence / Invisibility / Drain Endurance / Drain Magicka | herb | Cyrodiil, Skyrim | Hvitkald Peak | art/wolfsbane-petals.png |
| Powdered Mother of Pearl | Signature | 780 | 4 | Reflect / Spell Absorption / Restore Willpower / Drain Health | herb, Alchemist | Summerset | Summerset's beaches and clams (ESO) | art/powdered-mother-of-pearl.png |
| Salloweed | Signature | 781 | 3 | Fortify Maximum Magicka / Restore Magicka / Resist Magicka / Drain Strength | herb | Summerset | Auridon | art/salloweed.png |
| Arrowroot | Signature | 782 | 3 | Restore Agility / Drain Luck / Fortify Strength / Burden | herb | Valenwood, Cyrodiil | commonly found in Valenwood; a Gold Coast cluster (Oblivion) | art/arrowroot.png |
| Nightshade | Signature | 783 | 3 | Damage Health / Burden / Drain Luck / Fortify Magicka | herb | everywhere | common all across Tamriel (Oblivion, Skyrim, ESO) | art/nightshade.png |
| Nirnroot | Signature | 784 | 4 | Damage Health / Drain Fatigue / Invisibility / Water Breathing | herb | Cyrodiil, Skyrim, High Rock | Cyrodiil's riverbanks; Blackreach; the Systres | art/nirnroot.png |
| Bergamot | Signature | 785 | 2 | Resist Common Disease / Dispel / Drain Magicka | herb | Cyrodiil | the Nibenay, around Bravil | art/bergamot.png |
| Hist Sap | Signature | 786 | 5 | Fortify Health / Water Breathing / Resist Poison / Resist Common Disease | herb | Black Marsh | the Hist's own sap | art/hist-sap.png |
| Somnalius Frond | Tamriel | 787 | 2 | Restore Speed / Drain Endurance / Fortify Health / Feather | herb | Black Marsh, Cyrodiil | originates in the Black Marsh, and may also be found throughout the Great Forest and West Weald of Cyrodiil | art/somnalius-frond.png |
| Dragonthorn | Tamriel | 788 | 2 | Fortify Attack / Restore Fatigue / Drain Endurance / Fortify Luck | herb | Black Marsh | growing across Tamriel, particularly in Black Marsh | art/dragonthorn.png |
| Seriweed | Tamriel | 789 | 4 | Cure Poison / Resist Frost / Resist Poison / Restore Endurance | herb | Black Marsh | incredibly rare, and is a powerful curative, which will warm the mixture ... give those afflicted by poison a swift and painless recovery | art/seriweed.png |
| Xthari | Tamriel | 790 | 3 | Cure Poison / Poison / Drain Fatigue / Weakness to Poison | herb | Black Marsh | The leaves are extremely poisonous, but the petals ... act as a powerful curative ... the recovery will be very painful | art/xthari.png |
| Hist Bulb | Tamriel | 791 | 2 | Light / Resist Common Disease / Swift Swim / Resist Poison | herb | Black Marsh | native to Murkmire ... bioluminescent growths and produce a natural insect salve | art/hist-bulb.png |
| Springmint | Tamriel | 792 | 4 | Restore Health / Fortify Health / Resist Fire / Fortify Fatigue | herb | Elsweyr | only grows ... at high altitudes in southern Elsweyr. It has incredible healing properties ... patients wounded by Dragons | art/springmint.png |
| Blue Poppy | Tamriel | 793 | 2 | Fortify Health / Drain Intelligence / Fortify Willpower / Shadow | herb | Elsweyr | found in Southern Elsweyr ... used in painkilling medicine, and can give the patient strange dreams | art/blue-poppy.png |
| Arkay's Lash | Tamriel | 794 | 3 | Restore Health / Cure Common Disease / Resist Fire / Fortify Endurance | herb | Elsweyr | a flowering cactus found in Northern Elsweyr. Its flowers are known for their medicinal properties | art/arkays-lash.png |
| Sugar Daisy | Tamriel | 795 | 2 | Night Eye / Restore Fatigue / Fortify Personality / Restore Speed | herb | Elsweyr | smells faintly of sugar, and only grows within the caves of Elsweyr | art/sugar-daisy.png |
| Turmeric | Tamriel | 796 | 1 | Restore Endurance / Resist Common Disease / Fire Shield / Weakness to Fire | herb | Elsweyr, the Bay | found in Elsweyr and the Systres. It is ground into a deep orange-yellow powder that is used as a spice | art/turmeric.png |
| Gleamblossom | Tamriel | 797 | 4 | Resist Magicka / Drain Willpower / Restore Health / Paralyze | herb | Valenwood, Skyrim | found mainly within the Forgotten Vale in Skyrim. There have also been rare samples found in Valenwood caves | art/gleamblossom.png |
| Fluster Fume | Tamriel | 798 | 3 | Drain Intelligence / Blind / Chameleon / Detect Animal | herb | Valenwood | native to Valenwood with a wide variety of alchemical applications ... confusion-inspiring properties | art/fluster-fume.png |
| Flytrap | Tamriel | 799 | 4 | Fortify Personality / Restore Personality / Drain Willpower / Detect Animal | herb | Valenwood | Valenwood flytraps are very rare, and their leaves are used as a powerful aphrodisiac | art/flytrap.png |
| Nereid's Smile | Tamriel | 800 | 2 | Light / Swift Swim / Water Breathing / Fortify Personality | herb | Valenwood | a blue, fluorescent flower that grows in the Greenshade | art/nereids-smile.png |
| Clam Gall | Tamriel | 801 | 3 | Resist Magicka / Drain Speed / Weakness to Fire / Drain Health | herb, fishing | Summerset | found in Giant Clams on the beaches of Summerset Isle | art/clam-gall.png |
| Rose-of-Archon | Tamriel | 802 | 5 | Fortify Personality / Restore Personality / Dispel / Fortify Maximum Magicka | herb | Summerset | sacred to the goddess Mara, these flowers are only found on Summerset within Archon's Grove | art/rose-of-archon.png |
| Sunbird Shrub | Tamriel | 803 | 2 | Resist Fire / Slowfall / Fire Shield / Light | herb | Summerset | vibrant red-orange flowers ... shares a name with the Sun Birds of Alinor | art/sunbird-shrub.png |
| Jarrin Root | Tamriel | 804 | 5 | Damage Health / Drain Magicka / Drain Fatigue / Drain Intelligence | herb, Alchemist | Hammerfell | a rare plant unique to the island of Stros M'Kai. It is extremely toxic | art/jarrin-root.png |
| Satakal's Blossom | Tamriel | 805 | 4 | Detect Enchantment / Drain Intelligence / Fortify Willpower / Shadow | herb | Hammerfell | a rare flower found in the Alik'r Desert. It's known for its hallucinogenic properties ... used by the Ash'abah in rituals | art/satakals-blossom.png |
| Arabesque Nut | Tamriel | 806 | 1 | Restore Fatigue / Fortify Fatigue / Restore Strength / Fortify Endurance | herb | Hammerfell | growing wild in the Hammerfell mountains ... often the only nourishment of adventurers | art/arabesque-nut.png |
| Angelica | Tamriel | 807 | 1 | Cure Common Disease / Cure Paralyzation / Resist Poison / Restore Endurance | herb | Hammerfell | known among the inhabitants of Hammerfell as a delicacy when crystalised. It also has medical uses | art/angelica.png |
| Shamrock | Tamriel | 808 | 2 | Fortify Luck / Restore Luck / Detect Key / Fortify Agility | herb | High Rock | most commonly associated with the city of Camlorn in High Rock. They are considered lucky ... the "Luck of the Iliac" | art/shamrock.png |
| Crimson Moonflower | Tamriel | 809 | 4 | Poison / Detect Enchantment / Fortify Maximum Magicka / Fortify Intelligence | dungeon | High Rock | a slightly poisonous flower with a spicy aroma that can only be found in Ayleid ruins in Rivenspire | art/crimson-moonflower.png |
| Echatere Moss | Tamriel | 810 | 2 | Resist Frost / Frost Shield / Fortify Endurance / Fortify Health | herb | High Rock | grows in Wrothgar ... thrives in freezing temperatures. Believed to be quite healthy | art/echatere-moss.png |
| Dragon's Tongue | Tamriel | 811 | 2 | Resist Fire / Damage Health / Restore Health / Fire Shield | herb | Cyrodiil, Skyrim | Dragon's Tongue flowers grow in Cyrodiil and Skyrim, and are valued for their fire resistance | art/dragons-tongue.png |
| Foxglove Nectar | Tamriel | 812 | 2 | Resist Poison / Free Action / Restore Luck / Resist Common Disease | herb | Cyrodiil | very common in the Nibenay Valley region of Cyrodiil | art/foxglove-nectar.png |
| Lavender | Tamriel | 813 | 1 | Restore Personality / Fortify Willpower / Restore Health / Drain Luck | herb | Cyrodiil, Skyrim | found abundantly in the Nibenay Basin in Cyrodiil. In Skyrim, lavender flourishes in tundra | art/lavender.png |

**Two pairs share their four effects**, as they do in Morrowind: Meadow Rye and Nirthfly Stalks, Bittergreen and
Wolfsbane Petals. Each pair lives in different places.

**Left out:**

- Alit Hide, Guar Hide, Kagouti Hide, Netch Leather, Shalk Resin: Morrowind beasts the game lacks.
- Kwama Cuttle, Kwama Eggs, Scrib Jelly, Scrib Jerky, Scuttle: Kwama and Scrib the game lacks.
- Racer Plumes, Hound Meat, Durzog Meat, Grahl Eyeball, Horker Tusk: creatures the game lacks (Racer Plumes live on as Harpy Feathers).
- Ash Salts, Corprus Weepings, Corprusmeat, Human Flesh, Ghoul Heart: the Sixth House and the Blight; Ghoul Heart lives on as Ghoul's Tongue.
- Heartwood: a Master's-work catalyst; Spriggans keep it for Logging.
- Snow Bear Pelt, Snow Wolf Pelt: one Wolf Pelt and one Bear Hide stand for them.
- Meteor Slime, Roland's Tear, Treated Bittergreen, Unripened Belladonna, quest hearts and hides: quest items and variants.
- Black Pearl, Iridescent Pearl: Fishing's finds keep their own use.

## Where they live

| Province | Homed there | Found nowhere else |
|---|---|---|
| High Rock | 30 | Clover, Yellow Rose, Werewolf's Blood, Spider's Venom, Shamrock, Crimson Moonflower, Echatere Moss |
| Hammerfell | 30 | Sapphire, White Poppy, Aloe, Fig, Small Scorpion Stinger, Jarrin Root, Satakal's Blossom, Arabesque Nut, Angelica |
| Skyrim | 33 | Turquoise, Mercury, Raw Stalhrim, Gravetar, Belladonna Berries, Holly Berries |
| Morrowind | 48 | Adamantium Ore, Bittergreen Petals, Black Anther, Chokeweed, Comberry, Corkbulb Root, Fire Petal, Gold Kanet, Green Lichen, Hackle-Lo Leaf, Heather, Marshmerrow, Red Lichen, Roobrush, Stoneflower Petals, Wickwheat, Willow Anther, Golden Sedge Flowers, Horn Lily Bulb, Lloramor Spines, Meadow Rye, Nirthfly Stalks, Noble Sedge Flowers, Scrib Cabbage, Sweetpulp, Timsa-Come-By Flowers |
| Summerset | 11 | Sload Soap, Powdered Mother of Pearl, Salloweed, Clam Gall, Rose-of-Archon, Sunbird Shrub |
| Valenwood | 12 | Jade, Basilisk's Eye, Fluster Fume, Flytrap, Nereid's Smile |
| Elsweyr | 14 | Springmint, Blue Poppy, Arkay's Lash, Sugar Daisy |
| Black Marsh | 18 | Bamboo, Hist Sap, Dragonthorn, Seriweed, Xthari, Hist Bulb |
| Cyrodiil | 17 | Unicorn Horn, Bergamot, Foxglove Nectar |

"Everywhere" ingredients are not counted. How each source learns its homes:

- **Herbs** grow by province and climate, at their rarity: see "Herbs grow where lore puts them" below.
- **Foes** carry their own parts: see "Every foe carries its own part" below.
- **Skinning** is unchanged: Hunting's hides, and the tooth, venom, stinger or scale its rows give (`src/net/professionLaw.js`
  `HIDES`), on top of what the body holds.
- **Veins.** Raw Stalhrim is a rare Skyrim vein (`REGIONAL_MATERIALS`), on Skyrim's mountains at 1 in 20.
- **Alchemists.** Online the game server rolls an Alchemist's stock in its region. An ingredient is stocked at its
  homes by Daggerfall's law, and elsewhere a quarter as often at twice the price (`src/systems/alchemistStock.js`).
- **Dungeons.** Bonemeal and Gravedust in tombs, Scrap Metal in Dwemer ruins, the Grandmaster apparatus where named
  (`src/systems/loot/dungeonFinds.js`).
- **The Apothecaries' counter** is unchanged: its 17 reagents, everywhere.

## Every foe carries its own part

A foe's body holds its own ingredient: a rat its meat, a ghost its ectoplasm, a Daedroth its skin and heart. No foe
carries a random plant or another creature's part.

**What closes,** online, on the game server's bodies; offline keeps DFU's loot. Each foe's random plants, P1 and P2
of its DFU loot key, 1 to 10 in a hundred each (`src/systems/loot/loot.js` `LOOT_MATRICES`, and `RRI_LOOT_MATRICES`).
Its random creature parts, C1 to C3, which `CREATURE_INGREDIENT_THEME` narrows for 13 foes today. Their dice still
roll and mint nothing, so the loot after them rolls as before. A dungeon pile keeps its plant dice, but each plant it
mints is drawn from the place's herb table, as a foe's herb is.

**A part's chance** is set by its rarity. A boss doubles it, to at most 50 in 100:

| Part's tier | Chance on the body |
|---|---|
| 1 (Common) | 40 in 100 |
| 2 (Uncommon) | 25 in 100 |
| 3 (Rare) | 15 in 100 |
| 4 (Very rare) | 10 in 100 |
| 5 (Fabled) | 5 in 100 |

The bosses: Orc Warlord, Ancient Vampire, Daedra Lord, Ancient Lich, Vengeful King Lysandus, Dwarven Dragon.
Gravetar drops in Skyrim only. Each part rolls on its own, after the loot key's rolls.

**A foe's herb** is drawn from the herb table of the ground where it falls (below), its rarities and all; a dungeon's
foe takes the ground above it. No Herbalism rank is needed to loot one. Who carries one:

- **Spirits of the wild** (Spriggans, Nymphs, Will-o'-wisps): 25 in 100.
- **Folk of the wild** (Healers, Rangers, Druids, Witch Defenders, Orc Shamans, Centaurs, Lizard Men): 10 in 100.
- **Other people,** Orcs and Goblins: 2 in 100.
- **Beasts, the dead, Daedra and constructs:** never.

Online the game server draws a foe's herb by the gathering tables in force, as it reads them from the service
(`/v1/prof/tables`).

**What it brings,** from 240,391 live kills over 2,317 character-days (5 to 18 December), for each 100 character-days:

| | Today | By this design |
|---|---|---|
| Herbs from foes | 290 | 131 |
| Creature parts from foes | 459 | 2,064 |

The most found: Rat Meat 315, Small Tooth 305, Bonemeal 220, Orc's Blood 180, Gravedust 152, Ectoplasm 131. The rarest: Ichor 4, Scrap Metal 3, Dreugh Wax 2, Gorgon Snake 1.

**Every foe,** with its live kills:

| Foe | Kind | Kills | Its parts | Carries a herb | Carries a potion |
|---|---|---|---|---|---|
| Rat | Beast | 18,261 | Rat Meat 40% | never | never |
| Imp | Daedra | 2,413 | Daedra's Heart 5% | never | never |
| Spriggan | Spirit | 50 | none | 25% | never |
| Giant Bat | Beast | 10,790 | Small Tooth 40% | never | never |
| Grizzly Bear | Beast | 1,957 | Big Tooth 40% | never | never |
| Sabretooth Tiger | Beast | 2,028 | Big Tooth 40% | never | never |
| Spider | Beast | 5,899 | Spider's Venom 25% | never | never |
| Orc | Person | 10,501 | Orc's Blood 25% | 2% | never |
| Centaur | Monster | 1,030 | Nymph Hair 15% | 10% | never |
| Werewolf | Monster | 1,739 | Werewolf's Blood 25% | never | never |
| Nymph | Spirit | 128 | Nymph Hair 15% | 25% | never |
| Slaughterfish | Beast | 1,797 | Small Tooth 40% | never | never |
| Orc Sergeant | Person | 2,364 | Orc's Blood 25% | 2% | never |
| Harpy | Monster | 1,921 | Gryphon's Feather 15% | never | never |
| Wereboar | Monster | 612 | Wereboar's Tusk 25% | never | never |
| Skeletal Warrior | Undead | 5,987 | Bonemeal 40%, Gravetar 15% | never | never |
| Giant | Monster | 2,788 | Giant's Blood 15% | never | never |
| Zombie | Undead | 5,436 | Gravedust 40%, Ghoul's Tongue 25% | never | never |
| Ghost | Undead | 6,234 | Ectoplasm 25% | never | never |
| Mummy | Undead | 3,374 | Mummy Wrappings 25%, Gravedust 40% | never | never |
| Giant Scorpion | Beast | 1,625 | Giant Scorpion Stinger 25% | never | never |
| Orc Shaman | Person | 1,025 | Orc's Blood 25% | 10% | 30% |
| Gargoyle | Construct | 771 | Lodestone 25% | never | never |
| Wraith | Undead | 5,606 | Wraith Essence 15% | never | never |
| Orc Warlord (boss) | Person | 1,383 | Orc's Blood 50% | 2% | never |
| Frost Daedra | Daedra | 843 | Frost Salts 10%, Daedra's Heart 5% | never | never |
| Fire Daedra | Daedra | 807 | Fire Salts 10%, Daedra's Heart 5% | never | never |
| Daedroth | Daedra | 1,744 | Daedra Skin 10%, Daedra's Heart 5% | never | never |
| Vampire | Undead | 4,066 | Vampire Dust 5% | never | never |
| Daedra Seducer | Daedra | 1,689 | Void Salts 5%, Daedra's Heart 5% | never | never |
| Ancient Vampire (boss) | Undead | 1,189 | Vampire Dust 10% | never | never |
| Daedra Lord (boss) | Daedra | 1,256 | Daedra's Heart 10%, Void Salts 10% | never | never |
| Lich | Undead | 1,149 | Lich Dust 5%, Ectoplasm 25% | never | 30% |
| Ancient Lich (boss) | Undead | 893 | Lich Dust 10%, Ectoplasm 50% | never | 60%, 2 potions |
| Dragonling | Monster | 938 | Fairy Dragon's Scales 15% | never | never |
| Fire Atronach | Daedra | 500 | Fire Salts 10% | never | never |
| Iron Atronach | Daedra | 519 | Iron 40% | never | never |
| Flesh Atronach | Daedra | 325 | Ichor 25% | never | never |
| Ice Atronach | Daedra | 564 | Frost Salts 10% | never | never |
| Dreugh | Monster | 391 | Dreugh Wax 10% | never | never |
| Lamia | Monster | 313 | Snake Venom 40% | never | never |
| Mage | Person | 2,355 | none | 2% | 30% |
| Spellsword | Person | 2,029 | none | 2% | 30% |
| Battlemage | Person | 4,587 | none | 2% | 30% |
| Sorcerer | Person | 1,271 | none | 2% | 30% |
| Healer | Person | 2,067 | none | 10% | 30% |
| Nightblade | Person | 9,247 | none | 2% | 30% |
| Bard | Person | 679 | none | 2% | never |
| Burglar | Person | 3,631 | none | 2% | never |
| Rogue | Person | 9,386 | none | 2% | never |
| Acrobat | Person | 159 | none | 2% | never |
| Thief | Person | 13,674 | none | 2% | never |
| Assassin | Person | 4,721 | none | 2% | never |
| Monk | Person | 553 | none | 2% | never |
| Archer | Person | 4,421 | none | 2% | never |
| Ranger | Person | 374 | none | 10% | never |
| Barbarian | Person | 4,592 | none | 2% | never |
| Warrior | Person | 4,954 | none | 2% | never |
| Knight | Person | 11,855 | none | 2% | never |
| City Watch | Person | 811 | none | 2% | never |
| Goblin | Person | 1,811 | none | 2% | never |
| Homunculus | Daedra | 368 | Daedra's Heart 5% | never | never |
| Lizard Man | Person | 491 | none | 10% | never |
| Lizard Warrior | Person | 186 | none | 10% | never |
| Bat | Beast | 5,093 | Small Tooth 40% | never | never |
| Medusa | Monster | 133 | Gorgon Snake 15% | never | never |
| Wolf | Beast | 3,027 | Medium Tooth 40% | never | never |
| Snow Wolf | Beast | 301 | Medium Tooth 40% | never | never |
| Hell Hound | Daedra | 979 | Fire Salts 10% | never | never |
| Grotesque | Construct | 362 | Lodestone 25% | never | never |
| Skeletal Soldier | Undead | 1,662 | Bonemeal 40%, Gravetar 15% | never | never |
| Dog | Beast | 849 | Medium Tooth 40% | never | never |
| Nymph (Expansion) | Spirit | no kills yet | Nymph Hair 15% | 25% | never |
| Minotaur | Monster | 435 | Ivory 25% | never | never |
| Iron Golem | Construct | 461 | Iron 40% | never | never |
| Blood Spider | Beast | 1,167 | Spider's Venom 25% | never | never |
| Troll | Monster | 1,240 | Troll's Blood 15% | never | never |
| Gloom Wraith | Undead | 389 | Wraith Essence 15% | never | never |
| Faded Ghost | Undead | 1,645 | Ectoplasm 25% | never | never |
| Vengeful King Lysandus (boss) | Undead | no kills yet | Ectoplasm 50%, Wraith Essence 30% | never | never |
| Fire Daemon | Daedra | 1,034 | Fire Salts 10%, Daedra's Heart 5% | never | never |
| Ghoul | Undead | 1,367 | Ghoul's Tongue 25% | never | never |
| Boar | Beast | 1,587 | Medium Tooth 40% | never | never |
| Land Dreugh | Monster | 177 | Dreugh Wax 10% | never | never |
| Mountain Lion | Beast | 1,143 | Big Tooth 40% | never | never |
| Mudcrab | Beast | 773 | Crab Meat 40% | never | never |
| Ogre | Monster | 1,157 | Big Tooth 40% | never | never |
| Will-o'-wisp | Spirit | 1,290 | Ectoplasm 25% | 25% | never |
| Ice Golem | Construct | 276 | Frost Salts 10% | never | never |
| Dremora Churl | Daedra | 1,876 | Daedra's Heart 5% | never | never |
| Stone Golem | Construct | 326 | Lodestone 25% | never | never |
| Dire Ghoul | Undead | 758 | Ghoul's Tongue 25% | never | never |
| Scamp | Daedra | 2,077 | Scamp Skin 25% | never | never |
| Centurion Sphere | Construct | 299 | Scrap Metal 15% | never | never |
| Steam Centurion | Construct | 162 | Scrap Metal 15% | never | never |
| Druid | Person | 256 | none | 10% | 30% |
| Guard | Person | 94 | none | 2% | never |
| Knight Rider | Person | no kills yet | none | 2% | never |
| Rogue Rider | Person | 1,203 | none | 2% | never |
| Necromancer Acolyte | Person | 2,657 | Bonemeal 40% | 2% | 30% |
| Rogue Druid | Person | 163 | none | 10% | 30% |
| Bounty Hunter | Person | 1,181 | none | 2% | never |
| Royal Knight | Person | 356 | none | 2% | never |
| Thief Rider | Person | 202 | none | 2% | never |
| Necromancer Glaivier | Person | 1,706 | Bonemeal 40% | 2% | 30% |
| Necromancer Assassin | Person | 750 | Bonemeal 40% | 2% | 30% |
| Dark Slayer | Person | 99 | none | 2% | never |
| Witch Defender | Person | 516 | none | 10% | 30% |
| Spellsword Rider | Person | no kills yet | none | 2% | 30% |
| Archer Rider | Person | 50 | none | 2% | never |
| Dwarven Dragon (boss) | Construct | no kills yet | Scrap Metal 30% | never | never |

People carry no part of their own: their find is the herb of the place. A beast's hide stays Hunting's, so a wolf's
body holds its tooth and a hunter skins its pelt.

**Built** in the first foes session, with these choices the design left open:

- A body's parts and herb come after its loot cap, and the cap grows by what they add, so the cap never takes one
  and a player's bonus keeps its room.
- A carried herb is drawn in or out of season: it was picked before.
- The Dragonling's second body (Dragonling_Alternate) carries the Dragonling's scales.
- Each room thread reads the tables in force from the service with an ask the grant key signs
  (`/v1/gs/gather-tables`). With no read yet, or no key, the code's own tables stand.
- A body in open country lies on its own map pixel. An abyss past the Bay lies on its pit's ground, as its page says.
- A page rolls a room as the server does: the same ground, by the tables in force when the container was minted. A
  room the server does not judge gives the same herbs.

**Built** in the second foes session, with these choices the design left open:

- Raw Stalhrim stands on Skyrim's mountains alone, as its main source, at tier 5's 1 in 20.
- "Rarely, dearer" is a quarter of the stock chance at twice the price. The Bay's regions read their side's province.
- An Alchemist sells Sload Soap, Powdered Mother of Pearl and Jarrin Root, and its counter holds the four Apprentice
  apparatus. Journeyman and Master wait for the graded shelves, which say which Alchemists are better.
- Daggerfall has no Dwemer ruin: a Mine in Scrap Metal's homes stands for one, and a Ruined Castle in High Rock for
  Rivenspire's Ayleid ruins, which hold Crimson Moonflower.
- A pile's ingredient comes at its tier's chance, as a body's part. A Grandmaster apparatus is 5 piles in 1,000.
- Every ingredient now has a Stores key, so a found one can be mixed: the 27 found ones are `ingredient:` rows in
  the Essences, at their mixing tier, in the market's catalogue. A writ still prices a potion by gathered goods
  alone, so its pay is the same.

## Herbs grow where lore puts them

A Herbalism patch is one herb, drawn on the ground with its own picture, and named for it on the menu and the
Overworld ("Bittergreen Petals"). Daggerfall's 25 plants keep their item pictures (TEXTURE.254), as patches do today, and
Resin keeps Forestry's. The other 77 use their found pictures: one picture serves the bag and the ground, as Daggerfall's
own ingredients do.

**Where.** Each herb lists its provinces and the climates it grows on, from UESP's lore. It grows in every zone of
those provinces on those climates (`src/world/tamriel/tamrielBiomes.js` `BIOMES`: 44 zones past the Bay). The Bay's
High Rock and Hammerfell keep today's tables and gain their natives as equals. A province's herbs draw only on ground
the game server read, as home herbs do today. Unread ground draws the everywhere herbs, at most Uncommon.

**Rarity.** A patch draws one herb by its own weight. Past the Bay a province's own herb counts
3 times an everywhere herb, so a province looks like itself.

| Rarity | Weight | Herbalism to pick | Herbs |
|---|---|---|---|
| Common | 40 | rank 0 | 40 |
| Uncommon | 20 | rank 10 | 36 |
| Rare | 8 | rank 25 | 15 |
| Very rare | 3 | rank 40 | 9 |
| Fabled | 1 | rank 55 | 3 |

A departure: today a patch draws a tier first, then a herb in it, and a home herb on its own 1-in-6 roll. That made
a lone Uncommon more common than each of twelve Commons beside it.

**Seasons** stay as they are: flowers, petals and berries are bare in winter; roots, lichens, fungi, mosses and saps
stand all year.

**Staff** tune it on the Gathering tab: each region's herbs with their rarities, weights and climates, each climate's
everywhere herbs. The tables' versions work as today (`server-account/src/gatherTables.js`).

**Built** in the first herbs session, with these choices the design left open:

- A region's row of a herb stands in for its climate's row of it, so no herb is drawn twice.
- A patch whose first draw is bare in the season draws again among what is in season. A Seasonal Eye keeps it.
- A herb is worth 40 over its rarity's weight: 1, 2, 5, 13 and 40. A region's Court writs ask herbs up to Rare.
- White Rose, White Poppy and Golden Poppy leave the Bay's tables for their homes past it. Red and Yellow Berries
  are Common; White Rose and White Poppy are Uncommon.
- A new herb has its own Stores row (`herb:745`). Resin from a patch is Forestry's (`wood:resin`).
- A staff save refuses a herb row by chance; a read drops one.

The second session made each patch draw its herb's own picture, the found ones cropped to the plant so a patch stands
on the ground, and gave the Gathering tab a filter by name. The menu, the prompt and the Overworld name a patch for
its herb.

**A limit:** the game server reads a pixel's region and climate, not its zone. Two zones of one province on one
climate share a table: the Grazelands and the Ascadian Isles are both Morrowind woodland.

| Province | Zones | Its herbs | Found nowhere else | Rarest |
|---|---|---|---|---|
| High Rock | 4 | 8 | Clover, Yellow Rose, Shamrock, Echatere Moss | Nirnroot (Very rare) |
| Hammerfell | 4 | 14 | White Poppy, Aloe, Fig, Jarrin Root, Satakal's Blossom, Arabesque Nut, Angelica | Jarrin Root (Fabled) |
| Skyrim | 5 | 12 | Belladonna Berries, Holly Berries | Wolfsbane Petals (Very rare) |
| Morrowind | 10 | 39 | Bittergreen Petals, Black Anther, Chokeweed, Comberry, Corkbulb Root, Fire Petal, Gold Kanet, Green Lichen, Hackle-Lo Leaf, Heather, Marshmerrow, Red Lichen, Roobrush, Stoneflower Petals, Wickwheat, Willow Anther, Golden Sedge Flowers, Horn Lily Bulb, Lloramor Spines, Meadow Rye, Nirthfly Stalks, Noble Sedge Flowers, Scrib Cabbage, Sweetpulp, Timsa-Come-By Flowers | Black Rose (Rare) |
| Summerset | 3 | 7 | Powdered Mother of Pearl, Salloweed, Clam Gall, Rose-of-Archon, Sunbird Shrub | Rose-of-Archon (Fabled) |
| Valenwood | 4 | 8 | Fluster Fume, Flytrap, Nereid's Smile | Moon Sugar (Very rare) |
| Elsweyr | 4 | 9 | Springmint, Blue Poppy, Arkay's Lash, Sugar Daisy | Moon Sugar (Very rare) |
| Black Marsh | 4 | 16 | Bamboo, Hist Sap, Dragonthorn, Seriweed, Xthari, Hist Bulb | Hist Sap (Fabled) |
| Cyrodiil | 6 | 12 | Bergamot, Foxglove Nectar | Wolfsbane Petals (Very rare) |

**Every herb.** "Best" is its share of patches on its best ground.

| Herb | Rarity | Grows in | Best | Winter |
|---|---|---|---|---|
| Ampoule Pod | Common | Morrowind: the Bitter Coast; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 10 | stands |
| Angelica | Common | Hammerfell: the Abecean Coast, the Dragontail Mountains; the Bay's Hammerfell (mountain, subtropical) | 1 in 3 | stands |
| Arabesque Nut | Common | Hammerfell: the Alik'r Desert, the Abecean Coast; the Bay's Hammerfell (desert, subtropical) | 1 in 3 | stands |
| Ash Yam | Common | Skyrim: the Frozen Coast, the Tundra Plains, the Pinewoods, the Reach, the High Peaks; Morrowind: the Ashlands, the Grazelands, Red Mountain, the Ascadian Isles, Stonefalls, Deshaan, the Telvanni Peninsula, the Velothi Foothills, the Velothi Mountains | 1 in 5 | stands |
| Black Anther | Common | Morrowind: the Grazelands, the Ascadian Isles | 1 in 16 | bare |
| Bungler's Bane | Common | Morrowind: the Bitter Coast; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 10 | stands |
| Chokeweed | Common | Morrowind: the Grazelands, the Ascadian Isles, the Bitter Coast | 1 in 12 | stands |
| Clover | Common | High Rock: Bangkorai, the Northpoint Coast; the Bay's High Rock (woodland, mountain woods) | 1 in 4 | stands |
| Comberry | Common | Morrowind: the Grazelands, the Ascadian Isles, Deshaan, the Telvanni Peninsula | 1 in 11 | bare |
| Corkbulb Root | Common | Morrowind: the Grazelands, the Ascadian Isles, the Bitter Coast | 1 in 12 | stands |
| Gold Kanet | Common | Morrowind: the Ashlands, the Grazelands, Red Mountain, the Ascadian Isles, Stonefalls, the Velothi Foothills, the Velothi Mountains | 1 in 7 | bare |
| Green Berries | Common | Everywhere, on rainforest, mountain woods ground | 1 in 4 | bare |
| Green Leaves | Common | Everywhere, on swamp, woodland ground | 1 in 6 | stands |
| Green Lichen | Common | Morrowind: the Bitter Coast, Deshaan, the Telvanni Peninsula | 1 in 11 | stands |
| Heather | Common | Morrowind: the Grazelands, the Ascadian Isles | 1 in 16 | bare |
| Holly Berries | Common | Skyrim: the Frozen Coast, the Reach, the High Peaks | 1 in 6 | bare |
| Hypha Facia | Common | Morrowind: the Bitter Coast; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 10 | stands |
| Kresh Fiber | Common | Everywhere, on mountain, woodland, desert ground | 1 in 4 | stands |
| Lavender | Common | Skyrim: the Tundra Plains, the Pinewoods; Cyrodiil: the Nibenay Valley, the Gold Coast, the Jerall Highlands | 1 in 3 | bare |
| Luminous Russula | Common | Everywhere, on swamp, rainforest, haunted woodland ground | 1 in 6 | stands |
| Marshmerrow | Common | Morrowind: the Bitter Coast | 1 in 12 | stands |
| Meadow Rye | Common | Morrowind: the Grazelands, the Ascadian Isles, Deshaan, the Telvanni Peninsula | 1 in 11 | bare |
| Muck | Common | Morrowind: the Bitter Coast; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 10 | stands |
| Pine Branch | Common | High Rock: the Wrothgarian Mountains, Bangkorai; Skyrim: the Frozen Coast, the Tundra Plains, the Pinewoods, the Reach, the High Peaks; the Bay's High Rock (mountain, mountain woods); the Bay's Hammerfell (mountain) | 1 in 3 | stands |
| Red Berries | Common | Everywhere, on woodland ground | 1 in 11 | bare |
| Red Flowers | Common | Everywhere, on rainforest, woodland ground | 1 in 6 | bare |
| Roobrush | Common | Morrowind: the Ashlands, Red Mountain, Stonefalls, the Velothi Foothills, the Velothi Mountains | 1 in 7 | stands |
| Root Bulb | Common | Everywhere, on mountain, swamp ground | 1 in 5 | stands |
| Root Tendrils | Common | Everywhere, on swamp, mountain woods, haunted woodland ground | 1 in 6 | stands |
| Saltrice | Common | Morrowind: the Grazelands, the Ascadian Isles; Elsweyr: the Anequina Plains, the Pellitine Coast | 1 in 4 | bare |
| Scathecraw | Common | Skyrim: the Frozen Coast, the Reach, the High Peaks; Morrowind: the Ashlands, Red Mountain, Stonefalls, the Velothi Foothills, the Velothi Mountains | 1 in 6 | stands |
| Scrib Cabbage | Common | Morrowind: the Grazelands, the Ascadian Isles, Deshaan, the Telvanni Peninsula | 1 in 11 | stands |
| Spore Pod | Common | Morrowind: the Bitter Coast; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 10 | stands |
| Stoneflower Petals | Common | Morrowind: the Grazelands, the Ascadian Isles, Deshaan, the Telvanni Peninsula | 1 in 11 | bare |
| Turmeric | Common | Elsweyr: the Anequina Plains, the Pellitine Coast, the Tenmar Forest; the Bay's Hammerfell (rainforest, subtropical) | 1 in 3 | stands |
| Twigs | Common | Everywhere, on desert, mountain, haunted woodland ground | 1 in 4 | stands |
| Violet Coprinus | Common | Everywhere, on swamp, woodland, haunted woodland ground | 1 in 6 | stands |
| Wickwheat | Common | Morrowind: the Grazelands, the Ascadian Isles | 1 in 16 | bare |
| Yellow Berries | Common | Everywhere, on woodland ground | 1 in 11 | bare |
| Yellow Flowers | Common | Everywhere, on subtropical, woodland ground | 1 in 3 | bare |
| Aloe | Uncommon | Hammerfell: the Alik'r Desert, Craglorn, the Abecean Coast; the Bay's Hammerfell (desert, subtropical) | 1 in 5 | stands |
| Bamboo | Uncommon | Black Marsh: the Hist Swamps, the Shadowfen, Murkmire, Blackwood; the Bay's Hammerfell (rainforest, subtropical, swamp) | 1 in 5 | stands |
| Belladonna Berries | Uncommon | Skyrim: the Tundra Plains, the Pinewoods | 1 in 10 | bare |
| Bergamot | Uncommon | Cyrodiil: the Nibenay Valley, the Gold Coast | 1 in 10 | bare |
| Bittergreen Petals | Uncommon | Morrowind: the Grazelands, the Ascadian Isles, the Bitter Coast, Deshaan, the Telvanni Peninsula | 1 in 21 | bare |
| Black Lichen | Uncommon | Skyrim: the Frozen Coast, the Reach, the High Peaks; Morrowind: the Ashlands, Red Mountain, Stonefalls, the Velothi Foothills, the Velothi Mountains | 1 in 12 | stands |
| Bloat | Uncommon | Morrowind: the Bitter Coast; Valenwood: Greenshade; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 6 | stands |
| Blue Poppy | Uncommon | Elsweyr: the Anequina Badlands, the Anequina Plains, the Pellitine Coast | 1 in 4 | bare |
| Cactus | Uncommon | Hammerfell: the Alik'r Desert, Craglorn; Elsweyr: the Anequina Badlands; the Bay's Hammerfell (desert) | 1 in 4 | stands |
| Dragon's Tongue | Uncommon | Skyrim: the Tundra Plains, the Pinewoods; Cyrodiil: the Jerall Highlands | 1 in 6 | stands |
| Dragonthorn | Uncommon | Black Marsh: the Hist Swamps, the Shadowfen, Murkmire, Blackwood | 1 in 5 | stands |
| Echatere Moss | Uncommon | High Rock: the Wrothgarian Mountains; the Bay's High Rock (mountain) | 1 in 5 | stands |
| Fig | Uncommon | Hammerfell: the Abecean Coast; the Bay's Hammerfell (rainforest, subtropical) | 1 in 11 | stands |
| Fire Petal | Uncommon | Morrowind: the Ashlands, Red Mountain, Stonefalls, the Velothi Foothills, the Velothi Mountains | 1 in 14 | bare |
| Foxglove Nectar | Uncommon | Cyrodiil: the Nibenay Valley, the Gold Coast | 1 in 10 | bare |
| Ginkgo Leaves | Uncommon | Hammerfell: the Abecean Coast; Summerset: the Vine Coast; Cyrodiil: the Nibenay Jungle, the Colovian Jungle; the Bay's Hammerfell (rainforest) | 1 in 4 | stands |
| Hist Bulb | Uncommon | Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 20 | stands |
| Horn Lily Bulb | Uncommon | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 21 | stands |
| Nereid's Smile | Uncommon | Valenwood: Greenshade, Reaper's March | 1 in 2 | bare |
| Nirthfly Stalks | Uncommon | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 21 | stands |
| Noble Sedge Flowers | Uncommon | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 21 | bare |
| Palm | Uncommon | Hammerfell: the Alik'r Desert, Craglorn, the Abecean Coast; Black Marsh: Murkmire; the Bay's Hammerfell (desert, subtropical) | 1 in 5 | stands |
| Red Poppy | Uncommon | Hammerfell: the Abecean Coast; Cyrodiil: the Nibenay Valley, the Gold Coast; the Bay's High Rock (woodland) | 1 in 10 | bare |
| Red Rose | Uncommon | High Rock: the Northpoint Coast; Hammerfell: the Abecean Coast; the Bay's High Rock (woodland) | 1 in 10 | bare |
| Resin | Uncommon | Valenwood: Grahtwood, Malabal Tor; Cyrodiil: the Nibenay Jungle, the Colovian Jungle | 1 in 4 | stands |
| Shamrock | Uncommon | High Rock: Bangkorai, the Rivenspire Moors, the Northpoint Coast; the Bay's High Rock (woodland, mountain woods, haunted woodland) | 1 in 4 | stands |
| Somnalius Frond | Uncommon | Black Marsh: the Hist Swamps, the Shadowfen, Blackwood; Cyrodiil: Blackwood | 1 in 5 | stands |
| Sugar Daisy | Uncommon | Elsweyr: the Anequina Plains, the Pellitine Coast, the Tenmar Forest | 1 in 5 | bare |
| Sunbird Shrub | Uncommon | Summerset: the Vine Coast, Auridon, Eton Nir | 1 in 3 | bare |
| Sweetpulp | Uncommon | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 21 | bare |
| Timsa-Come-By Flowers | Uncommon | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 21 | bare |
| Trama Root | Uncommon | Skyrim: the Frozen Coast, the Reach, the High Peaks; Morrowind: the Ashlands, Red Mountain, Stonefalls, the Velothi Foothills, the Velothi Mountains | 1 in 12 | stands |
| White Poppy | Uncommon | Hammerfell: the Dragontail Mountains | 1 in 5 | bare |
| White Rose | Uncommon | High Rock: Bangkorai; Cyrodiil: the Nibenay Jungle, the Colovian Jungle, the Jerall Highlands | 1 in 5 | bare |
| Willow Anther | Uncommon | Morrowind: the Grazelands, the Ascadian Isles, the Bitter Coast | 1 in 25 | bare |
| Yellow Rose | Uncommon | High Rock: the Northpoint Coast; the Bay's High Rock (woodland) | 1 in 10 | bare |
| Arkay's Lash | Rare | Elsweyr: the Anequina Badlands, the Anequina Plains, the Pellitine Coast | 1 in 10 | bare |
| Arrowroot | Rare | Valenwood: Grahtwood, Malabal Tor, Reaper's March; Cyrodiil: the Nibenay Jungle, the Colovian Jungle | 1 in 6 | stands |
| Black Poppy | Rare | Hammerfell: the Dragontail Mountains; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood; the Bay's High Rock (haunted woodland) | 1 in 11 | bare |
| Black Rose | Rare | Morrowind: Deshaan, the Telvanni Peninsula; the Bay's High Rock (haunted woodland) | 1 in 11 | bare |
| Clam Gall | Rare | Summerset: the Vine Coast, Auridon | 1 in 10 | stands |
| Coda Flower | Rare | Morrowind: the Ashlands, Red Mountain, the Bitter Coast, Stonefalls, the Velothi Foothills, the Velothi Mountains; Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 35 | bare |
| Fluster Fume | Rare | Valenwood: Grahtwood, Malabal Tor, Greenshade | 1 in 11 | stands |
| Golden Poppy | Rare | Hammerfell: the Alik'r Desert, Craglorn, the Abecean Coast; Summerset: the Vine Coast, Auridon; Elsweyr: the Anequina Badlands, the Anequina Plains, the Pellitine Coast | 1 in 10 | bare |
| Golden Sedge Flowers | Rare | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 53 | bare |
| Hackle-Lo Leaf | Rare | Morrowind: the Grazelands, the Ascadian Isles | 1 in 78 | stands |
| Lloramor Spines | Rare | Morrowind: Deshaan, the Telvanni Peninsula | 1 in 53 | stands |
| Nightshade | Rare | Everywhere, on woodland, haunted woodland, swamp, mountain woods ground | 1 in 21 | stands |
| Red Lichen | Rare | Morrowind: the Ashlands, Red Mountain, Stonefalls, Deshaan, the Telvanni Peninsula, the Velothi Foothills, the Velothi Mountains | 1 in 35 | stands |
| Salloweed | Rare | Summerset: the Vine Coast, Auridon | 1 in 10 | stands |
| Xthari | Rare | Black Marsh: the Hist Swamps, the Shadowfen, Murkmire, Blackwood | 1 in 14 | stands |
| Flytrap | Very rare | Valenwood: Grahtwood, Malabal Tor, Greenshade | 1 in 28 | stands |
| Gleamblossom | Very rare | Skyrim: the Frozen Coast, the Reach, the High Peaks; Valenwood: Grahtwood, Malabal Tor | 1 in 28 | stands |
| Moon Sugar | Very rare | Valenwood: Grahtwood, Malabal Tor, Reaper's March; Elsweyr: the Anequina Plains, the Pellitine Coast, the Tenmar Forest | 1 in 15 | stands |
| Nirnroot | Very rare | High Rock: Bangkorai, the Northpoint Coast; Skyrim: the Tundra Plains, the Pinewoods; Cyrodiil: the Nibenay Valley, Blackwood, the Gold Coast, the Jerall Highlands; the Bay's High Rock (woodland, mountain woods) | 1 in 31 | stands |
| Powdered Mother of Pearl | Very rare | Summerset: the Vine Coast, Auridon | 1 in 27 | stands |
| Satakal's Blossom | Very rare | Hammerfell: the Alik'r Desert, Craglorn; the Bay's Hammerfell (desert) | 1 in 33 | bare |
| Seriweed | Very rare | Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 132 | stands |
| Springmint | Very rare | Elsweyr: the Anequina Plains, the Pellitine Coast, the Tenmar Forest | 1 in 35 | stands |
| Wolfsbane Petals | Very rare | Skyrim: the Tundra Plains, the Pinewoods; Cyrodiil: the Jerall Highlands | 1 in 38 | bare |
| Hist Sap | Fabled | Black Marsh: the Hist Swamps, the Shadowfen, Blackwood | 1 in 397 | stands |
| Jarrin Root | Fabled | Hammerfell: the Alik'r Desert, the Dragontail Mountains; the Bay's Hammerfell (mountain, desert) | 1 in 109 | stands |
| Rose-of-Archon | Fabled | Summerset: Auridon | 1 in 144 | bare |

## Potions are bought, brewed or taken from casters

Only a spellcaster's body holds a potion. Alchemists, general stores and every hall's Buy Potions sell potions, each
as good as the seller's quality and its town.

**What closes.** Every other way a potion is found today. Each door still draws its dice and mints nothing, so the loot
after it rolls as before. Both lanes read these files, so each door closes on the game server's rolls only, which
roll all online loot. Offline keeps DFU's.

| Where | What | Code |
|---|---|---|
| A looting foe | DFU's random potion | `src/systems/loot/loot.js` randomlyAddPotion |
| A dungeon pile | DFU's random potion | `src/systems/loot/loot.js` randomlyAddPotion |
| A looting foe and a deep pile | the Healing and Restore Power extras | `src/systems/healingSupply.js` installHealingSupply |
| A party room | Renown's bonus Healing and Restore Power | `src/systems/roomLoot.js` rollBonusSupplies |
| A searched container | a potion among the finds | `src/systems/searchables.js` searchMinters |
| A sunken wreck | Deep Waters' potion | `src/scenes/world.js` dwLootItem |

**What stays,** since none of it is found:

- A quest's own potion: its script names it as the quest's item or reward.
- The Lockpicking starting kit's potion (Roleplay & Realism: Items).
- DFU's potion recipes, which still drop for DFU's potion maker.
- Every potion already in a pack, chest or home, and every one a player brews.

**The grade,** the same for every seller. Its score is its building's quality, 1 to 20, plus a quarter of its town's
blocks, at most 16. A village is 4 blocks, a town 8 to 12, a city 30 to 64. Both come from the place and the
building, so a seller past the Bay grades the same way (`src/world/worldWide/worldPlaces.js` gives every place its
blocks).

| Grade | Score | Brews as | Restore Health | Restore Magicka | Fortify Health | Value |
|---|---|---|---|---|---|---|
| Novice | 0 to 11 | rank 10, INT 50, Luck 50, Mortar 0.5 | 13 | 7 | +1% for 20 s | 10 gold |
| Apprentice | 12 to 19 | rank 30, INT 50, Luck 50, Mortar 0.5 | 57 | 43 | +3% for 43 s | 20 gold |
| Journeyman | 20 to 27 | rank 50, INT 60, Luck 50, Mortar 1 | 141 | 101 | +8% for 128 s | 61 gold |
| Expert | 28 and up | rank 75, INT 70, Luck 50, Mortar 1.2 | 211 | 142 | +12% for 216 s | 104 gold |
| A player Master | | the Master above | 409 | 250 | +24% for 488 s | 171 gold |

No seller reaches a player Master, so brewing still pays. The Bay's sellers, from MAPS.BSA:

| Seller | Count | Novice | Apprentice | Journeyman | Expert |
|---|---|---|---|---|---|
| Alchemists | 1,065 | 211 | 305 | 395 | 154 |
| General stores | 7,303 | 3,245 | 2,490 | 1,238 | 330 |
| Temples that sell potions | 1,919 | 968 | 637 | 259 | 55 |

Every village, town and city has a general store, so Restore Health is sold everywhere. Alchemists, the only sellers
of the rest, are thinner:

| Places | Count | With an alchemist | Alchemists | Novice | Apprentice | Journeyman | Expert |
|---|---|---|---|---|---|---|---|
| Cities | 410 | 257 (63%) | 677 | 0 | 172 | 351 | 154 |
| Towns | 1,200 | 191 (16%) | 218 | 97 | 77 | 44 | 0 |
| Villages | 1,834 | 74 (4%) | 148 | 100 | 48 | 0 | 0 |
| Keeps | 843 | 22 (3%) | 22 | 14 | 8 | 0 | 0 |

**The shelves,** kept for the day as shelves are today. Online the game server rolls them, the temples' too
(`game-server/src/stockRolls.js`).

- **Alchemist:** the staples, Restore Health 2 + Prosperity/20 bottles (2 to 7), Restore Magicka and Restore Fatigue
  1 + Prosperity/34 (1 to 3), each cure one; and 2 + Prosperity/34 of its province's own (2 to 4), one bottle each. It
  replaces the daily Healing shelf (`src/systems/healingSupply.js` healingShelfCount) and Roleplay & Realism's random
  potions (`src/systems/roleplayRealismItems/rriKits.js` onShopShelfStocked).
- **General store:** Restore Health, 1 + quality/10 bottles (1 to 3), as its Healing shelf holds today. It replaces
  its daily Healing shelf (`src/systems/healingSupply.js` healingShelfCount).
- **A hall's Buy Potions** (the temples of Arkay, Zenithar, Mara, Akatosh, Dibella and Stendarr, and the Dark
  Brotherhood): the staples at the alchemist's counts, to its members, as Buy Potions sells today. It replaces Buy Potions' random DFU potions (`src/systems/shopStock.js` stockGuildPotions).
- **The staples** are Restore Health, Restore Magicka, Restore Fatigue, Cure Poison, Cure Common Disease.
- **The province's own** are drawn every day from the helpful effects two of the province's ingredients share. Each
  province has 33 to 43 of them, so a traveller finds new ones.
- **Prosperity** is the town economy's, 0 to 100 (`src/net/townEconLaw.js`): a busy town stocks more. The grade never
  moves with it, so a seller is always as good as you remember.
- **Price:** the potion's value through the counter, as any item. Online a potion stays an essential at half price.

**Casters carry potions.** A caster's body holds a potion more often than a looting foe's does today (about
9 in 100 at Renown 20). No other foe carries one.

| Caster | Chance of a potion |
|---|---|
| Plain | 30 in 100 |
| Elite | 45 in 100 |
| Champion or boss | 60 in 100, 2 potions |

**As strong as the foe is hard.** The foe's level sets the grade, brewed as a seller of that grade brews. An elite
steps up 1 grade, a champion or a boss 2. Every caster stops at Expert, the best shop's grade,
so only a player Master brews stronger. The Ancient Lich is a boss: it always rolls as a champion.

| Foe's level | Plain | Elite | Champion or boss | A plain one's Restore Health | And Restore Magicka |
|---|---|---|---|---|---|
| 1 to 9 | Novice | Apprentice | Journeyman | 13 | 7 |
| 10 to 19 | Apprentice | Journeyman | Expert | 57 | 43 |
| 20 to 29 | Journeyman | Expert | Expert | 141 | 101 |
| 30 and up | Expert | Expert | Expert | 211 | 142 |
| A player Master's, for comparison | | | | 409 | 250 |

**Who carries what.** Each family draws one potion by weight; the first is the most common:

| Family | Foes | Potions, by weight |
|---|---|---|
| Wizards | Mage, Spellsword, Battlemage, Sorcerer, Spellsword Rider | Restore Magicka 5, Restore Health 3, Fortify Intelligence 1, Fortify Maximum Magicka 1, Resist Magicka 1, Fortify Willpower 1 |
| Nightblades | Nightblade | Restore Magicka 3, Restore Health 3, Invisibility 2, Chameleon 2, Night Eye 1 |
| Necromancers | Necromancer Acolyte, Necromancer Glaivier, Necromancer Assassin | Restore Magicka 4, Restore Health 2, Night Eye 2, Fortify Willpower 1, Resist Common Disease 1, Resist Frost 1 |
| Healers | Healer | Restore Health 5, Cure Poison 2, Cure Common Disease 2, Restore Fatigue 2, Fortify Health 1 |
| The wise folk | Druid, Rogue Druid, Witch Defender, Orc Shaman | Restore Health 4, Restore Fatigue 3, Cure Poison 2, Resist Poison 1, Water Breathing 1, Night Eye 1 |
| Liches | Lich, Ancient Lich (boss) | Restore Magicka 4, Restore Health 2, Fortify Maximum Magicka 2, Resist Frost 2, Resist Magicka 1, Fortify Intelligence 1, Night Eye 1 |

**What it brings,** from 30,258 live caster kills (5 to 18 December). Every 100 character-days bring 490 potions,
against about 660 from every looting foe today. They come in 15% Novice, 19% Apprentice, 18% Journeyman, 48% Expert.
The live levels: 1 to 9 a fifth of caster kills, 10 to 19 a quarter, 20 to 29 a fifth, 30 and up the rest. Every
lich falls in 20 to 29; the Ancient Lich's kills count apart, as a boss's.

Online the game server rolls a caster's potion with its loot, from the foe's own level and marks.

**Built** in the first potion supply session, with these choices the design left open:

- The table's numbers come from each grade brewing with a full set of its tier's apparatus: a Novice the Apprentice
  Mortar and Pestle alone, then the Apprentice, Journeyman and Master sets (`src/net/potionGrades.js`).
- A champion's two potions each draw their own effect. An effect too weak at a grade would leave the draw; none is.
- A searched container whose slot drew a potion draws it again as another good, as it does for arrows.
- A caster's potions come with the body's own finds, after its loot cap, which grows by them.

**Built** in the second potion supply session, with these choices the design left open:

- Every hall that sells Buy Potions sells the staples, Dibella's, Stendarr's and the Dark Brotherhood's too: the files
  give all of them a potion seller. The temples of Akatosh are faction 92 in the files.
- The game server reads a seller's quality as the page stands its town: off the files where its key names no town
  pack, else under the packs, and past the Bay off the place host. A seat it cannot read sells as an Apprentice.
- Prosperity is the town's size and market cycle on the real day (`townProsperity`), and 50 where a place has no
  economy. The server does not read a seat's Standing, a raid, the players' share, sea lanes or the region's term.
- A general store's bottles read its building's quality. The province's own leave out the staples and any effect too
  weak at the seller's grade.
- A Journeyman seller sells the Journeyman apparatus, and an Expert the Master's too.

## Online only, for now

- **Online,** the account service decides a mix as it decides a brew: the goods spent, each roll, the count, the XP and
  the first-potion bonus, with a signed made word. A new table like `prof_brews` keeps each mix; another keeps each
  character's first potion of each effect.
- **A potion's record** carries its name, effects, magnitudes and durations, so the game server can check a drink
  as it does today and judge the new effects in vitals, combat and movement.
- **The apparatus** the service reads off the realm record's pack, as it reads Intelligence and Luck. A pack whose
  apparatus changed since the last save that landed is saved before the mix.
- **Offline stays DFU's,** as Professions' rule already says ("Online only; DFU's makers untouched"): DFU's potion
  maker and its twenty recipes, DFU's loot with its potions and random herbs, DFU's shops. Offline play makes no
  Alchemy potion and earns no Alchemy XP. Every closing in this design is made on the game server's rolls only.
- **An offline lane later** would add the page's own mix, roll and make, and close offline's drops as online's are.

## Art

Nothing is drawn or made by AI. Pictures are found online under free licences; edits are simple only.

- **Daggerfall's ingredients and the game's items** keep the icons they have.
- **New ingredients:** 93 of 93 have a picture from Wikimedia Commons: the real plant, or the nearest
  real look-alike, on a plain background or in an old botanical plate. Each is made to match Daggerfall's item
  pictures: cropped, the background cleared to see-through by a flood fill, scaled to at most 24 pixels with hard
  edges, and its colours set to Daggerfall's palette (ART_PAL). Some are also recoloured.
- **Apparatus:** Daggerfall's flask on a burner, flask with a bent neck and covered pot; the Mortar and Pestle is found.
- **Potions:** DFU's own potion pictures.
- **Licences:** public domain, CC0, CC BY and CC BY-SA only. CC BY and CC BY-SA need the author credited in the game;
  an edited CC BY-SA picture keeps that licence. A credits file ships with the pictures.

| Ingredient | Image | Author | Licence | Edits |
|---|---|---|---|---|
| Bonemeal | [Горсть костной муки 2014-05-07 13-57.jpg](https://commons.wikimedia.org/wiki/File:%D0%93%D0%BE%D1%80%D1%81%D1%82%D1%8C_%D0%BA%D0%BE%D1%81%D1%82%D0%BD%D0%BE%D0%B9_%D0%BC%D1%83%D0%BA%D0%B8_2014-05-07_13-57.jpg) | User:Аншарм | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette, recoloured |
| Crab Meat | [Paralithodes camtschaticus cheliped.jpg](https://commons.wikimedia.org/wiki/File:Paralithodes_camtschaticus_cheliped.jpg) | Rina Chen | CC0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Daedra Skin | [Fragment of a quiver (?) MET EG148.jpg](https://commons.wikimedia.org/wiki/File:Fragment_of_a_quiver_(%3F)_MET_EG148.jpg) | The Metropolitan Museum of Art | CC0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Dreugh Wax | [Pure Natural Beeswax Blocks.jpg](https://commons.wikimedia.org/wiki/File:Pure_Natural_Beeswax_Blocks.jpg) | Jack Soley | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Fire Salts | [Realgar-151586.jpg](https://commons.wikimedia.org/wiki/File:Realgar-151586.jpg) | Robert M. Lavinsky | CC BY-SA 3.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Frost Salts | [Blue halite (Prairie Evaporite Formation, Middle Devonian; Potash Saskatchewan-Lanigan Mine, Saskatchewan, Canada) 2.jpg](https://commons.wikimedia.org/wiki/File:Blue_halite_(Prairie_Evaporite_Formation,_Middle_Devonian;_Potash_Saskatchewan-Lanigan_Mine,_Saskatchewan,_Canada)_2.jpg) | James St. John | CC BY 2.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Void Salts | [Quartz-184660.jpg](https://commons.wikimedia.org/wiki/File:Quartz-184660.jpg) | Robert M. Lavinsky | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Gravedust | [Bone meal and meat meal.jpg](https://commons.wikimedia.org/wiki/File:Bone_meal_and_meat_meal.jpg) | Phu Thinh Co | CC BY-SA 2.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette, recoloured |
| Rat Meat | [13-09-01-kochtreffen-wien-Bi-frie-057.jpg](https://commons.wikimedia.org/wiki/File:13-09-01-kochtreffen-wien-Bi-frie-057.jpg) | Bi-frie (talk) | CC BY 3.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Scamp Skin | [Tarentola mauritanica shedding skin.jpg](https://commons.wikimedia.org/wiki/File:Tarentola_mauritanica_shedding_skin.jpg) | Daniela | CC BY-SA 2.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Scrap Metal | [Gears-th.JPG](https://commons.wikimedia.org/wiki/File:Gears-th.JPG) | VladimirZhV | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Vampire Dust | [San diego bay salt pile.jpg](https://commons.wikimedia.org/wiki/File:San_diego_bay_salt_pile.jpg) | Ruff tuff cream puff | CC0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette, recoloured |
| Raw Stalhrim | [Lazurite, calcite.jpg](https://commons.wikimedia.org/wiki/File:Lazurite,_calcite.jpg) | Parent Géry | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Sload Soap | [Savon Carrefour extra riche à l'huile d'avocat - 3.jpg](https://commons.wikimedia.org/wiki/File:Savon_Carrefour_extra_riche_%C3%A0_l%27huile_d%27avocat_-_3.jpg) | Lionel Allorge | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Gravetar | [2005-01-28-anthrazit koks.jpg](https://commons.wikimedia.org/wiki/File:2005-01-28-anthrazit_koks.jpg) | Winfried Mueller | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Ash Yam | [Wild tuber Buton Island.jpg](https://commons.wikimedia.org/wiki/File:Wild_tuber_Buton_Island.jpg) | David E Mead | CC0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Ampoule Pod | [Capsicum annuum (Guajillo) - dried.jpg](https://commons.wikimedia.org/wiki/File:Capsicum_annuum_(Guajillo)_-_dried.jpg) | ZooFari | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Bittergreen Petals | [Rose red on white background.jpg](https://commons.wikimedia.org/wiki/File:Rose_red_on_white_background.jpg) | Paolo Neo | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Black Anther | [WitteHeinrichFlora1868-037-Fritillaria meleagris.png](https://commons.wikimedia.org/wiki/File:WitteHeinrichFlora1868-037-Fritillaria_meleagris.png) | Abraham Jacobus Wendel | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Black Lichen | [Lichinella nigritella 19786.jpg](https://commons.wikimedia.org/wiki/File:Lichinella_nigritella_19786.jpg) | Jason Hollinger | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Bloat | [Calvatia craniiformis.JPG](https://commons.wikimedia.org/wiki/File:Calvatia_craniiformis.JPG) | Sindhu Ramchandran, the mushroom was identified by Mr Marco Della Maggiora, Italy | CC BY 2.5 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Bungler's Bane | [Atlas des champignons comestibles et vénéneux (Planche 50) BHL3270844.jpg](https://commons.wikimedia.org/wiki/File:Atlas_des_champignons_comestibles_et_v%C3%A9n%C3%A9neux_(Planche_50)_BHL3270844.jpg) | Dufour, L. | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Chokeweed | [Illustration by Jean Bernard, digitally enhanced by rawpixel-com 292.jpg](https://commons.wikimedia.org/wiki/File:Illustration_by_Jean_Bernard,_digitally_enhanced_by_rawpixel-com_292.jpg) | Rawpixel | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Coda Flower | [Daslook. Allium ursinum, zwellende bloemknop. 18-04-2022 (actm.) 04.jpg](https://commons.wikimedia.org/wiki/File:Daslook._Allium_ursinum,_zwellende_bloemknop._18-04-2022_(actm.)_04.jpg) | Agnes Monkelbaan | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Comberry | [Vaccinium vitis-idaea 2 RF.jpg](https://commons.wikimedia.org/wiki/File:Vaccinium_vitis-idaea_2_RF.jpg) | Robert Flogaus-Faust | CC BY 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Corkbulb Root | [CDC celery.jpg](https://commons.wikimedia.org/wiki/File:CDC_celery.jpg) | U.S. Centers for Disease Control and Prevention | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Fire Petal | [Naturalis Biodiversity Center - RMNH.ART.776 - Celosia argentea - Yūshi Ishizaki - Cock Blomhoff Collection - pencil drawing - water colour.jpg](https://commons.wikimedia.org/wiki/File:Naturalis_Biodiversity_Center_-_RMNH.ART.776_-_Celosia_argentea_-_Y%C5%ABshi_Ishizaki_-_Cock_Blomhoff_Collection_-_pencil_drawing_-_water_colour.jpg) | Ishizaki Yūshi | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Gold Kanet | [Yellow wildflower in Jordan Dandelion flower close-up Bright yellow flower in nature.jpg](https://commons.wikimedia.org/wiki/File:Yellow_wildflower_in_Jordan_Dandelion_flower_close-up_Bright_yellow_flower_in_nature.jpg) | Liyan Alsaideh14 | CC BY 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Green Lichen | [Flora Antarctica Plate CXCV.jpg](https://commons.wikimedia.org/wiki/File:Flora_Antarctica_Plate_CXCV.jpg) | Walter Hood Fitch | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette, recoloured |
| Hackle-Lo Leaf | [Aloe sp Blanco1.95.jpg](https://commons.wikimedia.org/wiki/File:Aloe_sp_Blanco1.95.jpg) | Francisco Manuel Blanco (O.S.A.) | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Heather | [204 Calluna vulgaris Salisb.jpg](https://commons.wikimedia.org/wiki/File:204_Calluna_vulgaris_Salisb.jpg) | Amédée Masclef | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Hypha Facia | [Brown-bracket-fungus-from-kottayam-kerala.jpg](https://commons.wikimedia.org/wiki/File:Brown-bracket-fungus-from-kottayam-kerala.jpg) | Deepugn | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Kresh Fiber | [Agave sisalana MHNT.BOT.2020.2.32.jpg](https://commons.wikimedia.org/wiki/File:Agave_sisalana_MHNT.BOT.2020.2.32.jpg) | Roger Culos | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Luminous Russula | [Bresadola - Russula carnicolor.png](https://commons.wikimedia.org/wiki/File:Bresadola_-_Russula_carnicolor.png) | Giacomo Bresadola | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Marshmerrow | [Typha latifolia — Flora Batava — Volume v10 clean.jpg](https://commons.wikimedia.org/wiki/File:Typha_latifolia_%E2%80%94_Flora_Batava_%E2%80%94_Volume_v10_clean.jpg) | Jan Kops | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Moon Sugar | [Candied sugar V1.jpg](https://commons.wikimedia.org/wiki/File:Candied_sugar_V1.jpg) | Poyraz 72 | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Muck | [Fulvic acid.jpg](https://commons.wikimedia.org/wiki/File:Fulvic_acid.jpg) | Alexignat | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Red Lichen | [Lichen Cladonia coccifera.jpg](https://commons.wikimedia.org/wiki/File:Lichen_Cladonia_coccifera.jpg) | Dmytro Leontyev | CC BY 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Roobrush | [Erica carnea Atlas Alpenflora.jpg](https://commons.wikimedia.org/wiki/File:Erica_carnea_Atlas_Alpenflora.jpg) | Anton Hartinger | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Saltrice | [Oryza sativa MHNT.BOT.2015.2.52.jpg](https://commons.wikimedia.org/wiki/File:Oryza_sativa_MHNT.BOT.2015.2.52.jpg) | Roger Culos | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Scathecraw | [Rumex patientia MHNT.BOT.2015.34.63.jpg](https://commons.wikimedia.org/wiki/File:Rumex_patientia_MHNT.BOT.2015.34.63.jpg) | Roger Culos | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Spore Pod | [Parelstuifzwam (Lycoperdon perlatum). Locatie, Hortus (Haren, Groningen) 03.JPG](https://commons.wikimedia.org/wiki/File:Parelstuifzwam_(Lycoperdon_perlatum)._Locatie,_Hortus_(Haren,_Groningen)_03.JPG) | Dominicus Johannes Bergsma | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Stoneflower Petals | [Saxifraga oppositifolia Atlas Alpenflora.jpg](https://commons.wikimedia.org/wiki/File:Saxifraga_oppositifolia_Atlas_Alpenflora.jpg) | Anton Hartinger | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Trama Root | [Ginger 2.jpg](https://commons.wikimedia.org/wiki/File:Ginger_2.jpg) | Tiia Monto | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Violet Coprinus | [Annie L. Prat (16085672293).jpg](https://commons.wikimedia.org/wiki/File:Annie_L._Prat_(16085672293).jpg) | Nova Scotia Archives | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Wickwheat | [Triticum turgidum subsp. turanicum MHNT.BOT.2015.2.35.jpg](https://commons.wikimedia.org/wiki/File:Triticum_turgidum_subsp._turanicum_MHNT.BOT.2015.2.35.jpg) | Roger Culos | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Willow Anther | [Willow catkin 2 aka.jpg](https://commons.wikimedia.org/wiki/File:Willow_catkin_2_aka.jpg) | André Karwath aka Aka | CC BY-SA 2.5 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Golden Sedge Flowers | [Carex flava - Niitvälja.jpg](https://commons.wikimedia.org/wiki/File:Carex_flava_-_Niitv%C3%A4lja.jpg) | Ivar Leidus | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Horn Lily Bulb | [2020-11-24 14 54 11 A Red Oxford Tulip bulb in the Franklin Farm section of Oak Hill, Fairfax County, Virginia.jpg](https://commons.wikimedia.org/wiki/File:2020-11-24_14_54_11_A_Red_Oxford_Tulip_bulb_in_the_Franklin_Farm_section_of_Oak_Hill,_Fairfax_County,_Virginia.jpg) | Famartin | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Lloramor Spines | [Echinocactus platyacanthus 2025 May 3.jpg](https://commons.wikimedia.org/wiki/File:Echinocactus_platyacanthus_2025_May_3.jpg) | Nesnad | CC BY 4.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Meadow Rye | [Secale cereale MHNT.BOT.2015.2.40.jpg](https://commons.wikimedia.org/wiki/File:Secale_cereale_MHNT.BOT.2015.2.40.jpg) | Roger Culos | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Nirthfly Stalks | [Asphodelus albus MHNT.BOT.2009.17.10.jpg](https://commons.wikimedia.org/wiki/File:Asphodelus_albus_MHNT.BOT.2009.17.10.jpg) | Roger Culos | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Noble Sedge Flowers | [Scirpus triqueter L. - Deutschlands Flora vol. 9 - t. 3.png](https://commons.wikimedia.org/wiki/File:Scirpus_triqueter_L._-_Deutschlands_Flora_vol._9_-_t._3.png) | J. Sturm | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Scrib Cabbage | [Couve-coração-de-boi.jpg](https://commons.wikimedia.org/wiki/File:Couve-cora%C3%A7%C3%A3o-de-boi.jpg) | Unknown authorUnknown author | CC BY 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Sweetpulp | [Mango on a white background.png](https://commons.wikimedia.org/wiki/File:Mango_on_a_white_background.png) | Ninjatacoshell | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Timsa-Come-By Flowers | [Deptford Pink Close Up.jpg](https://commons.wikimedia.org/wiki/File:Deptford_Pink_Close_Up.jpg) | Todd Owlett | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Belladonna Berries | [Atropa belladonna — Flora Batava — Volume v11.jpg](https://commons.wikimedia.org/wiki/File:Atropa_belladonna_%E2%80%94_Flora_Batava_%E2%80%94_Volume_v11.jpg) | Jan Kops | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Holly Berries | [Ilex aquifolium Sturm07023.jpg](https://commons.wikimedia.org/wiki/File:Ilex_aquifolium_Sturm07023.jpg) | Johann Georg Sturm (Painter: Jacob Sturm) | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Wolfsbane Petals | [Aconitum napellus Palmstruch.jpg](https://commons.wikimedia.org/wiki/File:Aconitum_napellus_Palmstruch.jpg) | Johan Wilhelm Palmstruch (1770–1811) | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Powdered Mother of Pearl | [Nacreous aragonite ("mother-of-pearl") 7.jpg](https://commons.wikimedia.org/wiki/File:Nacreous_aragonite_(%22mother-of-pearl%22)_7.jpg) | James St. John | CC BY 2.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Salloweed | [Laminaria hyperborea - Köhler–s Medizinal-Pflanzen-214.jpg](https://commons.wikimedia.org/wiki/File:Laminaria_hyperborea_-_K%C3%B6hler%E2%80%93s_Medizinal-Pflanzen-214.jpg) | Franz Eugen Köhler, Köhler's Medizinal-Pflanzen | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Arrowroot | [Maranta sp Blanco1.5.jpg](https://commons.wikimedia.org/wiki/File:Maranta_sp_Blanco1.5.jpg) | Francisco Manuel Blanco (O.S.A.) | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Nightshade | [Illustration Solanum dulcamara0 clean.png](https://commons.wikimedia.org/wiki/File:Illustration_Solanum_dulcamara0_clean.png) | unnamed | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Nirnroot | [Umbilicus rupestris kz04.jpg](https://commons.wikimedia.org/wiki/File:Umbilicus_rupestris_kz04.jpg) | Krzysztof Ziarnek, Kenraiz | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Bergamot | [WitteHeinrichFlora1868-057-Monarda didyma.png](https://commons.wikimedia.org/wiki/File:WitteHeinrichFlora1868-057-Monarda_didyma.png) | Abraham Jacobus Wendel | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Hist Sap | [Copal 7.jpg](https://commons.wikimedia.org/wiki/File:Copal_7.jpg) | James St. John | CC BY 2.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Somnalius Frond | [Davalia frond parts.png](https://commons.wikimedia.org/wiki/File:Davalia_frond_parts.png) | Kingfiser | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Dragonthorn | [TheRomanceOfNature 0077.jpg](https://commons.wikimedia.org/wiki/File:TheRomanceOfNature_0077.jpg) | Louisa Anne Meredith | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Seriweed | [Billeder af nordens flora (Plate 111) BHL10459423.jpg](https://commons.wikimedia.org/wiki/File:Billeder_af_nordens_flora_(Plate_111)_BHL10459423.jpg) | Mentz, August; Ostenfeld, C. H. | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Xthari | [RO BV Calendula 1.jpg](https://commons.wikimedia.org/wiki/File:RO_BV_Calendula_1.jpg) | Nicu Farcaș | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Hist Bulb | [Mycena interrupta 44151.jpg](https://commons.wikimedia.org/wiki/File:Mycena_interrupta_44151.jpg) | Michael (inski) | CC BY-SA 3.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Springmint | [Mentha × piperita - Köhler–s Medizinal-Pflanzen-095.jpg](https://commons.wikimedia.org/wiki/File:Mentha_%C3%97_piperita_-_K%C3%B6hler%E2%80%93s_Medizinal-Pflanzen-095.jpg) | Franz Eugen Köhler, Köhler's Medizinal-Pflanzen | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Blue Poppy | [Blue Poppy Meconopsis sp Pair 1000px.jpg](https://commons.wikimedia.org/wiki/File:Blue_Poppy_Meconopsis_sp_Pair_1000px.jpg) | Photo by and (c)2008 Derek Ramsey (Ram-Man). Co-attribution must be given to the Chanticleer Garden. | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Arkay's Lash | [20200812 EchinopsisOxygona DSC03461 PtrQs.jpg](https://commons.wikimedia.org/wiki/File:20200812_EchinopsisOxygona_DSC03461_PtrQs.jpg) | PtrQs | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Sugar Daisy | [Daisy Gänseblümchen Bellis perennis 01.jpg](https://commons.wikimedia.org/wiki/File:Daisy_G%C3%A4nsebl%C3%BCmchen_Bellis_perennis_01.jpg) | Norbert Nagel, Mörfelden-Walldorf, Germany | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Turmeric | [Curcuma longa roots.jpg](https://commons.wikimedia.org/wiki/File:Curcuma_longa_roots.jpg) | Simon A. Eugster | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Gleamblossom | [Campanula with waterdrops.jpg](https://commons.wikimedia.org/wiki/File:Campanula_with_waterdrops.jpg) | Amada44 | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Fluster Fume | [CDC horseradish.jpg](https://commons.wikimedia.org/wiki/File:CDC_horseradish.jpg) | U.S. Centers for Disease Control and Prevention | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Flytrap | [Dionaea muscipula detail, T. Green, The universal herbal. Wellcome L0025495 (cropped).jpg](https://commons.wikimedia.org/wiki/File:Dionaea_muscipula_detail,_T._Green,_The_universal_herbal._Wellcome_L0025495_(cropped).jpg) | Wellcome Collection | CC BY 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Nereid's Smile | [Ipomoea tricolor J1.jpg](https://commons.wikimedia.org/wiki/File:Ipomoea_tricolor_J1.jpg) | Jamain | CC BY-SA 4.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Clam Gall | [Amusium japonicum (Japanese moon scallop) 3.jpg](https://commons.wikimedia.org/wiki/File:Amusium_japonicum_(Japanese_moon_scallop)_3.jpg) | James St. John | CC BY 2.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Rose-of-Archon | [Rosa white background.jpg](https://commons.wikimedia.org/wiki/File:Rosa_white_background.jpg) | Filo gèn' | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Sunbird Shrub | [Kniphofia uvaria00.jpg](https://commons.wikimedia.org/wiki/File:Kniphofia_uvaria00.jpg) | James Andrews | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Jarrin Root | [Cicuta maculata 15-p.bot-cicu.macul-33.jpg](https://commons.wikimedia.org/wiki/File:Cicuta_maculata_15-p.bot-cicu.macul-33.jpg) | Ayotte, Gilles, 1948- | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Satakal's Blossom | [Datura inoxia in July.jpg](https://commons.wikimedia.org/wiki/File:Datura_inoxia_in_July.jpg) | Ввласенко | CC BY-SA 4.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Arabesque Nut | [Almond in an open shell.jpg](https://commons.wikimedia.org/wiki/File:Almond_in_an_open_shell.jpg) | GeXeS | CC BY-SA 4.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Angelica | [Angelica archangelica Sturm12026.jpg](https://commons.wikimedia.org/wiki/File:Angelica_archangelica_Sturm12026.jpg) | Johann Georg Sturm (Painter: Jacob Sturm) | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Shamrock | [Gluecksklee (white background).jpg](https://commons.wikimedia.org/wiki/File:Gluecksklee_(white_background).jpg) | Kolossos (photo); Spedona (remove the background) | CC BY-SA 3.0 | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Crimson Moonflower | [Ipomoea nationis (Quamoclit nationis) Bot. Mag. 90. 5432. 1864..jpg](https://commons.wikimedia.org/wiki/File:Ipomoea_nationis_(Quamoclit_nationis)_Bot._Mag._90._5432._1864..jpg) | Hooker | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Echatere Moss | [Hylocomium splendensP2994 v1.JPG](https://commons.wikimedia.org/wiki/File:Hylocomium_splendensP2994_v1.JPG) | Doug Murphy | CC BY-SA 3.0 | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette, recoloured |
| Dragon's Tongue | [Lilium bulbiferum 1787.jpg](https://commons.wikimedia.org/wiki/File:Lilium_bulbiferum_1787.jpg) | James Sowerby / William Curtis | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Foxglove Nectar | [245 Digitalis purpurea L.jpg](https://commons.wikimedia.org/wiki/File:245_Digitalis_purpurea_L.jpg) | Amédée Masclef | Public domain | background removed, scaled to 24 px, colours set to Daggerfall's palette |
| Lavender | [Lavandula angustifolia - Köhler–s Medizinal-Pflanzen-087.jpg](https://commons.wikimedia.org/wiki/File:Lavandula_angustifolia_-_K%C3%B6hler%E2%80%93s_Medizinal-Pflanzen-087.jpg) | Franz Eugen Köhler, Köhler's Medizinal-Pflanzen | Public domain | cropped, background removed, scaled to 24 px, colours set to Daggerfall's palette |

## Approvals

**Given:** the signatures, the departures (SCOPE1), Frugal, Grandmaster finds, effect-based names, the Transmuters,
Morrowind's tables typed in, the reveal rule, homes as UESP's lore has them, the 27 Tamriel natives with effects from
their games or written from their lore, found pictures with simple edits, and the range: "Alchemy's items take templates
700 to 849: the apparatus 700 to 715, the ingredients from 720 (the owner)."

**Signed on 18 December,** in the bible's voice. Each goes into the bible when its part is built, in place of the
rule named beside it, which still says how the game works until then:

1. **The lifted rule** (alchemyLaw's law 1): "Alchemy mixes Morrowind's way, any two to four ingredients. DFU's twenty
   recipes stay in DFU's potion maker (the owner)."
2. **Potions are bought, brewed or taken from casters** (the Economy arc's law 6, today "potions easy to come by"):
   "Online, potions are bought, brewed or taken from a caster. A caster's potion is as strong as the foe is hard; a
   seller's is as good as its quality and its town. Offline stays DFU's (the owner)."

Professions' rule "Online only; DFU's makers untouched" stands for Alchemy as for every craft.

## Risks

- **The servers carry most of the new effects.** Fortify Health, Attack, the shields, Blind, Swift Swim, Feather,
  Burden and Recall all change what the game server judges. Fortify Health, Magicka and Attack, the shields and Blind
  change what a fight with another player judges.
- **Potions are 77% Healing today.** Early alchemy is for learning, as in Morrowind; the strength of Journeyman potions
  is what pays.
- **Ranks come faster than other crafts'.** The rank-50 choice comes after about 160 potions (4.8 h) instead of about
  820, so the limit that holds a third craft at 50 costs Alchemy less. The best shop's grade, rank 75, comes after
  about 330 potions (9.6 h) instead of about 1,600. Shops then serve those who never brew.
- **Outside cities potions are weak.** Every village and town has a general store, but most sellers there are Novice
  or Apprentice: Restore Health 13 to 57. Strong potions mean a city, a brewer or a trip.
- **A character who never brews heals less late.** The best shop's or caster's Restore Health is 211; only a player Master's reaches 409; DFU's Healing, which drops
  today, heals 275 at level 30. Potions already held keep working.
- **Rank 0 for everyone** resets 354 characters at Provisioning 50 or more to Novice alchemists.
- **A lot to read.** 179 ingredients of up to 4 effects each: the Potion Maker lists what you hold and searches
  by effect.
- **Placement needs province herb tables**, a change to how patches draw, and the Bay must keep working as it does.
- **Parts come about 4 times as often,** mostly Common ones. A Common part's price will fall; watch the
  Stores and the market.
- **103 herbs in 44 zones** make the Gathering tab's tables long. Its Show only box filters them by name.

## The sessions

| Row | Sessions | What |
|---|---|---|
| Design | 2 | This file, then your review folded in. |
| The craft split | 3 | The Alchemy track from 0 on its own rank curve, Provisioning unchanged, the limit to 3, the free change of choice, the Transmuter moved, the third card. |
| Effects on the page | 3 | The new effects in the game's effect engine, on the page. |
| Effects on the servers | 2 | The game server judges them, and so does a fight with another player. |
| Mixing | 3 | The Potion Maker, the rules, potion names, a mixed potion's own record and its check, the service's decision and its tables. |
| Items and icons | 2 | The 109 templates, their found pictures and credits, the apparatus. |
| Herbs on the land | 3 | The province tables, the draw by weight, the patch pictures, the Gathering tab. |
| Foes and the rest | 2 | Each foe's parts and its herb, random plants and parts closed on the game server; veins, shops, dungeons. |
| Potion supply | 2 | The drops closed on the game server; graded shelves for alchemists, general stores and temples, rolled by the game server. |
| Balance and launch | 2 | Numbers from beta, then live after a beta week. |

**Merged with main** in the first balance and launch session, which brought the Profession and Mastery Scrolls. A
craft now passes rank 50 only once its player specializes in it, and the six crafts share three places. Alchemy's
ranks 50 and 51 are read on its own curve wherever a place is read. That is the limit, the Specialize press, the
service's count and a Profession Scroll's reset. The relay is world420 and the account service acct296. Alchemy's
migrations are 0244 to 0246.

## Still open

- Any ingredient whose effects, homes or picture feel wrong for its lore.
