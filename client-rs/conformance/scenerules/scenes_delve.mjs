// The delves' scene rules (crates/dfo-scenerules/src/scenes/delve.rs).
import { delveCrystalOf, delveCrystalC } from '../../../src/scenes/delve/delveBodies.js';
import { holdStandPlaces } from '../../../src/scenes/delve/delveHold.js';
import { chestYaw } from '../../../src/scenes/delve/delveHost.js';
import { delvePlanWire, phaseMs, delveView } from '../../../src/scenes/delve/delveOnline.js';
import { DELVE_KIND_NAMES, DP } from '../../../src/net/delve/delveLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const x of [999, 1000, 1015, 1016, 1255, 1256, 1100.5, NaN, -3]) c.add('delveCrystalOf', [x], delveCrystalOf(x));
for (const [i, j] of [[0, 0], [3, 7], [15, 15]]) c.add('delveCrystalC', [i, j], delveCrystalC(i, j));
const sites = [];
for (const [n, kind] of DELVE_KIND_NAMES.entries()) for (const tier of ['normal', 'elite'])
  sites.push({ i: n, kind, x: 10 + n * 3.3, y: -2 + n, z: -40 + n * 7.1, r: 6 + n, tier, vault: n % 2 ? [12 + n, -2, -30] : [10 + n * 3.3, -2 + n, -40 + n * 7.1 + 5] });
for (const s of sites.slice(0, 4)) for (const n of [0, 1, 4, 9]) c.add('holdStandPlaces', [s, n], holdStandPlaces(s, n));
for (const s of sites) c.add('chestYaw', [s], chestYaw(s));
c.add('chestYaw', [{ ...sites[0], vault: null }], chestYaw({ ...sites[0], vault: undefined }));
for (const tier of ['normal', 'elite']) c.add('delvePlanWire', [sites, 'h123', tier], delvePlanWire(sites, 'h123', tier));
for (const kind of DELVE_KIND_NAMES) for (const p of Object.values(DP)) for (const k of [0, 3, 5]) c.add('phaseMs', [kind, p, k], phaseMs(kind, { p }, k));
const words = [null, { p: 0 }, { p: DP.gather, wl: 1500 }, { p: DP.wave, w: 2, wz: 5, wl: -1, h: [5, 0, 3], hd: 1, me: { hd: 1 }, wt: [[1, 0, 2, 3], [0, 1, 4, 5]] },
  { p: DP.show, n: 4, or: [2, 0, 1], wl: 400, fl: 1, fx: [1, 2, 3], fo: 1, me: { fm: 1 } }, { p: DP.show, n: 4, wl: 900 },
  { p: DP.work, n: 5, wl: 1000, lt: 7, lb: 2, hx: 3, kn: 'k', nx: 99, me: { hd: -1 } }, { p: DP.spring, fo: 1, fx: [1, 2] }, { p: DP.won }, { p: DP.sunk, wl: 20000 }];
for (const s of sites) {
  let prev = null;
  for (const st of words) {
    const v = delveView(s, st, prev);
    c.add('delveView', [s, st, prev], v);
    if (v) prev = v;
  }
}
console.log(`scenerules scenes_delve: ${c.write('scenes_delve.json')} cases`);
