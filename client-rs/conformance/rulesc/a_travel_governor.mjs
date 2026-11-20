// travel/travelGovernor.js and travel/travelPorts.js against crates/dfo-rulesc/src/systems/travel/{governor,ports}.rs:
// fixtures/rulesc/a_travel_governor.json. A governor run is a list of frames; its answer each frame's rate and ceiling.
import * as G from '../../../src/systems/travel/travelGovernor.js';
import * as P from '../../../src/systems/travel/travelPorts.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const r = mulberry32(9);
add('consts', [], [G.TV_GOV_HOLD_S, G.TV_GOV_SETTLE_S, G.TV_GOV_CLEAR_S, G.TV_GOV_STEP, G.TV_GOV_FLOOR, G.TV_GOV_LEAD_S]);
for (const n of [0, 0.5, 4.9, 5, 7, 12.5, 99, 100, -3, NaN]) add('stepDown', [n], G.stepDown(n));
for (const max of [100, 40, 1]) for (let run = 0; run < 4; run++) {
  const g = G.createLoadGovernor({ max });
  const frames = [];
  for (let i = 0; i < 120; i++) {
    const owed = r() < 0.05 ? [[Math.floor(r() * 5) + 10, Math.floor(r() * 5) + 480]] : null;
    const f = { dt: r() * 0.3, unbuilt: r() < (run % 2 ? 0.7 : 0.3) ? Math.floor(r() * 4) : 0, requested: [1, 5, 40, 100, 0, 73][Math.floor(r() * 6)], owed, feet: owed && r() < 0.8 ? { x: 12 * 32768 + r() * 9000, z: 17 * 32768 } : null, speedMps: [0, 1.4, 6][i % 3] };
    if (i === 60) { g.reset(); frames.push(['reset', null, g.ceiling]); continue; }
    const got = g.step(f.dt, f);
    frames.push([f, got, g.ceiling]);
  }
  add('governor', [max, run], frames);
}
const dg = G.createLoadGovernor();
add('governorDefault', [], [dg.ceiling, dg.step(1), dg.step(1, {})]);
for (const q of [{ height: 150, pitch: -0.5, fovY: 0.9 }, { height: 450, pitch: -0.2, fovY: 0.6, back: 10, far: 9000 }, { height: 300, pitch: 0, fovY: 1 }, { height: 300, pitch: -0.45, fovY: 0.9, far: 2000 }])
  add('viewReach', [q.height, q.pitch, q.fovY, q.back ?? 0, q.far ?? Infinity], G.viewReach(q));
const built = (x, y) => (x * 3 + y * 5) % 4 !== 0;
for (const [c, rad] of [[{ x: 10, y: 10 }, 2], [{ x: 1400, y: 700 }, 3], [{ x: -1, y: 0 }, 0]]) {
  const out = [[9, 9]];
  const n = G.unbuiltAround(c, rad, built, out);
  add('unbuiltAround', [c.x, c.y, rad], [n, out]);
}
add('unbuiltCount', [], G.unbuiltCount());
for (let i = 0; i < 30; i++) {
  const owed = Array.from({ length: i % 4 }, () => [Math.floor(r() * 6), 494 + Math.floor(r() * 6)]);
  const feet = i % 7 === 0 ? null : { x: r() * 6 * 32768, z: r() * 6 * 32768 };
  add('owedMetres', [feet, owed], G.owedMetres(feet, owed));
}
for (const [m, s, l] of [[100, 1.4, 4], [5000, 1.4, 4], [5000, 6, 4], [3, 6, 4], [Infinity, 1, 4], [100, 0, 4], [100, NaN, 4], [800, 5, 2]]) add('leadCap', [m, s, l], G.leadCap(m, s, l));
for (const [p, b] of [[null, null], [{ speed: 3 }, null], [{ speed: 3 }, { way: 5 }], [{}, { way: 'x' }], [{ speed: 7 }, { way: 2 }]]) add('travellerPace', [p?.speed ?? null, b?.way ?? null], G.travellerPace(p, b));

add('portTables', [], [[...P.PORT_LOCATION_IDS_MAIN], [...P.PORT_LOCATION_IDS_EXTRAS]]);
const ids = [443401, 205676, 5229, 1, 0, null, undefined, NaN, Infinity, 443401 + (1 << 20), 443401 + (5 << 20), -1, 2 ** 31 + 443401, 1.5, 343439];
for (const id of ids) {
  add('maskMapId', [id ?? null], id == null ? null : P.maskMapId(id));
  add('hasPort', [id ?? null], P.hasPort(id));
}
P.setSeatHarbours((m) => m === 1 || m === 2 ** 31 + 443401 + 7);
for (const id of [1, 2, null, 443401, 2 ** 31 + 443401 + 7]) add('hasPortFor', [id], P.hasPortFor(id));
P.setSeatHarbours(null);
add('hasPortForCleared', [1], P.hasPortFor(1));
console.log(`a_travel_governor: ${write('a_travel_governor.json')} cases`);
