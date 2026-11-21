// The navmesh foes path on (src/ai/triRaster.js, src/ai/nav/navmesh.js, navBake.js, navClient.js pure rules), over
// synthetic triangle soups made here: a room with a pillar, two rooms through a door at y = 25, a stacked floor
// with a ramp, a room far from the origin, and bad soups. Each bake ships its soup, so the Rust test rebakes it and
// compares the shipped form and every path bit for bit. crates/dfo-actors/tests/nav.rs replays it.
import { part, rng } from './enc.mjs';
import { trianglesToColliders } from '../../../src/ai/triRaster.js';
import {
  AGENT, buildNav, buildCompact, buildRegions, buildContours, buildPolyMesh, buildPolyMeshDetail, findPath,
  reachableFrom, locatePolyLinear,
} from '../../../src/ai/nav/navmesh.js';
import { bakeSoup, navInputFromCollider, navPath, SOUP_AGENT, landAnchors } from '../../../src/ai/nav/navBake.js';
import { bakeHere, hydrateHere, navCacheKey, DEGENERATE_MIN_TRIS, DEGENERATE_MIN_POLYS, DEGENERATE_POLY_SHARE } from '../../../src/ai/nav/navClient.js';

const P = part('nav');
const R = rng(7);

// ---- soup builders: world-space triangles, CCW from above for floors -------------------------------------------
function soup() {
  const pos = [], idx = [];
  const tri = (a, b, c) => { for (const v of [a, b, c]) { idx.push(pos.length / 3); pos.push(v[0], v[1], v[2]); } };
  const quad = (a, b, c, d) => { tri(a, b, c); tri(a, c, d); };
  return {
    pos, idx, tri, quad,
    floor(x0, z0, x1, z1, y) { quad([x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]); },
    // a solid box: its top and four sides (the bottom is never stood on)
    box(x0, z0, x1, z1, y0, y1) {
      quad([x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
      quad([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]);
      quad([x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1]);
      quad([x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]);
      quad([x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]);
    },
    // a walled room: floor plus four 0.3 m walls 3 m tall; `door` cuts a gap in the +x wall at z in [d0, d1]
    room(x0, z0, x1, z1, y, door = null, doorW = null) {
      this.floor(x0, z0, x1, z1, y);
      const t = 0.3, h = y + 3;
      this.box(x0 - t, z0 - t, x1 + t, z0, y, h);
      this.box(x0 - t, z1, x1 + t, z1 + t, y, h);
      if (doorW) { this.box(x0 - t, z0, x0, doorW[0], y, h); this.box(x0 - t, doorW[1], x0, z1, y, h); }
      else this.box(x0 - t, z0, x0, z1, y, h);
      if (door) { this.box(x1, z0, x1 + t, door[0], y, h); this.box(x1, door[1], x1 + t, z1, y, h); }
      else this.box(x1, z0, x1 + t, z1, y, h);
    },
  };
}

const soups = {};
{ const s = soup(); s.room(0, 0, 10, 10, 0); s.box(4, 4, 5.2, 5.2, 0, 3); soups.pillar = s; }
{ const s = soup(); s.room(0, 0, 8, 8, 25, [3, 4.5]); s.floor(8, 2.7, 10, 4.8, 25); s.box(8, 2.7, 10, 3, 25, 28); s.box(8, 4.5, 10, 4.8, 25, 28); s.room(10, 0, 18, 8, 25, null, [3, 4.5]); soups.doors = s; }
{ const s = soup(); s.room(0, 0, 16, 16, 0); s.box(7.7, 7.7, 8.3, 8.3, 0, 3); s.box(3, 11, 3.5, 13, 0, 3); soups.hall = s; }
{
  const s = soup(); s.room(0, 0, 12, 12, 0);
  s.box(0, 6, 12, 12, 0, 2); // a raised half (2 m) with a ramp up its front
  s.quad([2, 0, 0.5], [2, 2, 6], [4, 2, 6], [4, 0, 0.5]);
  s.quad([2, 0, 0.5], [4, 0, 0.5], [4, 2, 6], [2, 2, 6]);
  s.box(7, 1, 9, 3, 0, 1.2); // a crate too tall to step: an island culled
  soups.stacked = s;
}
{ const s = soup(); s.room(5000, -3000, 5012, -2990, -40.5); s.box(5003, -2996, 5004, -2995, -40.5, -37); soups.far = s; }
{ const s = soup(); s.room(0, 0, 6, 6, 1.25); s.tri([1, 1, 1], [1, 1, 1], [2, 1, 2]); s.tri([NaN, 0, 0], [1, 0, 0], [0, 0, 1]); s.idx.push(99999, 0, 1); soups.dirty = s; }

// ---- triRaster on a small sloped soup, whole ------------------------------------------------------------------
{
  const s = soup();
  s.tri([0.1, 0, 0.1], [0.9, 0.3, 0.2], [0.4, 0.05, 0.8]);
  s.tri([0, 0, 0], [0, 1, 0.5], [0.6, 2, 0.3]); // steep
  s.tri([-0.6, 0.5, -0.3], [-0.1, 0.5, -0.3], [-0.1, 0.5, 0.2]); // level, on a voxel line
  s.tri([0, 0, 0], [1, 0, 0], [2, 0, 0]); // degenerate
  const pos = Float32Array.from(s.pos);
  for (const [cs, ms] of [[0.25, 0.7], [0.5, 0.3], [0.1, 2]]) {
    P.put('raster', { pos: [...pos], idx: s.idx, cs, maxSlope: ms }, trianglesToColliders(pos, s.idx, { cs, maxSlope: ms }));
  }
}

// ---- the queries a bake answers ---------------------------------------------------------------------------------
function queries(chf, bounds, n) {
  const [x0, z0, x1, z1, y0, y1] = bounds;
  const pt = () => [x0 + R() * (x1 - x0), y0 + R() * (y1 - y0), z0 + R() * (z1 - z0)];
  const qs = [];
  for (let i = 0; i < n; i++) qs.push([pt(), pt()]);
  qs.push([[NaN, 0, 0], pt()], [pt(), [Infinity, 0, 1]], [[x0 - 50, y0, z0], pt()], [pt(), [x1 + 0.3, y0, z1 + 0.3]]);
  return qs.map(([s, g]) => ({ s, g, p: findPath(chf, s, g) }));
}
function reach(chf, from, bounds, n) {
  const t = reachableFrom(chf, from);
  const [x0, z0, x1, z1, y0, y1] = bounds;
  const pts = [];
  for (let i = 0; i < n; i++) pts.push([x0 + R() * (x1 - x0), y0 + R() * (y1 - y0), z0 + R() * (z1 - z0)]);
  return { from, pts, r: t ? pts.map((p) => t(p)) : null };
}
const shipped = (b) => ({ ...b, walk: [...Buffer.from(b.walk, 'base64')] });

const bakes = [
  ['pillar', [5, 0, 1], [[8, 0, 8]], [-1, -1, 11, 11, -0.5, 1.5]],
  ['doors', [2, 25, 2], [[15, 25, 6], [15, 40, 6]], [-1, -1, 19, 9, 24.5, 26]],
  ['stacked', [1, 0, 1], [[10, 2, 10], [8, 1.2, 2]], [-1, -1, 13, 13, -0.5, 2.5]],
  ['hall', [1, 0, 1], [], [-1, -1, 17, 17, -0.5, 1]],
  ['far', [5001, -40.5, -2999], [], [4999, -3001, 5013, -2989, -41, -40]],
  ['dirty', [3, 1.25, 3], [], [-1, -1, 7, 7, 0.5, 2]],
];
for (const [name, anchor, anchors, bounds] of bakes) {
  const s = soups[name];
  const positions = Float32Array.from(s.pos), indices = Uint32Array.from(s.idx);
  let minY = Infinity, maxY = -Infinity;
  for (let i = 1; i < s.pos.length; i += 3) { if (s.pos[i] < minY) minY = s.pos[i]; if (s.pos[i] > maxY) maxY = s.pos[i]; }
  const input = { positions, indices, minY, maxY, tris: indices.length / 3 };
  const here = bakeHere(input, anchor, SOUP_AGENT, anchors);
  const chf = hydrateHere(here.baked, here.cols, input);
  const fresh = bakeSoup(positions, indices, { floor: minY - 10, anchor, anchors });
  const landed = landAnchors(fresh.chf, [anchor, ...anchors, [anchor[0], anchor[1] + 5, anchor[2]]]);
  const { ms, ...stats } = here.stats; void ms;
  P.put('bake', { name, positions: [...positions], indices: s.idx, minY, anchor, anchors }, {
    stats, baked: shipped(here.baked), landed,
    paths: queries(chf, bounds, 40),
    fresh: queries(fresh.chf, bounds, 10).map((q) => ({ ...q, p2: navPath(fresh, q.s, q.g) })),
    reach: [reach(chf, anchor, bounds, 30), reach(chf, [NaN, 0, 0], bounds, 1)],
    linear: Array.from({ length: 20 }, () => { const x = bounds[0] + R() * (bounds[2] - bounds[0]), z = bounds[1] + R() * (bounds[3] - bounds[1]); return [x, z, locatePolyLinear(chf, x, z)]; }),
  });
}
// empty soup: no triangles bake nothing (bakeNavFromCollider's `!input.tris`); a NaN-only soup bakes no mesh
P.put('empty', {}, trianglesToColliders(new Float32Array(0), new Uint32Array(0), {}).length);

// ---- the general body: colliders with a ramp, a rotated box, overhead cover, a hole and a ground ------------------
{
  const cols = [
    { x0: -0.5, x1: 0, z0: -0.5, z1: 12.5, top: 3 }, { x0: 12, x1: 12.5, z0: -0.5, z1: 12.5, top: 3 },
    { x0: 0, x1: 12, z0: -0.5, z1: 0, top: 3 }, { x0: 0, x1: 12, z0: 12, z1: 12.5, top: 3 },
    { x0: 6, x1: 12, z0: 6, z1: 12, top: 1.6 },
    { ramp: true, axis: 'z', x0: 6, x1: 8, z0: 2, z1: 6, yLo: 0, yHi: 1.6 },
    { ramp: true, axis: 'x', x0: 1, x1: 2, z0: 8, z1: 10, yLo: 0, yHi: 3 }, // too steep
    { x0: 2, x1: 4.2, z0: 2, z1: 4.2, top: 2, obb: { cx: 3.1, cz: 3.1, cs: Math.cos(0.6), sn: Math.sin(0.6), hu: 0.6, hw: 0.9 } },
    { x0: 0, x1: 12, z0: 0, z1: 12, top: 2.8, rayOnly: true },
    { x0: 9, x1: 10, z0: 1, z1: 2, top: 0.3, bottom: 0.1 },
    { x0: 3, x1: 4, z0: 9, z1: 10, top: 1, noNavTop: true },
    { x0: 1, x1: 1.5, z0: 5, z1: 5.5, top: -1 },
  ];
  for (const [gname, ground, holes] of [['flat', null, []], ['ground', { at: () => 0.25, min: -2 }, [{ x0: 9, x1: 11, z0: 3, z1: 5 }]]]) {
    const nav = buildNav(cols, AGENT, holes, ground);
    const chf = buildCompact(nav, AGENT);
    buildRegions(chf, { anchor: { x: 1, y: 0, z: 1 } });
    buildContours(chf);
    const mesh = buildPolyMesh(chf);
    buildPolyMeshDetail(chf, cols);
    P.put('arena', { cols, gname, ground: ground ? { at: 0.25, min: -2 } : null, holes }, {
      nx: nav.nx, nz: nav.nz, ny: nav.ny, ymin: nav.ymin, cells: nav.cells.map((c) => c.map((s) => [s.smin, s.smax, s.walkable ? 1 : 0])),
      nreg: chf.nreg, contours: chf.contours.map((c) => ({ reg: c.reg, hole: c.hole, raw: c.rawLen, v: c.verts.flatMap((v) => [v.x, v.z, v.y, v.rn]) })),
      verts: mesh.verts.flatMap((v) => [v.x, v.z, v.y]), polys: mesh.polys.map((p) => [p.reg, ...p.verts]),
      neis: mesh.polys.map((p) => p.neis),
      paths: queries(chf, [-0.5, -0.5, 12.5, 12.5, -0.5, 2], 30),
    });
  }
}

// ---- navInputFromCollider over a fake Collider's buckets ----------------------------------------------------------
{
  const c = Math.cos(0.3), sn = Math.sin(0.3);
  const collider = { _buckets: new Map([
    ['a', { tris: [[[0, 0, 0], [1, 0.1, 0], [0, 0.2, 1]]] }],
    ['b', { tris: [[[0.1, 0.2, 0.3], [1.7, -0.4, 0.2], [0.3, 0.9, 1.1]], [[2, 2, 2], [3, 2, 2], [2, 2, 3]]], t: () => [100.1, -3.3, 7.7], r: () => [c, 0, -sn, 0, 1, 0, sn, 0, c] }],
    ['door', { tris: [[[5, 5, 5], [6, 5, 5], [5, 5, 6]]] }],
  ]) };
  for (const opt of [{}, { exclude: new Set(['door']) }]) {
    const r = navInputFromCollider(collider, opt);
    P.put('input', { exclude: !!opt.exclude, c, sn }, { positions: [...r.positions], indices: [...r.indices], minY: r.minY, maxY: r.maxY, tris: r.tris });
  }
}

// ---- navClient's pure rules -----------------------------------------------------------------------------------
for (const [tris, polys] of [[0, 0], [999, 1], [1000, 19], [1000, 20], [5000, 99], [5000, 100], [20000, 401]]) {
  const t = tris >= DEGENERATE_MIN_TRIS && (polys < DEGENERATE_MIN_POLYS || polys < tris * DEGENERATE_POLY_SHARE);
  P.put('degenerate', [tris, polys], t);
}
for (const [minY, maxY, anchor, anchors] of [
  [-12.345, 30.005, [1, 2.5, 3], null], [0.125, 0.135, null, [[1, 2, 3], [-4.9, -0.5, 7.2]]], [-0, -0.001, [-0.1, -2.5, 1e6], []],
  [1.005, 2.675, [0, 0, 0], [[0.24, 0.5, 0.26]]], [NaN, Infinity, null, null], [1e21, -7.995, [3, 4, 5], [[5000.2, -40.5, -2999.9]]],
]) {
  P.put('cacheKey', { minY, maxY, anchor, anchors }, navCacheKey({ key: 'dun:1204685', tris: 1234, minY, maxY, anchor, anchors }));
}

console.log(`actors/nav: ${P.done()} cases`);
