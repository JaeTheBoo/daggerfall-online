// The sunken loot's and the deep's foes' spawn rules (world/underwater/underwaterLoot.js, underwaterEnemies.js) against
// the Rust port: conformance/fixtures/wrules/underwater.json. Each rolling case records its roll stream (a seeded
// mulberry32) as its first argument, so the Rust replays the same draws.
import * as L from '../../../src/world/underwater/underwaterLoot.js';
import * as E from '../../../src/world/underwater/underwaterEnemies.js';
import { wrulesCases } from './cases.mjs';

const { add, write } = wrulesCases();

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
/** A roll that records what it hands out. */
function recorded(seed) {
  const r = mulberry32(seed);
  const list = [];
  return { list, roll: () => { const v = r(); list.push(v); return v; } };
}
/** One rolling case: `run(roll)` answers; the rolls it drew go first in the args. */
function rolled(name, seed, args, run) {
  const { list, roll } = recorded(seed);
  const answer = run(roll);
  add(name, [list, ...args], answer);
}

// The water columns both sides read: a pure function of the point.
const column = (x, z) => {
  const d = ((Math.abs(Math.floor(x)) * 7 + Math.abs(Math.floor(z)) * 13) % 120) - 10;
  return d < 0 ? null : { oceanY: 5, seafloorY: 5 - d, depth: d };
};
const frame = { column, renderedSeafloorY: (col, x) => col.seafloorY + (Math.abs(Math.floor(x * 3)) % 3) * 0.25 };

const NUMS = [0, -0, 0.3, 1, -1, 47.9, -48, -48.1, 95.99, 1e6, -123456.7, NaN, Infinity, -Infinity];
const PLACES = [
  [0, 0, 0],
  [10, -3, 20],
  [-5000, -40, -8000], // past the Bay, negative
  [250000, 0, 130000], // x past 999 pixels, y past 499
  [-1e7, 2, 3e6],
];

// ── underwaterLoot ──
for (const x of NUMS) for (const z of [0, -47.5, 48, 1e9]) for (const c of [48, 1, 0, -10]) add('worldCellKey', [x, z, c], L.worldCellKey(x, z, c));
for (const col of [null, { depth: 0 }, { depth: 50 }, { depth: 250 }, { depth: -5 }, { depth: NaN }])
  for (const w of [200, 0, 0.5, -10, NaN, 1000]) add('depthSpawnMultiplier', [col?.depth ?? null, w], L.depthSpawnMultiplier(col, w));
let seed = 1;
for (const rate of [0, -1, 0.1, 0.5, 2, NaN])
  for (const cove of [false, true])
    for (const [live, max] of [[0, 3], [3, 3], [5, 3]])
      for (const shore of [1, 0.125, 0]) {
        const s = { rate, liveClusters: live, maxLiveClusters: max, cove, shore, depthMultiplier: 1.5 };
        rolled('shouldSpawnTreasureCluster', seed++, [s], (r) => L.shouldSpawnTreasureCluster(s, r));
      }
for (const rate of [0, -1, 0.1, 0.5, 2, 7.3, NaN])
  for (const cove of [false, true])
    for (const clusterSpawned of [false, true])
      for (const shore of [1, 0.125]) {
        const s = { clusterSpawned, cove, rate, shore, depthMultiplier: 1.7 };
        rolled('rollStrayLootCount', seed++, [s], (r) => L.rollStrayLootCount(s, r));
      }
const FWD = [null, [0, 0, 0], [0, 1, 0], [1, 0, 0], [0.3, -0.2, -0.9], [-0.7, 0, -0.7], [0.01, 0, 0.01]];
for (const cam of FWD) for (const pl of [null, [0, 0, 1], [-1, 0, 0]]) for (let k = 0; k < 4; k++)
  rolled('pickSpawnAngle', seed++, [cam, pl], (r) => L.pickSpawnAngle(cam, pl, r));
for (const pos of PLACES) for (const cam of FWD) for (const [max, rev] of [[130, 60], [130, 128], [130, 127.9], [50, 10], [130, NaN]])
  rolled('tryPickFogAheadPoint', seed++, [pos, max, cam, rev], (r) => L.tryPickFogAheadPoint(pos, max, cam, rev, r));
for (const c of [
  null,
  { depth: 10, oceanY: 0, renderedSeafloorY: -10, entry: null },
  { depth: 10, oceanY: 0, renderedSeafloorY: -10, entry: {} },
  { depth: 1.9, oceanY: 0, renderedSeafloorY: -10, entry: {} },
  { depth: 10, oceanY: 0, renderedSeafloorY: -1.5, entry: {} },
  { depth: NaN, oceanY: 0, renderedSeafloorY: -10, entry: {} },
  { depth: 10, oceanY: NaN, renderedSeafloorY: -10, entry: {} },
  { depth: 2, oceanY: 3, renderedSeafloorY: 1, entry: {} },
]) add('resolveSeafloorAt', [c && { ...c, entry: !!c.entry }], L.resolveSeafloorAt(c)?.y ?? null);
for (const d of [null, 0, 99.9, 100, 150, NaN, -1]) for (const w of [200, 0, NaN, 2])
  add('isDeepEnoughForWreck', [d, w], L.isDeepEnoughForWreck(d == null ? null : { depth: d }, w));
const SPOTS = [[], [[0, 0, 0]], [[2, 5, 2], [10, 0, 10]], [[-5001, 0, -8001]]];
for (const p of [[0, 0, 0], [3, 0, 0], [2.9, 0, 0], [12, 0, 12], [-5000, 0, -8000], [NaN, 0, 0]]) for (const s of SPOTS)
  add('isFarEnoughFromClusterLoot', [p, s], L.isFarEnoughFromClusterLoot(p, s));
for (const c of PLACES) for (const s of SPOTS) {
  rolled('pickClusterLootSpot', seed++, [c, s], (r) => L.pickClusterLootSpot(c, s, r));
}
// A crowded cluster: every try falls within 3 m of a spot.
const crowd = [];
for (let x = -12; x <= 12; x += 2) for (let z = -12; z <= 12; z += 2) crowd.push([x, 0, z]);
rolled('pickClusterLootSpot', seed++, [[0, 0, 0], crowd], (r) => L.pickClusterLootSpot([0, 0, 0], crowd, r));
for (const c of PLACES) {
  rolled('pickClusterDebrisPoint', seed++, [c], (r) => L.pickClusterDebrisPoint(c, r));
  rolled('pickLooseDebrisPoint', seed++, [c], (r) => L.pickLooseDebrisPoint(c, r));
}
for (const cove of [false, true]) {
  add('clusterDebrisCount', [cove], L.clusterDebrisCount(cove));
  for (let k = 0; k < 6; k++) {
    rolled('rollClusterTreasureCount', seed++, [cove], (r) => L.rollClusterTreasureCount(cove, r));
    rolled('rollClusterItemCount', seed++, [cove], (r) => L.rollClusterItemCount(cove, r));
    rolled('rollLooseDebrisCount', seed++, [cove], (r) => L.rollLooseDebrisCount(cove, r));
  }
}
for (let k = 0; k < 12; k++) {
  rolled('pickTreasurePileRecord', seed++, [], (r) => L.pickTreasurePileRecord(r));
  rolled('pickRubbleRecord', seed++, [], (r) => L.RUBBLE_RECORDS.indexOf(L.pickRubbleRecord(r)));
}
for (const used of [null, [], [0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], [...Array(17).keys()], [3, 3, 3]]) {
  const set = used && new Set(used.map((i) => L.RUBBLE_RECORDS[i]));
  rolled('pickRubbleRecordExcept', seed++, [used], (r) => L.RUBBLE_RECORDS.indexOf(L.pickRubbleRecordExcept(set, r)));
}
for (const v of [0, 0.2499, Math.fround(0.25), 0.25, 0.45, 0.6, 0.7499, 0.85, 0.95, 0.9499, 0.99, 1, -1, NaN])
  add('pickRandomItemKind', [v], L.pickRandomItemKind(v));
for (const player of [[0, 0, 0], [-5000, 0, -8000], [250000, 0, 130000]]) {
  const centres = [[0, 0, 0], [140, 9, 0], [140.1, 0, 0], [-5100, 0, -8100], [250000, 0, 130139], [99, 0, 99.5]];
  const kept = centres.map((c) => [...c]);
  L.pruneLiveClusters(kept, player);
  add('pruneLiveClusters', [centres, player], kept);
}
for (const p of [[], [[1, 2, 3]], [[1, 2, 3], [-4, 0.5, 9]], [[-5000, 0, -8000], [250000, 1, 130000], [0.1, 0.2, 0.3]]])
  add('centroidLocal', [p], L.centroidLocal(p.map((local) => ({ local }))));
add('lootConsts', [], [L.MAX_CLUSTER_CHANCE, L.TREASURE_COVE_LOOSE_LOOT_DEBRIS_CHANCE, L.FORWARD_BIAS_CHANCE, L.LOOT_FLOOR_LIFT,
  L.LOOT_VIEWPORT_MARGIN, L.RUBBLE_ARCHIVES, L.TREASURE_PILE_RECORDS, L.RUBBLE_RECORDS.map((r) => [r.archive, r.record])]);

// ── underwaterEnemies ──
add('enemyRoster', [], E.enemyRoster());
add('depthAquaticTable', [], E.DEPTH_AQUATIC_TABLE.map((e) => [e.type, e.weight, e.minDepthFraction, e.maxDepthFraction]));
const DEPTHS = [0, 0.1, 0.15, 0.3, 0.44, 0.5, 0.6, 0.7, 0.75, 0.85, 0.9, 1, 1.2, -0.2, NaN];
for (let i = 0; i < E.DEPTH_AQUATIC_TABLE.length; i++) for (const d of DEPTHS)
  add('depthBandWeight', [i, d], E.depthBandWeight(E.DEPTH_AQUATIC_TABLE[i], d));
for (const d of DEPTHS) for (let k = 0; k < 4; k++) {
  rolled('pickAquaticForDepth', seed++, [d], (r) => E.pickAquaticForDepth(d, r));
  rolled('pickEnemyForDepth', seed++, [d], (r) => E.pickEnemyForDepth(d, r));
}
// A boss due: a low first roll past 0.6 of the depth.
add('pickEnemyForDepth', [[0.005, 0.7], 0.8], E.pickEnemyForDepth(0.8, ((l) => () => l.shift())([0.005, 0.7])));
for (const ib of [false, true]) for (const bs of [false, true]) for (let k = 0; k < 3; k++)
  rolled('pickTreasureGuardType', seed++, [ib, bs], (r) => E.pickTreasureGuardType(ib, bs, r));
for (let t = 0; t < 45; t++) add('mustSpawnOnFloor', [t], E.mustSpawnOnFloor(t));
for (const [x, z] of [[0, 0], [3, 7], [1.5, 1], [-5000.2, -8000.7], [250000, 130000], [1e7, -3e6], [12, 0], [NaN, 0]])
  for (const w of [200, 0, 50]) {
    const r = E.resolveSpawnColumn(frame, x, z, w);
    add('resolveSpawnColumn', [x, z, w], r && { floorY: r.floorY, surfaceY: r.surfaceY, depth: r.column.depth, depthFraction: r.depthFraction });
  }
for (const t of [11, 17, 28, 10, 41]) for (const d of [0, 0.5, 0.56, 0.8, 1, NaN])
  rolled('pickEnemyPosition', seed++, [-5000, 130000, -40, -3, t, d], (r) => E.pickEnemyPosition(-5000, 130000, -40, -3, t, d, r));
for (const [y, h] of [[0, 2], [-30, 1.8], [NaN, 2]]) add('alignFloorEnemyY', [y, h], E.alignFloorEnemyY(y, h));
for (const f of [0, 0.5, 0.25, 1, 0.0026041, 0.0078125, 2.5, -1, NaN, 1e30]) {
  add('scaledEnemyAttemptsPerPixel', [f], E.scaledEnemyAttemptsPerPixel(f));
  rolled('rollTreasureGuardCount', seed++, [f], (r) => E.rollTreasureGuardCount(f, r));
}
for (const c of [0, 0.5, 2.25, 7, -3, NaN]) rolled('rollCount', seed++, [c], (r) => E.rollCount(c, r));
for (const [a, b] of [[8, 30], [0, 1], [30, 8], [42, 72]]) rolled('pickRingDistance', seed++, [a, b], (r) => E.pickRingDistance(a, b, r));
const VIEWS = [[0, 0, 1], [0, 0, 0], [1, 0, 0], [0.02, 0, 0.02], [-0.6, 0.1, -0.8]];
for (const player of [[0, 0, 0], [-5000, 0, -8000], [250000, 0, 130000]])
  for (const off of [[0, 0, 20], [0, 0, -20], [5, 0, -5], [30, 0, 100], [-200, 3, 1], [11.9, 0, 0], [0, 0, -12]])
    for (const fw of VIEWS) {
      const p = [player[0] + off[0], player[1] + off[1], player[2] + off[2]];
      add('isBehindPlayerHeading', [p, player, fw], E.isBehindPlayerHeading(p, player, fw));
      for (const reveal of [15, 60]) {
        // A plain camera: a field of 100 m across at the player, looking down +z.
        const view = { forward: fw, revealDistance: reveal, viewport: (q) => [(q[0] - player[0]) / 100 + 0.5, (q[1] - player[1]) / 100 + 0.5, q[2] - player[2]] };
        add('isOutsideImmediateView', [p, player, 90, 0.08, fw, reveal], E.isOutsideImmediateView(p, player, 90, 0.08, view));
      }
    }
add('isOutsideImmediateView', [[0, 0, 0], [0, 0, 0], 90, 0.08, null, 0], E.isOutsideImmediateView([0, 0, 0], [0, 0, 0], 90, 0.08, null));
for (const [v, vel] of [[60, [0, 0, 0]], [60, [3, -9, 4]], [0, [-1, 0, -1]], [NaN, [1, 1, 1]]])
  add('spawnRevealDistance', [v, vel], E.spawnRevealDistance(v, vel));

console.log('underwater.json', write('underwater.json'));
