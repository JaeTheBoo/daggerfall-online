// A berth's geometry and the quays (crates/dfo-sysb/src/naval/ship_life.rs, quays.rs).
import * as S from '../../../src/systems/naval/shipLife.js';
import * as Q from '../../../src/systems/naval/quays.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const h of [0, 1, 2, 3, 4]) {
  c.add('hullSize', [h], S.hullSize(h)); c.add('berthSize', [h], S.berthSize(h)); c.add('reachOf', [h], S.reachOf(h));
  for (const cell of [20, 5]) c.add('gridClearOf', [h, cell], S.gridClearOf(h, cell));
  c.add('gangwaySide', [h], Q.gangwaySide(h));
}
for (const h of [-1, 0, 1, 2, 3, 4, 5, 2.5, NaN]) c.add('draftOf', [h], S.draftOf(h));
c.add('deepestBerther', [], S.deepestBerther());
const berths = [{ pos: [100, 50], yaw: 0.3, normal: [0.6, -0.8] }, { pos: [-20, 7], yaw: -2.5, normal: [-1, 0] }, { pos: [5000, -9000], yaw: 3.1, normal: [0, 1] }];
for (const b of berths) for (const h of [0, 1, 2, 4]) for (const hh of [4, 2]) c.add('alongside', [b, h, hh], S.alongside(b, h, hh));
const water = (x, z) => (Math.floor(x / 7) + Math.floor(z / 5)) % 9 !== 0 && x < 140;
for (const p of [[0, 0], [100, 50], [130, 10], [-300, 40]]) for (const yaw of [0, 1, -2]) for (const h of [0, 1, 2, 4]) {
  c.add('footprintClear', [p, yaw, h], S.footprintClear(p, yaw, h, water));
  for (const b of berths.slice(0, 2)) c.add('quayBox', [p, yaw, b.normal, h], S.quayBox(p, yaw, b.normal, h));
}
for (const z of [-30, -28.24, -25, 0, 10, 20, 23.71, 25, NaN]) for (const h of [0, 2, 4]) c.add('waterplaneHalf', [z, h], S.waterplaneHalf(z, h));
const keep = (x, z) => x > 120 && z > 30;
const ground = (x, z) => (x > 115 ? 0.5 : -1);
for (const p of [[100, 50], [90, 20], [0, 0], [60, 60]]) for (const yaw of [0.3, 1.8]) for (const h of [1, 4]) for (const quay of [true, false])
  for (const [k, g] of [[false, false], [true, false], [false, true], [true, true]])
    c.add('berthStands', [p, yaw, [0.6, -0.8], h, k, g, quay], S.berthStands(p, yaw, [0.6, -0.8], h, { keep: k ? keep : null, ground: g ? ground : null, water }, quay));
const quads = [[[0, 0], [2, 0], [2, 2], [0, 2]], [[1, 1], [3, 1], [3, 3], [1, 3]], [[2, 0], [4, 0], [4, 2], [2, 2]], [[5, 5], [6, 5], [6, 6], [5, 6]], [[0, -1], [1, 0], [0, 1], [-1, 0]]];
for (const a of quads) for (const b of quads) c.add('boxesMeet', [a, b], S.boxesMeet(a, b));
const ring = [[0, 10], [10, 0], [0, -10], [-10, 0]];
const clr = (a, b) => !(a[0] > 0 && b[1] < 0);
c.add('ringOver', [ring], S.ringOver(ring, [0, 0], clr));
c.add('ringOver', [[]], S.ringOver([], [0, 0], clr));
c.add('ringOver', [[[5, -5]]], S.ringOver([[5, -5]], [0, 0], clr));
for (const s of [0, 1, 777, 2 ** 32 - 1, -3]) { const r = S.errandRng(s); c.add('errandRng', [s], [r(), r(), S.dwellOf(r)]); }
// quays
for (const b of berths) for (const h of [0, 2, 4]) {
  const f = Q.quayFrame(b, h);
  c.add('quayFrame', [b, h], f);
  for (const [lx, lz] of [[0, 0], [3, -7], [-2.5, 11]]) {
    c.add('quayToScene', [b, h, lx, lz], Q.quayToScene(f, lx, lz));
    c.add('sceneToQuay', [b, h, lx, lz], Q.sceneToQuay(f, lx + 100, lz - 3));
  }
}
for (const k of ['', 'Daggerfall', '207,213', 'é漢']) c.add('keyHash', [k], Q.keyHash(k));
c.add('lanternHead', [1, 2, 1.6], Q.lanternHead(1, 2, 1.6));
c.add('jettyLanternHead', [1, 2, -1, 1.6], Q.jettyLanternHead(1, 2, -1, 1.6));
const docks = [
  { key: 'a', index: 0, berth: berths[0], hull: 4, name: 'Pier', free: true }, { key: 'a', index: 1, berth: { pos: [110, 60], yaw: 0.3, normal: [0.6, -0.8] }, free: false },
  { key: 'b', index: 2, berth: { pos: [90, 45], yaw: 0.3 + Math.PI, normal: [0.6, -0.8] }, hull: 2 },
];
for (const pos of [[100, 0, 50], [92, 0, 44], [0, 0, 0], [106, 0, 56]]) for (const yaw of [0.3, 0.3 + Math.PI, 1.2, -2.9]) for (const h of [1, 2, 3, 4]) {
  const d = Q.dockFor({ pos, yaw, hull: h }, docks);
  c.add('dockFor', [pos, yaw, h], d);
  c.add('madeFast', [pos, yaw, h], Q.madeFast({ yaw }, d));
  if (d) for (const dt of [0, 0.016, 1, 10, -1]) c.add('warpStep', [pos, yaw, h, dt], Q.warpStep([pos[0], pos[2]], yaw, d, dt));
}
for (const yaw of [0, 1, 2, -2, 3.14]) for (const lw of [[1, 0], [0, 1], [-0.6, 0.8]]) c.add('quaySide', [yaw, lw], Q.quaySide(yaw, lw));
for (const [hx, hy] of [[0.95, 0.7], [5.45, 6.7], [6.21, 8.31], [1.9, 1.75], [1.9, 1.76], [9, 30]]) for (const [x0, x1] of [[0, 4.5], [0.5, 2]]) c.add('gangwayFoot', [hx, hy, x0, x1], Q.gangwayFoot(hx, hy, x0, x1));
for (const b of berths) c.add('landwardOf', [b], Q.landwardOf(b));
console.log(`sysb naval_harbour: ${c.write('naval_harbour.json')} cases`);
