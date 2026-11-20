// The shot field's box tests, the fishing boats and the packet lanes (naval_shots.rs, fishing_boats.rs, sea_lanes.rs).
import * as N from '../../../src/systems/naval/navalShots.js';
import * as F from '../../../src/systems/naval/fishingBoats.js';
import * as L from '../../../src/systems/naval/seaLanes.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const boxes = [
  { c: [0, 0, 0], ax: [1, 0, 0], ay: [0, 1, 0], az: [0, 0, 1], h: [2, 1, 5] },
  { c: [10, 2, -4], ax: [0.6, 0, 0.8], ay: [0, 1, 0], az: [-0.8, 0, 0.6], h: [3, 2, 9] },
];
const pts = [[0, 0, 0], [3, 0, 0], [10, 2, -4], [20, 5, 20], [-7, -1, 2], [12.5, 3.9, 3]];
boxes.forEach((b, bi) => {
  for (const p of pts) {
    c.add('boxGap', [bi, p], N.boxGap(b, p));
    for (const r of [0, 1, 3]) c.add('insideGrown', [bi, p, r], N.insideGrown(b, p, r));
    for (const q of pts) for (const u of [1, 0.5, 2, -1]) {
      const s = N.segmentNearBox(p, q, b, u);
      c.add('segmentNearBox', [bi, p, q, u], [s.u, s.gap, s.point]);
    }
  }
});
// fishing
const keys = ['', 'Daggerfall', '207,213', 'Sentinel', '3001,1200'];
const days = [0, 1, 100, 2 ** 32 + 5, -1];
for (const k of keys) for (const d of days) c.add('fishersOf', [k, d], F.fishersOf(k, d));
for (const cl of ['fishingSmack', 'fishingSkiff', 'navyCutter']) for (const s of [0, 1, 99999, 2 ** 32 - 1, -5]) c.add('fisherCatch', [cl, s], F.fisherCatch(cl, s));
const harbours = keys.map((key) => ({ key }));
for (const s of [F.fishersOf('Daggerfall', 1)[0].seed, F.fishersOf('3001,1200', 100).at(-1).seed, 12345]) c.add('fisherPlace', [s], F.fisherPlace(s, harbours, [0, 1, 100]));
const water = (x, z) => (Math.floor(x / 7) + Math.floor(z / 5)) % 9 !== 0 && x < 400;
const hbs = [
  { mouth: [0, 0], hull: 4, berths: [{ pos: [-60, -40], yaw: 0.2, normal: [0, 1], approach: [-60, -10] }, { pos: [-20, -60], yaw: 1.4, normal: [0.3, 0.95], approach: [-20, -20] }] },
  { mouth: [100, 100], berths: [{ pos: [100, 100.5], yaw: -2, normal: [-1, 0], approach: [130, 100] }] },
  { mouth: [5000, -9000], hull: 2, berths: [{ pos: [4950, -9100], yaw: 3, normal: [0, 1], approach: [4950, -9050] }] },
];
const grid = { clear: (a, b) => b[0] + b[1] > -400, path: (a, b) => b[1] > -300 };
hbs.forEach((h, hi) => {
  const n = F.harbourOutwardOf(h);
  c.add('harbourOutwardOf', [hi], n);
  for (const len of [20, 40]) c.add('berthSpan', [hi, len], F.berthSpan(h, n, [n[1], -n[0]], len));
  for (const p of [[0, 0], [-60, -30], [-90, 10], [4950, -9080]]) c.add('clearOfBerths', [hi, p], F.clearOfBerths(p, h, 30));
  for (const i of [0, 1, 2, 3]) for (const seed of [1, 777]) for (const hull of [0, 1]) {
    const w = F.fishingWaters({ harbour: h, i, seed, hull, isWater: water, grid });
    c.add('fishingWaters', [hi, i, seed, hull], w);
    if (w) for (const lights of [true, false]) {
      const e = F.fishingErrand({ key: 'k', waters: w, lights });
      c.add('fishingErrand', [hi, i, seed, hull, lights], [e.errand.kind, e.pos, e.yaw]);
    }
  }
});
c.add('fishingWaters', [-1], F.fishingWaters({ harbour: { mouth: [0, 0], berths: [] }, i: 0, seed: 1, hull: 0, isWater: water, grid }));
// lanes
const open = (x, y) => (x * 7 + y * 3) % 5 === 0 || x > 2000;
for (const [px, py] of [[10, 10], [0, 0], [-3, 4], [3000, 1200], [207, 213]]) for (const roomy of [false, true]) c.add('roadsteadOf', [px, py, roomy], L.roadsteadOf({ px, py }, open, roomy));
c.add('roadsteadOf', [5, 5, false], L.roadsteadOf({ px: 5, py: 5 }, () => false));
const ports = [
  { id: 7, name: 'A', px: 10, py: 10, region: 17 }, { id: 3, name: 'B', px: 30, py: 22 }, { id: 12, name: 'C', px: 14, py: 40, region: 5 },
  { id: 20, name: 'D', px: 3000, py: 1200, region: 60 }, { id: 21, name: 'E', px: 3020, py: 1210, region: 60, reach: 50, neighbours: 3 },
  { id: 22, name: 'F', px: 3300, py: 1500 }, { id: 4, name: 'G', px: 90, py: 90 },
];
const net = (args) => L.laneNetwork(ports, open, ...args).map((l) => [l.key, l.a.id, l.b.id, l.a.road, l.b.road]);
for (const args of [[], [30, true], [30, false, 400], [100, false, 0]]) c.add('laneNetwork', args, net(args));
const lanes = L.laneNetwork(ports, open, 30, false, 400);
for (const l of lanes) for (const k of [0, 1, 3, 2.5]) for (const n of [1, 4]) {
  const p = L.packetOf(l, k, n);
  c.add('packetOf', [l.a.id, l.b.id, k, n], [p.seed, p.cls?.id ?? null, p.speed, p.phase]);
}
const ways = [{ pts: [{ x: 0, z: 0 }, { x: 32768, z: 0 }, { x: 32768, z: 65536 }], len: 2457.6 }, { pts: [{ x: 5, z: 5 }], len: 0 }, { pts: [{ x: 1e8, z: 3e7 }, { x: 1e8 + 4e5, z: 3e7 - 2e5 }], len: 11000 }];
const pk = (p) => [p.id, p.k, p.voyage, p.seeds, p.cls?.id ?? null, p.region, p.phase, p.from.id, p.to.id, p.port?.id ?? null, [p.at.x, p.at.z], [p.dir.x, p.dir.z], p.until];
for (const l of lanes.slice(0, 4)) ways.forEach((w, wi) => {
  for (const ms of [0, 1e6, 5e6, 1.7e12, 1.7e12 + 123456789]) for (const [k, n] of [[0, 1], [1, 3], [2, 3]]) c.add('packetAt', [l.key, wi, ms, k, n], pk(L.packetAt(l, w, ms, k, n)));
  c.add('packetsAt', [l.key, wi], L.packetsAt(l, w, 0).length);
});
const legs = [[], [[1, 2]], [[0, 0], [10, 0], [10, 10]], [[0, 0], [0, 0], [5, 5]], [[3000, 1200], [3010, 1190], [3050, 1250]]];
legs.forEach((leg, li) => {
  for (const [x, z] of [[0, 0], [5, 3], [12, 12], [-5, -5], [3020, 1200]]) for (const ahead of [0, 4, 30, -2]) c.add('pursue', [li, x, z, ahead], L.pursue(leg, x, z, ahead));
});
console.log(`sysb naval_lanes: ${c.write('naval_lanes.json')} cases`);
