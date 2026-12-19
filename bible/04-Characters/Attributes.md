# Attributes

A character's eight attributes are Strength, Intelligence, Willpower, Agility, Endurance, Personality, Speed and Luck.
A level-up stops a permanent attribute at 100 (`MAX_STAT_VALUE`, `src/systems/statMods.js`). Gear, Fortify Attribute,
potions and every other bonus carry the total past 100, with no hard cap. Past 100 each point counts a little less
than the one before, on a curve of the attribute's own (`src/systems/attributeSoftcap.js`).

## The curve

Up to 100 a point is a point. Past 100 a total counts as
`100 + rate x knee x ln(1 + (total - 100) / knee)`, rounded down (`effectiveAttribute`, `ATTRIBUTE_CURVES`). The
first point past 100 is worth `rate` of a point. At `knee` points past 100, a point is worth half of that
(`attributePointWorth`). Agility and Endurance bend soonest, since their formulas pay the most a point. Personality
bends least, since trade and talk already hold it.

| Attribute | Rate | Knee | 120 counts as | 150 | 200 | 300 |
| --- | --- | --- | --- | --- | --- | --- |
| Strength | 0.5 | 100 | 109 | 120 | 134 | 154 |
| Intelligence | 0.35 | 60 | 106 | 112 | 120 | 130 |
| Willpower | 0.5 | 100 | 109 | 120 | 134 | 154 |
| Agility | 0.5 | 30 | 107 | 114 | 121 | 130 |
| Endurance | 0.5 | 30 | 107 | 114 | 121 | 130 |
| Personality | 1 | 150 | 118 | 143 | 176 | 227 |
| Speed | 0.3 | 50 | 105 | 110 | 116 | 124 |
| Luck | 0.3 | 50 | 105 | 110 | 116 | 124 |

## The total and what it counts as

`liveStatTotal` is the total: the permanent value, every bonus and every drain, never under 0. `liveStat` is what that
total counts as, and every formula reads it. A curse's drain, a potion's temporary Drain and a survival tier's drain
act on the total, so a curse or a potion still stops at a total of 1 (`Potion-Effects.md`). The character sheet, the stats card, the level-up screen and the profile card print the
total, and past 100 add what it counts as: "150 (counts as 120)". The enhanced sheet says once that each point past
100 counts a little less. The profile card carries a total up to 999 (`CARD_STAT_MAX`, `src/net/wire.js`).

## Luck and loot

Loot reads `lootLuck`. Gear carries Luck past 100 for loot as for anything else. A spell or a potion (Fortify
Attribute, or a poison's drain) counts only up to 100, so a scroll of Luck does not buy a richer find. Under 100
`lootLuck` is `liveStat`. Past 100 Luck keeps its 1% a point on each rarity threshold, with no top (`luckMult`,
`src/systems/loot/lootRarity.js`). A unique find's chance reads Luck from 0 with no top (`uniqueFindChance`).

## Endurance and health

A bonus to Endurance adds health (`enduranceHealthOf`, `src/systems/statMods.js`): a tenth of a point for each level
past the first, for each point Endurance counts as above its permanent value. A drain takes none away. The health is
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
  `src/combat/pvpSpellCrit.js` too).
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
(`fortifyMagnitudeGold`, `src/systems/spellcost.js`). Each point of its average magnitude costs 40 gold
(`FORTIFY_GOLD_PER_POINT`). Past 100 points (`FORTIFY_STEEP_FROM`), the square of the points past 100 is added. Skill
turns the gold into magicka as for every effect. So a spell that gives more at a higher level costs more there. The
cast, the spell maker's label and the shop's price all read the level the spell is cast at: a mentor's is their
mentor level (`castingLevel`). A Fortify with no per-level part costs what it costs in DFU. Duration is priced as in
DFU.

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
counts (Fortify Attribute, above).

## Code and tests

- `src/systems/attributeSoftcap.js` - the curves
- `src/systems/statMods.js` - `liveStatTotal`, `liveStat`, `lootLuck`, `enduranceHealthOf`, `isSpellFortify`,
  `countsStrongestOnly`
- `src/systems/spellcost.js` - `fortifyMagnitudeGold`, Fortify's price at the casting level
- `src/systems/attributeVitals.js` - Willpower's magicka and the Endurance fall, each magic round
- `src/ui/attributeText.js` - the total, what it counts as, and the regeneration row
- `test/systems/attributesoftcap.test.js` - the curves, the total, loot Luck, Endurance health, Willpower's magicka,
  the guards
- `test/systems/fortifyprice.test.js` - Fortify's price at the casting level, the strongest spell alone counting, and
  what adds on top, on the page and on the game server
