// src/ai/cover.js's pure laws: which flats are cover, their proxies, the ray against one (sight ends, missile holds,
// felled and person proxies) and a missile's step. tests/cover.rs replays them.
import * as C from '../../../src/ai/cover.js';
import { part, rng } from './enc.mjs';

const P = part('cover');
const R = rng(88);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
for (let i = 0; i < 300; i++) {
  const arch = pick([199, 201, 210, 216, 500, 504, 213]), size = R() < 0.1 ? null : { w: pick([0.4, 0.5, 1, 3, 15]), h: pick([1, 1.2, 2, 8]) };
  P.put('flat', [arch, size ? [size.w, size.h] : null], C.isCoverFlat(arch, 0, size));
  if (size) {
    const base = [(R() - 0.5) * 100, R() * 5, (R() - 0.5) * 100], tree = R() < 0.5;
    P.put('proxies', [base, size.w, size.h, tree], C.coverProxies(base, size, { tree }).map(({ c, r, h, lift }) => ({ c, r, h, lift })));
  }
}
for (let i = 0; i < 3300; i++) {
  const base = [(R() - 0.5) * 6, R() * 2, (R() - 0.5) * 6];
  const cyl = { c: base, r: pick([0.3, 0.5, 1, 2]), h: pick([1, 2, 5]), lift: pick([0, 0, 1.5]) };
  const no = R() < 0.05;
  if (no) cyl.c = Object.assign([...base], { noCover: true });
  const o = [(R() - 0.5) * 12, R() * 6 - 1, (R() - 0.5) * 12];
  let d = R() < 0.05 ? [0, pick([1, -1]), 0] : R() < 0.7 ? [base[0] - o[0] + (R() - 0.5), base[1] + cyl.lift + R() * cyl.h - o[1], base[2] - o[2] + (R() - 0.5)] : [R() - 0.5, (R() - 0.5) * 0.6, R() - 0.5];
  const l = Math.hypot(...d); d = d.map((v) => v / l);
  const max = pick([1, 5, 20, Infinity]), end = R() < 0.4 ? R() * 12 : null;
  const holds = R() < 0.2 ? Array.from({ length: 1 + Math.floor(R() * 2) }, () => [base[0] + (R() - 0.5), base[1] + R() * 2, base[2] + (R() - 0.5)]) : [];
  let got;
  if (holds.length) {
    // the holds reach rayUpright through the index's hit alone: an index of this one proxy, with the switch on
    const idx = C.createCoverIndex({ enabled: () => true });
    idx.add('k', [{ c: cyl.c, r: cyl.r, h: cyl.h, lift: cyl.lift }]);
    got = idx.hit(o, d, Number.isFinite(max) ? max : 20, false, holds.flat());
  } else got = C.rayCylinder(o, d, cyl, max, end);
  P.put('ray', [base, cyl.r, cyl.h, cyl.lift, no, o, d, holds.length && !Number.isFinite(max) ? 20 : max, holds.length ? null : end, holds], got);
}
for (let i = 0; i < 600; i++) {
  const cov = pick([Infinity, 0, 0.1, 0.5, 1, 3, R() * 4]), wall = pick([Infinity, 0.2, 1, 2, R() * 4]);
  const reach = pick([0.5, 1, 2, 3]), rad = pick([0, 0.1, 0.25]), len = pick([0, 1e-10, 0.5, 2]), swept = R() < 0.3;
  P.put('step', [cov, wall, reach, rad, len, swept], C.coverStep(cov, wall, reach, rad, len, swept));
}
console.log(`actors/cover: ${P.done()} cases`);
