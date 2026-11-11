// A TOWN'S LAWS AT ITS EDGES: no way through a building (settlementGen.js wayGap, and the validator's word for one), a
// door within reach of its street in every style (DOOR_STREET_M), a service in its own building (SERVICE_TRIES), and a
// wall that meets its gates, keeps its yards inside it and lets its tracks out by its gates.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../../../src/world/gen2/regionSampler.js';
import { generateBakedTown, townRectOf, wayGap, polyDist, PREFABS, DOOR_STREET_M } from '../../../src/world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../../../src/world/gen2/settle/settlementValidate.js';
import { TEST_SETTLEMENTS } from '../../../src/world/gen2/settle/testSettlements.js';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { TERRAIN_SIZE as P } from '../../../src/world/terrain/terrainSampler.js';

const S = {};
for (const id of ['hammerfell-test', 'blackmarsh-test']) S[id] = regionSampler(decodeBake(readBake(`${BAKE_DIR}/${id}.wg2.gz`)), { bare: true });
const SENTRY = TEST_SETTLEMENTS.find((spec) => spec.id === 'set-sentry-hold'), HOLLOW = TEST_SETTLEMENTS.find((spec) => spec.id === 'set-dragontail-mine');
const made = new Map();
const town = (spec) => { const key = JSON.stringify(spec); if (!made.has(key)) made.set(key, generateBakedTown(S[spec.region], spec)); return made.get(key); };
const local = (t) => (point) => [(point[0] - t.centre.x) * P, (point[1] - t.centre.y) * P];
const lines = (t) => t.features.filter((f) => f.kind === 'wall').map((w) => { const pts = w.pts.map(local(t)); return w.closed === false ? pts : [...pts, pts[0]]; });

test('TOWN LAWS a way\'s gap to a rectangle is exact: one through its middle between every corner and side meets it, one clear of it measures true (mutants: the crossing unread; the corners unread)', () => {
  const rect = townRectOf([0, 0], [0, 1], [10, 10], 0);
  assert.equal(wayGap([[-20, 2], [20, 2]], rect), 0, 'across it, no corner of the way inside it');
  assert.equal(wayGap([[1, 1], [30, 1]], rect), 0, 'begun inside it');
  assert.ok(Math.abs(wayGap([[8, -20], [8, 20]], rect) - 3) < 1e-9, 'beside it');
  assert.ok(Math.abs(wayGap([[8, 8], [20, 20]], rect) - Math.sqrt(18)) < 1e-9, 'off its corner');
});

test('TOWN LAWS no way runs through a building of any prototype, and the validator names one that does (mutants: the plot\'s way test by its samples; the validator\'s word gone)', () => {
  for (const spec of TEST_SETTLEMENTS) {
    const t = town(spec), toLocal = local(t), ways = t.roads.map((way) => ({ ...way, pts: way.pts.map(toLocal) }));
    for (const b of t.buildings) {
      const rect = townRectOf(toLocal([b.at.x, b.at.y]), b.at.dir, b.footprint, 0);
      assert.ok(ways.every((way) => wayGap(way.pts, rect) >= way.width / 2), `${spec.name}: ${b.genKey}`);
    }
  }
  const t = town(SENTRY), b = t.buildings[0], across = [-b.at.dir[1], b.at.dir[0]];
  const lane = { kind: 'lane', width: 3, pts: [-1, 1].map((k) => [b.at.x + (across[0] * k * 30) / P, b.at.y + (across[1] * k * 30) / P, 0]) };
  assert.ok(settlementProblems(S[SENTRY.region], { ...t, roads: [...t.roads, lane] }).some((line) => line.startsWith(`${b.genKey} (${b.role}): a lane runs through it`)));
});

test('TOWN LAWS every style\'s doors reach their streets: a Nord, an Imperial and a Dunmer town as sound as a Redguard one, each door within DOOR_STREET_M (mutants: the building left in its plot\'s middle)', () => {
  for (const style of ['nord', 'imperial', 'dunmer']) {
    const spec = { ...HOLLOW, id: `x-${style}`, type: 'town', style }, t = town(spec);
    assert.deepEqual(settlementProblems(S[spec.region], t), [], style);
    const ways = t.roads.map((way) => ({ ...way, pts: way.pts.map(local(t)) }));
    for (const b of t.buildings.filter((one) => one.doors.length)) {
      const [x, y] = local(t)([b.doors[0].x, b.doors[0].y]);
      assert.ok(Math.min(...ways.map((way) => polyDist(way.pts, x, y) - way.width / 2)) <= DOOR_STREET_M + 0.6, `${style}: ${b.genKey}`);
    }
  }
});

test('TOWN LAWS a service stands in its own building: every prototype\'s taverns, temples, banks, warehouses and barracks their roles\' own prefabs (mutants: the best plot whatever its size; no plot grown)', () => {
  const own = (role) => new Set(PREFABS.filter((prefab) => prefab.role === role).map((prefab) => prefab.id));
  let services = 0;
  for (const spec of TEST_SETTLEMENTS) {
    for (const service of town(spec).services.filter((one) => one !== 'well')) {
      const role = service === 'store' ? 'shop' : service, held = town(spec).buildings.filter((b) => b.role === role);
      assert.ok(held.some((b) => own(role).has(b.prefab)), `${spec.name}: its ${role} in a ${role}'s building, not ${held.map((b) => b.prefab).join(', ')}`);
      services++;
    }
  }
  assert.ok(services >= 14);
});

test('TOWN LAWS a wall meets its gates square on its own line, keeps its yards inside it and lets its tracks out by its gates (mutants: the gate facing its road; the hull\'s corners thinned away; the yards outside the hull; the track by the entrance)', () => {
  const walled = [SENTRY, { ...SENTRY, id: 'x-town', type: 'town', style: 'nord' }, { ...SENTRY, id: 'x-mon', type: 'monastery', style: 'breton' }, { ...HOLLOW, id: 'x-mon2', type: 'monastery', style: 'breton' }, { ...SENTRY, id: 'x-fort', type: 'fortifiedTown', style: 'nord' }];
  const cross = (a, b, from, to) => { const side = (p, q, r) => (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]); return side(a, b, from) * side(a, b, to) < 0 && side(from, to, a) * side(from, to, b) < 0; };
  // a point WALL_MARGIN out in eight ways stands no nearer the hull's edge than its margin's cosine of a sixteenth turn
  const clear = 8 * Math.cos(Math.PI / 8) - 0.01;
  for (const spec of walled) {
    const t = town(spec), walls = lines(t), gates = t.features.filter((f) => f.kind === 'gate');
    assert.ok(walls.length && gates.length, `${spec.id}: walled, with gates`);
    for (const gate of gates) {
      const at = local(t)(gate.at);
      const on = walls.flatMap((pts) => pts.slice(1).map((b, i) => {
        const a = pts[i], len = Math.hypot(b[0] - a[0], b[1] - a[1]), run = [(b[0] - a[0]) / len, (b[1] - a[1]) / len], along = (at[0] - a[0]) * run[0] + (at[1] - a[1]) * run[1];
        return along >= -1e-6 && along <= len + 1e-6 ? { off: Math.abs((at[0] - a[0]) * -run[1] + (at[1] - a[1]) * run[0]), square: Math.abs(gate.dir[0] * run[0] + gate.dir[1] * run[1]) } : null;
      })).filter(Boolean).sort((a, b) => a.off - b.off)[0];
      assert.ok(on && on.off < 1e-6 && on.square < 1e-6, `${spec.id}: a gate on the wall's line, square to it (${on?.off}, ${on?.square})`);
    }
    const corners = t.buildings.flatMap((b) => townRectOf(local(t)([b.at.x, b.at.y]), b.at.dir, b.footprint, 0).corners);
    for (const point of [...corners, ...t.features.filter((f) => f.kind === 'yard').flatMap((yard) => yard.pts.map(local(t)))]) {
      assert.ok(Math.min(...walls.map((pts) => polyDist(pts, point[0], point[1]))) >= clear, `${spec.id}: a building's corner or a yard ${clear.toFixed(2)} m inside the wall, no piece cutting in`);
    }
    for (const pts of t.roads.filter((way) => way.from === 'approach').map((way) => way.pts.map(local(t)))) {
      // from half a metre out: a track leaving by its gate begins on the wall's own line
      const len = Math.hypot(pts[1][0] - pts[0][0], pts[1][1] - pts[0][1]), track = [[pts[0][0] + ((pts[1][0] - pts[0][0]) * 0.5) / len, pts[0][1] + ((pts[1][1] - pts[0][1]) * 0.5) / len], ...pts.slice(1)];
      assert.ok(!track.slice(1).some((b, i) => walls.some((line) => line.slice(1).some((to, k) => cross(track[i], b, line[k], to)))), `${spec.id}: a track never through its wall`);
    }
  }
});
