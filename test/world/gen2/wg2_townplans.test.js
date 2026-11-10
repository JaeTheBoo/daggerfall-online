// WG2 TOWN PLANS: the laws that lay a town to its land. A ring rounds its plaza; a spine and a waterfront run long, a
// waterfront along its nearest shore; no way in leaves off the shore. A wall rounds what is built and stays open at the
// water; each gate stands on its road. A door more than a step off its ground has a stair, and a path on to its street;
// a house with room has a yard walled round it. The kernel wears a town's ways into the tile corners, never over water.
// Pins mutation-checked (tools/mutants/wg2.json, wg2towns.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../../../src/world/gen2/regionSampler.js';
import { generateBakedTown, typeOf, SETTLEMENT_KINDS, STYLES, wallHull, inHull, wallRing, WALL_DIG, WALL_PIECE, RAYS, RAY_STEP, WALL_MARGIN, YARD, STAIR_TREAD_LEAST_M, polyDist } from '../../../src/world/gen2/settle/settlementGen.js';
import { pointInRing } from '../../../src/world/settlement/settlementGeometry.js';
import { TEST_SETTLEMENTS } from '../../../src/world/gen2/settle/testSettlements.js';
import { drawnAt, groundOnPad, PAD_MARGIN_M, STAIR_M } from '../../../src/world/gen2/padLaw.js';
import { TERRAIN_SIZE as P } from '../../../src/world/terrain/terrainSampler.js';
import { paintTownWays, WAY_HALF_MIN } from '../../../src/world/road/townWays.js';

const S = {}, BAKED = {};
for (const id of ['hammerfell-test', 'blackmarsh-test']) {
  const d = decodeBake(readBake(`${BAKE_DIR}/${id}.wg2.gz`));
  S[id] = regionSampler(d, { bare: true });
  BAKED[id] = regionSampler(d);
}
const made = new Map();
/** A prototype town made again on its region's ground, that ground with its pads laid, and its frame: metres east and
 *  north of its centre. */
const shipped = (spec) => {
  if (!made.has(spec.id)) made.set(spec.id, generateBakedTown(S[spec.region], spec));
  const t = made.get(spec.id), s = S[spec.region], cx = t.centre.x, cy = t.centre.y, pads = t.terrainOps.filter((o) => o.kind === 'pad');
  const h = (x, y) => { let z = s.heightAt(x, y); for (const p of pads) z = groundOnPad(p, x, y, z); return z; };
  return { t, s, h, L: (p) => [(p[0] - cx) * P, (p[1] - cy) * P], Wd: (p) => [cx + p[0] / P, cy + p[1] / P] };
};
const named = (n) => shipped(TEST_SETTLEMENTS.find((q) => q.name === n));
/** How long a shape runs against how wide: the root of its second moments' ratio. */
function elongation(pts) {
  let xx = 0, yy = 0, xy = 0;
  for (const [x, y] of pts) { xx += x * x; yy += y * y; xy += x * y; }
  const h = (xx + yy) / 2, r = Math.sqrt(h * h - (xx * yy - xy * xy));
  const major = Math.abs(xy) > 1e-9 ? [h + r - yy, xy] : xx >= yy ? [1, 0] : [0, 1], n = Math.sqrt(major[0] ** 2 + major[1] ** 2);
  return { ratio: Math.sqrt((h + r) / (h - r)), major: [major[0] / n, major[1] / n] };
}
const segDist = (p, a, b) => {
  const ex = b[0] - a[0], ey = b[1] - a[1], l = ex * ex + ey * ey;
  const t = l ? Math.max(0, Math.min(1, ((p[0] - a[0]) * ex + (p[1] - a[1]) * ey) / l)) : 0;
  return Math.hypot(p[0] - a[0] - t * ex, p[1] - a[1] - t * ey);
};

test('WG2 TOWN BAKE: the bake ships each town\'s ways and features as the generator makes them, so the laws below hold of what ships', () => {
  const plain = (v) => JSON.parse(JSON.stringify(v));
  for (const spec of TEST_SETTLEMENTS) {
    const { t } = shipped(spec), ship = BAKED[spec.region].towns.find((q) => q.id === spec.id);
    assert.deepEqual(plain(ship.features), plain(t.features), `${t.name}: its features`);
    assert.deepEqual(plain(ship.roads), plain(t.roads), `${t.name}: its ways`);
    assert.deepEqual(plain([ship.footprint, ship.entrances]), plain([t.footprint, t.entrances]), `${t.name}: its shape`);
  }
});

test('WG2 PLAN: every type names a ring, a spine or a waterfront; a spine and a waterfront run long and a ring does not; a waterfront runs along its nearest shore; no way in leaves by a ray the water stopped (mutants: the ellipse, the shore\'s axis, the shore skip)', () => {
  for (const k of SETTLEMENT_KINDS) assert.ok(['ring', 'spine', 'waterfront'].includes(k.plan), `${k.key}: ${k.plan}`);
  const plans = new Set();
  for (const spec of TEST_SETTLEMENTS) {
    const { t, s, L, Wd } = shipped(spec), plan = typeOf(t.type).plan, { ratio, major } = elongation(t.footprint.map(L));
    plans.add(plan);
    if (plan === 'ring') assert.ok(ratio < 1.3, `${t.name}, a ring: ${ratio.toFixed(2)} long to wide`);
    else assert.ok(ratio > 1.4, `${t.name}, a ${plan}: ${ratio.toFixed(2)} long to wide`);
    if (plan === 'waterfront') {
      let near = Infinity, bk = -1;
      for (let k = 0; k < 48; k++) for (let m = RAY_STEP; m <= t.radius && m < near; m += RAY_STEP) if (s.waterAt(...Wd([RAYS[k][0] * m, RAYS[k][1] * m]))) { near = m; bk = k; }
      assert.ok(bk >= 0, `${t.name} has a shore`);
      assert.ok(Math.abs(RAYS[bk][0] * major[0] + RAYS[bk][1] * major[1]) < 0.3, `${t.name} runs along its shore`);
    }
    if (STYLES.find((y) => y.key === t.style)?.raised) continue;   // a boardwalk's ways in go on over the water
    for (const e of t.entrances) {
      const o = L([e.at[0], e.at[1]]);
      assert.ok(!s.waterAt(...Wd([o[0] + e.dir[0] * RAY_STEP, o[1] + e.dir[1] * RAY_STEP])), `${t.name}: a way in off its shore`);
    }
  }
  assert.deepEqual([...plans].sort(), ['ring', 'spine', 'waterfront'], 'the prototypes hold every plan');
});

test('WG2 WALL: the hull grows each point its margin round, in turn round it, and holds what it grew from; a ringed town\'s wall rounds every building it built; a waterfront\'s is open runs, none on the water; each gate stands on its road (mutants: the margin, the turn, the open run, the stub built, the gate\'s street)', () => {
  const one = wallHull([[0, 0]], 8);
  assert.equal(one.length, 8);
  for (const [x, y] of one) assert.ok(Math.abs(Math.hypot(x, y) - 8) < 1e-9, 'each point its margin out');
  let area = 0;
  for (let i = 0; i < one.length; i++) { const a = one[i], b = one[(i + 1) % one.length]; area += a[0] * b[1] - b[0] * a[1]; }
  assert.ok(area > 0, 'in turn round it, counter-clockwise');
  assert.ok(inHull(one, 0, 0) && inHull(one, 7, 0) && !inHull(one, 9, 0) && !inHull(one, 0, -9));
  const box = wallHull([[0, 0], [40, 0], [40, 30], [0, 30]], WALL_MARGIN);
  assert.ok([[0, 0], [40, 30], [20, 15], [-7, 15], [47, 15]].every(([x, y]) => inHull(box, x, y)) && !inHull(box, 20, -9) && !inHull(box, 49, 15));

  const hold = named('Sentry Hold'), walls = hold.t.features.filter((f) => f.kind === 'wall');
  assert.equal(walls.length, 1);
  assert.notEqual(walls[0].closed, false, 'a ring, whole');
  const ring = walls[0].pts.map(hold.L);
  const within = ([x, y]) => { let c = false; for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) if ((ring[i][1] > y) !== (ring[j][1] > y) && x < ((ring[j][0] - ring[i][0]) * (y - ring[i][1])) / (ring[j][1] - ring[i][1]) + ring[i][0]) c = !c; return c; };
  for (const b of hold.t.buildings) {
    const c = hold.L([b.at.x, b.at.y]), n = b.at.dir, [w, d] = b.footprint;
    for (const [a, e] of [[1, 1], [1, -1], [-1, -1], [-1, 1]]) assert.ok(within([c[0] - n[1] * a * w / 2 + n[0] * e * d / 2, c[1] + n[0] * a * w / 2 + n[1] * e * d / 2]), `${b.genKey} within the wall`);
  }
  const reed = named('Reedford'), runs = reed.t.features.filter((f) => f.kind === 'wall');
  assert.ok(runs.length >= 1 && runs.every((f) => f.closed === false), 'open at its waterfront');
  for (const f of runs) {
    const pts = f.pts.map(reed.L), len = pts.slice(1).reduce((sum, p, i) => sum + Math.hypot(p[0] - pts[i][0], p[1] - pts[i][1]), 0);
    assert.ok(len >= WALL_PIECE - 1e-6, `a run of ${len.toFixed(1)} m: none a stub alone between two openings`);
  }
  for (const f of runs) for (const p of f.pts) assert.ok(!reed.s.waterAt(...p), 'no piece on the water');
  for (const tw of [hold, reed]) {
    const gates = tw.t.features.filter((f) => f.kind === 'gate'), roads = tw.t.roads.map((r) => r.pts.map(tw.L));
    assert.ok(gates.length >= 2, `${tw.t.name}: its gates`);
    for (const g of gates) {
      const p = tw.L(g.at);
      assert.ok(roads.some((r) => r.some((q, i) => i > 0 && segDist(p, r[i - 1], q) < 0.01)), `${tw.t.name}: a gate on its road`);
    }
  }
});

/** A ring's signed area (counter-clockwise positive) and whether any two of its edges that share no corner cross. */
const ringArea = (ring) => ring.reduce((sum, a, i) => { const b = ring[(i + 1) % ring.length]; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2;
const ringCrosses = (ring) => ring.some((a, i) => ring.some((c, k) => {
  if (Math.abs(i - k) <= 1 || (i === 0 && k === ring.length - 1) || (k === 0 && i === ring.length - 1)) return false;
  const b = ring[(i + 1) % ring.length], d = ring[(k + 1) % ring.length], side = (p, q, r) => (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
  return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
}));

test('WG2 WALL RING: a bent town\'s wall follows its bend - an L of houses walled round its arms, not across its empty corner; every house inside by the grown octagon\'s clearance, in turn round it, no edge crossing another, the same ring twice, a way\'s end in its corner never cut off; the gaps between its houses filled again (mutants: the dig unread, the clearance unread, the cut-off unread, the crossing unread, the fill unread, a notch filled outward)', () => {
  const outline = ([x, y]) => { const c = [[x - 5, y - 4], [x + 5, y - 4], [x + 5, y + 4], [x - 5, y + 4]]; return [...c, c[0]]; };
  const houses = [];
  for (let k = 0; k < 8; k++) houses.push([k * 16, 0], [0, (k + 1) * 16]);
  const runs = houses.map(outline), points = runs.flatMap((run) => run.slice(0, -1)), keep = runs.flatMap((run) => run.slice(1).map((p, k) => [run[k], p]));
  const hull = wallHull(points, WALL_MARGIN), ring = wallRing(points, keep, WALL_MARGIN);
  assert.ok(ringArea(ring) > 0 && !ringCrosses(ring), 'in turn round it, simple');
  assert.ok(ringArea(ring) < 0.65 * ringArea(hull), `walled round its arms: ${ringArea(ring).toFixed(0)} of the hull's ${ringArea(hull).toFixed(0)} m2`);
  assert.ok(!pointInRing([50, 50], ring) && inHull(hull, 50, 50), 'its empty corner outside');
  const clear = WALL_MARGIN * Math.cos(Math.PI / 8) - 0.01;
  for (const [a, b] of keep) {
    assert.ok(pointInRing([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], ring), 'every house inside');
    assert.ok(polyDist([...ring, ring[0]], a[0], a[1]) >= clear, `a house's corner ${clear.toFixed(2)} m inside the wall`);
  }
  assert.deepEqual(wallRing(points, keep, WALL_MARGIN), ring, 'the same ring twice');
  // a kept point no house's octagon covers (a road's end in the empty corner) is never cut off by the dig
  const road = [50, 50], held = wallRing(points, [...keep, [road, road]], WALL_MARGIN);
  assert.ok(pointInRing(road, held) && !ringCrosses(held), 'a way\'s end in the corner held inside');
  // no notch of the ring holds less than WALL_DIG.fill: each turn inward spans more
  ring.forEach((at, i) => {
    const before = ring[(i + ring.length - 1) % ring.length], after = ring[(i + 1) % ring.length];
    const turn = (at[0] - before[0]) * (after[1] - before[1]) - (at[1] - before[1]) * (after[0] - before[0]);
    assert.ok(turn >= 0 || -turn / 2 >= WALL_DIG.fill, `a notch of ${(-turn / 2).toFixed(0)} m2`);
  });
  // a row of houses is walled as its hull: nothing to dig
  const row = [0, 1, 2, 3, 4, 5].map((k) => outline([k * 16, 0])), rowPoints = row.flatMap((run) => run.slice(0, -1));
  assert.ok(Math.abs(ringArea(wallRing(rowPoints, row.flatMap((run) => run.slice(1).map((p, k) => [run[k], p])), WALL_MARGIN)) - ringArea(wallHull(rowPoints, WALL_MARGIN))) < 1, 'a row: its hull');
});

test('WG2 WALL ON NO WAY IN: the dug wall keeps its clearance of the town\'s ways in, so it stands on a road only at its gate - three seeds whose dig cut across one (mutants: the ways in unkept)', () => {
  for (const [name, type, k] of [['Sentry Hold', 'fortifiedTown', 8], ['Sentry Hold', 'town', 10], ['Hollowstone', 'town', 6]]) {
    const base = TEST_SETTLEMENTS.find((q) => q.name === name), spec = { ...base, id: `${base.id}-${type}-${k}`, type, seed: base.seed + k * 7919 };
    const t = generateBakedTown(S[spec.region], spec), L = (q) => [(q[0] - t.centre.x) * P, (q[1] - t.centre.y) * P];
    const walls = t.features.filter((f) => f.kind === 'wall').map((w) => ({ pts: w.pts.map(L), closed: w.closed !== false })), gates = t.features.filter((f) => f.kind === 'gate').map((g) => L(g.at));
    assert.ok(walls.length && gates.length, `${spec.id}: walled, with gates`);
    for (const road of t.roads.filter((r) => r.from === 'gate' || r.from === 'dock'))
      for (const q of road.pts.map(L)) {
        if (gates.some((g) => Math.hypot(g[0] - q[0], g[1] - q[1]) <= 12)) continue;   // at its gate, the wall meets it
        for (const w of walls) for (let i = 0; i < w.pts.length - (w.closed ? 0 : 1); i++)
          assert.ok(segDist(q, w.pts[i], w.pts[(i + 1) % w.pts.length]) >= 2, `${spec.id}: a wall on its way in at ${q.map((v) => v.toFixed(0))}, away from its gates`);
      }
  }
});

/** Where a building's stair starts: past its terrace's pad, at its sill on a plinth or where its pad is drawn flush. */
const stairStart = (t, b) => (b.ground.kind === 'terrace' && !t.terrainOps.find((op) => op.kind === 'pad' && op.at[0] === b.at.x && op.at[1] === b.at.y)?.flush ? PAD_MARGIN_M : 0);

test('WG2 STAIRS: every door whose drawn ground where its stair lands, or at its sill\'s foot, is more than a step off has a stair, and no other door does; each stair\'s foot meets the ground it lands on within a step, and stands short of its street (mutants: the landing\'s reach, the sill\'s foot, the step, the flush front)', () => {
  let need = 0, flush = 0;
  for (const spec of TEST_SETTLEMENTS) {
    const { t, h, L } = shipped(spec), stairs = new Set(t.features.filter((f) => f.kind === 'stairs').map((f) => `${f.at[0]},${f.at[1]}`));
    for (const b of t.buildings) {
      const d = b.doors[0];
      if (!d || b.ground.kind === 'stilts') continue;
      const at = (m) => drawnAt(h, d.x + (d.dir[0] * m) / P, d.y + (d.dir[1] * m) / P);
      const start = stairStart(t, b);
      if (b.ground.kind === 'terrace' && start === 0) flush++;
      const off = Math.max(Math.abs(d.z - at(start + STAIR_M.tread)), Math.abs(d.z - at(STAIR_M.tread)));
      const has = stairs.has(`${d.x},${d.y}`);
      if (off > STAIR_M.rise) need++;
      assert.equal(has, off > STAIR_M.rise, `${t.name} ${b.genKey}: ${off.toFixed(2)} m off its ground, ${has ? 'a' : 'no'} stair`);
      const f = has && t.features.find((q) => q.kind === 'stairs' && q.at[0] === d.x && q.at[1] === d.y);
      if (!f) continue;
      const foot = d.z - f.rise, steps = Math.ceil(Math.abs(f.rise) / STAIR_M.rise);
      assert.equal(f.treads, steps, `${t.name} ${b.genKey}: its model counts the treads its rise asks`);
      assert.equal(f.start, start, `${t.name} ${b.genKey}: it starts at its sill, else past its pad`);
      assert.ok(f.tread >= STAIR_TREAD_LEAST_M && f.tread <= STAIR_M.tread, `${t.name} ${b.genKey}: its tread drawn in no further than the least`);
      const miss = Math.min(Math.abs(foot - at(start + steps * f.tread)), Math.abs(foot - at(STAIR_M.tread)));
      // its foot short of its street's edge, unless its treads are drawn in as far as they go
      const [fx, fy] = L([d.x + (d.dir[0] * (start + steps * f.tread)) / P, d.y + (d.dir[1] * (start + steps * f.tread)) / P]);
      const edge = Math.min(...t.roads.map((way) => polyDist(way.pts.map(L), fx, fy) - way.width / 2));
      assert.ok(edge >= 0, `${t.name} ${b.genKey}: its stair's foot ${(-edge).toFixed(2)} m into a way`);
      assert.ok(miss < STAIR_M.rise, `${t.name} ${b.genKey}: its stair's foot ${miss.toFixed(2)} m off the ground it lands on`);
    }
  }
  assert.ok(need > 40, `${need} doors climb to their ground`);
  assert.ok(flush > 0, 'a terrace by its street drawn flush, its stair from the sill');
});

test('WG2 YARDS AND PATHS: a house its plot leaves room round has a yard - a low wall round it with that room, in short pieces, open at its door, on no water, way or building; a door\'s path runs from its stair\'s foot (else its sill) to its street and meets the ground there (mutants: the room, the piece, the shore, the path\'s start, its end, its reach)', () => {
  let yards = 0, paths = 0;
  for (const spec of TEST_SETTLEMENTS) {
    const { t, s, h, L } = shipped(spec), roads = t.roads.map((r) => ({ w: r.width, pts: r.pts.map(L) }));
    const corners = (b) => { const c = L([b.at.x, b.at.y]), n = b.at.dir, [w, d] = b.footprint; return [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(([a, e]) => [c[0] - n[1] * a * w / 2 + n[0] * e * d / 2, c[1] + n[0] * a * w / 2 + n[1] * e * d / 2]); };
    const inBox = (b, p, m) => { const c = L([b.at.x, b.at.y]), n = b.at.dir, dx = p[0] - c[0], dy = p[1] - c[1]; return Math.abs(dx * -n[1] + dy * n[0]) < b.footprint[0] / 2 + m && Math.abs(dx * n[0] + dy * n[1]) < b.footprint[1] / 2 + m; };
    for (const f of t.features.filter((x) => x.kind === 'yard')) {
      yards++;
      const pts = f.pts.map(L), segs = pts.slice(1).map((q, i) => [pts[i], q]);
      assert.ok(segs.every(([a, b]) => Math.hypot(b[0] - a[0], b[1] - a[1]) <= YARD.piece + 1e-9), `${t.name}: a yard's pieces short`);
      assert.ok(Math.abs(Math.hypot(pts[0][0] - pts.at(-1)[0], pts[0][1] - pts.at(-1)[1]) - YARD.gap) < 1e-9, `${t.name}: its gap`);
      const home = t.buildings.find((b) => corners(b).every((c) => segs.every(([a, q]) => segDist(c, a, q) >= YARD.room - 1e-9)) && inBox(b, [(pts[0][0] + pts.at(-1)[0]) / 2, (pts[0][1] + pts.at(-1)[1]) / 2], YARD.room + 6) && b.role === 'house');
      assert.ok(home, `${t.name}: a yard rounds its house with room`);
      for (const p of f.pts) assert.ok(!s.waterAt(...p), `${t.name}: a yard on no water`);
      for (const p of pts) {
        assert.ok(t.buildings.every((b) => !inBox(b, p, 0.3)), `${t.name}: a yard through no building`);
        assert.ok(roads.every((r) => r.pts.every((q, i) => i === 0 || segDist(p, r.pts[i - 1], q) > r.w / 2)), `${t.name}: a yard across no way`);
      }
    }
    const stairs = new Map(t.features.filter((x) => x.kind === 'stairs').map((x) => [`${x.at[0]},${x.at[1]}`, x]));
    for (const f of t.features.filter((x) => x.kind === 'path')) {
      paths++;
      const end = [f.at[0] + (f.dir[0] * f.length) / P, f.at[1] + (f.dir[1] * f.length) / P];
      assert.ok(Math.abs(f.level + f.rise - drawnAt(h, ...end)) < 1e-9, `${t.name}: a path meets its street's ground`);
      const b = t.buildings.find((x) => x.doors[0] && Math.abs((f.at[0] - x.doors[0].x) * -f.dir[1] + (f.at[1] - x.doors[0].y) * f.dir[0]) * P < 1e-6 && x.at.dir[0] === f.dir[0] && x.at.dir[1] === f.dir[1] && Math.hypot(f.at[0] - x.doors[0].x, f.at[1] - x.doors[0].y) * P < 6);
      assert.ok(b, `${t.name}: a path from a door`);
      const d = b.doors[0], st = stairs.get(`${d.x},${d.y}`), from = Math.hypot(f.at[0] - d.x, f.at[1] - d.y) * P;
      const foot = stairStart(t, b) + (st ? st.treads * st.tread : 0);
      assert.ok(Math.abs(from - foot) < 1e-6 && Math.abs(f.level - (st ? d.z - st.rise : d.z)) < 1e-9, `${t.name}: a path from its stair's foot, else its sill`);
      const e = L(end);
      assert.ok(roads.some((r) => r.pts.some((q, i) => i > 0 && segDist(e, r.pts[i - 1], q) <= r.w / 2)), `${t.name}: a path on to its street`);
    }
  }
  assert.ok(yards >= 10 && paths >= 40, `${yards} yards, ${paths} paths`);
});

test('WG2 WAYS: a town\'s ways are worn into the tile corners - a street and a lane to dirt at least their least half width out, a square in stone, a field ploughed - water keeps its corners, and a tile two of whose corners a way wore is a path, a field\'s no path (mutants: the least width, the water, the square, the path\'s count, the field\'s path)', () => {
  const D = 129, td = new Uint8Array(D * D).fill(2), paths = new Uint8Array(128 * 128), at = (x, y) => td[x + y * D], path = (x, y) => paths[y * 128 + x];
  td[60 + 10 * D] = 0;
  assert.ok(WAY_HALF_MIN.street > WAY_HALF_MIN.lane && WAY_HALF_MIN.lane > 0.5);
  const laid = paintTownWays(td, { streets: [[10.3, 10.3, 100.3, 10.3, 0.1]], lanes: [[20.5, 30.5, 20.5, 60.5, 0.1]], squares: [[64, 90, 5]], fields: [[30, 70, 50, 70, 50, 80, 30, 80]] }, paths);
  assert.ok(laid > 200);
  assert.deepEqual([at(50, 10), at(50, 11), at(50, 9), at(50, 12)], [1, 1, 2, 2], 'a street worn its least half width either side');
  assert.equal(at(60, 10), 0, 'water keeps its corner');
  assert.deepEqual([at(20, 45), at(21, 45), at(19, 45), at(22, 45)], [1, 1, 2, 2], 'a lane its own');
  assert.deepEqual([at(64, 90), at(64, 95), at(69, 90), at(64, 96)], [3, 3, 3, 2], 'a square in stone');
  assert.deepEqual([at(40, 75), at(30, 70), at(29, 75), at(51, 75)], [1, 1, 2, 2], 'a field ploughed');
  assert.deepEqual([path(50, 10), path(50, 9), path(9, 9), path(50, 8)], [1, 1, 0, 0], 'a path where two corners were worn, not one');
  assert.equal(path(40, 75), 0, 'a field is no path');
});
