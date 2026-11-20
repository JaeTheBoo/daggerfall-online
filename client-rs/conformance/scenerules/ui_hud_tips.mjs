// The status tiles' hover cards (crates/dfo-scenerules src/ui/hud/status_tips.rs), under each state the cards read:
// the place's regeneration rule and the safe streets.
import { statusTip, spellTipLines, diseaseLines, needCostLine, madeRulesLines, madeRulesTile, kindSaid } from '../../../src/ui/hud/statusTips.js';
import { setCourtRules } from '../../../src/systems/courtRules.js';
import { zoneSafeFrame } from '../../../src/systems/wild/zoneSafe.js';
import { zoneWord } from '../../../src/systems/wild/wildZone.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const k of [undefined, null, '', 'waterWalking', 'aBC', 'aBcD', '  fooBar ', 'x', 7, 'ÉtéFoo', 'continuousDamageFatigue']) c.add('kindSaid', [k ?? null], kindSaid(k));
for (let id = -1; id < 19; id++) c.add('diseaseLines', [id], diseaseLines(id));
c.add('diseaseLines', [1.5], diseaseLines(1.5));
const fx = (o) => ({ bundleId: 7, ...o });
const entity = {
  activeEffects: [
    fx({ kind: 'fortifyAttribute', stat: 'strength', magnitude: 10 }),
    fx({ kind: 'fortifyAttribute', stat: 'strength', magnitude: 10 }),
    fx({ kind: 'drainAttribute', stat: 'oddStat' }),
    fx({ kind: 'transferAttribute' }),
    fx({ kind: 'regenerate' }),
    fx({ kind: 'shield', shieldRemaining: 12.5 }),
    fx({ kind: 'shield', shieldRemaining: -4 }),
    fx({ kind: 'shield' }),
    fx({ kind: 'elementalResistance', element: 2, chance: 40 }),
    fx({ kind: 'elementalResistance', element: '4' }),
    fx({ kind: 'elementalResistance', element: 9 }),
    fx({ kind: 'openArmed' }),
    fx({ kind: 'somethingNew' }),
    fx({ kind: 'light', ended: true }),
    fx({ kind: 'paralyze', instant: true }),
    { kind: 'levitate', bundleId: 8 },
    { kind: 'waterBreathing', bundleId: '7' },
    null,
    { kind: 'survival', statMods: { strength: -5, agility: 0, speed: 3, weird: 2 } },
  ],
};
c.add('entity', [entity], null);
const tiles = [
  null, { key: 'more', name: '+3', kind: 'more' }, { key: 'wild', name: 'Ring 2 of the wilds', foot: 2 }, { key: 'wild', name: 'x' },
  { key: 'mentor', name: 'Mentor', foot: 'L5' }, { key: 'rules', name: 'Court', level: 'court', foot: '3s' }, { key: 'rules', name: 'Spire', level: 'spire' },
  { key: 'rested', name: 'Rested', kind: 'buff', foot: '5h' }, { key: 'poison', name: 'Poison', kind: 'debuff' }, { key: 'bleed', name: 'Bleed', kind: 'debuff', foot: 3 },
  { key: 'disease:2', name: 'D', kind: 'debuff' }, { key: 'disease:99', name: 'D', kind: 'debuff' }, { key: 'need:hunger', name: 'Hungry', kind: 'warn', foot: '2/4' },
  { key: 'need:stiff', name: 'Stiff', kind: 'danger', foot: '3' }, { key: 'need:boon:fed', name: 'Fed', kind: 'buff', foot: '1h' }, { key: 'need:boon:hearth', name: 'Hearth' },
  { key: 'need:boon:meal', name: 'Meal' }, { key: 'need:boon:nope', name: '?' }, { key: 'need:drunk', name: 'Drunk', kind: 'danger' },
  { key: 'set:x', name: 'Set', kind: 'set', set: 'technique', recovering: true, foot: '4s' }, { key: 'set:y', name: 'Set', kind: 'set', set: 'martial' },
  { key: 'set:z', name: 'Set', kind: 'set', foot: 'on' }, { key: 'spell:7', name: 'Spell', kind: 'buff', bundle: 7, foot: '1', endable: true },
  { key: 'spell:8', name: 'Spell', kind: 'debuff', bundle: 8, foot: '12' }, { key: 'spell:9', name: 'Spell', kind: 'buff', bundle: 9, item: true },
  { key: 'spells', name: 'S', kind: 'debuff' }, { key: 'other', name: 'Other', kind: 'buff', foot: 5 }, { name: 'No key' },
];
const setLine = (tile) => (tile.key === 'set:x' ? 'Your swing cleaves.' : null);
const mentorEntity = { mentor: { level: 5 } };
for (const regen of [false, true]) {
  setCourtRules(regen, 0);
  for (const safe of [false, true]) {
    zoneSafeFrame(true, safe, () => {});
    for (const tile of tiles) {
      const e = tile?.key === 'mentor' ? mentorEntity : entity;
      c.add('statusTip', [tile, tile?.key === 'mentor' ? 1 : 0, regen, safe, zoneWord('chipTip')], statusTip(tile, e, { setLine, endHint: 'Right-click to end it.' }));
    }
    c.add('spellTipLines', [7, regen], spellTipLines(entity, 7));
  }
}
setCourtRules(false, 0);
c.add('spellTipLines', [null, false], spellTipLines(entity, null));
c.add('needCostLine', [0], needCostLine(entity));
c.add('needCostLine', [1], needCostLine({ activeEffects: [{ kind: 'survival', statMods: { luck: 0 } }] }));
for (const lv of ['court', 'hour', 'spire', 'ketch', 'nope', null]) {
  c.add('madeRulesLines', [lv], madeRulesLines(lv));
  for (const ms of [0, 1, 2500, 5000]) c.add('madeRulesTile', [lv, ms], madeRulesTile(lv, ms));
}
console.log(`scenerules ui_hud_tips: ${c.write('ui_hud_tips.json')} cases`);
