# Potion Mixing

Alchemy mixes potions by Morrowind's rules. Two to four ingredients make each effect two of them share, as strong and
as long as the mixer and the apparatus allow. `src/net/mixLaw.js` is the law, and the page and the service read the
same one. `src/net/mixTables.js` holds its effects, ingredients and apparatus. This page says what a mix makes, how
strong it is, what it is worth, what it teaches, and what a mixed potion carries.

## How it works

**The effects.** The table has 76 effects. A potion can carry 74 of them. Damage Intelligence and Vampirism are each
on one ingredient only, so no mix makes them. Each effect has Morrowind's base cost and, where Morrowind's cost breaks
the game's balance, the game's own cost: the Fortifies of an attribute, a vital or the attack, Restore Fatigue and
Restore Magicka, Fortify Maximum Magicka and Invisibility. An effect lands at once with a magnitude (a Restore), at
once with none (a Cure), with a magnitude for a time (a Fortify), or for a time alone (Levitate). Some stop at a
ceiling: 75 for the Resists but Common Disease, 50 for the elemental Shields, Reflect, Spell Absorption and Blind,
100 for Resist Common Disease and Swift Swim.

**The ingredients.** The table has 179 ingredients on their own item templates: Daggerfall Unity's 78, seven of the
game's hides and ores, 60 from Morrowind, the seven signatures and 27 natives of Tamriel, the new ones on templates
720 to 813. Each carries three or four effects, in the order a rising Alchemy shows them, and a tier from 1 to 5. An
ingredient shows its first effect from Alchemy 0, its second from 50, its third from 75 and its fourth from 90.

**The apparatus.** Templates 700 to 715 are the Mortar and Pestle, the Alembic, the Retort and the Calcinator, each
at Apprentice (quality 0.5), Journeyman (1), Master (1.2) and Grandmaster (1.5). The best of each kind the mixer holds
counts. A station lends an Apprentice Mortar and Pestle. A mix needs a Mortar and Pestle.

**What a mix makes.** A mix makes each effect two or more of its ingredients carry, in the table's order whatever
order the slots hold them. One set of ingredients always makes the same potion, with the same name and the same
stack. A mix refuses, and spends nothing, when it has fewer than two or more than four ingredients, one twice, an item
that is no ingredient, no shared effect, no Mortar and Pestle, or only effects too weak to count.

**Strength.** The mixer's factor is the Alchemy rank + Intelligence / 10 + Luck / 10, at most 140. The strength is
the factor x the Mortar's quality x 0.5. The Distiller makes it 15% more, and the Master Alchemist 25% more. A
magnitude is strength / 1.5 / cost, and a duration is strength / 0.5 / cost in Morrowind's seconds. An effect that
lands at once lands 20 times Morrowind's magnitude. A duration is twice Morrowind's seconds, run in rounds of 5
seconds, rounded up. A magnitude reads the game's cost, and a duration the lower of the two costs. An effect whose
magnitude or duration rounds below 1 drops out of the potion.

**The apparatus' share**, as OpenMW's `applyTools`. A helpful effect gains the Retort's quality; with a Calcinator too,
twice the Retort's and the Calcinator's. A harmful effect is divided by 1 + the Alembic's quality; with a Calcinator
too, by twice the Alembic's and three times the Calcinator's. A Calcinator alone adds its quality to either. An effect
with no magnitude takes the quality + 0.5 from one tool, or two thirds of both + 0.5 from the pair.

**Success, worth and XP.** A potion comes out at 25% + the factor, at most 100%. It is worth the factor x the
Mortar's quality in gold, never past twice its ingredients' worth. A potion of the Apothecaries' reagents alone is
worth what they cost. A potion gives 10 XP an effect and 5 a tier of its rarest ingredient. Past rank 40, a potion of
tier-1 ingredients alone gives a quarter. Each effect the mixer never made before is a discovery: half the XP from the
mixer's rank to the next. The Brewer's potion comes out twice at 15%. Frugal keeps each ingredient at 20%. A potion of
the reagents alone gives a quarter of its XP, no discovery, no second potion and no kept ingredient.

**A mixed potion's record.** A mixed potion carries its effects as rows of id, magnitude and rounds, and its name if
its maker gave one. A record passes its check when it has one to eight effects, each a potion's effect, once, in the
table's order, with whole numbers. Each has a magnitude where its kind has one and rounds where it lasts. None is past
the most a mix reaches: rank 100, Intelligence and Luck at 200, both quality choices and Grandmaster apparatus in its
best setup for that effect.

**Its name, picture and drink.** A maker's name is 1 to 31 characters, the spell maker's limit, with no control
character and no space at either end. A potion with none is "Potion of" its first effect. Its picture is Daggerfall
Unity's bottle for its first effect, else the default bottle. `mixBundle` gives the effect engine a record in
`potionBundle`'s shape. Each effect lands at its own magnitude and rounds whatever the drinker's level, at a chance of
100%, so a Cure or Paralyze always lands.

## Daggerfall Unity

Daggerfall Unity brews fixed recipes: a recipe's ingredients make its one potion (`DaggerfallPotionMakerWindow`,
`PotionRecipe`), and the potion grows with the drinker's level through its effect settings. Online, Alchemy mixes by
Morrowind's rules instead, and a mixed potion is as strong as its maker made it. This is a departure. So are the
changes to Morrowind's own rules: the x20 of an effect that lands at once, the doubled durations in 5-second rounds,
the 25% floor on success, the factor's cap of 140, and the game's costs.

## Code and tests

- `src/net/mixLaw.js` - what a mix makes, its strength, success, worth, XP and choices; a mixed potion's record, its
  check, name, picture and bundle
- `src/net/mixTables.js` - the effects, the ingredients and the apparatus
- `test/net/mixlaw.test.js` - the tables, the numbers at three mixers, the apparatus, the record's check and the drink

## Open

- The service does not mix yet: the station still brews Daggerfall Unity's 20 recipes. The service's act, the Mix
  page and the check of a mixed potion's record where it is drunk come next.
- The rank-50 and rank-100 choices still describe the station's brew.
