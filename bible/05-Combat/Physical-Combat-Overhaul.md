# Physical Combat and Armor Overhaul (PCAAO)

Kirk.O's DFU mod Physical Combat And Armor Overhaul 1.44, ported from its shipped DLL: armour reduces the damage taken
instead of the chance to be hit, plus critical strikes that add damage, condition-based effectiveness, soft-material
requirements and a strength fix. It is on by default in the Mods pane; while on, the player and foes both fight by its
formulas. The vendored record is `vendor/pcaao/`.

## How it works

- **Overrides.** The mod replaces FormulaHelper's combat formulas through `RegisterOverride`; the port does the same
  through `registerFormulaOverride` in `src/combat/formulas.js`. Every function in `src/combat/pcaao.js` names the C#
  method it restates; its Meaner Monsters table is `src/combat/pcaaoMeanerMonsters.js`.
- **Modules** (`pcaaoModules`, settings in `src/systems/modSettings.js`): `armorHitFormulaRedone`,
  `criticalStrikesIncreaseDamage`, `conditionBasedEffectiveness`, `softMaterialRequirements`,
  `fixedStrengthDamageModifier` (all on), `equipmentDamageEnhanced` and `fadingEnchantedItems` (off). Dependent modules
  resolve as the mod resolves them. Offline the switches are the player's; online the room reads the defaults.
- **The blow** (`pcaaoAttackDamage`): the enemy weapon-or-natural swap, the material gate or soft-material multiplier,
  the 150% skill, the critical, the swing, proficiency and racial terms, the struck part (`pcaaoStruckBodyPart`,
  feet likelier than the head), the backstab's bonus on the roll before the critical's multiplier, to which Ruthless gear
  adds (`src/combat/criticalMight.js`), then armour reduction by material, weapon kind and piece or shield, and the monsters'
  hides, then the port's armour points. Seventeen monsters' blows count as the weapon their sprite carries (`SPECIAL_WEAPON_MONSTERS`).
- **Shields.** A shield is DFU's `GetIsShield` (`isShield`); every read of the left hand goes through
  `leftHandShield`, so a weapon in the left hand never blocks as a shield.
- **Other mods.** Its Meaner Monsters arm reads Meaner Monsters' own switch; its archery arm reads Roleplay & Realism's
  `Enabled` and `advancedArchery` (`modSettingIfDeclared`). With Meaner Monsters on, its row lands first and this mod's
  edit over it. The bow's draw time (`lastDrawMs`) feeds the archery arm.
- **Wear and repair.** With the mod's wear off, a blow wears gear as DFU's `DamageEquipment` says
  (`damageEquipment`), with the weapon actually used. Repairs Objects mends what is worn first, most worn first, then the
  pack (`repairsObjectsTarget`, `mendOrder`), a fiftieth of a piece's condition a tick, never less than DFU's point
  (`repairsObjectsMend`, `src/systems/enchantments.js`); a magic item's uses keep DFU's point. Weapons share one
  condition pool (`repoolWeapon`, `src/systems/conditionRepair.js`).

## Rules

- Integrated 1:1 with complete parity, and every mod on by default (Mac).
- Departures from the mod, each the decision named:
  1. The hit chance is clamped to 3..97, the clamp the C# computes and discards (Mac).
  2. The two wear modules ship off and the mod's core follows the switch: vanilla durability values (the repair
     triage, Mac's call).
  3. The condition bands above 75% stand only while the mod's wear stands (`sharpEdge`, `Balance-Arc.md`).
  4. One hit and crit rule for every striker (`Balance-Arc.md`).
  5. A beast's claws add their worn gauntlets' metal (`Balance-Arc.md`).
  6. A weapon in the left hand is no shield.
  7. A bow doubles the strength term as a two-handed weapon does.
  8. The backstab is a bonus on every blow at a foe's back, never a chance of triple damage or a to-hit term
     (the owner, `Combat.md`).
  9. Past 100 an attribute counts on its curve, so the shield's and natural resistance's discarded clamps hold
     (`04-Characters/Attributes.md`).
- A tenth departure: a metal of the light or the mail set (Brigandine, Mail) never stops less of a blow than a cheaper
  one (`firstRowOf`). The mod reads a piece at the row of its own armour value, and its first two rows are plain
  leather's, strong against blunt weapons, and plain chain's, strong against blades. By those rows Brigandine Steel stops
  half of what Brigandine Iron does. So such a metal takes the best row from its plain material's to its own. Leather,
  fur and chain keep the mod's rows.
- An eleventh departure: on a player, plate stops the most in every metal, then mail, then Brigandine (`PLAYER_ROWS`).
  By the mod's rows Iron plate stopped less than Iron Brigandine. The raises are in plate of Iron, Steel, Silver and
  Elven and in mail of Iron to Dwarven. No piece lost protection, and against maces Iron and Steel Brigandine still
  stop a little more than mail. A foe in the same armour keeps the mod's rows, so no foe got harder to hurt.

| Worn by a player, average of the blows it meets | Plate | Mail | Brigandine |
| --- | --- | --- | --- |
| Iron | 28% | 26% | 24% |
| Steel, Silver | 30% | 27% | 25% |
| Elven | 33% | 30% | 28% |
| Dwarven | 35% | 32% | 28% |
| Mithril, Adamantium | 42% | 35% | 30% |
| Ebony | 49% | 42% | 35% |
| Orcish | 58% | 49% | 35% |
| Daedric | 65% | 58% | 42% |

- The port's armour points (an affix's, a set's) take a share off the damage, as the mod's armour does, and not off the
  chance to be hit (`Balance-Arc.md`).
- The part of a foe's blow past 30 points, its critical strike with it, takes less of the foe's scale (heavy harm,
  `Balance-Arc.md`).
- Not the mod's either: a foe built against a player past level 10 misses that player less often, after the clamp
  (the hero's accuracy, `Balance-Arc.md`). A foe's blow at a player takes no Dodging off its sum: the player's Dodging
  rolls after the clamp (`Balance-Arc.md`).
- Kept bug for bug: Unity's round-half-to-even and float32 arithmetic (`unityRound`, `Math.fround`); the other
  discarded clamps; C# integer truncation; the unreachable archery arm; a class enemy's bare fists deal nothing.
- Not carried: the Vanilla Combat Event Handler mirror (no consumer) and a debug log line.
- Repair stops trying to match DFU's single point (the owner); a tick mends 2% of any piece.

## Daggerfall Unity

DFU's own formulas are `FormulaHelper.cs`; the mod overrides them. The port reads the shipped 1.44 decompiled, with the
v1.40 source naming what the decompiler numbered.

## Code and tests

- `src/combat/pcaao.js` - every formula; `src/combat/pcaaoMeanerMonsters.js` - its monster table
- `src/systems/enchantments.js`, `src/systems/conditionRepair.js` - Repairs Objects, weapon condition pools
- `test/systems/pcaao.test.js` - the formulas, the departures, the shield
- `test/systems/rri1_items.test.js` - the light and mail metals in order; plate, mail and Brigandine in order on a
  player, and a foe's armour as the mod has it
- `test/systems/wear_vanilla.test.js` - the wear modules off
- `test/systems/mend_worn.test.js`, `test/systems/weaponpool.test.js`, `test/systems/itemwalk.test.js` - repair, pools,
  save walks

## Open

- The permission record is open in the Mod-Registry (Mac handed the bundle over; the repository states no licence).
