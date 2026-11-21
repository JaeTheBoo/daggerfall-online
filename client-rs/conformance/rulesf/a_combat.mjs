// The combat files' fight rules against the Rust (crates/dfo-rulesf combat): pvpPotions.js's kinds, pvpGuard.js's
// ward, Reflect, Absorb and Shield, pvpArmourCasting.js's cast speed and pvpEvade.js's line.
import { readFileSync } from 'node:fs';
import * as pots from '../../../src/combat/pvpPotions.js';
import * as guard from '../../../src/combat/pvpGuard.js';
import { pvpArmourCastSpeed, pvpArmourCast, PVP_ARMOUR_CAST_MOD } from '../../../src/combat/pvpArmourCasting.js';
import { potionBundle, potionRecipeKeys } from '../../../src/systems/potions.js';
import { spellReflectionChance } from '../../../src/systems/effects.js';
import { elementalResistanceChance, savingChance, elementFlag, savingLands } from '../../../src/systems/spellcast.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();

// pvpPotions.js: every recipe's bundle, in and out of a fight
for (const key of potionRecipeKeys()) {
  const effects = potionBundle(key)?.effects ?? [];
  const item = { potionRecipeKey: key };
  add('pvpPotionKind', [effects], pots.pvpPotionKind(item));
  add('potionKindsOf', [effects, true], pots.potionKindsOf(item, true));
  add('potionKindsOf', [effects, false], pots.potionKindsOf(item, false));
}
add('pvpPotionKind', [[]], pots.pvpPotionKind({ potionRecipeKey: 0 }));
const bundles = [{ effects: [{ key: 'a' }, { key: 'b' }], x: 1 }, { effects: [{ key: 'a' }] }, { effects: [] }, {}, null];
for (const fight of [false, true]) {
  pots.setPvpFight(fight);
  for (const b of bundles) add('pvpPotionBundle', [b, fight], pots.pvpPotionBundle(b) ?? null);
}
pots.setPvpFight(false);

// pvpGuard.js
const fx = (kind, extra = {}) => ({ kind, ...extra });
const ents = [
  { level: 1, activeEffects: [] },
  { level: 7, activeEffects: [fx('spellAbsorption', { chanceBase: 10, chanceMod: 2, chancePerLevel: 2 })] },
  { level: 30, activeEffects: [fx('spellAbsorption', { chanceBase: 40, chanceMod: 5, chancePerLevel: 1 }), fx('spellAbsorption', { chanceBase: 1, chanceMod: 0, chancePerLevel: 1, ended: true })] },
  { level: 0, activeEffects: [fx('spellAbsorption', { chanceBase: 5, chanceMod: 1, chancePerLevel: 0 })] },
  { level: 12.7, activeEffects: [fx('shield', { shieldRemaining: 5 }), fx('spellReflection', { chanceBase: 20, chanceMod: 1, chancePerLevel: 1 })] },
  { level: 3, activeEffects: [fx('shield', { shieldRemaining: 0 }), fx('shield', { shieldRemaining: 9, ended: 1 })] },
  { level: 3, activeEffects: [fx('shield', { shieldRemaining: 9, ended: 0 })] },
];
for (const e of ents) {
  add('pvpAbsorbChance', [e.activeEffects, e.level], guard.pvpAbsorbChance(e));
  add('pvpShielded', [e.activeEffects], guard.pvpShielded(e));
  const reflect = spellReflectionChance(e);
  add('pvpReflectChance', [reflect], guard.pvpReflectChance(e));
  const els = [0, 1, 2, 3, 4].map((el) => {
    const sc = savingChance(el, elementFlag(el), e);
    return { resisted: elementalResistanceChance(e, el), immune: !!sc.immune, chance: sc.chance };
  });
  add('pvpWardKept', [reflect, guard.pvpAbsorbChance(e), els], guard.pvpWardKept(e));
}
for (const r of [-5, 0, 37.5, 100, 140]) add('pvpReflectChanceRaw', [r], Math.max(0, Math.min(100, r)));
for (let s = -10; s <= 120; s += 7) add('savingLands', [s], savingLands(s));

// pvpArmourCasting.js: the speed in and out of a fight, for a player and not
for (const fight of [false, true]) {
  pots.setPvpFight(fight);
  for (const isPlayer of [false, true]) {
    const e = { isPlayer, equipTable: [] };
    add('pvpArmourCastSpeed', [fight, isPlayer, pvpArmourCast(e).slow], pvpArmourCastSpeed(e));
  }
  add('pvpArmourCastSpeed', [fight, false, 0], pvpArmourCastSpeed(null));
}
pots.setPvpFight(false);
add('pvpArmourCastMod', [], PVP_ARMOUR_CAST_MOD);

// pvpEvade.js: the line the one evading reads (the text the JS passes to t())
const evade = /t\('pvp\.evade', '([^']*)'\)/.exec(readFileSync(new URL('../../../src/combat/pvpEvade.js', import.meta.url), 'utf8'))[1];
add('pvpEvadeText', [], evade);

console.log(`rulesf a_combat: ${write('a_combat.json')} cases`);
