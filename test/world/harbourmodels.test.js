// THE HARBOUR QUARTER'S BUILDINGS (world/harbourModels.js) and their pictures (world/portArt.js): each kind built, held
// to its footprint, free of z-fights, its roof in a picture snow lies on, its people clear of every edge and its
// lanterns' glass where HARBOUR_POINTS says. Each pinned on the built model itself.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { buildHarbourModel, HARBOUR_FOOT, HARBOUR_VARIANTS, HARBOUR_POINTS } from '../../src/world/harbourModels.js';
import {
  PORT_REC,
  PORT_ARCHIVE,
  PORT_PAINTERS,
  HARBOUR_SIGNS,
  HARBOUR_GLYPHS,
  portHarbourSignArt,
  portFishArt,
  portThatchArt,
} from '../../src/world/portArt.js';
import { portWinterOf } from '../../src/world/portWinter.js';
import { YARD_SINK } from '../../src/world/merchantYards/merchantYardModels.js';
import {
  YARD_ART_SIZE,
  SIGN_ART_W,
  SIGN_ART_H,
  SIGN_EMBLEM,
  SIGN_GLYPH_W,
  SIGN_LETTER_SCALE,
  signGlyph,
} from '../../src/world/merchantYards/merchantYardArt.js';
import { KEEPER_HALF, KEEPER_HEIGHT } from '../../src/scenes/merchantYardsHost.js';
import { Collider } from '../../src/player/collider.js';

/** Every model the module builds: each HARBOUR_FOOT kind but the cottage, and each cottage's look. */
const KINDS = Object.keys(HARBOUR_FOOT).flatMap((kind) =>
  kind in HARBOUR_VARIANTS
    ? Array.from({ length: HARBOUR_VARIANTS[/** @type {'cottage'} */ (kind)] }, (_, i) => `${kind}${i}`)
    : [kind],
);
const footOf = (kind) => HARBOUR_FOOT[kind.replace(/\d+$/, '')];
const MODELS = new Map(KINDS.map((kind) => [kind, buildHarbourModel(kind)]));
const recName = Object.fromEntries(Object.entries(PORT_REC).map(([k, v]) => [v, k]));

// ── the models' own triangles (test/systems/shipyards1_audit_port.test.js's checkers) ─────────────────────────────
/** Each triangle of a built model: its corners, unit normal, picture and bounds. */
function trisOf(m) {
  const P = m.positions,
    I = m.indices,
    recOf = new Array(I.length / 3),
    out = [];
  for (const sm of m.subMeshes)
    for (let t = sm.startIndex / 3; t < sm.startIndex / 3 + sm.primitiveCount; t++) recOf[t] = sm.textureRecord;
  for (let t = 0; t < I.length / 3; t++) {
    const v = [0, 1, 2].map((k) => {
      const i = I[t * 3 + k];
      return [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]];
    });
    const e1 = v[1].map((x, k) => x - v[0][k]),
      e2 = v[2].map((x, k) => x - v[0][k]);
    const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]],
      l = Math.hypot(...n);
    if (l < 1e-9) continue;
    out.push({
      v,
      n: n.map((x) => x / l),
      area: l / 2,
      rec: recOf[t],
      hung: m.sight[t] === 1,
      min: [0, 1, 2].map((k) => Math.min(v[0][k], v[1][k], v[2][k])),
      max: [0, 1, 2].map((k) => Math.max(v[0][k], v[1][k], v[2][k])),
    });
  }
  return out;
}
/** The area two flat polygons (2D) share: `a` clipped by the triangle `b`. */
function sharedArea(a, b) {
  const area = (P) => {
    let s = 0;
    for (let i = 0; i < P.length; i++) {
      const p = P[i],
        q = P[(i + 1) % P.length];
      s += p[0] * q[1] - q[0] * p[1];
    }
    return s / 2;
  };
  const sb = area(b) > 0 ? 1 : -1;
  let poly = a.slice();
  for (let i = 0; i < 3 && poly.length; i++) {
    const p = b[i],
      q = b[(i + 1) % 3],
      inside = (r) => sb * ((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])) >= 0,
      next = [];
    for (let k = 0; k < poly.length; k++) {
      const c = poly[k],
        d = poly[(k + 1) % poly.length],
        ci = inside(c);
      if (ci) next.push(c);
      if (ci !== inside(d)) {
        const A = q[1] - p[1],
          B = p[0] - q[0],
          den = A * (d[0] - c[0]) + B * (d[1] - c[1]),
          t = den === 0 ? 0 : (A * p[0] + B * p[1] - A * c[0] - B * c[1]) / den;
        next.push([c[0] + (d[0] - c[0]) * t, c[1] + (d[1] - c[1]) * t]);
      }
    }
    poly = next;
  }
  return poly.length >= 3 ? Math.abs(area(poly)) : 0;
}
/** THE Z-FIGHTS: faces facing one way in DIFFERENT pictures, every corner of one within `tol` of the other's plane,
 *  sharing an area - `{ pictures, area }` per pair of pictures. */
function zFights(m, tol = 0.008) {
  const T = trisOf(m),
    grid = new Map(),
    seen = new Set(),
    out = new Map();
  T.forEach((t, i) => {
    for (let gx = Math.floor(t.min[0] / 0.5); gx <= Math.floor(t.max[0] / 0.5); gx++)
      for (let gy = Math.floor(t.min[1] / 0.5); gy <= Math.floor(t.max[1] / 0.5); gy++)
        for (let gz = Math.floor(t.min[2] / 0.5); gz <= Math.floor(t.max[2] / 0.5); gz++) {
          const k = `${gx},${gy},${gz}`;
          (grid.get(k) ?? grid.set(k, []).get(k)).push(i);
        }
  });
  for (const list of grid.values())
    for (let x = 0; x < list.length; x++)
      for (let y = x + 1; y < list.length; y++) {
        const a = T[list[x]],
          b = T[list[y]],
          key = `${list[x]}|${list[y]}`;
        if (a.rec === b.rec || seen.has(key)) continue;
        seen.add(key);
        if (a.n[0] * b.n[0] + a.n[1] * b.n[1] + a.n[2] * b.n[2] < 0.9995) continue;
        const d = a.n[0] * a.v[0][0] + a.n[1] * a.v[0][1] + a.n[2] * a.v[0][2];
        if (b.v.some((p) => Math.abs(a.n[0] * p[0] + a.n[1] * p[1] + a.n[2] * p[2] - d) > tol)) continue;
        const n = a.n,
          ref = Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
        const s = [n[1] * ref[2] - n[2] * ref[1], n[2] * ref[0] - n[0] * ref[2], n[0] * ref[1] - n[1] * ref[0]],
          sl = Math.hypot(...s);
        const u = s.map((c) => c / sl),
          w = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]];
        const pr = (p) => [p[0] * u[0] + p[1] * u[1] + p[2] * u[2], p[0] * w[0] + p[1] * w[1] + p[2] * w[2]];
        const area = sharedArea(a.v.map(pr), b.v.map(pr));
        if (area < 1e-4) continue;
        const k = [recName[a.rec] ?? a.rec, recName[b.rec] ?? b.rec].sort().join(' / ');
        out.set(k, +((out.get(k) ?? 0) + area).toFixed(4));
      }
  return Object.fromEntries(out);
}
/** Whether the segment a-b runs through the open box [x0, y0, z0, x1, y1, z1] (along its faces is not through it). */
function through(a, b, B) {
  let t0 = 0,
    t1 = 1;
  for (let k = 0; k < 3; k++) {
    const d = b[k] - a[k],
      lo = B[k],
      hi = B[k + 3];
    if (Math.abs(d) < 1e-12) {
      if (a[k] <= lo || a[k] >= hi) return false;
      continue;
    }
    let p = (lo - a[k]) / d,
      q = (hi - a[k]) / d;
    if (p > q) [p, q] = [q, p];
    t0 = Math.max(t0, p);
    t1 = Math.min(t1, q);
    if (t0 >= t1) return false;
  }
  return t1 - t0 > 1e-9;
}
/** Every edge of a built model running through the box `B` shrunk by 2 cm (a prop resting on another touches it). */
function edgesThrough(m, B) {
  const P = m.positions,
    I = m.indices,
    pt = (i) => [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]],
    b = [B[0] + 0.02, B[1] + 0.02, B[2] + 0.02, B[3] - 0.02, B[4] - 0.02, B[5] - 0.02],
    out = [];
  for (let t = 0; t < I.length; t += 3)
    for (const [x, y] of [
      [0, 1],
      [1, 2],
      [2, 0],
    ]) {
      const a = pt(I[t + x]),
        c = pt(I[t + y]);
      if (through(a, c, b)) out.push([a, c].map((p) => p.map((v) => +v.toFixed(2))));
    }
  return out;
}

// ── the tests ─────────────────────────────────────────────────────────────────────────────────────────────────────
test("HARBOUR every kind builds: each HARBOUR_FOOT kind and each cottage look, in the port's pictures under PORT_ARCHIVE, under its triangle budget; the cottage kind alone is its first look; an unknown kind throws", () => {
  assert.deepEqual(KINDS, [
    'tavern',
    'chandlery',
    'warehouse',
    'cottage0',
    'cottage1',
    'cottage2',
    'netshed',
    'smokehouse',
    'market',
    'well',
    'lamp',
    'boat',
  ]);
  const records = new Set(Object.values(PORT_REC));
  for (const [kind, m] of MODELS) {
    const tris = m.indices.length / 3;
    assert.ok(tris > 100 && tris < (kind.startsWith('cottage') ? 2500 : 6000), `${kind}: ${tris} triangles`);
    assert.equal(m.sight.length, tris, `${kind}: a mark for each triangle`);
    for (const sm of m.subMeshes) {
      assert.equal(sm.textureArchive, PORT_ARCHIVE, kind);
      assert.ok(records.has(sm.textureRecord), `${kind}: record ${sm.textureRecord} is one of the port's`);
    }
    assert.ok(m.positions.every(Number.isFinite), `${kind}: every corner a number`);
  }
  assert.deepEqual([...buildHarbourModel('cottage').positions], [...MODELS.get('cottage0').positions]);
  assert.deepEqual(
    [...buildHarbourModel('tavern').positions],
    [...MODELS.get('tavern').positions],
    'the same model every time',
  );
  assert.throws(() => buildHarbourModel('palace'), /no harbour building/);
});

test('HARBOUR NO Z-FIGHT: no two faces of any harbour model facing one way in different pictures lie within 8 mm of one plane over a shared area', () => {
  for (const [kind, m] of MODELS) assert.deepEqual(zFights(m), {}, kind);
});

test("HARBOUR IN ITS FOOTPRINT: every corner stands within [-hx, hx] x [-hz, hz] and no deeper than the walls' sink, but for eaves (at most 0.5 m out, over 1.5 m up), a hung sign or a lantern's bracket (at most 1.2 m in front, never under 2.2 m) and a front step (at most 0.6 m in front, at most 0.2 m up)", () => {
  for (const [kind, m] of MODELS) {
    const { hx, hz } = footOf(kind),
      P = m.positions,
      out = [];
    for (let i = 0; i < P.length; i += 3) {
      const [x, y, z] = [P[i], P[i + 1], P[i + 2]];
      const side = Math.max(0, Math.abs(x) - hx - 1e-6),
        back = Math.max(0, -hz - z - 1e-6),
        front = Math.max(0, z - hz - 1e-6);
      if (y < -YARD_SINK - 1e-6) out.push(['below', x, y, z]);
      if (!side && !back && !front) continue;
      const eave = side <= 0.5 && back <= 0.5 && front <= 0.5 && y >= 1.5;
      const hung = !side && !back && front <= 1.2 && y >= 2.2;
      const step = !side && !back && front <= 0.6 && y <= 0.2;
      if (!eave && !hung && !step) out.push([x, y, z].map((v) => +v.toFixed(3)));
    }
    assert.deepEqual(out.slice(0, 5), [], kind);
  }
});

test('HARBOUR THE FRONT IS +z: every door of a building looks along +z on its street side, or is one of its back and side doors behind its front', () => {
  for (const kind of [
    'tavern',
    'chandlery',
    'warehouse',
    'cottage0',
    'cottage1',
    'cottage2',
    'netshed',
    'smokehouse',
  ]) {
    const doors = trisOf(MODELS.get(kind)).filter((t) => t.rec === PORT_REC.door);
    const front = doors.filter((t) => t.n[2] > 0.99);
    assert.ok(front.length >= 2, `${kind}: a door to the street`);
    const frontZ = Math.max(...front.map((t) => t.v[0][2]));
    assert.ok(
      doors.every((t) => t.v.every((p) => p[2] <= frontZ + 1e-6)),
      `${kind}: no door before its street door`,
    );
  }
});

test("HARBOUR THE ROOFS TAKE SNOW: every face open to the sky over a building's eaves wears its roof's picture, nine parts in ten of that area at least (a ridge board, a chimney's cap and pots and the bargeboards' edges besides), and the roof is shingle or slate - which world/portWinter.js turns in winter - or the thatched cottage's thatch", () => {
  const roofs = {
    tavern: [PORT_REC.slate, 5.0],
    chandlery: [PORT_REC.shingle, 2.5],
    warehouse: [PORT_REC.shingle, 4.0],
    cottage0: [PORT_REC.thatch, 1.8],
    cottage1: [PORT_REC.slate, 1.9],
    cottage2: [PORT_REC.shingle, 1.9],
    netshed: [PORT_REC.shingle, 3.0],
    smokehouse: [PORT_REC.slate, 1.8],
    market: [PORT_REC.shingle, 2.7],
    well: [PORT_REC.shingle, 1.7],
  };
  const I4 = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const snows = (rec) => portWinterOf(PORT_ARCHIVE, rec) !== PORT_ARCHIVE || rec === PORT_REC.thatch;
  for (const [kind, [roof, eave]] of Object.entries(roofs)) {
    assert.ok(snows(roof), `${kind}: ${recName[roof]}`);
    const m = MODELS.get(kind),
      col = new Collider();
    col.addMesh(kind, m.positions, m.indices, I4);
    const open = trisOf(m).filter(
      (t) =>
        t.n[1] > 0.3 &&
        t.min[1] >= eave &&
        !Number.isFinite(
          col.raycastHit(
            [0, 1, 2].map((k) => (t.v[0][k] + t.v[1][k] + t.v[2][k]) / 3 + t.n[k] * 0.002),
            [0, 1, 0],
            50,
          ).dist,
        ),
    );
    const total = open.reduce((s, t) => s + t.area, 0),
      worn = open.filter((t) => snows(t.rec)).reduce((s, t) => s + t.area, 0);
    assert.ok(worn / total >= 0.9, `${kind}: ${(worn / total).toFixed(3)} of its roof`);
    const own = open.filter((t) => t.rec === roof).reduce((s, t) => s + t.area, 0);
    assert.ok(own >= 0.7 * total, `${kind}: its roof wears ${recName[roof]}`);
  }
  for (const kind of [
    'tavern',
    'chandlery',
    'warehouse',
    'cottage0',
    'cottage1',
    'cottage2',
    'netshed',
    'smokehouse',
    'market',
    'well',
  ])
    assert.ok(kind in roofs, kind);
});

test("HARBOUR PEOPLE STAND CLEAR: the fishmonger, the fisher and the porter each stand inside their footprint or at most 1.5 m before it, a person's box there clear of every edge of the model", () => {
  for (const [kind, spots] of Object.entries(HARBOUR_POINTS))
    for (const [who, at] of Object.entries(spots)) {
      if (at.length !== 2) continue;
      const { hx, hz } = footOf(kind),
        [x, z] = at;
      assert.ok(
        Math.abs(x) + KEEPER_HALF <= hx && z - KEEPER_HALF >= -hz && z <= hz + 1.5,
        `${kind} ${who}: on its ground`,
      );
      const B = [x - KEEPER_HALF, 0, z - KEEPER_HALF, x + KEEPER_HALF, KEEPER_HEIGHT, z + KEEPER_HALF];
      assert.deepEqual(edgesThrough(MODELS.get(kind), B), [], `${kind} ${who}`);
    }
  assert.deepEqual(Object.keys(HARBOUR_POINTS.market), ['fishmonger']);
  assert.deepEqual(Object.keys(HARBOUR_POINTS.netshed), ['fisher']);
  assert.deepEqual(Object.keys(HARBOUR_POINTS.warehouse), ['porter']);
});

test("HARBOUR THE LANTERNS: the tavern's, the chandlery's and the lamp's lantern points are the middle of a glass box drawn there, the light within its glass", () => {
  for (const kind of ['tavern', 'chandlery', 'lamp']) {
    const at = HARBOUR_POINTS[kind].lantern;
    assert.equal(at.length, 3);
    const glass = trisOf(MODELS.get(kind))
      .filter((t) => t.rec === PORT_REC.glass)
      .flatMap((t) => t.v)
      .filter((p) => Math.hypot(p[0] - at[0], p[1] - at[1], p[2] - at[2]) < 0.4);
    assert.ok(glass.length >= 12, `${kind}: its glass`);
    for (let k = 0; k < 3; k++) {
      const lo = Math.min(...glass.map((p) => p[k])),
        hi = Math.max(...glass.map((p) => p[k]));
      assert.ok(lo < at[k] && at[k] < hi && Math.abs((lo + hi) / 2 - at[k]) < 1e-6, `${kind}: axis ${k}`);
    }
  }
  assert.ok(HARBOUR_POINTS.lamp.lantern[1] > 3 && HARBOUR_POINTS.lamp.lantern[1] < 3.6, "a street lamp's height");
});

test("HARBOUR WHAT HANGS: the boards, the hung nets and the bunting are drawn with no body, and so is every rope off a hoist, a well or a bow; the tavern's and the chandlery's boards each wear their own picture", () => {
  const hangs = new Set([PORT_REC.signTavern, PORT_REC.signChandler, PORT_REC.net, PORT_REC.bunting]);
  for (const [kind, m] of MODELS)
    for (const t of trisOf(m))
      if (hangs.has(t.rec) && t.n[1] < 0.9) assert.ok(t.hung, `${kind}: ${recName[t.rec]} hangs`); // a lobster pot's netted top is its lid
  const worn = (kind, rec) => trisOf(MODELS.get(kind)).filter((t) => t.rec === rec).length;
  assert.equal(worn('tavern', PORT_REC.signTavern), 4, "the tavern's board, both faces");
  assert.equal(worn('chandlery', PORT_REC.signChandler), 4, "the chandler's board, both faces");
  for (const kind of ['netshed', 'cottage1']) assert.ok(worn(kind, PORT_REC.net) > 0, `${kind}: its nets`);
  for (const kind of ['market', 'smokehouse']) assert.ok(worn(kind, PORT_REC.fish) > 0, `${kind}: its fish`);
  for (const kind of ['warehouse', 'well', 'boat'])
    assert.ok(
      trisOf(MODELS.get(kind)).some((t) => t.rec === PORT_REC.rope && t.hung),
      `${kind}: a hung rope`,
    );
});

test("HARBOUR THE PICTURES: the two boards, the fish and the thatch are painted, each once, the same every time - the boards at a sign's size with their words in the yards' letters fitted right of the emblem, the fish and the thatch at YARD_ART_SIZE; every record of PORT_REC painted exactly once", () => {
  assert.deepEqual([PORT_REC.signTavern, PORT_REC.signChandler, PORT_REC.fish, PORT_REC.thatch], [34, 35, 36, 37]);
  assert.equal(
    new Set(PORT_PAINTERS.map(([rec]) => rec)).size,
    Object.keys(PORT_REC).length,
    'every picture painted once',
  );
  assert.equal(PORT_PAINTERS.length, Object.keys(PORT_REC).length);
  for (const [paint, w, h] of [
    [() => portHarbourSignArt('tavern'), SIGN_ART_W, SIGN_ART_H],
    [() => portHarbourSignArt('chandlery'), SIGN_ART_W, SIGN_ART_H],
    [() => portFishArt(), YARD_ART_SIZE, YARD_ART_SIZE],
    [() => portThatchArt(), YARD_ART_SIZE, YARD_ART_SIZE],
  ]) {
    const img = paint();
    assert.deepEqual([img.width, img.height], [w, h]);
    assert.equal(img.colors.length, w * h * 4);
    assert.ok(
      img.colors.every((x, i) => i % 4 !== 3 || x === 255),
      'no hole',
    );
    assert.deepEqual([...paint().colors], [...img.colors], 'the same picture on every client');
  }
  assert.notDeepEqual(
    [...portHarbourSignArt('tavern').colors],
    [...portHarbourSignArt('chandlery').colors],
    'two boards',
  );
  for (const [place, { word, gap }] of Object.entries(HARBOUR_SIGNS)) {
    for (const letter of word)
      assert.ok(signGlyph(letter) || HARBOUR_GLYPHS[letter], `${place}: a glyph for ${letter}`);
    const width = word.length * (SIGN_GLYPH_W * SIGN_LETTER_SCALE + gap) - gap;
    assert.ok(width <= SIGN_ART_W - SIGN_EMBLEM - 8, `${place}: ${word} fits (${width} texels)`);
  }
  for (const [rec, paint] of PORT_PAINTERS.filter(([rec]) => rec >= PORT_REC.signTavern))
    assert.ok(paint().width > 0, recName[rec]);
});
