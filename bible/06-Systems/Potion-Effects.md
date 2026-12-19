# Potion Effects

Some of Daggerfall Online's potion effects have no class in Daggerfall Unity's effect engine. They come from
Morrowind: a Fortify of a vital, of the maximum magicka and of the attack. Alchemy brews them (`Professions-Arc.md`).
One potion of each is in force at a time. This page says how each lands, how long it holds and what it leaves when it
ends.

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

**Ending one.** The player may end each of these as any buff (`ENDABLE_KINDS`, `src/systems/mysticism.js`). Expiry,
Dispel Magic and an ended buff settle the entry the same way (`settlePotionEnds`). The status tips say what each entry
does (`src/ui/hud/statusTips.js`). A Fortify spell outranked by an online potion says it counts when the potion ends.

## Daggerfall Unity

Daggerfall Unity has no Fortify of a vital, of the maximum magicka or of the attack. These are the game's own, after
Morrowind. One potion of each in force, and the online rule for a potion's Fortify Attribute, are departures.
`DaggerfallInventoryWindow.UseItem` drinks a potion (`EntityEffectManager.DrinkPotion`) and then removes the bottle
(`RemoveOne`), and `useItem` keeps that order.

## Code and tests

- `src/systems/spell/potionEffects.js` - the keys, one of each, the settle at the end, Fortify Attack's blow, the
  bottle's check
- `src/systems/statMods.js` - `countsStrongestOnly`, `liveFortifyPct`, `fortifyPoolOn`, `fortifyMaxMagickaOn`,
  `maxFatigue`
- `src/systems/chargen.js` - the maximum health and magicka with a Fortify on them
- `src/systems/effects.js` - `applySpell` hands each effect over, and `tickActiveEffects` settles what expired
- `src/scenes/hostMagic.js` `drinkPotion`, `src/systems/useItem.js` - the drink door and the kept bottle
- `test/systems/spell/potion_effects.test.js` - each effect, one of each, the ends, the bottle, the real drink door

## Open

- No recipe brews the five keyed effects. Alchemy's mixing will.
- The game server does not judge them: a fight with another player, its drink check and its dispel kinds wait for it.
