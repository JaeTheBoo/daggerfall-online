// allyCast.js against the Rust (crates/dfo-rulesf systems::ally_cast): the reaches and lists, the castable tests, the
// receiver's record, the frame, the lines and the quiet gate.
import * as ac from '../../../src/systems/allyCast.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(2718);
const int = (lo, hi) => lo + Math.floor(rng() * (hi + 1 - lo));
const pick = (a) => a[Math.floor(rng() * a.length)];
const chance = (p) => rng() < p;

add('consts', [], [ac.PERSON_RADIUS, ac.ALLY_TOUCH_REACH, ac.ALLY_RANGE_REACH, [...ac.ALLY_CAST_TYPES], [...ac.COMPANION_UNREAD_TYPES],
  [...ac.STRANGER_CAST_TYPES], ac.ALLY_ARM_RADIUS, ac.ALLY_ARMED_LINE, ac.COMPANION_ARMED_LINE, ac.GIFT_LINE_QUIET_S]);

const effect = () => {
  const r = int(0, 12);
  if (r === 0) return pick([null, 5, 'x', {}, { type: -1 }, { type: 10.5 }, { type: '10' }]);
  const type = r < 7 ? pick([...ac.ALLY_CAST_TYPES]) : int(0, 45);
  return { type, subType: int(-1, 7), magnitude: int(1, 20) };
};
const spell = () => {
  const s = {};
  if (chance(0.95)) s.effects = chance(0.05) ? pick([{}, 'x', null]) : [...Array(int(0, 5))].map(effect);
  if (chance(0.9)) s.name = pick(['Heal', 'Regen', '', 7, null, { a: 1 }]);
  if (chance(0.8)) s.element = pick([0, 1, 2, 3, 4, null, 'x']);
  if (chance(0.8)) s.rangeType = pick([0, 1, 2, 3, 4, '2', null]);
  if (chance(0.8)) s.icon = pick([0, 5, 68, 69, -1, 3.5, '4', null]);
  return s;
};
for (let n = 0; n < 300; n++) {
  const s = chance(0.03) ? pick([null, 5, 'x']) : spell();
  const effects = Array.isArray(s?.effects) ? s.effects : [];
  const level = pick([1, 5, 30, 34, 0, -3, 12.7, '9', 'x', null, true, 1e9]);
  const to = pick(['p1', 7, null]);
  let frame;
  try { frame = ac.allyCastFrame(s, level, to); } catch { frame = 'throw'; }
  add('spell', [s, level, to], {
    fx: effects.map((e) => [ac.allyEffect(e), ac.companionEffect(e), ac.strangerEffect(e)]),
    castable: [ac.allyCastable(s), s && Array.isArray(s.effects) ? ac.companionCastable(s) : null, ac.strangerCastable(s)],
    record: [ac.allyCastSpell(s), ac.allyCastSpell(s, { stranger: true }), ac.allyCastSpell(s, { companion: true })],
    reach: ac.allyReachFor(s?.rangeType ?? null),
    frame,
  });
}
add('lines', [], [ac.allyCastCasterLine('Heal', 'Bran'), ac.allyCastCasterLine('', 'Bran'), ac.allyCastTargetLine('Bran', 'Heal'),
  ac.allyCastTargetLine('Bran', ''), ac.allyCastPlaqueLine('Heal', 'Hilda'), ac.allyCastPlaqueLine('', 'Hilda')]);
for (const names of [[], ['A'], ['A', 'B'], ['A', '', 'B', 'A', 'C'], ['', '']]) add('many', [names], ac.allyCastCasterLineMany('Heal', names));

for (let n = 0; n < 6; n++) {
  let now = 0;
  const gate = ac.createGiftLineGate(() => now);
  const steps = [];
  for (let i = 0; i < 400; i++) {
    now += pick([0, 50, 500, 3000, 9999, 10000, 12000]);
    const key = `k${int(0, n === 0 ? 3 : 90)}`;
    const fresh = chance(0.05);
    steps.push([now, key, fresh, gate(key, fresh)]);
  }
  add('gate', [steps], null);
}
console.log('d_ally_cast', write('d_ally_cast.json'));
