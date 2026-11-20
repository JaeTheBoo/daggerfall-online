// Makes delve_pieces.json from the JS (scenes/delve/delvePieces.js siteShapes): sites and ledgers made here, never
// game data. Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/delve_pieces.mjs
import { writeFileSync } from 'node:fs';
import { siteShapes } from '../../../../../../src/scenes/delve/delvePieces.js';
import { DP } from '../../../../../../src/net/delve/delveLaw.js';

const site = (kind, i = 1) => ({ i, kind, x: 10, y: 2, z: -4, r: 6, tier: 'mid', vault: [13, 2, -1] });
const cases = [
  ['hold idle', site('hold'), null, [], false, true, 1.3],
  ['hold wave', site('hold'), { p: DP.wave }, [], false, true, 2.1],
  ['hold won', site('hold'), { p: DP.won }, [], true, false, 70.5],
  ['litany', site('litany'), { p: DP.show }, [1, 2, 3, 0, 2], false, true, 3],
  ['litany won', site('litany'), { p: DP.won }, [2, 2, 2], true, true, 4],
  ['wellsprings idle', site('wellsprings', 3), null, [], false, true, 0.5],
  ['wellsprings pour', site('wellsprings'), { p: DP.spring, k: 3, hp: [5, 0, 2] }, [], false, true, 5],
  ['vigil', site('vigil'), { p: DP.wave, lt: 1 }, [], false, false, 6],
  ['vigil idle', site('vigil'), null, [], false, false, 6],
  ['brazier', site('brazier'), { p: DP.work, fl: 1, k: 4, lb: 5 }, [], false, true, 7],
  ['brazier heart', site('brazier'), { p: DP.work, fl: 0 }, [], false, true, 7],
  ['weighing', site('weighing'), { p: DP.work }, [1, 0, 1], false, true, 8],
  ['seals', site('seals'), { p: DP.work, k: 4, hp: [1, 0, 3, 2] }, [], false, true, 9],
  ['seals won', site('seals'), { p: DP.won }, [], true, true, 9],
];
const json = cases.map(([name, s, led, looks, won, sealed, t]) => ({
  name,
  site: s,
  led,
  looks,
  won,
  sealed,
  s: t,
  shapes: siteShapes(s, led, looks, { won, sealed, s: t, seed: 7 }).map((h) => [
    h.kind, h.origin[0], h.origin[1], h.r, h.r0, ...h.color, h.alpha, h.t, h.since,
  ]),
}));
writeFileSync(new URL('delve_pieces.json', import.meta.url), JSON.stringify(json));
