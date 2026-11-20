// spell/spellActs.js against crates/dfo-rulesc/src/systems/spell/acts.rs: fixtures/rulesc/a_spell_acts.json. The
// curse grant is the live curse's (liveCurseGrant) over made-up records, handed to the Rust as an argument.
import * as S from '../../../src/systems/spell/spellActs.js';
import { setSpellRecordsByIndex } from '../../../src/systems/loot/loot.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
const snap = (v) => JSON.parse(JSON.stringify(v ?? null));

const book = () => [
  { index: 3, name: 'Fireball', icon: 4, effects: [] },
  { index: -7, name: 'Mine', custom: false, noIcon: true },
  null,
  { index: -100003, name: 'Ready' },
  0,
];
const edits = [
  {}, { x: 0 }, { x: 0, m: 'Blaze' }, { x: 1, m: 'Mine two', i: 3, o: 1 }, { x: 1, o: 0 }, { x: 1, o: 2 }, { x: 2, m: 'a' },
  { x: 4, m: 'a' }, { x: 5, m: 'a' }, { x: -1, m: 'a' }, { x: 1.5, m: 'a' }, { x: '0', m: 'a' }, { x: 0, m: '' },
  { x: 0, m: 'x'.repeat(64) }, { x: 0, m: 'x'.repeat(65) }, { x: 0, m: 'bad\u0007' }, { x: 0, m: 5 }, { x: 0, i: -1 },
  { x: 0, i: 1.5 }, { x: 0, i: 0 }, { x: 0, i: 69 }, { x: 0, i: 70 }, { x: 0, i: 2000 }, { x: 0, i: '3' }, { x: 3, m: 'é😀', i: 9 },
  { x: 0, m: null },
];
for (const a of edits) {
  const entity = { spells: book() };
  const before = S.spellEditRefusal(entity, a);
  const got = S.editSpell(entity, a);
  add('editSpell', [a], [before, snap(got), snap(entity.spells)]);
}
for (const e of [{}, null, { spells: 'x' }, { spells: [] }]) add('editNoBook', [snap(e), { x: 0, m: 'a' }], S.spellEditRefusal(e, { x: 0, m: 'a' }));
add('editBookSpell', [], [
  S.editBookSpell(null, 0, { name: 'x' }),
  S.editBookSpell([], 0, { name: 'x' }),
  (() => { const l = [{ a: 1, custom: false, b: 2 }]; S.editBookSpell(l, 0, { b: 3, c: 4 }); return l; })(),
]);

const made = [
  {}, { lastMadeIndex: -5 }, { lastMadeIndex: -5, spells: [{ index: -9 }, { index: -3 }, { index: 4 }] },
  { lastMadeIndex: 3, spells: [{ index: -2 }, null, { index: -100002 }, { index: '-50' }, { index: -2.5 }] },
  { lastMadeIndex: -100001, spells: [{ index: -100005 }, { index: -1 }] }, { lastMadeIndex: '-4' }, null,
  { lastMadeIndex: -9007199254740991 }, { lastMadeIndex: -9007199254740992, spells: [{ index: -8 }] }, { spells: 'no' },
];
for (const e of made) add('nextMadeIndex', [e], S.nextMadeIndex(e));

const effect = (type, sub, k) => ({
  type, subType: sub, durationBase: k, durationMod: k + 1, durationPerLevel: k + 2, chanceBase: k + 3, chanceMod: k + 4,
  chancePerLevel: k + 5, magnitudeBaseLow: k + 6, magnitudeBaseHigh: k + 7, magnitudeLevelBase: k + 8, magnitudeLevelHigh: k + 9,
  magnitudePerLevel: k + 10,
});
add('madeRows', [{ effects: [effect(1, 2, 3), null, effect(-1, 0, 0), effect(0, -1, 7), { type: 5 }, { type: null, subType: 1 }, { type: '4' }, { subType: 2 }, 0] }],
  S.madeRows({ effects: [effect(1, 2, 3), null, effect(-1, 0, 0), effect(0, -1, 7), { type: 5 }, { type: null, subType: 1 }, { type: '4' }, { subType: 2 }, 0] }));

// The curse grant over made-up records: 92 (the werebeast's) and some of the vampires'.
const records = new Map();
for (const id of [92, 4, 90, 50, 85, 23, 6, 20]) records.set(id, { index: id, name: `!Rec${id}`, effects: [] });
setSpellRecordsByIndex(records);
const grantOf = (entity) => {
  const g = S.liveCurseGrant(entity);
  if (!g) return null;
  return { tag: g.tag, ids: g.ids, spells: g.ids.map((id) => records.get(id)).filter(Boolean).map((r) => g.copy(r)) };
};
const vamp = (clan) => ({ kind: 'racialOverride', racial: 'vampirism', clan });
const were = { kind: 'racialOverride', racial: 'lycanthropy' };
const books = [
  [],
  [{ index: 1, name: 'A' }, { index: 92, tag: 'lycanthrope', name: 'Wolf me' }, { index: 90, tag: 'vampire' }, { index: 50, tag: 'vampire' }, null],
  [{ index: 92, tag: 'other' }, { index: 4, tag: 'vampire', name: 'Kept' }, { index: 85, tag: 'vampire' }, { index: 23, tag: 'lycanthrope' }, { index: 3 }],
];
const effectsSets = [[], [were], [vamp(153)], [vamp(150), were], [{ ...vamp(155), ended: true }, were], [vamp('nope')], [null, vamp(151)]];
for (const fx of effectsSets) {
  for (const b of books) {
    const entity = { activeEffects: fx, spells: snap(b) };
    const grant = grantOf(entity);
    const got = S.curseBookOf(entity);
    add('curseBookOf', [snap(b), snap(grant)], snap(got));
  }
}
add('curseBookOf', [null, null], snap(S.curseBookOf({ spells: 'x' })));

console.log(`a_spell_acts: ${write('a_spell_acts.json')} cases`);
