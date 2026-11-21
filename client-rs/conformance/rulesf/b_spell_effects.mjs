// spellEffects.js's readers against the Rust (crates/dfo-rulesf systems::spell::spell_effects).
import * as se from '../../../src/systems/spell/spellEffects.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();
add('STAT_SUBGROUPS', [], se.STAT_SUBGROUPS);
add('PORTED_KEYS', [], [...se.PORTED_KEYS].sort());
add('groups', [], se.spellMakerGroups());
for (const g of [...se.spellMakerGroups(), 'Nope', 'Morph Self']) add('subgroups', [g], se.spellMakerSubgroups(g).map((e) => e.key));
for (const e of se.SPELL_MAKER_EFFECTS) {
  add('byKey', [e.key], se.effectByKey(e.key)?.key ?? null);
  add('dfuKey', [e.type, e.subType], se.dfuEffectKeyOf(e.type, e.subType));
  for (const k of [e.key]) {
    add('book', [k], se.spellBookDescriptionId(k));
    add('maker', [k], se.spellMakerDescriptionId(k));
    add('port', [k], se.portEffectDescription(k));
  }
}
for (const [t, s] of [[1, -1], [null, null], [12, -1], [99, 0], [7, 261], [-256, 255]]) add('dfuKey', [t, s], se.dfuEffectKeyOf(t ?? undefined, s ?? undefined));
for (const k of ['45,255', '46,255', 'x', '7,5', '7,6', '99,1']) {
  add('book', [k], se.spellBookDescriptionId(k));
  add('maker', [k], se.spellMakerDescriptionId(k));
  add('port', [k], se.portEffectDescription(k));
}
const rec = { durationBase: 3, durationMod: 2, durationPerLevel: 0, chanceBase: 10, chanceMod: 5, chancePerLevel: 4,
  magnitudeBaseLow: 1.5, magnitudeBaseHigh: 9, magnitudeLevelBase: 2, magnitudeLevelHigh: 3, magnitudePerLevel: -2 };
const eff = [null, {}, { type: 4, subType: 0 }, { type: 4, subType: 0, ...rec }, { type: 23, subType: 1, ...rec },
  { type: 34, subType: -1, ...rec }, { type: 9, subType: 2, ...rec }, { type: 99, subType: 0, ...rec },
  { type: 1, subType: 256, durationBase: 7 }, { type: 12, subType: 255, chanceBase: 50 }];
for (const e of eff) {
  const m = se.effectMacroSource(e ?? undefined);
  add('settings', [e], [se.classicEffectSettings(e ?? undefined), Object.fromEntries(Object.entries(m).map(([k, f]) => [k, f()]))]);
}
console.log(`b_spell_effects: ${write('b_spell_effects.json')} cases`);
