// A harbour town's keep (crates/dfo-sysb/src/naval/harbour_keep.rs).
import * as K from '../../../src/systems/naval/harbourKeep.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const [name, W] of Object.entries(K.CAPITAL_WALLS)) {
  const xs = [W.x0 - W.band - 1, W.x0 - W.band, W.x0, (W.x0 + W.x1) / 2, W.x1, W.x1 + W.band + 0.5];
  const zs = [W.z0 - W.band - 1, W.z0, (W.z0 + W.z1) / 2, W.z1, W.z1 + W.band / 2, W.z1 + W.band, W.z1 + W.band + 3];
  for (const dx of xs) for (const dz of zs) c.add('inCapitalWalls', [name, { ...W }, dx, dz], K.inCapitalWalls(W, dx, dz));
}
const walls = [
  [[0, 0], [100, 0], [100, 80], [0, 80]],
  [[10, -50], [250, 30], [180, 300], [-30, 190], [40, 90]],
  [[0, 0], [50, 50]],
  [[-200, 10], [5, -220], [20, 5]],
];
for (const line of walls) for (const [w, h] of [[1, 1], [3, 2]]) {
  const f = K.townKeepField({ line }, w, h);
  let hash = 0, ones = 0;
  for (let i = 0; i < f.cells.length; i++) if (f.cells[i]) { ones++; hash = (Math.imul(hash, 31) + i) >>> 0; }
  c.add('townKeepField', [line, w, h], [f.W, f.H, ones, hash]);
}
console.log(`sysb naval_keep: ${c.write('naval_keep.json')} cases`);
