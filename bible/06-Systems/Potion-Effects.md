# Potion Effects

Some of Daggerfall Online's potion effects have no class in Daggerfall Unity's effect engine. They come from
Morrowind, and Alchemy mixes them (`Potion-Mixing.md`). A Fortify of a vital, of the maximum magicka or of the attack
is one of each in force. Resist Common Disease, Weakness, Blind, a temporary Drain, Feather, Burden, Swift Swim and
Night Eye stack, as Morrowind's do. A Fire, Frost or Lightning Shield joins the game's own Shield and resistance, and
Recall goes to the Teleport anchor. This page says how each lands, how long it holds and what it leaves when it ends.
Apothecary gear makes a heal larger and a helpful effect longer (`Support-Affixes.md`).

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
| `ElementalShield-Fire`, `-Frost`, `-Shock` | `shield` and `elementalResistance` | A Shield pool and a ward of the element |
| `Feather`, `Burden` | `feather`, `burden` | Takes kilograms off the load, or adds them |
| `SwiftSwim` | `swiftSwim` | Raises swimming speed by a per cent |
| `NightEye` | `nightEye` | Lifts the dark |
| `Recall` | none | Carries the drinker to the Teleport anchor |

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

**Blind** takes its points off the drinker's chance to hit (`blindToHit`), at most 50 in all, for weapons, fists and
arrows. Both cores read it: `calculateSuccessfulHit` and the overhaul's `pcaaoSuccessfulHit` (`src/combat/pcaao.js`).

**A temporary Drain** is Morrowind's Drain, which lasts its duration only. On an attribute it lowers the total
(`liveStatTotal`) by all it says. A stat it takes to a live 0 kills, as any harm to a stat does
(`killIfAnyLiveStatZero`). On a vital it takes its points at once, through the host's fatigue or magicka sink, and
keeps what it took (`taken`). Fatigue is taken in 64ths of a point. Health is written down to 1, and the rest goes
through the damage door, so a Drain past the body kills as a blow does. Fatigue and magicka never fall below 0. At its
end the points come back, never past the maximum. The dead regain nothing, and a death ends the Drain
(`DEATH_HOLDS`, `src/systems/deathRespawn.js`).

**An elemental shield** lands two of the game's own entries at once, each of the potion's magnitude and at most 50
(`ELEMENTAL_SHIELD_MAX`). One is a Shield pool of that many points, with the drinker's own share and cap
(`Shield-Spell.md`). The other is an Elemental Resistance of the element at that per cent: Fire, Frost, or Shock for
Lightning. Each joins one in force as a recast does (`landShieldPool`, `landWard`, `src/systems/effects.js`). The
pool tops up to its first size and renews its rounds. The ward renews its rounds and keeps its own chance.

**Feather and Burden** take their kilograms off the load or add them, every live one summed (`carriedShiftKg`).
`carriedWeight` (`src/systems/inventory.js`) adds the sum. Feather takes the load to nothing at most, and a purse
below nothing still reads below it. So every reader of the load follows: the carry limit, the character sheet, the
bank, a swimmer's sinking and the speed a heavy pack costs.

**Swift Swim** multiplies swimming speed by 1 and its per cent, every live one summed, at most double (`swimBoost`).
The motor reads it through `motorStats` (`src/scenes/shared.js`) in both of its swim speeds (`swimSpeed`,
`src/player/motor.js`).

**Night Eye** lasts its duration and has no magnitude. The player's magic asks the renderer each frame whether one is
live (`setNightEye`, `src/render/renderer.js`). While it is, the renderer draws its ambient light lifted, the flat one
and a dungeon's trilight (`src/render/nightEye.js`). A colour is scaled until its brightest channel reaches the
default ambient of 0.45, at most six times. Its hue stays, and a light already that bright, or black, does not change.
Each lifted light remembers the scene's own, so a pass that saves the light and puts it back never lifts it twice.
The page alone draws it.

**Recall** acts at once and leaves no entry. `applySpell` marks it (`recall`) on a CasterOnly arrival, and the
player's magic (`src/scenes/hostMagic.js`) hands it to the host's Teleport seam with `{ recall: true }`. The host takes
the Teleport box's teleport arm at once (`recallToAnchor`). So the drinker goes to the Teleport anchor and the anchor
is used up, or reads that one must be set. Recall is refused where a Teleport spell would be: on a battlefield, on the
arena's sand and with PvP on. The player reads that refusal's own line, and the rest of the bottle still lands.

**Ending one.** The player may end a Fortify, a Resist Common Disease, a Feather, a Swift Swim, a Night Eye or an
elemental shield as any buff (`ENDABLE_KINDS`, `src/systems/mysticism.js`), but never a bottle with a harm in it. Expiry, Dispel Magic and an ended buff settle the
entry the same way (`settlePotionEnds`). The status tips say what each entry
does (`src/ui/hud/statusTips.js`). A Fortify spell outranked by an online potion says it counts when the potion ends.

**Its clock online.** A drunk potion's entries are marked (`bundlePotion`), and online their rounds are the world's:
the relay's event clock, a round each 5 real seconds (`tickActiveEffects`, `potionWorldRoundsDue`). A rest, a journey,
training or the Overworld's speed moves the character's clock and spends none of them. Each entry keeps the world
minute it last counted (`worldRoundAt`), and the save keeps it too. A span the page did not tick, such as a logout or
a hidden tab, is spent whole and runs one round, so a potion runs out while its drinker is away. After a load the
rounds hold until the relay's clock is heard (`potionRoundMinute`, `src/systems/worldTick.js`). A spell's rounds stay
the character's (`Lived-Time.md`). Offline a potion runs on the one clock.

**On the game server.** A save's own entries of these kinds count for nothing there (`toldOff`,
`game-server/src/seatBuffs.js`). A bottle the server judged lands its keyed effects on the seat's target, at their
most and under the one-potion rule. The sheet every roll reads wears them (`wearBuffs`). So the server's blows read
Fortify Attack and Blind, its maxima read a Fortify of a vital, and a foe's spell meets Weakness. The count is
credited what a Fortify of a vital raises and what a temporary Drain gives back. An elemental shield raises the
count's Shield pool by the drinker's rule (`bottleShield`). `Server-Combat.md` says how a bottle is judged.

**What the server leaves to the page.** It rolls no disease, so Resist Common Disease is the page's. It reads no
load, so Feather and Burden change nothing there. A swim under Swift Swim goes to it as free movement, held to a speed
and the walls (`unmodelled`, `src/scenes/gsShadowHost.js`). Recall's arrival is judged as a Teleport's
(`game-server/src/placeCause.js`). Night Eye is the page's alone.

**In a fight with another player.** A duel, a siege or the Wild Zone's flag holds a drink to its first effect and its
kind's clock (`PvP-Rework.md`). The drink tells the relay its own word for a Fortify Health, a Fortify Magicka or an
elemental shield (`ownPotionCode`, `src/combat/pvpDeclare.js`), and each waits on the other potions' clock. A declared
Fortify Health opens a lift (`src/net/siege/refereeHealthShare.js`). For 70 seconds the referee lets the maximum and
the current health rise together, by at most 30% of the maximum it saw first. When the lift ends, the referee takes
back what it carried, never below 1. In the Wild Zone a Fortify Magicka credits 30% of the magicka bar and an elemental
shield pays for a Shield (`src/net/wild/pvpVitals.js`).

**A blow between players** is rolled on the striker's sheet (`duelAttackerOf`, `src/combat/duelCombat.js`). The sheet
carries Fortify Attack and Blind, so the referee's roll reads them as the page's does. A fight's minute cuts a potion's
buffs as it cuts a spell's (`capPvpBuffs`). The flag ends a potion's buffs as it goes up and settles each end
(`PVP_DISPEL_KINDS`, `src/systems/wild/pvpRules.js`). A potion drunk under the flag stays, and a harm always stays.

## Daggerfall Unity

Daggerfall Unity has none of these effects. They are the game's own, after Morrowind. One potion of each Fortify in
force, and the online rule for a potion's Fortify Attribute, are departures. DFU's own Drain (7, 0..7) lasts until it
is healed. It stays as it is, and a temporary Drain is a separate effect.

A potion's Drain Health kills as Morrowind's does. A Drain that takes an attribute to 0 kills by Daggerfall Unity's
rule (`EntityEffectManager.UpdateEntityMods`), where Morrowind's would not. Morrowind's resistances cut damage
by a per cent. Here Weakness lowers the saving throw, which is how this game resists an element, and Resist Common
Disease is a ward, as Resist Poison is.

Morrowind's elemental shield raises the armour rating and resists its element by a per cent. Here it is the game's own
Shield pool and a ward of the element. Morrowind's Recall goes to a Mark that stays. Here it goes to Daggerfall
Unity's Teleport anchor and uses it up, as DFU's Teleport does. Morrowind's Night Eye brightens by its magnitude. Here
it has none and lifts the dark to one level. Swift Swim stops at double.
`DaggerfallInventoryWindow.UseItem` drinks a potion (`EntityEffectManager.DrinkPotion`) and then removes the bottle
(`RemoveOne`), and `useItem` keeps that order.

Daggerfall Unity counts a potion's rounds on its one clock (`EntityEffectBroker`), so a rest or a journey spends them.
Online a potion counts the world's rounds instead. This is a departure.

## Code and tests

- `src/systems/spell/potionEffects.js` - the keys, one of each, the ones that stack, the settle at the end, Fortify
  Attack's blow, Blind, Weakness and the disease ward, the bottle's check, a potion's world rounds
- `src/systems/statMods.js` - `countsStrongestOnly`, `liveFortifyPct`, `fortifyPoolOn`, `fortifyMaxMagickaOn`,
  `maxFatigue`, and `liveStatTotal`'s temporary Drain
- `src/systems/spellcast.js` - `wardChance` and `savingChance`, which read the ward and the Weakness;
  `src/ui/statsCard.js` shows both
- `src/systems/chargen.js` - the maximum health and magicka with a Fortify on them
- `src/systems/effects.js` - `applySpell` hands each effect over, lands an elemental shield's two halves and marks
  Recall, marks a potion's entries, and `tickActiveEffects` counts a potion's world rounds and settles what expired
- `src/systems/inventory.js` `carriedWeight`, `src/scenes/shared.js` `motorStats`, `src/player/motor.js`
  `swimSpeed` - the load and the swim
- `src/render/nightEye.js`, `src/render/renderer.js` `setNightEye` - Night Eye's light
- `src/scenes/hostMagic.js` `drinkPotion`, `src/systems/useItem.js` - the drink door and the kept bottle; hostMagic
  also asks Night Eye each frame and hands Recall to the host
- `game-server/src/seatBuffs.js`, `game-server/src/seatMagic.js` `drank`, `game-server/src/seatVitals.js`
  `bottleShield` - the game server's told entries, its judged bottle, the count's credit and its Shield pool
- `src/combat/pvpDeclare.js` `ownPotionCode`, `src/combat/pvpPotions.js` - a fight's drink and its word to the relay
- `src/net/wild/pvpVitals.js`, `src/net/siege/refereeHealthShare.js` - the relay's credit and Fortify Health's lift
- `src/combat/duelCombat.js` `duelAttackerOf`, `src/combat/pcaao.js` - a blow between players, and the overhaul's
  Blind
- `src/systems/wild/pvpRules.js` `PVP_DISPEL_KINDS` - the flag ends a potion's buffs
- `test/systems/spell/potion_effects.test.js` - each Fortify, one of each, the ends, the bottle, the real drink door
- `test/systems/spell/potion_lasting.test.js` - the ones that stack: the Drains and their ends, Weakness, the ward,
  Blind
- `test/systems/spell/potion_body.test.js` - the elemental shields, Feather and Burden, Swift Swim, Night Eye and
  Recall
- `test/systems/spell/potion_worldclock.test.js` - a potion's rounds on the world's clock: a rest, a logout, an unheard
  clock, the ticker and offline
- `test/server/gameserver_potioneffects.test.js` - the game server: the told entries, a judged bottle and its sheet,
  the count's credit, the Shield pool, a foe's landing and the free swim
- `test/net/pvp_potioneffects.test.js` - a fight with another player: the words, the lift, the ledgers, the blows and
  the flag

## Open

- No recipe brews the keyed effects. Only a mix at a station makes them (`Potion-Mixing.md`).
- The relay takes a fight's drink at its word, as it takes a Restore Health's. The game server reads a mixed bottle by
  its record and its check (`Potion-Mixing.md`).
- In a fight, a temporary Drain Health's points come back only as far as a heal may.
- The arena's cap on a blow between players (`arenaBlowCap`) can clip a Fortify Attack blow at the very top.
- Fortify Health's lift stays in its cell. The next Wild Zone cell counts the drinker's health as it counts any
  carried health.
- A big boss's blows read the record alone (`game-server/src/bossBlows.js`), so a potion's Fortify Attack and Blind
  do not count there, as a potion's Fortify Attribute does not.
- The game server keeps a potion's entry that the player ended on the page until its rounds run out.
