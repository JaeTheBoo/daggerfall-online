// Hunting's trace act and the Recall anchor (crates/dfo-sysb/src/sw/trace_act.rs, teleport_anchor.rs). The trace's
// runs are seeded: the Rust test draws the same line and aims off mulberry32 in the same order.
import { toLine, createTraceAct } from '../../../src/systems/traceAct.js';
import * as ta from '../../../src/systems/teleportAnchor.js';
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const lines = [[[0, 0]], [[0, 0], [1, 1]], [[-7, 0.5], [-3.5, -1], [0, 2], [3.5, 0], [7, -0.4]], [[1, 1], [1, 1]]];
for (const l of lines) for (const [x, y] of [[0, 0], [2, -1], [-9, 3], [7, -0.4], [0.5, 0.5]]) c.add('toLine', [x, y, l], toLine(x, y, l));

// a run: the line off the seed, then frames aiming along it with noise, holding mostly
for (let seed = 1; seed <= 80; seed++) {
  const r = mulberry32(seed);
  const tier = Math.floor(r() * 7), rank = Math.floor(r() * 120), band = 0.5 + r(), gentle = r() < 0.15;
  const act = createTraceAct({ tier, rank, band, gentle, rng: r });
  const out = [act.state.points.length];
  let yaw = -7 + (r() - 0.5) * 2;
  for (let i = 0; i < 90 && !act.state.done; i++) {
    const dt = [0.016, 0.05, 0.1, 0.4, NaN][Math.floor(r() * 5)];
    const held = r() < 0.93;
    yaw += r() * 0.6;
    const pts = act.state.points;
    const near = pts.reduce((b, p) => (Math.abs(p[0] - yaw) < Math.abs(b[0] - yaw) ? p : b), pts[0]);
    const aim = r() < 0.03 ? null : { yaw, pitch: near[1] + (r() - 0.5) * 2 };
    act.tick(dt, { held, aim });
    if (r() < 0.004) act.cancel();
    out.push([act.progress, act.state.reached, act.state.tracing, act.state.slips, act.state.t]);
  }
  out.push(act.report());
  c.add('traceAct', [seed], out);
}

const opts = [
  { pixel: { x: 109, y: 158 }, nativeX: 5, nativeZ: 6 },
  { worldContext: 'Interior', pixel: { x: 1500, y: 700 }, nativeX: 1, nativeZ: 2, y: 3, local: [1, 2, 3], yaw: 90, pitch: -5, interior: { a: 1 }, buildingKey: 77, terrainScale: 2, groundFrame: -1 },
  { worldContext: 'Dungeon', pixel: { x: 3, y: 4 }, dungeon: { ins: '0123456789abcdef.89abcdef', whole: true }, buildingKey: 9, interior: 5 },
  { worldContext: 'Dungeon', pixel: { x: 3, y: 4 }, dungeon: { ins: 'bad', whole: 1 } },
  { worldContext: 'Dungeon', pixel: { x: 3, y: 4 } }, { worldContext: 'Exterior', pixel: { x: 0, y: 0 }, terrainScale: 0, groundFrame: 4 },
];
for (const o of opts) c.add('makeAnchor', [o], ta.makeAnchor(o));
const anchors = [null, ...opts.map((o) => ta.makeAnchor(o)), { mode: 'interior', pixel: { x: 1500, y: 700 }, buildingKey: 77 }, { mode: 'dungeon', pixel: { x: 3, y: 4 } }, { mode: 'x' }];
const heres = [{}, { insideBuilding: true, pixel: { x: 1500, y: 700 }, buildingKey: 77 }, { insideBuilding: true, pixel: { x: 1500, y: 700 } },
  { insideDungeon: true, pixel: { x: 3, y: 4 } }, { insideDungeon: true, pixel: { x: 3, y: 5 } }, { insideBuilding: true, pixel: { x: 109, y: 158 }, buildingKey: 0 }];
for (const a of anchors) for (const h of heres) c.add('teleportPlan', [a, h], [ta.anchorContextOf(a), ta.isSameInterior(a, h), ta.teleportPlan(a, h)]);
console.log(`sysb sw_trace: ${c.write('sw_trace.json')} cases`);
