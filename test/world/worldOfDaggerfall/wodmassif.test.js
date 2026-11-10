// World of Daggerfall's Mountains layouts stand as one rock massif an instance (world/worldOfDaggerfall/wodMassif.js),
// not as their stretched pebbles. Pinned on a made layout (no game data): the mesh closed but for the skirt's lowest ring,
// the summit's cap, the footprint against the pieces' outlines, the build the same twice, the collision form against
// the drawn one, the texture's density on every face, the snow over the line, the forms' triangles and the build's time,
// the stand's keep and its far twin in the draw. With ARENA2_PATH, the real layout at (824,399).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

import {
  buildMassif,
  massifOutlines,
  massifPieceMatrix,
  hugePiece,
  convexHull,
  underCap,
  WOD_MASSIF,
  WOD_MASSIF_TOP_M,
  WOD_MASSIF_ROCK,
  WOD_MASSIF_TOP_FACE,
} from '../../../src/world/worldOfDaggerfall/wodMassif.js';
import {
  standWodMassif,
  massifGround,
  floatPrint,
  wodMassifsKept,
  _resetWodMassifs,
  WOD_MASSIF_KEEP,
  isWodMassifId,
  isWodMassifPrefab,
} from '../../../src/world/worldOfDaggerfall/wodMassifStand.js';
import { gatherMassifPiece } from '../../../src/scenes/wodMassifHost.js';
import { customModelFor, _resetCustomModels } from '../../../src/world/customModels.js';
import { LANDFORM_DIALS } from '../../../src/world/landforms.js';
import { capShare } from '../../../src/world/peaks/snowcap.js';
import {
  HEIGHTMAP_DIMENSION,
  MAX_TERRAIN_HEIGHT,
  STREAMING_TERRAIN_SCALE,
  TERRAIN_SIZE,
} from '../../../src/world/terrain/terrainSampler.js';

const ARENA2 = process.env.ARENA2_PATH;
const skipReal = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set or missing - the real layout skipped' : false;

/** A unit pebble: an icosphere subdivided once (ARCH3D's pebbles are the player's), 80 faces. */
function pebble() {
  const t = (1 + Math.sqrt(5)) / 2;
  let v = [
    [-1, t, 0],
    [1, t, 0],
    [-1, -t, 0],
    [1, -t, 0],
    [0, -1, t],
    [0, 1, t],
    [0, -1, -t],
    [0, 1, -t],
    [t, 0, -1],
    [t, 0, 1],
    [-t, 0, -1],
    [-t, 0, 1],
  ].map((p) => p.map((c) => c / Math.hypot(...p)));
  let f = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
  ];
  const mid = new Map(),
    out = [];
  const m = (a, b) => {
    const k = a < b ? `${a},${b}` : `${b},${a}`;
    if (!mid.has(k)) {
      const p = v[a].map((c, i) => (c + v[b][i]) / 2);
      const l = Math.hypot(...p);
      v.push(p.map((c) => c / l));
      mid.set(k, v.length - 1);
    }
    return mid.get(k);
  };
  for (const [a, b, c] of f) {
    const ab = m(a, b),
      bc = m(b, c),
      ca = m(c, a);
    out.push([a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]);
  }
  f = out;
  return { positions: new Float32Array(v.flat().map((x) => x * 0.5)), indices: new Uint32Array(f.flat()) };
}
const P = pebble();
const BASE = 900;
const piece = (pos, scale, rot = { x: 0, y: 0, z: 0, w: 1 }) => ({
  positions: P.positions,
  indices: P.indices,
  matrix: massifPieceMatrix([pos[0], BASE + pos[1], pos[2]], rot, { x: scale[0], y: scale[1], z: scale[2] }),
});
/** A made Mountains layout as the mod lays one: a spire 1.4 km tall, a broad body, its flanks, a plinth under the level
 *  and the lost object scaled by a million. Pixel-local metres about (300, 300). */
function layout() {
  return [
    piece([300, 0, 300], [300, 2800, 300]), // the spire: 1.4 km over the level
    piece([180, -100, 360], [1100, 900, 900], { x: 0, y: 0.38, z: 0, w: 0.92 }),
    piece([520, -150, 180], [700, 600, 520]),
    piece([-80, -60, 520], [520, 300, 700]),
    piece([420, -40, 760], [380, 240, 380]),
    piece([300, -700, 300], [3000, 1200, 3000]), // the plinth: its top under the level
    piece([9000, -80000, -11000], [1171118, 947380, 2304958]), // the lost object
  ];
}
/** The ground: a slope, a swell and a bump field - no level ground anywhere. */
const ground = (x, z) =>
  BASE -
  40 +
  0.06 * x -
  0.03 * z +
  25 * Math.sin(x / 210) * Math.cos(z / 170) +
  3 * Math.sin(x / 9.1) * Math.sin(z / 7.3);
const JOB = { pieces: layout(), ground, base: BASE, seed: 4242, snowLine: 1000, seaY: 34, snowArchive: 103 };
let _m = null,
  _ms = 0;
const massif = () => {
  if (!_m) {
    const t = performance.now();
    _m = buildMassif(JOB);
    _ms = performance.now() - t;
  }
  return _m;
};

/** A form's faces welded by position: the edges and the faces each one has, keyed by its two ends in order. */
function welded(mesh) {
  const id = new Map(),
    at = (v) => {
      const k = `${mesh.positions[v * 3]},${mesh.positions[v * 3 + 1]},${mesh.positions[v * 3 + 2]}`;
      if (!id.has(k)) id.set(k, id.size);
      return id.get(k);
    };
  const faces = [];
  for (let k = 0; k < mesh.indices.length; k += 3)
    faces.push([at(mesh.indices[k]), at(mesh.indices[k + 1]), at(mesh.indices[k + 2])]);
  const pos = [];
  for (const [k, i] of id) pos[i] = k.split(',').map(Number);
  const directed = new Map();
  for (const f of faces)
    for (let e = 0; e < 3; e++) {
      const key = `${f[e]}>${f[(e + 1) % 3]}`;
      directed.set(key, (directed.get(key) ?? 0) + 1);
    }
  return { faces, pos, directed };
}
/** The height of a heightfield form at (x, z) - its face over the point, by its plane - or null where none is. */
function surfaceAt(mesh) {
  const C = 64,
    grid = new Map(),
    tris = [];
  const p = mesh.positions,
    I = mesh.indices;
  for (let k = 0; k < I.length; k += 3) {
    const a = I[k] * 3,
      b = I[k + 1] * 3,
      c = I[k + 2] * 3;
    const t = [p[a], p[a + 1], p[a + 2], p[b], p[b + 1], p[b + 2], p[c], p[c + 1], p[c + 2]];
    const ny = (t[3] - t[0]) * (t[8] - t[2]) - (t[5] - t[2]) * (t[6] - t[0]);
    if (Math.abs(ny) < 1e-9) continue; // a skirt's wall
    tris.push(t);
    const x0 = Math.floor(Math.min(t[0], t[3], t[6]) / C),
      x1 = Math.floor(Math.max(t[0], t[3], t[6]) / C),
      z0 = Math.floor(Math.min(t[2], t[5], t[8]) / C),
      z1 = Math.floor(Math.max(t[2], t[5], t[8]) / C);
    for (let i = x0; i <= x1; i++)
      for (let j = z0; j <= z1; j++) {
        const k2 = i * 100000 + j;
        if (!grid.has(k2)) grid.set(k2, []);
        grid.get(k2).push(tris.length - 1);
      }
  }
  return (x, z) => {
    for (const ti of grid.get(Math.floor(x / C) * 100000 + Math.floor(z / C)) ?? []) {
      const t = tris[ti],
        d = (t[3] - t[0]) * (t[8] - t[2]) - (t[6] - t[0]) * (t[5] - t[2]);
      const l1 = ((t[3] - x) * (t[8] - z) - (t[6] - x) * (t[5] - z)) / d,
        l2 = ((t[6] - x) * (t[2] - z) - (t[0] - x) * (t[8] - z)) / d,
        l3 = 1 - l1 - l2;
      if (l1 >= -1e-9 && l2 >= -1e-9 && l3 >= -1e-9) return l1 * t[1] + l2 * t[4] + l3 * t[7];
    }
    return null;
  };
}

test("WOD-MASSIF: the cap is the landforms' own - their tallest peak, 400 m - and a third of the footprint's width", () => {
  assert.equal(WOD_MASSIF_TOP_M, LANDFORM_DIALS.lands.mountain.peaks.high * STREAMING_TERRAIN_SCALE);
  assert.equal(WOD_MASSIF_TOP_M, 400);
  assert.equal(WOD_MASSIF.widthShare, 1 / 3);
  const m = massif();
  assert.equal(m.stats.capM, Math.min(400, m.stats.widthM * WOD_MASSIF.widthShare));
  assert.ok(
    m.stats.summitM > 0.8 * m.stats.capM,
    `a summit near the cap (${m.stats.summitM.toFixed(0)} of ${m.stats.capM.toFixed(0)} m)`,
  );
  assert.ok(m.stats.summitM < m.stats.capM, 'and never over it');
  // every vertex of every form stands no more than the cap over its base (or a sink under the land, where the land is
  // higher) - the spire stood 1.4 km over the level
  for (const form of [m.near, m.far, m.collide]) {
    for (let k = 0; k < form.positions.length; k += 3) {
      const x = form.positions[k],
        y = form.positions[k + 1],
        z = form.positions[k + 2];
      const most = Math.max(m.groundAt(x, z) + m.stats.capM, m.underAt(x, z) - WOD_MASSIF.sink);
      assert.ok(y < most + 0.01, `a vertex ${(y - m.groundAt(x, z)).toFixed(1)} m over its base`);
    }
  }
  // the cap's law: a height to 90 % of it is itself, past that eased toward it, never reaching it however high
  assert.equal(underCap(200, 400), 200);
  assert.equal(underCap(360, 400), 360);
  let last = 360;
  for (const h of [361, 380, 400, 500, 2000, 1e6]) {
    const held = underCap(h, 400);
    assert.ok(held > last && held < 400, `${h} m held to ${held}`);
    last = held;
  }
  assert.ok(Math.abs(underCap(360.001, 400) - 360.001) < 1e-5, 'no step at 90 %');
  // a narrow layout: its cap is its width's third, not the landforms'
  const thin = buildMassif({ ...JOB, pieces: [piece([300, 0, 300], [180, 2400, 700])] });
  assert.ok(thin.stats.widthM < 400, `the thin layout ${thin.stats.widthM.toFixed(0)} m wide`);
  assert.equal(thin.stats.capM, thin.stats.widthM * WOD_MASSIF.widthShare);
  assert.ok(thin.stats.summitM < thin.stats.capM);
});

test("WOD-MASSIF: a hill of the land's own under it is not stacked on - the massif rises from the land's lie, the hill stands through", () => {
  // a 380 m hill, the landforms' own size, under the spire's middle
  const hill = (x, z) =>
    ground(x, z) + 380 * Math.exp(-((x - 300) * (x - 300) + (z - 300) * (z - 300)) / (2 * 220 * 220));
  const m = buildMassif({ ...JOB, ground: hill });
  const top = surfaceAt(m.near);
  const over = top(300, 300) - hill(300, 300);
  assert.ok(
    over < 0.5 * m.stats.capM,
    `over the hill's top the massif stands ${over.toFixed(0)} m - stacked it would stand ${m.stats.capM.toFixed(0)}`,
  );
  // and nowhere is it higher than its cap over its base or the land itself
  let highest = -Infinity;
  for (let k = 1; k < m.near.positions.length; k += 3) highest = Math.max(highest, m.near.positions[k]);
  assert.ok(
    highest < hill(300, 300) + 0.5 * m.stats.capM,
    `its highest rock ${highest.toFixed(0)} m, the hill's top ${hill(300, 300).toFixed(0)} m`,
  );
  // where the land stands higher than the massif, the rock stays buried at its own height: no shell held just under
  // the land, whose faces would show through the land's hollows
  let under = 0,
    deep = 0;
  const p = m.near.positions;
  for (let k = 0; k < p.length; k += 3) {
    const land = m.underAt(p[k], p[k + 2]);
    if (p[k + 1] >= land || (p[k] - 300) * (p[k] - 300) + (p[k + 2] - 300) * (p[k + 2] - 300) > 300 * 300) continue;
    under++;
    if (p[k + 1] < land - 4 * WOD_MASSIF.sink) deep++;
  }
  assert.ok(under > 0, 'the hill stands through the massif');
  assert.ok(deep > under / 2, `${deep} of the ${under} buried vertices lie deep, not a shell under the hill`);
  // and the buried rock stands no rock box: the land over it is grass, for the woods and the flora
  for (const b of m.rocks) assert.ok(b[4] > b[1], 'a rock box stands where rock stands over the land');
  assert.ok(
    !m.rocks.some((b) => b[0] <= 300 && b[3] >= 300 && b[2] <= 300 && b[5] >= 300 && b[4] < hill(300, 300)),
    "no rock box over the hill's top, where the land stands through",
  );
});

test("WOD-MASSIF: the footprint is the pieces' union over the level - the plinth under it and the lost object left out", () => {
  const pieces = layout();
  assert.ok(
    hugePiece(pieces[6].matrix) && !hugePiece(pieces[1].matrix),
    'the lost object is the one stretched past a hundred thousand',
  );
  assert.equal(
    buildMassif({ ...JOB, pieces: [piece([300, 0, 300], [300, 600, 300]), piece([20300, 0, 300], [300, 600, 300])] }),
    null,
    'pieces 20 km apart are no layout',
  );
  const outs = massifOutlines(pieces, BASE);
  assert.equal(outs.length, 5, 'five pieces stand over the level: the plinth is under it, the lost object out');
  const m = massif();
  const inAny = (x, z, grow) =>
    outs.some((o) => {
      const h = o.hull;
      for (let k = 0; k < h.length; k++) {
        const a = h[k],
          b = h[(k + 1) % h.length],
          ex = b[0] - a[0],
          ez = b[1] - a[1],
          l = Math.sqrt(ex * ex + ez * ez);
        if ((ex * (z - a[1]) - ez * (x - a[0])) / l < -grow) return false;
      }
      return true;
    });
  // what stands over its ground stands within the outlines (an outline grid's step of rounding)
  let over = 0;
  for (let k = 0; k < m.near.positions.length; k += 3) {
    const x = m.near.positions[k],
      z = m.near.positions[k + 2];
    if (m.near.positions[k + 1] - m.groundAt(x, z) <= 0.5) continue;
    over++;
    assert.ok(
      inAny(x, z, 2 * WOD_MASSIF.lattice * WOD_MASSIF.fieldStep),
      `(${x}, ${z}) stands over the ground past every outline`,
    );
  }
  assert.ok(over > 1000, `${over} vertices stand over the ground`);
  // and the outlines are the massif's: a point well inside one stands it over its ground
  const top = surfaceAt(m.near);
  for (const o of outs) {
    const cx = o.hull.reduce((s, p) => s + p[0], 0) / o.hull.length,
      cz = o.hull.reduce((s, p) => s + p[1], 0) / o.hull.length;
    const y = top(cx, cz);
    assert.ok(
      y != null && y > m.groundAt(cx, cz) + 1,
      `the outline about (${cx.toFixed(0)}, ${cz.toFixed(0)}) stands the massif`,
    );
  }
  // the box: the union's, the foot's run past it, not the plinth's three kilometres nor the lost object's
  assert.ok(
    m.box[3] - m.box[0] < 1800 && m.box[5] - m.box[2] < 1800,
    `the box ${(m.box[3] - m.box[0]).toFixed(0)} x ${(m.box[5] - m.box[2]).toFixed(0)} m`,
  );
});

test("WOD-MASSIF: closed - every edge met by as many faces the other way, but the skirt's lowest ring, which stands under the ground", () => {
  const m = massif();
  for (const [name, form] of [
    ['near', m.near],
    ['far', m.far],
  ]) {
    const { directed, pos } = welded(form);
    let open = 0,
      pinch = 0;
    for (const [key, n] of directed) {
      const [a, b] = key.split('>').map(Number);
      const back = directed.get(`${b}>${a}`) ?? 0;
      if (n > 1) pinch++; // where two of the rim's loops touch, their skirts share a corner's upright: two faces each way
      if (back) {
        assert.equal(back, n, `${name}: edge ${key} has ${n} faces one way and ${back} the other`);
        continue;
      }
      assert.equal(n, 1, `${name}: an open edge ${key} is one face's`);
      open++;
      // an open edge is the skirt's lowest: both ends a skirt and a sink under the ground at that point
      for (const v of [a, b]) {
        const [x, y, z] = pos[v];
        assert.ok(
          y <= m.groundAt(x, z) - WOD_MASSIF.skirt - WOD_MASSIF.sink + 0.01,
          `${name}: an open edge's end at (${x}, ${y.toFixed(1)}, ${z}) is not the skirt's foot`,
        );
      }
    }
    assert.ok(open > 50, `${name}: the skirt's ring is there (${open} edges)`);
    assert.ok(pinch < 16, `${name}: ${pinch} edges where the rim touches itself`);
  }
  // the foot: the top's rim stands a sink under the ground, so no edge of it floats
  const { directed, pos } = welded(m.near);
  let rim = 0;
  for (const [key] of directed) {
    const [a, b] = key.split('>').map(Number);
    const [ax, ay, az] = pos[a],
      [bx, by, bz] = pos[b];
    if (ax === bx && az === bz && Math.abs(ay - by - WOD_MASSIF.skirt) < 0.01) {
      // a skirt's upright, from the foot down
      rim++;
      assert.ok(
        ay <= m.groundAt(ax, az) - WOD_MASSIF.sink + 0.01,
        `the foot at (${ax}, ${az}) stands ${(ay - m.groundAt(ax, az)).toFixed(2)} m off the ground`,
      );
    }
  }
  assert.ok(rim > 50, `the foot's rim (${rim} edges)`);
});

test('WOD-MASSIF: the same build twice is the same massif, to the bit; another seed moves its rock, never its footprint', () => {
  const a = massif(),
    b = buildMassif(JOB);
  for (const form of ['near', 'far', 'collide']) {
    for (const k of ['positions', 'normals', 'uvs', 'indices'])
      if (a[form][k]) assert.deepEqual(b[form][k], a[form][k], `${form}.${k}`);
  }
  assert.deepEqual(b.rocks, a.rocks);
  assert.deepEqual(b.box, a.box);
  const c = buildMassif({ ...JOB, seed: 99 });
  assert.notDeepEqual(c.near.positions, a.near.positions);
  assert.equal(c.stats.widthM, a.stats.widthM);
  assert.equal(c.stats.capM, a.stats.capM);
  // the noise is the module's own: no engine's sine, cosine, power or hypotenuse decides a height
  const text = readFileSync(new URL('../../../src/world/worldOfDaggerfall/wodMassif.js', import.meta.url), 'utf8');
  for (const law of [
    'Math.sin',
    'Math.cos',
    'Math.tan',
    'Math.atan',
    'Math.pow',
    'Math.hypot',
    'Math.exp',
    'Math.log',
    'Math.cbrt',
  ])
    assert.ok(!text.includes(law), `wodMassif.js reads ${law}`);
  assert.ok(!/[\w)\]]\s*\*\*\s*[\w(]/.test(text), 'wodMassif.js raises a power');
});

test('WOD-MASSIF: the collision form is the drawn one simplified - within its tolerance of it across the surface', () => {
  const m = massif();
  const near = surfaceAt(m.near),
    solid = surfaceAt(m.collide);
  let worst = 0,
    n = 0;
  for (let x = m.box[0] + 3.1; x < m.box[3]; x += 11.3) {
    for (let z = m.box[2] + 2.7; z < m.box[5]; z += 11.9) {
      const a = near(x, z),
        b = solid(x, z);
      if (a == null || b == null || a < m.groundAt(x, z)) continue;
      // across the surface: the vertical gap by the drawn surface's slope there
      const g = 2,
        sx = ((near(x + g, z) ?? a) - (near(x - g, z) ?? a)) / (2 * g),
        sz = ((near(x, z + g) ?? a) - (near(x, z - g) ?? a)) / (2 * g);
      const d = Math.abs(a - b) / Math.sqrt(1 + sx * sx + sz * sz);
      if (d > worst) worst = d;
      n++;
    }
  }
  assert.ok(n > 4000, `${n} points compared`);
  assert.ok(
    worst <= 2 * WOD_MASSIF.collide.tol,
    `the collision form ${worst.toFixed(2)} m off the drawn one (its tolerance ${WOD_MASSIF.collide.tol} m)`,
  );
  assert.ok(m.stats.collideTris <= m.stats.nearTris, 'and no finer than it');
});

test("WOD-MASSIF: its forms - several thousand faces near, a far form a third of it or less - and its build's time", () => {
  const m = massif();
  const { nearTris, farTris, collideTris } = m.stats;
  assert.ok(nearTris >= 3000 && nearTris <= WOD_MASSIF.near.tris * 1.15, `near ${nearTris} faces`);
  assert.ok(
    farTris <= WOD_MASSIF.far.tris * 1.15 && farTris * 2.5 < nearTris,
    `far ${farTris} faces against near ${nearTris}`,
  );
  assert.ok(collideTris <= WOD_MASSIF.collide.tris * 2 && collideTris > 0, `collision ${collideTris} faces`);
  // the far form stands past its distance, never inside the massif's own reach
  assert.ok(m.lodM >= WOD_MASSIF.lodMin && m.lodM <= WOD_MASSIF.lodMax);
  assert.ok(_ms < 4000, `built in ${_ms.toFixed(0)} ms`);
  console.log(
    `# WOD-MASSIF made layout: near ${nearTris}, collide ${collideTris}, far ${farTris} faces; built in ${_ms.toFixed(0)} ms; far past ${m.lodM.toFixed(0)} m; summit ${m.stats.summitM.toFixed(0)} of ${m.stats.capM.toFixed(0)} m`,
  );
});

test("WOD-MASSIF: its texture by world position, a ground tile a repeat - no face stretched past the planes' bound", () => {
  const m = massif();
  const { positions: p, uvs: u, indices: I } = m.near;
  let worst = 1;
  for (let k = 0; k < I.length; k += 3) {
    const a = I[k],
      b = I[k + 1],
      c = I[k + 2];
    const e1 = [p[b * 3] - p[a * 3], p[b * 3 + 1] - p[a * 3 + 1], p[b * 3 + 2] - p[a * 3 + 2]],
      e2 = [p[c * 3] - p[a * 3], p[c * 3 + 1] - p[a * 3 + 1], p[c * 3 + 2] - p[a * 3 + 2]];
    const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]],
      nl = Math.hypot(...n);
    if (nl < 1e-6) continue;
    const t = e1.map((v) => v / Math.hypot(...e1)),
      bb = [n[1] * t[2] - n[2] * t[1], n[2] * t[0] - n[0] * t[2], n[0] * t[1] - n[1] * t[0]].map((v) => v / nl);
    const x1 = e1[0] * t[0] + e1[1] * t[1] + e1[2] * t[2],
      y1 = 0,
      x2 = e2[0] * t[0] + e2[1] * t[1] + e2[2] * t[2],
      y2 = e2[0] * bb[0] + e2[1] * bb[1] + e2[2] * bb[2];
    const du1 = u[b * 2] - u[a * 2],
      dv1 = u[b * 2 + 1] - u[a * 2 + 1],
      du2 = u[c * 2] - u[a * 2],
      dv2 = u[c * 2 + 1] - u[a * 2 + 1],
      kk = x1 * y2 - x2 * y1;
    const A = (du1 * y2 - du2 * y1) / kk,
      B = (du2 * x1 - du1 * x2) / kk,
      C = (dv1 * y2 - dv2 * y1) / kk,
      D = (dv2 * x1 - dv1 * x2) / kk;
    const s1 = A * A + B * B + C * C + D * D,
      s2 = Math.sqrt((A * A + B * B - C * C - D * D) ** 2 + 4 * (A * C + B * D) ** 2);
    const fine = Math.sqrt((s1 + s2) / 2),
      coarse = Math.sqrt(Math.max(0, (s1 - s2) / 2));
    assert.ok(Math.abs(fine - 1 / WOD_MASSIF.tile) < 1e-3, `a face's finest repeat ${fine} a metre`);
    worst = Math.max(worst, fine / coarse);
  }
  // from above, a face turned up by WOD_MASSIF_TOP_FACE at least: 1 / 0.7; on the nearest of four upright planes, 22.5
  // degrees off at most on a face turned up by 0.7 at most: 1 / (sqrt(1 - 0.49) cos 22.5)
  const bound = Math.max(
    1 / WOD_MASSIF_TOP_FACE,
    1 / (Math.sqrt(1 - WOD_MASSIF_TOP_FACE * WOD_MASSIF_TOP_FACE) * Math.cos(Math.PI / 8)),
  );
  assert.ok(
    worst <= bound + 1e-6 && bound < 1.52,
    `the most stretched face ${worst.toFixed(3)} times (bound ${bound.toFixed(3)})`,
  );
  assert.deepEqual(
    [m.near.subMeshes[0].textureArchive, m.near.subMeshes[0].textureRecord],
    [...WOD_MASSIF_ROCK],
    "the rock first: the ground set's stone, the climate's by its swap",
  );
});

test("WOD-MASSIF: over the snowline its faces take the winter set's ground by the snow-cap law; none where no line reaches", () => {
  const m = massif();
  const snow = m.near.subMeshes.find((s) => s.textureArchive === 103 && s.textureRecord === 2);
  assert.ok(snow && snow.primitiveCount > 100, 'faces in the snow');
  const { positions: p, indices: I } = m.near;
  for (let k = snow.startIndex; k < snow.startIndex + snow.primitiveCount * 3; k += 3) {
    const a = I[k] * 3,
      b = I[k + 1] * 3,
      c = I[k + 2] * 3;
    const e1 = [p[b] - p[a], p[b + 1] - p[a + 1], p[b + 2] - p[a + 2]],
      e2 = [p[c] - p[a], p[c + 1] - p[a + 1], p[c + 2] - p[a + 2]];
    const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
    const ny = n[1] / Math.hypot(...n),
      h = (p[a + 1] + p[b + 1] + p[c + 1]) / 3 - JOB.seaY;
    assert.ok(
      capShare(h, ny, JOB.snowLine) >= 0.5,
      `a face in the snow at ${h.toFixed(0)} m, its normal ${ny.toFixed(2)} up`,
    );
  }
  const none = buildMassif({ ...JOB, snowLine: undefined });
  assert.deepEqual(
    none.near.subMeshes.map((s) => s.textureArchive),
    [WOD_MASSIF_ROCK[0]],
    'no line, no snow',
  );
});

test("WOD-MASSIF: its ground - the pixel's own samples on its tile, a neighbour's kernel past it, east and north as the kernel lays them", () => {
  const samples = new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(0.5);
  const asked = [];
  const g = massifGround(samples, 100, 200, (x, y) => {
    asked.push([x, y]);
    return () => 0.25;
  });
  const H = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
  assert.equal(g(10, 10), 0.5 * H);
  assert.equal(g(TERRAIN_SIZE, TERRAIN_SIZE), 0.5 * H, "the tile's edge is its own");
  assert.equal(g(TERRAIN_SIZE + 1, 10), 0.25 * H);
  assert.equal(g(10, TERRAIN_SIZE + 1), 0.25 * H);
  g(-1, -1);
  g(TERRAIN_SIZE + 1, 20);
  assert.deepEqual(
    asked,
    [
      [101, 200],
      [100, 199],
      [99, 201],
    ],
    'east is px + 1, north (past the tile in z) py - 1; a kernel made once',
  );
  assert.notEqual(floatPrint([1, 2, 3]), floatPrint([1, 2, 3.001]));
  assert.equal(floatPrint(new Float32Array([1, 2, 3])), floatPrint([1, 2, 3]));
});

test('WOD-MASSIF: stood on the model door - kept by its instance and its ground, its far twin linked, one past the keep let go', async () => {
  _resetCustomModels();
  _resetWodMassifs();
  const asked = [];
  const getGpuMesh = async (id) => {
    asked.push(id);
    const model = customModelFor(id);
    return model ? { vao: {}, subMeshes: model.subMeshes, id } : null;
  };
  const job = JOB;
  const a = await standWodMassif({ key: 'A', groundKey: 'g1', job, getGpuMesh });
  assert.ok(isWodMassifId(a.id) && isWodMassifId(a.id + 1));
  assert.equal(a.gpu.lodFar.mesh, a.far, 'the near mesh carries its far twin');
  const d = a.massif.reach + a.massif.lodM;
  assert.equal(a.gpu.lodFar.d2, d * d);
  assert.deepEqual(a.gpu.lodFar.at, a.massif.centre);
  // kept, it holds its forms and numbers, not its build's ground grids (some 3 MB a massif)
  assert.ok(a.massif.near && a.massif.collide && a.massif.rocks && a.massif.stats);
  for (const field of ['groundAt', 'underAt', 'frame', 'relief']) assert.equal(a.massif[field], undefined, field);
  const again = await standWodMassif({ key: 'A', groundKey: 'g1', job: { ...job, pieces: [] }, getGpuMesh });
  assert.equal(again.id, a.id, 'the same instance on the same ground: kept, not built again');
  const moved = await standWodMassif({ key: 'A', groundKey: 'g2', job, getGpuMesh });
  assert.notEqual(moved.id, a.id, 'its ground moved: built again, a new id');
  assert.equal(customModelFor(a.id), customModelFor(a.id) ?? null);
  // the keep: the oldest let go past WOD_MASSIF_KEEP
  const small = { ...job, pieces: [piece([300, 0, 300], [300, 600, 300])] };
  for (let k = 0; k < WOD_MASSIF_KEEP + 2; k++)
    await standWodMassif({ key: `K${k}`, groundKey: 'g', job: small, getGpuMesh });
  const kept = wodMassifsKept();
  assert.equal(kept.length, WOD_MASSIF_KEEP);
  assert.ok(!kept.some((k) => k.key === 'A'), 'the first let go');
  assert.equal(
    await standWodMassif({ key: 'none', groundKey: 'g', job: { ...job, pieces: [] }, getGpuMesh }),
    null,
    'no piece over the level, no massif',
  );
  assert.ok(isWodMassifPrefab('WOD_Mountain_01r1') && !isWodMassifPrefab('WOD_Rocks_Large'));
  _resetCustomModels();
  _resetWodMassifs();
});

test("WOD-MASSIF: a piece read for its massif as the mod laid it - the roads and a breach's clearing refuse it whole; the lost object never asked", () => {
  const massifs = new Map();
  const aabb = () => [-0.5, -0.5, -0.5, 0.5, 0.5, 0.5];
  const m = (pick, scale, pos = [10, 900, 10]) => ({
    modelId: 60711,
    objectID: 3,
    pick,
    pos,
    rot: { x: 0, y: 0, z: 0, w: 1 },
    scale: { x: scale, y: scale, z: scale },
  });
  assert.equal(
    gatherMassifPiece(
      massifs,
      m(0, 200),
      P,
      aabb,
      () => false,
      () => false,
    ),
    'kept',
  );
  assert.equal(
    gatherMassifPiece(
      massifs,
      m(0, 200),
      P,
      aabb,
      () => true,
      () => false,
    ),
    'road',
  );
  assert.equal(
    gatherMassifPiece(
      massifs,
      m(0, 200),
      P,
      aabb,
      () => false,
      () => true,
    ),
    'gate',
  );
  let roadAsked = false;
  assert.equal(
    gatherMassifPiece(
      massifs,
      m(0, 2e6),
      P,
      aabb,
      () => {
        roadAsked = true;
        return true;
      },
      () => false,
    ),
    'huge',
  );
  assert.equal(roadAsked, false);
  assert.equal(massifs.get(0).length, 1);
  assert.deepEqual(
    massifs.get(0)[0].matrix,
    massifPieceMatrix([10, 900, 10], { x: 0, y: 0, z: 0, w: 1 }, { x: 200, y: 200, z: 200 }),
  );
});

test('WOD-MASSIF: the draw stands the far twin past its distance, the near one inside it', async () => {
  const { Renderer } = await import('../../../src/render/renderer.js');
  const near = { vao: 1 },
    far = { vao: 2 };
  near.lodFar = { mesh: far, at: [10, 0, 0], d2: 100 * 100 };
  const M = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 500, 0, 0, 1];
  const lod = (cam) => Renderer.prototype._lodOf.call({ _camPos: cam }, near, M);
  assert.equal(lod([510, 0, 0]), near);
  assert.equal(lod([510, 0, 99]), near);
  assert.equal(lod([510, 0, 101]), far);
  far.vao = null;
  assert.equal(lod([510, 0, 101]), near, 'a far twin let go: the near one stands');
});

test("WOD-MASSIF: the pixel build gathers a Mountains pick's pieces and stands its massif through its own doors", () => {
  const src = readFileSync(new URL('../../../src/scenes/pixelBuild.js', import.meta.url), 'utf8');
  assert.match(src, /if \(isWodMassifPrefab\(stood\[m\.pick\]\?\.prefabName\)\) \{/);
  assert.match(src, /const why = gatherMassifPiece\(massifs, m, cpuModels\.get\(m\.modelId\), archAabb,/);
  assert.match(src, /await standWodMassifs\(massifs, \{/);
  assert.match(
    src,
    /remap: \(massifMesh\) => remapSubMeshes\(massifMesh\.subMeshes, texRemap, townClimateArchive, pipeline, townClimateBase\)/,
  );
  assert.match(
    src,
    /solid: \(solidForm\) => late\.add\(key, solidForm\.positions, solidForm\.indices, identity\(\), \{ translation: wodBucket \}\)/,
  );
  const host = readFileSync(new URL('../../../src/scenes/wodMassifHost.js', import.meta.url), 'utf8');
  assert.match(
    host,
    /const snowLine = opts\.snowLane \? capLineOfPixel\(opts\.px, opts\.py, opts\.climateAt\) : CAP_NONE;/,
  );
});

test('WOD-MASSIF: the convex hull counter-clockwise from above, its inner points gone', () => {
  const h = convexHull([
    [0, 0],
    [2, 0],
    [1, 1],
    [2, 2],
    [0, 2],
    [1, 0.5],
  ]);
  assert.deepEqual(h, [
    [0, 0],
    [2, 0],
    [2, 2],
    [0, 2],
  ]);
});

test(
  'WOD-MASSIF: the real layout at (824,399) - WOD_Mountain_01r1 - as one massif on the real ground',
  { skip: skipReal },
  async () => {
    const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
    const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
    const { loadLocationPrefab, validateValue } =
      await import('../../../src/world/worldOfDaggerfall/wodLocationData.js');
    const { placeObjects, WOD_TERRAIN_HEIGHT_MAX } =
      await import('../../../src/world/worldOfDaggerfall/wodLocationLoader.js');
    const { MapsFile } = await import('../../../src/formats/mapsFile.js');
    const { WoodsFile } = await import('../../../src/formats/woodsFile.js');
    const G = await import('../../../src/world/tamriel/tamrielGround.js');
    const { createLandforms, landformClimates } = await import('../../../src/world/landforms.js');
    const { sampleKernel } = await import('../../../src/world/terrain/terrainSampler.js');
    const bytes = (n) => new Uint8Array(readFileSync(join(ARENA2, n)));
    const arch = new Arch3dFile();
    arch.load(bytes('ARCH3D.BSA'));
    const maps = new MapsFile();
    maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
    const bay = new WoodsFile();
    bay.load(bytes('WOODS.WLD'));
    G.dropGroundCache();
    G.groundMaps(maps);
    const woods = G.groundWoods(bay);
    const lf = createLandforms({ woods, climates: landformClimates((x, y) => maps.getClimateIndex(x, y)) });
    const px = 824,
      py = 399,
      tx = 33,
      ty = 14;
    const own = sampleKernel(woods, px, py, 129, true, lf),
      samples = new Float32Array(129 * 129);
    for (let x = 0; x < 129; x++) for (let y = 0; y < 129; y++) samples[x * 129 + y] = own(x, y);
    const prefab = loadLocationPrefab(
      readFileSync(
        new URL('../../../vendor/world-of-daggerfall/LocationPrefab/WOD_Mountain_01r1.txt', import.meta.url),
        'utf8',
      ),
    );
    let s = 0;
    for (let x = tx; x <= tx + 1; x++) for (let y = ty; y <= ty + 1; y++) s += samples[x * 129 + y];
    const avg = Math.fround(s / 4);
    const pieces = [];
    for (const { obj, pos } of placeObjects(
      { rect: { x: tx, y: ty, width: 1, height: 1 }, prefab },
      avg,
      validateValue,
    )) {
      if (obj.type !== 0) continue;
      const m = dfMeshToModel(arch.getMesh(arch.getRecordIndex(Number(obj.name))), () => ({ width: 64, height: 64 }));
      pieces.push({ positions: m.positions, indices: m.indices, matrix: massifPieceMatrix(pos, obj.rot, obj.scale) });
    }
    assert.equal(pieces.length, 36);
    assert.equal(pieces.filter((p) => hugePiece(p.matrix)).length, 1, 'one lost object: object 2, scaled by a million');
    const ground = massifGround(samples, px, py, (x, y) => sampleKernel(woods, x, y, 129, true, lf));
    const t = performance.now();
    const m = buildMassif({ pieces, ground, base: Math.fround(avg * WOD_TERRAIN_HEIGHT_MAX), seed: 7 });
    const ms = performance.now() - t;
    assert.ok(m.stats.pieces < 36, `${m.stats.pieces} pieces stand over the level`);
    assert.equal(m.stats.capM, 400);
    assert.ok(
      m.stats.summitM <= 400 && m.stats.summitM > 300,
      `its summit ${m.stats.summitM.toFixed(0)} m over its ground - the spires stood 1,434 m over the level`,
    );
    assert.ok(
      m.stats.widthM > 1200 && m.stats.widthM < 4000,
      `its footprint ${m.stats.widthM.toFixed(0)} m across at its narrowest`,
    );
    assert.ok(m.stats.nearTris >= 3000 && m.stats.nearTris <= WOD_MASSIF.near.tris * 1.15);
    console.log(
      `# WOD-MASSIF (824,399) WOD_Mountain_01r1: ${m.stats.pieces} pieces over the level, ${m.stats.widthM.toFixed(0)} m wide, summit ${m.stats.summitM.toFixed(0)} m; near ${m.stats.nearTris}, collide ${m.stats.collideTris}, far ${m.stats.farTris} faces; built in ${ms.toFixed(0)} ms`,
    );
  },
);
