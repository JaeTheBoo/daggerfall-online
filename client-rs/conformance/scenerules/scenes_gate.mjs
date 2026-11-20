// The Oblivion gate's scene rules (crates/dfo-scenerules/src/scenes/gate.rs).
import { screenBearing, wayOut, orderPeril, spoilsKeep } from '../../../src/scenes/gate/gateCourt.js';
import { gateSeatRegion } from '../../../src/scenes/gate/gateSeat.js';
import { vanguardLine } from '../../../src/scenes/gate/gateVanguard.js';
import { captiveShown } from '../../../src/scenes/gate/gateCaptive.js';
import { COURTS, ATTACKS } from '../../../src/net/gate/gateBrain.js';
import { GATE_LANE_SPAN } from '../../../src/net/gate/gateLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const d of [[1, 0], [0, 1], [-0.6, 0.8], [0.3, -2]]) for (const y of [0, 1, -2.5, Math.PI]) c.add('screenBearing', [d, y], screenBearing(d, y));
const disc = ([cx, cz, r]) => (x, z) => (x - cx) ** 2 + (z - cz) ** 2 < r * r;
for (const k of [0, 1, 5, 9]) {
  const C = COURTS[k] ?? COURTS[0];
  for (const d of [[0, 0, 3], [2, -1, 6.3], [0, 0, 40]]) for (const [ox, oz] of [[0, 0], [1.3, -0.7], [20, 3], [23.5, 0]]) {
    const dd = [C[0] + d[0], C[1] + d[1], d[2]];
    c.add('wayOut', [dd, C[0] + ox, C[1] + oz, k], wayOut(disc(dd), C[0] + ox, C[1] + oz, k));
  }
}
const os = [null, { name: 'Gaze', t: 0.5, now: 1, order: 'Hide', dir: [1, 0] }, { name: 'Brand', t: 1, color: [0, 1, 0], dir: [0, 0] }, { name: 'x', dir: null }, { name: 'y', dir: [-0.2, 0.9], now: 0 }];
for (const o of os) for (const yaw of [null, 0.7, NaN]) c.add('orderPeril', [o, yaw], orderPeril(o, yaw));
for (const C of COURTS) for (const [dx, dz] of [[0, 0], [10, -3]]) c.add('spoilsKeep', [C[0] + dx, C[1] + dz], spoilsKeep(C[0] + dx, C[1] + dz));
for (const d of [-1, 0, 5, 1.5, GATE_LANE_SPAN - 1, GATE_LANE_SPAN, GATE_LANE_SPAN * 3 + 7, GATE_LANE_SPAN * 9, GATE_LANE_SPAN * 10, NaN])
  c.add('gateSeatRegion', [d], gateSeatRegion(d, null));
for (const w of [null, { e: 0, s: 0, w: 1 }, { e: 0, s: 1, w: 1 }, { e: 0, s: 0, w: 2 }, { e: 1 }, { e: 2 }, { e: 3 }, { e: 4 }, { e: 5 }, { e: '1' }])
  c.add('vanguardLine', [w, 'Dagon'], vanguardLine(w, 'Dagon'));
const R = ATTACKS.reckon.id;
const cps = [null, { at: 0 }, { at: 100, s: 0, w: 0 }, { at: 100, s: 900, w: 0 }, { at: 100, s: 0, w: 7 }];
const atks = [null, { i: 7, a: R, at: 1000 }, { i: 8, a: R, at: 1000 }, { i: 7, a: R + 1, at: 1000 }];
for (const cp of cps) for (const atk of atks) for (const fell of [false, true]) for (const wrath of [null, 1]) for (const now of [500, 1000, 1200, 2600, 3000])
  c.add('captiveShown', [cp, atk, fell, wrath != null, now], captiveShown({ cp, atk, fell, wrath }, now));
console.log(`scenerules scenes_gate: ${c.write('scenes_gate.json')} cases`);
