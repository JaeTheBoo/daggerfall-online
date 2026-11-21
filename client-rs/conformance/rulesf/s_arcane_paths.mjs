// arcanePaths.js's choice and words against the Rust (crates/dfo-rulesf systems::arcane_paths).
import * as ap from '../../../src/systems/arcanePaths.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const SCHOOLS = [22, 23, 24, 25, 26, 27];
const rng = mulberry32(4711);
const pick = (a) => a[Math.floor(rng() * a.length)];
const sub = (a, n) => a.filter(() => rng() < n);

// characters: Master Skills on or off, online or not, masteries among the schools and others, careers' groups
const ents = [];
for (let i = 0; i < 60; i++) {
  const groups = { primarySkills: sub(SCHOOLS, 0.2), majorSkills: sub(SCHOOLS, 0.3), minorSkills: sub(SCHOOLS, 0.4) };
  ents.push({
    isPlayer: true,
    _online: rng() < 0.3,
    masterSkills: rng() < 0.7,
    masteredSkills: [...sub(SCHOOLS, 0.5), ...(rng() < 0.3 ? [0, 5] : [])],
    career: groups,
    skills: Array.from({ length: 35 }, () => Math.floor(rng() * 120)),
    arcanePath: rng() < 0.25 ? pick(['battlemage', 'seer', 'nope', 7]) : undefined,
    pathPrompted: rng() < 0.2,
  });
}
const ids = ['battlemage', 'trickster', 'riftwalker', 'warden', 'wardwright', 'shadowcaster', 'spellbreaker', 'bloodmage',
  'elementalist', 'seer', 'lightbringer', 'enchanter', 'necromancer', 'soulbinder', 'hierophant', 'nope', ''];
for (const id of ids) {
  add('pathWords', [id], ap.pathWords(id));
  add('isPathId', [id], ap.isPathId(id));
}
for (const a of [...SCHOOLS, 0]) for (const b of [...SCHOOLS, 0]) add('pathOfPair', [a, b], ap.pathOfPair(a, b)?.id ?? null);
for (let n = 0; n <= 16; n++) add('pathOfSignatureIndex', [-46100 - n], ap.pathOfSignatureIndex(-46100 - n)?.id ?? null);
for (const p of ap.PATHS) {
  add('pathSchoolsText', [p.id], ap.pathSchoolsText(p));
  add('pathPowerRows', [p.id], ap.pathPowerRows(p));
  add('pathAboutRows', [p.id], ap.pathAboutRows(p));
}
add('pathAboutRows', [null], ap.pathAboutRows(null));
add('PATH_SPELL_MOST', [], ap.PATH_SPELL_MOST);
add('declined', [], [ap.pathDeclinedText(), ap.pathDeclinedGrowthText()]);
for (const e of ents) {
  const view = JSON.parse(JSON.stringify(e));
  add('entity', [view], {
    pathPossible: ap.pathPossible(e),
    masteredSchools: ap.masteredSchools(e),
    pathOf: ap.pathOf(e)?.id ?? null,
    pathChoices: ap.pathChoices(e).map((p) => p.id),
    next: ap.nextPathChoice(e)?.id ?? null,
    refusals: ids.map((id) => ap.pathRefusal(e, id)),
    rows: ids.map((id) => [ap.pathChoiceRows(e, id), ap.pathChoiceRows(e, id, { others: false })]),
    choose: ids.map((id) => {
      const c = { ...e, masteredSkills: [...e.masteredSkills] };
      const r = ap.choosePath(c, id);
      return [r.ok, r.text, c.arcanePath ?? null];
    }),
  });
}
for (let n = 0; n <= 4; n++) {
  const open = ap.PATHS.slice(n, n * 2);
  add('pathsOpenRows', [open.map((p) => p.id), false], ap.pathsOpenRows(open));
  add('pathsOpenRows', [open.map((p) => p.id), true], ap.pathsOpenRows(open, { growth: true }));
}
const saves = [null, 3, {}, { arcanePath: null }, { arcanePath: 'nope' }, { arcanePath: 5 }, { arcanePath: 'seer' },
  { arcanePath: 'seer', masteredSkills: [24] }, { arcanePath: 'seer', masteredSkills: [24, 27] },
  { arcanePath: 'seer', masteredSkills: ['24', '27'] }, { arcanePath: 'warden', masteredSkills: 'x' }];
for (const s of saves) add('pathFindings', [s], ap.pathFindings(s));
const sig = (id) => ({ path: id, index: ap.PATH_BY_ID[id].spell.index });
const books = [[], null, [sig('seer')], [sig('seer'), sig('seer')], [sig('seer'), sig('warden')],
  [{ path: 'seer', index: 4 }], [sig('seer'), { name: 'x' }], [{ path: 'seer', index: '-46110' }]];
for (const b of books) for (const m of [[24, 27], [24], [], null, [25, 23]]) add('pathWitnessed', [b, m], ap.pathWitnessed(b, m));
console.log(`rulesf s_arcane_paths: ${write('s_arcane_paths.json')} cases`);
