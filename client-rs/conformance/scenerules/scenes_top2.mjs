// More rules of the files directly in src/scenes (landform_sites_host.rs, poi_host.rs).
import { sitesMoved } from '../../../src/scenes/landformSitesHost.js';
import { sameBuild, sameStand } from '../../../src/scenes/poiHost.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const plans = [[], [[1, 'a'], [2, 'b']], [[1, 'a'], [2, 'c'], [5, 'x']], [[2, 'b'], [10, 'z'], [-3, 'q']]];
for (const a of plans) for (const b of plans) c.add('sitesMoved', [a, b], sitesMoved(new Map(a), new Map(b)));
const P = (key, mesh, extra = {}) => ({ key, mesh, materials: ['m1'], collide: true, shadow: false, t: [0, 0, 0], r: [0, 0, 0, 1], s: [1, 1, 1], ...extra });
const docs = [
  { place: [1, 2], parts: [P('a', 'm.glb')] },
  { place: [1, 2], parts: [P('a', 'm.glb', { t: [1, 0, 0] })] },
  { place: [1, 3], parts: [P('a', 'm.glb')] },
  { place: [1, 2], parts: [P('a', 'n.glb')] },
  { place: [1, 2], parts: [P('a', 'm.glb'), P('b', 'm.glb')] },
  { place: [1, 2], parts: [P('a', 'm.glb')], lights: [] },
  { place: [1, 2], parts: [P('a', 'm.glb')], lights: [{ c: 1 }] },
  { place: [1, 2], parts: [{ key: 'a', mesh: 'm.glb', materials: ['m1'], collide: true }] },
];
for (const a of docs) for (const b of docs) { c.add('sameBuild', [a, b], sameBuild(a, b)); c.add('sameStand', [a, b], sameStand(a, b)); }
console.log(`scenerules scenes_top2: ${c.write('scenes_top2.json')} cases`);
