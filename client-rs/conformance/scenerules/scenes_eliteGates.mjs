// The Elite Gates' scene rules (crates/dfo-scenerules/src/scenes/elite_gates.rs).
import { egBackOf, egRestVitals, egWitnessDamp, egLifelineOf } from '../../../src/scenes/eliteGates/egClient.js';
import { egToldAt, egPlateY, egPresenceOf, egGivenAt, egShieldBreach, egTouchedX, egChainMates, egPhaseCard } from '../../../src/scenes/eliteGates/egFight.js';
import { maxFatigue } from '../../../src/systems/statMods.js';
import { EG_BOSS_KEYS } from '../../../src/net/eliteGates/egLords.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const B = '0123456789abcdef';
const backs = [null, 5, 'nope', '{"b":"0123456789abcdef","seed":-1}', { b: B }, { b: B, x: 1 }, { b: 'XYZ' }, { b: B.toUpperCase() },
  { b: B, seed: 4294967297, op: 2.5, geo: 3, ew: -1, rh: 1, h: 2.2, in: 1, li: [3, 1.5, -2, 0], wf: 9 },
  { b: B, seed: 7, op: NaN, li: [0, 1, 2, 3] }, { b: B, li: [2, 1, 2] }, { b: B, li: [2, 1, 'x', 3], rh: true, in: '1' },
  JSON.stringify({ b: B, seed: 12, op: -4, geo: 1e16, h: 1 })];
for (const v of backs) c.add('egBackOf', [v], egBackOf(v));
for (const [m, mm, f, st, en] of [[10, 100, 5, 0.5, 0.25], [95, 100, 49, 0.4, 0.4], [0, 0, 0, 0, 0], [undefined, 80, undefined, 0.2, 0.3], [3, 7, 2, 50, 50]])
  for (const p of [-1, 0, 0.1, 0.25, 0.5, 1, NaN]) {
    const ent = { magicka: m, maxMagicka: mm, fatigue: f, stats: { strength: st, endurance: en } };
    const fm = maxFatigue(ent);
    egRestVitals(ent, p);
    c.add('egRestVitals', [m ?? 0, mm, f ?? 0, fm, p], [ent.magicka ?? 0, ent.fatigue ?? 0]);
  }
let cur = null;
const wants = [[0, 0, 0], [1, 0, 0], [1.5, 0.2, -0.3], [1.5, 0.2, -0.3], [20, 0, 0], [20.4, 1, 0.1], [21, 1, 0.2]];
for (const dt of [0.016, 0.1, 0, 0.5]) for (const w of wants) {
  const before = cur ? { p: [...cur.p], v: [...cur.v], who: cur.who } : null;
  cur = egWitnessDamp(cur, w, dt, 'w' + dt);
  c.add('egWitnessDamp', [before, w, dt, 'w' + dt], { p: [...cur.p], v: [...cur.v], who: cur.who });
}
const E = { h: 3, co: [['a', 'Ann', 1, 1, 0, 1], ['b', 'Bo', 2, 0, 1, 0], ['c', 'Cy', 3, 1, 1, 1]],
  ms: [['a', 1, 2, 3, 4, [], [[26, 2]], 1], ['b', 0, 0, 0, 0, [], [[26, 3], [5, 1]], 2], ['c', 0, 0, 0, 0, [], [[26, 1]], -1]] };
const E2 = { co: [['a', 'Ann', 1, 1, 1, 1], ['z', 'Zed', 2, 1, 1, 1]], ms: [['z', 0, 0, 0, 0, [], [[26, 7]], 0]] };
for (const s of [E, E2]) for (const me of ['a', 'b', 'c', 'q']) {
  c.add('egLifelineOf', [s, me, ['a', 'b', 'c', 'z']], egLifelineOf(s, me, ['a', 'b', 'c', 'z']));
  for (const hy of [null, { x: 1 }]) c.add('egShieldBreach', [s, me, 0.4, hy], egShieldBreach(s, me, 0.4, hy));
}
c.add('egShieldBreach', [{ co: [] }, null, 1, null], egShieldBreach({ co: [] }, null, 1, null));
for (const bl of [null, {}, { s: [] }, { s: [['x', 1, 2], ['d', 3, 4]] }, { s: [null, ['l', 1, NaN], ['c', -2, 5.5]] }, { s: ['d12', ['r', 0, 0]] }, { s: [['d', '1', 2]] }])
  for (const feet of [null, [7, 8, 9]]) c.add('egToldAt', [bl, feet], egToldAt(bl, feet));
const spec = { discs: [{ role: 'pillar', x: 0, z: 0, r: 2, y: 4 }, { role: 'floor', x: 10, z: 0, r: 5, y: 9 }, { role: 'pillar', x: 20, z: 0, r: 1 }],
  ramps: [{ ax: 0, az: 10, bx: 0, bz: 20, hw: 1, y0: 0, y1: 5 }, { ax: 5, az: 5, bx: 5, bz: 5, hw: 2, y0: 1, y1: 3 }] };
for (const p of [[0, 0], [1.9, 0.5], [10, 0], [20, 0.5], [0, 10], [0.5, 15], [0, 20], [1.2, 15], [5, 5], [6, 6], [50, 50]])
  for (const sp of [spec, {}]) c.add('egPlateY', [sp, p], egPlateY(sp, { plate: p }));
for (const k of [...EG_BOSS_KEYS, 'nobody', '']) c.add('egPresenceOf', [k], egPresenceOf(k));
const bodies = [{ x: 1, z: 2, y: 0.5, role: 0 }, { x: -3, z: 4, role: 1 }, { x: 0, z: 0, y: 2, role: 2, mv: { x: 0, z: 0, tx: 10, tz: 0, v: 2, at: 1000, y: 1, ty: 3 } }];
for (const b of bodies) for (const t of [0, 2000, 9000]) for (const top of [NaN, 7.5])
  c.add('egGivenAt', [b, [100, 10, -50], t, top], egGivenAt(b, [100, 10, -50], t, top));
const twins = EG_BOSS_KEYS.indexOf('twins'), other = twins === 0 ? 1 : 0;
const F = { bodies: [{ i: 1, role: 0, k: twins, pt: 0 }, { i: 2, role: 0, k: twins, pt: 1 }, { i: 3, role: 0, k: other }, { i: 4, role: 1, k: twins }],
  mk: [['me', 2, 5000], ['me', 3, 1000], ['you', 3, 9000]] };
for (const o of [1, 2, 3, 4, 9, 1.5, undefined]) for (const me of ['me', 'you', null]) for (const t of [500, 3000, 6000])
  c.add('egTouchedX', [F, { o }, me, t], egTouchedX(F, { o }, me, t));
// a boss key read as a property: a canonical whole-number string is the same index
const FK = { bodies: [{ i: 1, role: 0, k: String(twins), pt: 0 }, { i: 2, role: 0, k: `0${twins}`, pt: 0 }, { i: 3, role: 0, k: `${twins}.0`, pt: 0 }, { i: 4, role: 0, k: -0, pt: 0 }],
  mk: [['me', 2, 5000], ['me', 3, 5000]] };
for (const o of [1, 2, 3, 4]) c.add('egTouchedX', [FK, { o }, 'me', 3000], egTouchedX(FK, { o }, 'me', 3000));
// rows whose cells are missing, null, numbers or absent: undefined drops, null stays, === is strict, keys are String()
const E3 = { h: 2, co: [['a', 'Ann', 1, 1, 0, 1], [5, 'Five', 1, 0, 1, 1], ['5', 'Str', 1, 1, 1, 0], [], [null, 'Nul', 1, 1, 1, 1], [true, 'T', 1]],
  ms: [['a', 0, 0, 0, 0, [], null], [5, 1, 1, 1, 1, [], [[26, 1]], 3], ['5', 0, 0, 0, 0, []], [], [null, 0, 0, 0, 0, [], [], null]] };
for (const me of ['a', '5', null]) c.add('egShieldBreach', [E3, me, null, null], egShieldBreach(E3, me, null, null));
const tx = [['a', 'b', 2], ['b', 'c', 2], ['c', 'd', 1], ['e', 'd', 2], ['d', 'a', 2], [1, 'a', 2], null, ['x', 'y', 2]];
for (const me of ['a', 'b', 'd', 'x', 'q', '']) c.add('egChainMates', [tx, me], egChainMates(tx, me));
c.add('egChainMates', [[], 'a'], egChainMates([], 'a'));
for (const k of [...EG_BOSS_KEYS, 'nobody']) for (const ph of [1, 2, 3, 4, 2.5]) for (const cc of [0, 1, 2])
  c.add('egPhaseCard', [k, ph, cc], egPhaseCard(k, ph, cc));
console.log(`scenerules scenes_eliteGates: ${c.write('scenes_eliteGates.json')} cases`);
