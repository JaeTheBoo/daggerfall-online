// scenes/gate/gateArsenal.js createGateArsenal against the Rust: runs of judge and order calls on one arsenal (its
// marks remembered between calls), what each landed, pulled and stung, and the orders it gave.
import { createGateArsenal } from '../../../src/scenes/gate/gateArsenal.js';
import * as B from '../../../src/net/gate/gateBrain.js';
import { ruleseCases, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const rnd = mulberry32(31);
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];
const r2 = (a, b) => Math.round((a + rnd() * (b - a)) * 100) / 100;
const MARKED = ['chains', 'brand', 'torment', 'gaze'].map((k) => B.ATTACKS[k].id);
const PLACES = { p1: [3, 4], p2: [-6, 2], p3: [30, 30] };
const NAMES = { p1: 'Ann', p2: '', p3: 'Silas' };
const PROFS = [null, ['rime', 'colossal', 'vengeful'], ['storm', 'scarring', 'echoing'], ['venom', 'favoured']];
const ATK = () => {
  const a = rnd() < 0.9 ? pick(MARKED) : Math.floor(rnd() * 20);
  const tg = Array.from({ length: Math.floor(rnd() * 3) }, () => [r2(-12, 12), r2(-12, 12)]);
  const o = { i: Math.floor(rnd() * 4), a, at: pick([10000, 10000, 10000, NaN]), x: r2(-8, 8), z: r2(-8, 8), yw: 0, tg };
  if (rnd() < 0.8) o.pk = Array.from({ length: Math.max(1, tg.length) }, () => pick(['me', 'p1', 'p2', 'p3', '', 'q9']));
  return o;
};
for (let run = 0; run < 340; run++) {
  const me = pick(['me', 'p1', null]);
  const others = Array.from({ length: Math.floor(rnd() * 4) }, () => [r2(-12, 12), r2(-12, 12)]);
  const watching = rnd() < 0.08;
  const md = pick(PROFS), P = B.fightProfile(md);
  const log = [];
  const ars = createGateArsenal({
    me: () => me,
    placeOf: (id) => PLACES[id] ?? null,
    nameOf: (id) => NAMES[id] ?? null,
    others: () => others,
    land: (_atk, _P, so) => log.push(['land', so.pct, so.base, so.name, so.el ?? null, so.saved]),
    pull: (vx, vz) => log.push(['pull', vx, vz]),
    pullDecay: 18,
    sting: () => log.push(['sting']),
    watching: () => watching,
  });
  const steps = [],
    outs = [];
  let atk = ATK();
  for (let k = 0; k < 14; k++) {
    if (rnd() < 0.35) atk = ATK();
    const s = rnd() < 0.05 ? null : { atk: rnd() < 0.05 ? null : atk, phase: pick([1, 2, 3]), fell: rnd() < 0.05, wrath: rnd() < 0.05 ? pick([1, false, 0]) : null };
    const mine = rnd() < 0.08 ? null : rnd() < 0.5 ? [r2(-6, 6), r2(-6, 6)] : [r2(-14, 14), r2(-14, 14)];
    const yaw = r2(-Math.PI, Math.PI), now = pick([8000, 9000, 9500, 9850, 9900, 9999, 10000, 10000, 10050, 10100, 10300, 10500, 11000, 13000]);
    log.length = 0;
    if (rnd() < 0.5) {
      const standing = rnd() < 0.9;
      ars.judge(s, now, P, mine, yaw, standing);
      steps.push(['judge', s, now, mine, yaw, standing]);
      outs.push([[...log], ars.blindAt()]);
    } else {
      const o = ars.order(s, now, P, mine, yaw);
      steps.push(['order', s, now, mine, yaw]);
      outs.push([o ?? null, [...log]]);
    }
    if (rnd() < 0.03) {
      ars.reset();
      steps.push(['reset']);
      outs.push(null);
    }
  }
  add('run', [me, others, watching, md, steps], outs);
}
console.log(`rulese scenes_gate_arsenal: ${write('scenes_gate_arsenal.json')} cases`);
