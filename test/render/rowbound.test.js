// The far window light reads only the nearest WL_FAR_MAX rows (and the first one left out), yet every lit row within
// its reach was measured against the eye every frame. A built cell's lit rows stand inside one ball, so a cell whose
// near edge is past the distance by which that many rows are sure to stand holds none of them: its rows are counted,
// not measured. These hold that the frame is the same, byte for byte, with the bound and without it - walking a town,
// turning in it, after the origin moves - that the count of rows is the same, and that the bound does pass cells in a
// town and none where the rows are few.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WindowLightPass, WL_FAR_MAX, WL_FAR_GATHER } from '../../src/render/windowLight.js';
import { perspective, lookAt } from '../../src/world/mat4.js';
import { fakeGl, crossMask, frontMesh, place, town, rng } from '../lightReachRig.mjs';

const LAMP = [1, 0.8, 0.5], PROJ = perspective(1.1, 16 / 9, 0.1, 500);
const viewAt = (eye, dir) => lookAt(eye, [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]], [0, 1, 0]);
const stage = (bound) => {
  const pass = new WindowLightPass(fakeGl(), { activeTexture: () => {} });
  pass.addMask('m', crossMask());
  pass.rowBound = bound;
  return pass;
};
/** One street frame of `T` on a pass, and what the far tier and the near one made of it. */
function frame(pass, T, eye, dir, now) {
  for (const { mesh, m } of T) pass.note(mesh, m, null, 'street', now);
  pass.frame({ kind: 'street', eye, view: viewAt(eye, dir), proj: PROJ, now, lamp: LAMP, glass: () => 'window' });
  return {
    far: Array.from(pass.farData), farBoxes: Array.from(pass.farBoxes.subarray(0, pass.farCount * 18)), farCount: pass.farCount, cutFar: pass._cutFar,
    near: Array.from(pass.data.subarray(0, pass.count * 28)), count: pass.count, rows: pass.stats.rows, lit: pass.stats.far,
  };
}
/** Every lit row of every built cell, its nearest tile's distance - the measure the pass takes, written out again. */
function rowDistances(pass, eye) {
  const out = [];
  for (const [, list] of pass.sources.street) for (const s of list) for (const p of s.subs ?? []) if (p) for (const t of p.tiles) if (t) for (const row of t.rows) {
    if (!row.lit) continue;
    const P = t.cent, a = row.js[0] * 3, b = row.js.at(-1) * 3;
    const ax = P[a] - eye[0], ay = P[a + 1] - eye[1], az = P[a + 2] - eye[2], ex = P[b] - P[a], ey = P[b + 1] - P[a + 1], ez = P[b + 2] - P[a + 2];
    const L2 = ex * ex + ey * ey + ez * ez, k = L2 > 0 ? Math.max(0, Math.min(1, -(ax * ex + ay * ey + az * ez) / L2)) : 0;
    out.push({ t, d: Math.hypot(ax + ex * k, ay + ey * k, az + ez * k) });
  }
  return out;
}

test('walking and turning in a town, the frame is the same with the bound and without it, byte for byte, and the bound passes cells', () => {
  const T = town(), on = stage(true), off = stage(false);
  let passed = 0, measuredOn = 0, measuredOff = 0;
  for (let f = 0; f < 90; f++) {
    // down a street, across to the next, and a turn on the spot: the eye and the view both move
    const eye = f < 40 ? [2, 1.7, 150 - 6 * f] : f < 70 ? [2 + 4 * (f - 40), 1.7, -90] : [122, 1.7, -90];
    const a = 0.21 * f, dir = [Math.sin(a), 0, -Math.cos(a)], now = 1000 + 16 * f;
    const x = frame(on, T, eye, dir, now), y = frame(off, T, eye, dir, now);
    assert.deepEqual(x, y, `frame ${f}: the far rows, their boxes, the cuts, the near lights and the rows' count`);
    assert.equal(off.stats.passed, 0, 'without the bound every cell is measured');
    passed += on.stats.passed; measuredOn += on._farUsed; measuredOff += off._farUsed;
  }
  assert.ok(passed > 0, `the bound passes cells in a town (${passed} over the walk)`);
  assert.ok(measuredOn < 0.75 * measuredOff, `and a quarter of the rows at least go unmeasured (${measuredOn} of ${measuredOff})`);
});

test('a passed cell holds no row among the nearest the far frame reads; where the rows are few none is passed', () => {
  const T = town(), pass = stage(true);
  for (let f = 0; f < 6; f++) frame(pass, T, [2, 1.7, 40], [0, 0, -1], 1000 + 16 * f);   // the cells built
  const eye = [2, 1.7, 30];
  const measured = new Set(), asked = [];
  const gather = pass._gatherRows.bind(pass), rowsIn = pass._rowsIn.bind(pass);
  pass._gatherRows = (s, sub, t, ci, mask, e, count) => { if (!count) measured.add(t); return gather(s, sub, t, ci, mask, e, count); };
  pass._rowsIn = (e, from) => { for (let i = 0; i < pass._rowCellN; i++) asked.push(pass._rowCells[i].t); return rowsIn(e, from); };
  const out = frame(pass, T, eye, [0, 0, -1], 1200);
  const all = rowDistances(pass, eye).filter((r) => r.d <= WL_FAR_GATHER).sort((a, b) => a.d - b.d);
  assert.ok(all.length > 2 * WL_FAR_MAX, `the town has rows to spare (${all.length} in reach)`);
  const last = all[WL_FAR_MAX].d;   // the first row the far frame leaves out
  const passedCells = asked.filter((t) => !measured.has(t));
  assert.ok(passedCells.length > 0 && passedCells.length === pass.stats.passed);
  for (const r of all) if (passedCells.includes(r.t)) assert.ok(r.d > last, `a passed cell's row at ${r.d.toFixed(2)} m is past the nearest ${WL_FAR_MAX + 1} (${last.toFixed(2)} m)`);
  assert.ok(out.rows > pass._farUsed && out.farCount > 0, 'the rows counted and not measured are in the frame\'s count');
  // one house: its rows are all the far frame has, and each is measured
  const one = stage(true), H = [{ mesh: frontMesh(), m: place(0, 0, -30, 0) }];
  for (let f = 0; f < 4; f++) frame(one, H, [3, 1.7, 60], [0, 0, -1], 1000 + 16 * f);
  assert.equal(one.stats.passed, 0);
  assert.ok(one.farCount > 0, 'and its rows light');
});

test('scattered fronts of every length, few and many, the eye among them: the frame is the same with the bound and without it', () => {
  // the town's rows stand far inside the bound; these stand anywhere - at its edge, inside the near fade, across the
  // reach - so a bound a metre short, or sure of a row it is not, leaves a row out and the far cut shows it
  const meshes = [frontMesh(1, 1), frontMesh(2, 1), frontMesh(4, 2), frontMesh(8, 2), frontMesh(10, 1, 3)];
  let passed = 0, tight = 0;
  for (let seed = 1; seed <= 14; seed++) {
    const R = rng(seed * 7919), count = [140, 260, 420, 700][seed % 4];
    const T = [];
    for (let i = 0; i < count; i++) T.push({ mesh: meshes[Math.floor(R() * meshes.length)], m: place(-70 + 140 * R(), 0, -4 - 175 * R() ** (seed % 2 ? 1 : 0.5), 0) });
    const on = stage(true), off = stage(false);
    for (let f = 0; f < 44; f++) {
      const eye = [f < 30 ? 0 : 0.9 * (f - 30), 1.7, f < 30 ? 0 : -1.3 * (f - 30)], dir = [0, 0, -1], now = 1000 + 16 * f;
      const x = frame(on, T, eye, dir, now), y = frame(off, T, eye, dir, now);
      assert.deepEqual(x, y, `seed ${seed} frame ${f}`);
      passed += on.stats.passed;
      if (on.stats.passed && x.rows > WL_FAR_MAX && x.rows < 3 * WL_FAR_MAX) tight++;
    }
  }
  assert.ok(passed > 0, 'the bound passes cells among them');
  assert.ok(tight > 0, 'and where the rows are barely more than the far frame reads');
});

test('one window a metre, the bound at its edge: the rows it measures are the nearest and the first left out, and no fewer', () => {
  // a front one tile wide with one lit room, found by its storeys and its turn (a room's light is its seed's, and the
  // seed reads the tile and the normal): its cell's ball is that one tile, and `off` the tile's centre from the front's own place
  let found = null;
  for (let storeys = 1; storeys <= 6 && !found; storeys++) for (let k = 0; k < 16 && !found; k++) {
    const p = stage(true), yaw = (k * Math.PI) / 8, mesh = frontMesh(1, storeys);
    for (let f = 0; f < 3; f++) frame(p, [{ mesh, m: place(0, 0, 0, yaw) }], [0, 1.7, 100], [0, 0, -1], 1000 + 16 * f);
    if (p.stats.rows !== 1) continue;
    const t = [...p.sources.street.values()][0][0].subs[0].tiles.find(Boolean), row = t.rows.find((r) => r.lit);
    if (t.rows.filter((r) => r.lit).length === 1 && row.js.length === 1) found = { mesh, yaw, off: Array.from(t.cent.subarray(3 * row.js[0], 3 * row.js[0] + 3)) };
  }
  assert.ok(found, 'a front with one lit one-tile row');
  // that tile's centre `d` metres from the eye, before it or behind: two rows a metre out to 97.5 m, then one a metre
  const { mesh, yaw, off: o } = found;
  const at = (d, side) => ({ mesh, m: place(-o[0], 1.7 - o[1], side * d - o[2], yaw) });
  const T = [];
  for (let d = 58.5; d < 160; d++) { T.push(at(d, -1)); if (d < 98) T.push(at(d, 1)); }
  const on = stage(true), off = stage(false), eye = [0, 1.7, 0];
  for (let f = 0; f < 6; f++) assert.deepEqual(frame(on, T, eye, [0, 0, -1], 1000 + 16 * f), frame(off, T, eye, [0, 0, -1], 1000 + 16 * f), `frame ${f}`);
  assert.equal(off._farUsed, T.length, 'every row is in reach and past the near fade');
  // 80 rows by 97.5 m, the 127th at 144.5 and the 128th at 145.5: that many are sure by 146 m, so the rows from 146.5 on
  // are passed - and the rows measured are the nearest WL_FAR_MAX and the first left out, which is all the far frame reads
  assert.equal(on._farUsed, WL_FAR_MAX + 1, 'the rows measured');
  assert.equal(on.stats.passed, T.length - on._farUsed, 'the rest counted');
});

test('a cell\'s ball holds every lit row\'s end tiles, and counts the lit rows alone', () => {
  const pass = stage(true);
  // a row of three tiles along x, a row of one beside its first tile, and a dark row high above: the first row's LAST tile is the farthest
  const cent = new Float32Array([0, 0, 0, 3, 0, 0, 9, 0, 0, -5, 5, -2, 1, 30, 1, 2, 31, 1]);
  const dark = { cent, rows: [{ js: [4, 5], lit: false }] };
  const t = { cent, rows: [{ js: [0, 1, 2], lit: true }, dark.rows[0], { js: [3], lit: true }] };
  // the second cell of a placement's three: its ball is made in its own five of the placement's array
  const p = { tiles: [null, t, dark], rb: new Float64Array(15).fill(NaN) };
  const at = pass._rowBall(p, 1, t), rb = p.rb.subarray(at, at + 5);
  assert.equal(at, 5);
  assert.equal(rb[4], 2, 'two lit rows');
  assert.deepEqual([t.lit, Array.from(t.ab)], [[t.rows[0], t.rows[2]], [0, 6, 9, 9]], 'the lit rows side by side, each by its first and last tile');
  for (const j of [0, 2, 3]) {
    const d = Math.hypot(cent[3 * j] - rb[0], cent[3 * j + 1] - rb[1], cent[3 * j + 2] - rb[2]);
    assert.ok(d <= rb[3] + 1e-9, `tile ${j} is inside (${d.toFixed(3)} of ${rb[3].toFixed(3)})`);
  }
  assert.ok(Math.abs(Math.hypot(cent[6] - rb[0], cent[7] - rb[1], cent[8] - rb[2]) - rb[3]) < 1e-9, 'and it is no larger than its farthest end (a last tile here)');
  assert.ok(Math.hypot(cent[12] - rb[0], cent[13] - rb[1], cent[14] - rb[2]) > rb[3], 'a dark row is not in it');
  const was = Array.from(rb);
  t.cent = new Float32Array(18);   // (a cell's centres do not change under a ball; this shows the ball is not made twice)
  assert.equal(pass._rowBall(p, 1, t), 5);
  assert.deepEqual(Array.from(rb), was, 'kept until the origin moves');
  assert.ok(Number.isNaN(p.rb[0]) && Number.isNaN(p.rb[10]), 'no other cell is made by it');
  pass._rowBall(p, 2, dark);
  assert.deepEqual(Array.from(p.rb.subarray(10)), [0, 0, 0, 0, 0], 'a cell of dark rows has none');
});

test('after the origin moves the cells\' balls are made again: the frames stay the same', () => {
  const T = town(), on = stage(true), off = stage(false);
  const eye = [2, 1.7, 20], dir = [0, 0, -1];
  for (let f = 0; f < 5; f++) assert.deepEqual(frame(on, T, eye, dir, 1000 + 16 * f), frame(off, T, eye, dir, 1000 + 16 * f));
  const by = [1024, 0, -2048];
  on.shift(by); off.shift(by);
  const moved = T.map(({ mesh, m }) => { const k = Float32Array.from(m); k[12] += by[0]; k[13] += by[1]; k[14] += by[2]; return { mesh, m: k }; });
  const eye2 = [eye[0] + by[0], eye[1] + by[1], eye[2] + by[2]];
  let passed = 0;
  for (let f = 5; f < 12; f++) {
    const x = frame(on, moved, eye2, dir, 1000 + 16 * f), y = frame(off, moved, eye2, dir, 1000 + 16 * f);
    assert.deepEqual(x, y, `frame ${f} after the move`);
    assert.ok(x.farCount > 0, 'the rows still light');
    passed += on.stats.passed;
  }
  assert.ok(passed > 0, 'and the bound still passes cells');
});
