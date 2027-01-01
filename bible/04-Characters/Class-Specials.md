# Class Specials

A class's special advantages and disadvantages are the picks a custom class buys and sells for difficulty points.
The stock classes carry them from their CLASS files. The picks, their costs and the builder's windows are DFU's
(`src/systems/specialAdvantages.js`), but for one price below. What several of them do is Daggerfall Online's own, so
that each is worth what it costs. This page lists those departures; every other pick works as DFU's does.

## Tolerances and the saving throw

The saving throw starts at 50 (`savingChance`, `src/systems/spellcast.js`). A class's Immunity adds 50, Resistance 25,
and Low Tolerance takes 25. Worn resistance and Willpower add to it, and it is held to 5..95. A roll over the save lands
whole, one within 20 under it lands in part, and any other is resisted (`savingThrow`).

- **Immunity to Paralysis or to Poison is whole** (`WHOLE_CLASS_IMMUNITIES`), for a player as for a foe, as in DFU: the
  harm is dropped before any roll, and the Stats page says Immune. A hold and a poison's dose have no part to land, so a
  save made only in part lets either in whole. Under the 95 cap one in four would still land.
- **Immunity to Paralysis costs 14 points** (`OWN_PRICES`), as much as Regenerate Health or Spell Absorption. Every other
  Immunity costs DFU's 10. A class keeps the leveling multiplier it was made with, so the price reaches new classes
  only. The birth law reckons a new class at the same price (`birthClass.js`).
- **What Immunity to Poison covers**: the dose of a poisoned blade or arrow (`inflictPoison`), and any spell or boss
  strike of the poison element (`savingThrow`). A disease is of the same element and is not covered.
- **Any other Immunity is never whole for a player.** A class's Immunity, and worn resistance however high, stop at the
  95 cap, so that harm still lands now and then. DFU makes a save of 100 immune. Only a race's immunity, or a curse's,
  still makes a player wholly immune.
- **No hard block for a disease.** A class's Immunity to it does not refuse it outright (`isEntityImmuneToDisease`). It
  adds to the save instead.
- **Critical Weakness to an element** (Fire, Frost, Shock, Magic) leaves the save as it is and doubles what lands
  (`CRITICAL_WEAKNESS_DAMAGE_SCALE`). Gear raises the save as it does for anyone and never lifts the double. DFU takes
  50 off the save, which worn resistance can make up whole at the cap. Low Tolerance keeps DFU's 25 off the save.
- **Critical Weakness to Paralysis, Disease or Poison** takes 30 off the save after the 95 cap
  (`CRITICAL_WEAKNESS_STATUS_SAVE`), so the best save is 65.
- A boss's elemental strike (`savedShare`, `src/net/gate/gateStrike.js`) and the PvP ward (`pvpWardKept`) read the
  double too; the ward holds it to the whole. The Stats page marks the weak element.
- Foes keep DFU's rules: a foe whose career is immune takes none, and a foe's Critical Weakness takes 50 off the save.

## Attack modifiers

- **Bonus to Hit** adds 5 to the chance to hit a foe of its group (`pcaaoBonusToHit`, `src/combat/pcaao.js`), and a
  tenth of the blow's damage, at least 1. Neither fades with the foe's level. DFU's is a Willpower roll that fades
  to nothing against a level-20 foe, and adds no chance to hit.
- **The group of a foe** (`pcaaoEnemyGroup`) is humanoid for a player and for a class foe, such as a Knight or a
  Nightblade. Any other foe takes its career's group. Phobia reads the same group.

## Heals and burns

Each scales with the maximum health, a departure from DFU's flat points (`src/systems/passiveSpecials.js`).

- **Regenerate Health** heals 1% of the maximum every round (5 s), and 2% while under half health
  (`REGENERATE_LOW_SHARE`), at least 1 point. DFU's heals 1 point every fourth round. In the PvP zone the relay pays
  unseen healing back only at its own rate (`PVP_VITALS.hpRegen`, `src/net/wild/pvpVitals.js`), this one too.
- The **Regenerates Health** enchantment on worn gear heals a player 0.2% of the maximum every round for each one, 0.6%
  at most, and never less than DFU's 1 point every fourth round (`src/systems/itemRegen.js`). Its light or darkness must
  still hold. A foe's keeps DFU's rate. The game server credits the most the worn pieces could give.
- **Rapid Healing** heals in rest as DFU's does, faster where its flag holds. It also heals 2% of the maximum each
  round out of a fight: once no harm has reached the player for `RAPID_HEALING_CALM_MS` (10 s), where its flag holds
  (Always anywhere, In Light in the sun, In Darkness out of it).
- **Damage from Sunlight** burns 2% of the maximum every fourth round in the sun, at least 12. A raised hood halves
  the burn; it still lifts the travel rules the pick keys (`careerSunAverse`). A vampire's curse burns the same.
  The rounds of a fast travel, its arrival, prison, the turn and a clock the home tells do not burn
  (`syntheticTimeIncrease`). They pass in no real time, so they would land every burn of the span at once. This is a
  departure from DFU.
- **Damage from Holy Places** burns 2% of the maximum every fourth round in a temple or a Fighters Guild hall, at
  least 12. A vampire's curse keeps DFU's 12. Neither burns in the rounds above.
- The **User Takes Damage** enchantment burns as these picks do (`src/systems/burnAmounts.js`): 2% of the maximum
  every fourth round, at least 12, the sun's halved under a raised hood. None burns in a fast travel's rounds. DFU's
  burns 1 point.
- **The sun burns once a round.** The vampire's curse, Damage from Sunlight and any number of User Takes Damage
  items in sunlight burn together as one burn, never one each (`roundSunBurn`, `src/systems/worldTick.js`). On holy
  ground each item still burns on its own. DFU burns each.
- A made level holds each heal as it holds every regeneration (`regenShare`, `src/systems/courtRules.js`).

## Magicka

- **Light- and Darkness-Powered Magery** may be taken only beside Increased Magery (`MAGERY_NEEDS_INCREASED`). Without
  it a class has the least magicka there is, and gave nothing up for the points. Removing Increased Magery in the
  builder removes them too, and the birth law refuses a new class that has one without it (`birthClass.js`). A
  character made before keeps its picks.
- **Inability to Regenerate Spell Points**: offline a rest gives no magicka, as in DFU. Online a rest brings magicka
  up to half of its maximum and no further (`restMagickaCeiling`, `src/systems/rest/rest.js`), and so does a cautious
  journey. Willpower's magicka each round (`Attributes.md`) follows the same rule: none offline, all of it online.
- **Spell Absorption** from the class is a roll of 50% where its flag holds (`CAREER_ABSORB_CHANCE`,
  `src/systems/absorption.js`), the same as an absorbing item's. DFU's always absorbs. It still gives back half of
  what it drinks.

## Movement and weapons

- **Athleticism** also runs 10% faster on foot (`runStrideOf`, `src/systems/skills.js`). DFU's moves only the jump and
  fatigue. The run's scale is a motor stat (`stride`), so the game server's replay of the body runs it too, held to
  the record's. Long Stride footwear adds to it, and to the walk's (`walkStride`; `06-Systems/Support-Affixes.md`). The
  Wayfinder gem adds to it away from a fight (`06-Systems/Special-Gems.md`).
- **Forbidden Hand-to-Hand** also forbids bare fists (`fistsForbidden`, `src/systems/equip.js`). DFU's refuses only
  hand wraps. The page throws no punch and says why; the game server refuses a fist blow from such a class.

## The server's part

The game server credits the career's heals (`game-server/src/careerHeal.js`) and the half-magicka rest
(`seatVitals.js`), and refuses a forbidden fist (`foes.js`). See `11-Multiplayer/Server-Combat.md`.

## Code and tests

- `src/systems/specialAdvantages.js`, `src/systems/passiveSpecials.js`, `src/systems/spellcast.js`,
  `src/combat/pcaao.js`, `src/systems/absorption.js`, `src/systems/rest/rest.js`
- `test/systems/classspecials_effects.test.js` - each departure above, and the server's credit of the heals
