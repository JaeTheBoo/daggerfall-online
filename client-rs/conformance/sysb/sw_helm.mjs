// The journey's hand on the helm (crates/dfo-sysb/src/sw/sea_helm.rs): seaHelm.js. Seeded runs of many frames, so the
// helm's memory carries from frame to frame as it does at sea.
import * as h from '../../../src/systems/seaHelm.js';
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const d of [-540, -360, -181, -180, -179.5, -0, 0, 179, 180, 181, 359, 360, 720.25, 1e9, NaN]) c.add('foldDeg', [d], h.foldDeg(d));
for (const [x, z] of [[0, 1], [1, 0], [-1, 0], [0, -1], [0.3, -0.7], [-0, -1], [0, 0], [-0, 0]]) c.add('headingOf', [x, z], h.headingOf(x, z));
for (const w of [-5, 0, 3, 9.23, 20]) c.add('reach', [w, 500], [h.seaHelmReach(w), h.seaHelmLook({ reach: 500 }, w), h.seaHelmLook(null, w)]);
for (const [s, sq] of [[0, 0], [2, 2], [3, 2], [1, 0]]) c.add('squareOnly', [s, sq], h.squareOnly({ Sails: Array(s), SailsSquare: Array(sq) }));

const pick = (r, l) => l[Math.floor(r() * l.length)];
// The Rust test draws the same frames off the same mulberry32 seed, in the same order: only the answers are written.
for (let seed = 1; seed <= 60; seed++) {
  const r = mulberry32(seed);
  const st = h.createSeaHelm();
  const fixed = { hasSails: r() < 0.85, squareOnly: r() < 0.3, landfall: r() < 0.3, crewed: r() < 0.3, free: r() < 0.2 };
  const frames = [];
  for (let i = 0; i < 50; i++) {
    const q = {
      ...fixed,
      heading: (r() - 0.5) * 720, bearing: (r() - 0.5) * 720, wind: [(r() - 0.5) * 4, (r() - 0.5) * 4],
      sailsUp: r() < 0.5, canSail: r() < 0.8, way: (r() - 0.2) * 12, dt: pick(r, [0.016, 0.5, 2, 5]),
      landAhead: pick(r, [Infinity, 50, 110, 150, 400]), freer: pick(r, [-1, 1]), oarWay: r() * 4, sailWay: r() * 6,
      markAhead: pick(r, [Infinity, 90, 300]), hullAhead: pick(r, [Infinity, Infinity, 100]), dist: r() * 40000,
    };
    const out = h.seaHelmStep(st, q);
    frames.push([out.turn, out.sails, out.row, out.course, st.tack, st.stall, st.oars, st.reach]);
  }
  c.add('seaHelmStep', [seed], frames);
}
for (let seed = 1; seed <= 40; seed++) {
  const r = mulberry32(seed * 7);
  const st = { ...h.seaClock(), helm: { reach: 0 } };
  const frames = [];
  let dist = 5000;
  for (let i = 0; i < 200; i++) {
    dist += (r() - 0.6) * 30;
    st.helm.reach = r() < 0.2 ? 200 : 0;
    const gs = pick(r, [1, 5, 10]);
    const stop = h.seaNoWay(st, dist, gs);
    frames.push([stop, st.best, st.ref, st.bestS, st.detourS]);
  }
  c.add('seaNoWay', [seed], frames);
}
console.log(`sysb sw_helm: ${c.write('sw_helm.json')} cases`);
