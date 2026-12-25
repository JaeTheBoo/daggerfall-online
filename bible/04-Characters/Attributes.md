# Attributes

A character's eight attributes are Strength, Intelligence, Willpower, Agility, Endurance, Personality, Speed and Luck.
A level-up stops a permanent attribute at 100 (`MAX_STAT_VALUE`, `src/systems/statMods.js`). Gear, Fortify Attribute,
potions and every other bonus carry the total past 100, with no hard cap. Past 100 each point counts a little less
than the one before, on a curve of the attribute's own (`src/systems/attributeSoftcap.js`).

## The curve

Up to 100 a point is a point. Past 100 a total counts as
`100 + rate x knee x ln(1 + (total - 100) / knee)`, rounded down (`effectiveAttribute`, `ATTRIBUTE_CURVES`). The
first point past 100 is worth `rate` of a point. At `knee` points past 100, a point is worth half of that
(`attributePointWorth`). Personality bends least, since trade and talk already hold it.

Strength and Endurance start at 0.8 of a point, since a point of theirs pays least late in the game. Ten points of
counted Strength add 1 damage to a one-handed blow, and 2 to a two-handed one and to a bow's (`pcaaoDamageModifier`,
`src/combat/pcaao.js`). Both bend soon after, so worn gear gains more by the high start than a huge Fortify does.
Agility bends soon too, since its formulas pay the most a point.

| Attribute | Rate | Knee | 120 counts as | 150 | 200 | 300 |
| --- | --- | --- | --- | --- | --- | --- |
| Strength | 0.8 | 60 | 113 | 129 | 147 | 170 |
| Intelligence | 0.35 | 60 | 106 | 112 | 120 | 130 |
| Willpower | 0.5 | 100 | 109 | 120 | 134 | 154 |
| Agility | 0.5 | 30 | 107 | 114 | 121 | 130 |
| Endurance | 0.8 | 25 | 111 | 121 | 132 | 143 |
| Personality | 1 | 150 | 118 | 143 | 176 | 227 |
| Speed | 0.3 | 50 | 105 | 110 | 116 | 124 |
| Luck | 0.3 | 50 | 105 | 110 | 116 | 124 |

## The total and what it counts as

`liveStatTotal` is the total: the permanent value, every bonus and every drain, never under 0. `liveStat` is what that
total counts as, and every formula reads it. A curse's drain, a potion's temporary Drain and a survival tier's drain
act on the total, so a curse or a potion still stops at a total of 1 (`Potion-Effects.md`). The character sheet, the stats card, the level-up screen and the profile card print the
total, and past 100 add what it counts as: "150 (counts as 120)". The enhanced sheet says once that each point past
100 counts a little less. The profile card carries a total up to 999 (`CARD_STAT_MAX`, `src/net/wire.js`).

## Luck, loot and critical hits

Loot and critical hits read `steadyLuck`. Gear carries Luck past 100 for them as for anything else. A spell or a potion
(Fortify Attribute, or a poison's drug) counts only up to 100. So a Fortify Luck does not buy a richer find, and does
not double every critical chance: a total of 315 would (`critLuckDivisor`). Under 100 `steadyLuck` is `liveStat`. A
weapon's blow, a spell at a player and the Stats page read it alike, on the page and on the game server. A chance to
hit reads `liveStat`.

Loot asks through `lootLuck`, which is 50 where nobody opens the find. Past 100 Luck keeps its 1% a point on each rarity threshold, with no top (`luckMult`,
`src/systems/loot/lootRarity.js`). A unique find's chance reads Luck from 0 with no top (`uniqueFindChance`).

## Endurance and health

A bonus to Endurance adds health (`enduranceHealthOf`, `src/systems/statMods.js`): a tenth of a point for each level
past the first, for each point Endurance counts as above its permanent value. At level 30 and a permanent 100, a bonus
of 50 adds 60 health and one of 100 adds 92. A drain takes none away. The health is
part of the maximum (the `maxHealth` getter, `src/systems/chargen.js`) and is never stored. A rise heals nothing.
When a bonus ends, the next magic round holds health to the lower maximum (`attributeVitalsRound`,
`src/systems/attributeVitals.js`). The online level floor (`src/systems/renownLayer.js`) reads permanent Endurance
only, so a bonus is never counted twice.

## Willpower and magicka

Willpower restores magicka each magic round (a classic minute, five real seconds): 0.006% of the maximum for each
point it counts as (`WILLPOWER_REGEN_PER_POINT`, `willpowerRegenPct`). At 100 that is 0.6% a round and 7.2% a real
minute. A total of 200 counts as 134: 9.6% a minute. It runs in a fight as out of one, and adds to every other
regeneration with no cap. The Stats page shows it a minute (`magickaRegenRow`, `src/ui/attributeText.js`).

- Offline, a career with Inability to Regenerate Spell Points gets none, as rest gives it none (`regeneratesMagicka`).
  Online every career's runs, as the Wellspring of Artaeum's does.
- The page runs the local player's round. A game server credits the same share in its pool book
  (`game-server/src/poolCount.js` `poolBookOf`).

## Guards past 100

A formula built for 0..100 is held where a value past 100 would break it.

- **The critical roll's divisor**, 4 less the Luck term, is never under 1 (`critLuckDivisor`, `src/combat/pcaao.js`;
  `src/combat/pvpSpellCrit.js` too). Its Luck is `steadyLuck`'s.
- **The shield and natural resistance** hold to the C#'s own clamps, which the C# computes and discards: the strong
  spot 7..95, the weak spot 0..50 (`SHIELD_STRONG_MIN`, `SHIELD_STRONG_MAX`, `SHIELD_WEAK_MAX`), and natural damage
  resistance within 0.2 either way (`NATURAL_RESIST_MAX`).
- **The haggle** reads Personality only up to 100, offline as online (`src/systems/shopStock.js`).
- **The cast rate** reads Speed from 0 with no top; `CAST_RATE_MAX` still holds (`src/systems/castSpeed.js`).
- **The swing**: Speed's tempo reads 0..100. Each point Speed counts as past 100 quickens a swing by about 1.33%
  (`SWING_SPEED_PAST_PCT`), a pace modifier (`speedPast100`, `src/combat/swingLaw.js`). It shares the pace cap
  (`SWING_PACE_MOST`) and the frame's floor. The heft reads Strength up to 150 (`SWING_HEFT_STRENGTH_MOST`).

## Sources past 100

Every bonus follows the curve, and none lifts a ceiling, since there is none. The Firmament's attribute stars, a
vampire's night, an artifact such as the Mace of Molag Bal, Fortify Attribute, potions and gear all add to the total.

## Fortify Attribute

**The price.** A Fortify Attribute's magnitude is priced by what it gives at the caster's level
(`fortifyMagnitudeGold`, `src/systems/spellcost.js`). Each of the first 100 points of its average magnitude
(`FORTIFY_FULL_PRICE_POINTS`) costs 40 gold (`FORTIFY_GOLD_PER_POINT`), and each point past them 6
(`FORTIFY_GOLD_PER_POINT_PAST`). Skill turns the gold into magicka as for every effect. So a spell that gives more at a higher level costs more there. The
cast, the spell maker's label and the shop's price all read the level the spell is cast at: a mentor's is their
mentor level (`castingLevel`). A Fortify with no per-level part costs what it costs in DFU. Duration is priced as in
DFU.

**The limit.** The spell maker gives a Fortify Attribute at most 30 points a level step (`FORTIFY_PER_LEVEL_MAX`,
`src/systems/spell/spellMaker.js`), where every other effect goes to 100. Its base still goes to 100. A made spell past
the limit comes down to it when the game server reads its book (`madeSpellHeld`), for a boot and for a seat alike. A
page load boots the record, so a character online while a limit changes plays by it from the next load. An
offline save's spell keeps its numbers.

The limit and the price go together: the largest spell takes most of a high-end caster's magicka. With a base of 100,
30 a level, 20 rounds and Restoration at 100:

| Level | Points | Magicka | Gold |
| --- | --- | --- | --- |
| 10 | 400 | 159 | 6,360 |
| 20 | 700 | 204 | 8,160 |
| 30 | 1,000 | 249 | 9,960 |
| 45 | 1,450 | 316 | 12,660 |

**Stacking.** Of the Fortify spells on one stat, only the strongest counts (`isSpellFortify`, `liveStatTotal`). A
spell is one the character cast on itself, an item's Cast When Used, or a party mate's gift. A potion drunk online
joins them: one potion of each Fortify is in force, and it counts only if it is the strongest (`countsStrongestOnly`,
`Potion-Effects.md`). An offline potion, a dish, a shared party feast, a loot power's proc and a worn item's constant
effect are not spells here: each adds on top. A weaker one counts again when the stronger one ends, and its status tip
says so. The game server keeps the same rule: a feast is known by its record on each side (`isFeastRecord`),
never by a mark its sender sets.

## Daggerfall Unity

DFU clamps a live attribute to 0..`MaxStatValue` (`DaggerfallStats.GetLiveStatValue`). The Mace of Molag Bal raises
that ceiling beside its gain (`MaceOfMolagBalEffect.cs`). Daggerfall Online departs: there is no ceiling past 100,
only the curves. DFU restores magicka only by rest, and its maximum health ignores a bonus to Endurance. Both are departures
too, and the guards above are the port's own.

DFU prices a per-level magnitude as if the caster were level 1 (`FormulaHelper.CalculateEffectCosts`), and its
parallel Fortify bundles add up. Its clamp at 100 kept both small. With no clamp, Fortify Attribute departs on both
counts, and in the limit a level (Fortify Attribute, above). DFU's critical roll and loot read all of the live Luck.

## Code and tests

- `src/systems/attributeSoftcap.js` - the curves
- `src/systems/statMods.js` - `liveStatTotal`, `liveStat`, `steadyLuck`, `lootLuck`, `enduranceHealthOf`,
  `isSpellFortify`, `countsStrongestOnly`
- `src/systems/spellcost.js` - `fortifyMagnitudeGold`, Fortify's price at the casting level
- `src/systems/spell/spellMaker.js` - `FORTIFY_PER_LEVEL_MAX`, `spinnerRange`, the maker's limits
- `src/systems/attributeVitals.js` - Willpower's magicka and the Endurance fall, each magic round
- `src/ui/attributeText.js` - the total, what it counts as, and the regeneration row
- `test/systems/attributesoftcap.test.js` - the curves, the total, the Luck loot and critical hits read, Endurance
  health, Willpower's magicka, the guards
- `test/systems/fortifyprice.test.js` - Fortify's price at the casting level, its limit a level and a book's older
  spells held to it, the strongest spell alone counting, and what adds on top, on the page and on the game server
