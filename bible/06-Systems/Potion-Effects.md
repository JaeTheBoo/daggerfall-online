# Potion Effects

Some of Daggerfall Online's potion effects have no class in Daggerfall Unity's effect engine. They come from
Morrowind, and Alchemy brews them (`Professions-Arc.md`). A Fortify of a vital, of the maximum magicka or of the attack
is one of each in force. Resist Common Disease, Weakness, Blind and a temporary Drain stack, as Morrowind's do. This
page says how each lands, how long it holds and what it leaves when it ends.

## How it works

**The keys.** Each effect rides its bundle under a string key, as `Heal-SpellPoints` does (`src/systems/potions.js`).
`src/systems/spell/potionEffects.js` maps each key to the entry it lands as.

| Key | Entry | What it does |
|---|---|---|
| `Fortify-Health` | `fortifyPool`, health | Raises the maximum health by a per cent of it |
| `Fortify-Fatigue` | `fortifyPool`, fatigue | Raises the maximum fatigue by a per cent of it |
| `Fortify-SpellPoints` | `fortifyPool`, magicka | Raises the maximum magicka by a per cent of it |
| `Fortify-MaxSpellPoints` | `fortifyMaxMagicka` | Adds a per cent of Intelligence to the maximum magicka |
| `Fortify-Attack` | `fortifyAttack` | Adds a per cent to the damage of each landed blow |
| `Resist-CommonDisease` | `resistDisease` | A chance to turn a disease away whole |
| `Weakness-Fire`, `Weakness-Poison` | `elementWeakness` | Lowers the saving throw against the element |
| `Blind` | `blind` | Lowers the chance to hit |
| `TemporaryDrain-Strength` .. `-Luck` | `tempDrainAttribute` | Lowers the attribute while it lasts |
| `TemporaryDrain-Health`, `-Fatigue`, `-SpellPoints` | `tempDrainPool` | Holds back points of the vital while it lasts |

**A Fortify of a vital.** The per cent is of the maximum with every other bonus in it. Health and magicka read it in
`defineLiveMaxHealth` and `defineLiveMaxMagicka` (`src/systems/chargen.js`), fatigue in `maxFatigue`
(`src/systems/statMods.js`). As it lands, the current amount rises by what the maximum gained, through the host's own
heal or restore sink. The entry keeps the points it gave (`given`). When it ends, the current amount falls by those
points, never below 1 and never above the new maximum. A body already at 0 stays there.

**Fortify Maximum Magicka** adds its per cent of the live Intelligence to the maximum alone (`fortifyMaxMagickaOn`).
The current magicka does not rise. A Fortify Magicka beside it is a per cent of the maximum with it. When it ends,
the magicka past the new maximum goes.

**Fortify Attack** is laid on at the tail of `calculateAttackDamage` (`src/combat/formulas.js`, `fortifiedBlow`), after
either core rolls the blow. So it counts for weapons, fists and arrows, and never for a spell. The damage is rounded
with a floor of 1, and a miss stays a miss. It is not one of the power ceiling's rooms (`Power-Ceiling.md`).

**One of each** (`landOnePotion`). An entry is found by its kind and pool alone. A stronger or equal potion replaces it
and runs its own full duration. A weaker one is refused. A Fortify of a vital that replaces another raises the current
amount only by what the maximum gained over the old one, and `given` keeps both shares. `applySpell` counts the
effects refused (`refused`) and landed (`fortified`).

**The bottle.** Before a drink, `weakerPotionRefusal` asks whether every effect in the bottle is weaker than its kind in
force, at the most it could roll. If so, the bottle stays in the pack and the player reads why (`potion.weaker`). A
bottle with anything else in it is drunk, and its weaker part is refused as it lands, with the same line. `useItem`
drinks first and takes the bottle second, so a refused bottle is kept.

**A Fortify Attribute online.** A potion's Fortify Attribute drunk online takes the same rule (`isOnlinePage`). Its
entry is marked `onePotion`, and it counts only if it is the strongest Fortify on its stat, as a spell's does
(`countsStrongestOnly`, `Attributes.md`). Offline, potions add as Daggerfall Unity's do.

**The ones that stack** (`landLasting`). Each lands as its own entry with its full duration, and two of a kind add up.
None is refused, so a bottle of harmful effects is drunk.

**Resist Common Disease** is a ward: a chance to turn a disease away whole. It is summed with Resist Poison's chance in
the roll before the saving throw (`wardChance`, `src/systems/spellcast.js`), as DFU sums its resistance chances.
At 100 no disease is caught. It reads for a disease from a foe's blow or a spoiled meal (`inflictDisease`), and
never for a poison. A quest that makes the player ill is not a catch, and no ward stops it. The Stats page's Disease row shows it as part of the ward.

**Weakness to Fire and to Poison** take the per cent off the saving throw against that element (`weaknessOn`, in
`savingChance`). The Stats page, the saving throw and the PvP guard read the same rule. The save still stops at 5,
and a race's immunity stands. Weakness to Poison does not reach a disease.

**Blind** takes its points off the drinker's chance to hit (`blindToHit`, in `calculateSuccessfulHit`), at most 50
in all, for weapons, fists and arrows.

**A temporary Drain** is Morrowind's Drain, which lasts its duration only. On an attribute it lowers the total
(`liveStatTotal`) and never takes it below a live 1, as a curse's drain stops there. On a vital it takes its points
at once, through the host's fatigue or magicka sink, and keeps what it took (`taken`). Fatigue is taken in 64ths of a
point. Health never falls below 1, and fatigue and magicka never below 0. At its end the points come back, never past
the maximum. The dead regain nothing.

**Ending one.** The player may end a Fortify or a Resist Common Disease as any buff (`ENDABLE_KINDS`,
`src/systems/mysticism.js`), but never a bottle with a harm in it. Expiry, Dispel Magic and an ended buff settle the
entry the same way (`settlePotionEnds`). The status tips say what each entry
does (`src/ui/hud/statusTips.js`). A Fortify spell outranked by an online potion says it counts when the potion ends.

## Daggerfall Unity

Daggerfall Unity has none of these effects. They are the game's own, after Morrowind. One potion of each Fortify in
force, and the online rule for a potion's Fortify Attribute, are departures. DFU's own Drain (7, 0..7) lasts until it
is healed. It stays as it is, and a temporary Drain is a separate effect.

Morrowind's Drain Health can kill. Here a drunk potion never takes health below 1. Morrowind's resistances cut damage
by a per cent. Here Weakness lowers the saving throw, which is how this game resists an element, and Resist Common
Disease is a ward, as Resist Poison is.
`DaggerfallInventoryWindow.UseItem` drinks a potion (`EntityEffectManager.DrinkPotion`) and then removes the bottle
(`RemoveOne`), and `useItem` keeps that order.

## Code and tests

- `src/systems/spell/potionEffects.js` - the keys, one of each, the ones that stack, the settle at the end, Fortify
  Attack's blow, Blind, Weakness and the disease ward, the bottle's check
- `src/systems/statMods.js` - `countsStrongestOnly`, `liveFortifyPct`, `fortifyPoolOn`, `fortifyMaxMagickaOn`,
  `maxFatigue`, and `liveStatTotal`'s temporary Drain
- `src/systems/spellcast.js` - `wardChance` and `savingChance`, which read the ward and the Weakness;
  `src/ui/statsCard.js` shows both
- `src/systems/chargen.js` - the maximum health and magicka with a Fortify on them
- `src/systems/effects.js` - `applySpell` hands each effect over, and `tickActiveEffects` settles what expired
- `src/scenes/hostMagic.js` `drinkPotion`, `src/systems/useItem.js` - the drink door and the kept bottle
- `test/systems/spell/potion_effects.test.js` - each Fortify, one of each, the ends, the bottle, the real drink door
- `test/systems/spell/potion_lasting.test.js` - the ones that stack: the Drains and their ends, Weakness, the ward,
  Blind

## Open

- No recipe brews the keyed effects. Alchemy's mixing will.
- The game server does not judge them: a fight with another player, its drink check and its dispel kinds wait for it.
