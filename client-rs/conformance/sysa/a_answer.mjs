// Part a's talk answer rules (crates/dfo-sysa answer_pipeline), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_answer.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as ap from '../../../src/systems/answerPipeline.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261128);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];

for (let q = -1; q < 14; q++) add('ans.qindex', [q], ap.getClassicQuestionIndex(q));
for (const i of [0, 7, 8, 9, 33, -1]) add('ans.org', [i], ap.organizationInfoRecord(i));
add('ans.lookups', [], ap.REGIONAL_LOOKUP_INDEXES);
for (let i = 0; i < 600; i++) {
  const key = pick([int(0, 0xffffff), int(0, 0x7fffffff), -int(1, 1e6), 2 ** 32 + int(0, 255), NaN]);
  const index = pick([...ap.REGIONAL_LOOKUP_INDEXES, int(0, 45), 1.5, -1]);
  const faction = pick([21, 22, 24, 26, 27, 29, 33, 35, 40]);
  add('ans.key', [key, index, faction], ap.checkLocationKeyForRegionalBuilding(key, index, faction));
}
const line = (id) => (id === 477 ? null : `Castle ${id}...`);
for (const [r, l] of [['Daggerfall', 'Daggerfall'], ['Wayrest', 'Wayrest'], ['Sentinel', 'Sentinel'], ['Betony', 'Betony'], ['Daggerfall', 'Old Mine...'], ['Daggerfall', null], [null, null]])
  add('ans.dungeon', [r, l], ap.specialDungeonName(r, l, line));
console.log(`sysa a_answer: ${write('a_answer.json')} cases`);
