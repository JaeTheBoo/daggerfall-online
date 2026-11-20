// The POI editor against the JS: src/poi/uv/uvMesh.js (the session's weld, seams and islands, the UV vertices, the
// projections, the LSCM unwrap over src/poi/sparseCholesky.js, the packing, the texel density, the mesh made again),
// src/poi/uv/uvEdit.js (a script of presses and tools, with its undo), src/poi/uv/uvUnwrapWorker.js (the worker's
// answer), src/poi/poiEdit.js (the transforms, Unity's Euler angles, keys and names, the working set's steps),
// src/poi/poiGizmo.js (handles, picks and drags) and src/poi/poiThumb.js (the picture and its PNG). Read by
// crates/dfo-scene/tests/poi.rs. Every mesh here is made in code (no game data); pictures and PNGs are hashed.
import { fnv } from './_util.mjs';

const um = await import('../../../src/poi/uv/uvMesh.js');
const ue = await import('../../../src/poi/uv/uvEdit.js');
const uw = await import('../../../src/poi/uv/uvUnwrapWorker.js');
const pe = await import('../../../src/poi/poiEdit.js');
const gz = await import('../../../src/poi/poiGizmo.js');
const th = await import('../../../src/poi/poiThumb.js');

// JSON writes -0 as 0: the meshes hold no -0, so the Rust reads back the very same float32 bytes
const z = (a) => Float32Array.from(a, (x) => x + 0);
const mesh = (pos, nor, uv, idx, subs = null) => ({
  positions: z(pos),
  normals: z(nor),
  uvs: Float32Array.from(uv),
  indices: Uint32Array.from(idx),
  submeshes: subs ?? [{ start: 0, count: idx.length }],
});

/** A unit cube, each face its own four vertices and UVs (poi5_uv.test.js's). */
function cube() {
  const faces = [
    [[1, 0, 0], [0, 1, 0], [0, 0, 1]], [[-1, 0, 0], [0, 1, 0], [0, 0, -1]],
    [[0, 1, 0], [0, 0, 1], [1, 0, 0]], [[0, -1, 0], [0, 0, -1], [1, 0, 0]],
    [[0, 0, 1], [0, 1, 0], [-1, 0, 0]], [[0, 0, -1], [0, 1, 0], [1, 0, 0]],
  ];
  const pos = [], nor = [], uv = [], idx = [];
  for (const [n, a, b] of faces) {
    const c = n.map((x) => x * 0.5);
    const base = pos.length / 3;
    for (const [i, j] of [[0, 0], [1, 0], [1, 1], [0, 1]]) {
      pos.push(...[0, 1, 2].map((k) => c[k] + (i - 0.5) * b[k] + (j - 0.5) * a[k])); nor.push(...n); uv.push(i, 1 - j);
    }
    idx.push(base, base + 2, base + 1, base, base + 3, base + 2);
  }
  return mesh(pos, nor, uv, idx);
}
/** A wavy n x n grid, its vertices shared, UVs nought; two submeshes when `split`. */
function grid(n, split = false) {
  const pos = [], nor = [], uv = [], idx = [];
  for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) { pos.push(i, Math.sin(i * 0.7) * 0.3 * Math.cos(j * 0.5), j); nor.push(0, 1, 0); uv.push(0, 0); }
  const at = (i, j) => j * (n + 1) + i;
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) idx.push(at(i, j), at(i + 1, j + 1), at(i + 1, j), at(i, j), at(i, j + 1), at(i + 1, j + 1));
  const half = Math.floor(idx.length / 6) * 3;
  return mesh(pos, nor, uv, idx, split ? [{ start: 0, count: half }, { start: half, count: idx.length - half }] : null);
}
/** An open cylinder round +y, one seam where its ends meet. */
function cylinder(seg = 16, rows = 4) {
  const pos = [], nor = [], uv = [], idx = [];
  for (let r = 0; r <= rows; r++) for (let k = 0; k <= seg; k++) {
    const a = (k / seg) * 2 * Math.PI;
    pos.push(Math.cos(a), (r / rows) * 2, Math.sin(a)); nor.push(Math.cos(a), 0, Math.sin(a)); uv.push(k / seg, r / rows);
  }
  const at = (k, r) => r * (seg + 1) + k;
  for (let r = 0; r < rows; r++) for (let k = 0; k < seg; k++) idx.push(at(k, r), at(k + 1, r + 1), at(k + 1, r), at(k, r), at(k, r + 1), at(k + 1, r + 1));
  return mesh(pos, nor, uv, idx);
}
/** A UV sphere (poles and all), a seam at longitude nought; a stitched face of no area at the end. */
function sphere(lon = 12, lat = 8) {
  const pos = [], nor = [], uv = [], idx = [];
  for (let j = 0; j <= lat; j++) for (let i = 0; i <= lon; i++) {
    const th = (j / lat) * Math.PI, ph = (i / lon) * 2 * Math.PI;
    const p = [Math.sin(th) * Math.cos(ph), Math.cos(th), Math.sin(th) * Math.sin(ph)];
    pos.push(...p); nor.push(...p); uv.push(i / lon, j / lat);
  }
  const at = (i, j) => j * (lon + 1) + i;
  for (let j = 0; j < lat; j++) for (let i = 0; i < lon; i++) idx.push(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1));
  idx.push(at(0, 1), at(0, 1), at(1, 1)); // a stitch: a face of no area
  return mesh(pos, nor, uv, idx);
}

const MESHES = { cube: cube(), grid: grid(6), split: grid(4, true), cylinder: cylinder(), sphere: sphere() };
const plainMesh = (m) => ({
  positions: [...m.positions], normals: [...m.normals], uvs: [...m.uvs], indices: [...m.indices], submeshes: m.submeshes,
});
const hashMesh = (m) => ({
  positions: fnv(m.positions), normals: fnv(m.normals), uvs: fnv(m.uvs), indices: fnv(m.indices), wide: m.indices.BYTES_PER_ELEMENT === 4,
  submeshes: m.submeshes, vertices: m.positions.length / 3,
});
const allFaces = (s) => Array.from({ length: s.faces }, (_, i) => i);
const uvs = (s) => [...s.cornerUv];

function sessions() {
  const out = {};
  for (const [name, m] of Object.entries(MESHES)) {
    const s = um.uvSessionOf(m);
    const vx = um.uvVertices(s);
    const half = allFaces(s).filter((f) => f % 2 === 0);
    out[name] = {
      welded: s.welded,
      edges: s.edgeKeyOf.length,
      seams: [...s.seams].sort(),
      islands: um.islandsOf(s),
      islandsHalf: um.islandsOf(s, half),
      uvIslands: um.uvIslandsOf(s),
      uvIslandsHalf: um.uvIslandsOf(s, half),
      uvVertices: { islandOf: [...vx.islandOf], vertOf: [...vx.vertOf], start: [...vx.start], corners: [...vx.corners] },
      vertexCorners: um.uvVertexCorners(s, 4),
      bounds: um.uvBounds(s, um.cornersOf(half)),
      centre: um.uvCentre(s, um.cornersOf(half)),
      density: um.texelDensity(s, allFaces(s), 256, 128),
      mesh: hashMesh(um.meshFromSession(s)),
    };
  }
  return out;
}

function tools() {
  const out = {};
  for (const [name, m] of Object.entries(MESHES)) {
    const all = (s) => allFaces(s);
    const run = (fn) => {
      const s = um.uvSessionOf(m);
      const r = fn(s);
      return { r: r ?? null, uv: uvs(s), mesh: hashMesh(um.meshFromSession(s)) };
    };
    const centre = [0.1, 0.9, -0.2];
    out[name] = {
      transform: run((s) => um.transformCorners(s, um.cornersOf([0, 1, 2]), { move: [0.25, -0.5], turn: 33, scale: [1.5, 0.75] })),
      planarY: run((s) => um.projectPlanar(s, all(s), [0, 1, 0])),
      planarTilt: run((s) => um.projectPlanar(s, all(s), [0.3, 0.8, -0.5])),
      box: run((s) => um.projectBox(s, all(s))),
      cylinder: run((s) => um.projectCylinder(s, all(s), [0, 1, 0], centre)),
      cylinderX: run((s) => um.projectCylinder(s, all(s), [1, 0.2, 0], [0, 0, 0])),
      sphere: run((s) => um.projectSphere(s, all(s), centre)),
      unwrap: run((s) => um.unwrapLscm(s, all(s))),
      unwrapHalf: run((s) => um.unwrapLscm(s, all(s).filter((f) => f % 3 !== 0))),
      pack: run((s) => {
        um.unwrapLscm(s, all(s));
        return um.packIslands(s, um.uvIslandsOf(s));
      }),
      packBox: run((s) => {
        um.projectBox(s, all(s));
        return um.packIslands(s, um.uvIslandsOf(s), { margin: 0.02, rotate: false });
      }),
      packTight: run((s) => um.packIslands(s, um.islandsOf(s), { margin: 0.4 })),
      density: run((s) => {
        um.projectBox(s, all(s));
        um.setTexelDensity(s, um.uvIslandsOf(s), 64, 256, 256);
        return um.texelDensity(s, all(s), 256, 256);
      }),
    };
  }
  // a cut cylinder: the seam marked down one side
  const s = um.uvSessionOf(MESHES.cylinder);
  s.seams = new Set();
  const cut = um.setSeam(s, s.weld[0], s.weld[17], true);
  const pieces = um.unwrapLscm(s, allFaces(s));
  out.cutCylinder = { cut, pieces, uv: uvs(s) };
  return out;
}

function hulls() {
  const sets = [
    [[0, 0], [1, 0], [1, 1], [0, 1], [0.5, 0.5]],
    [[0, 0], [2, 1], [1, 3], [-1, 2], [0.2, 1.1], [0.4, 0.1]],
    [[0, 0], [0.1, 0.2]],
    [[0, 0], [1, 0], [2, 0], [3, 1], [1, 1]],
  ];
  return sets.map((p) => ({ pts: p, hull: um.hull2(p), turn: um.minAreaTurn(p) }));
}

/** A UV editor driven through a script, every press's answer and the UVs after it. */
function uvEditScript() {
  const out = [];
  for (const name of ['cube', 'cylinder', 'split']) {
    const ed = ue.createUvEdit(MESHES[name], { workerFactory: null });
    const log = [];
    const snap = (op, r) => log.push({ op, r: r ?? null, sel: [...ed.selection()].sort((a, b) => a - b), corners: [...ed.selectedCorners()].sort((a, b) => a - b), uv: [...ed.session.cornerUv], undo: ed.canUndo(), redo: ed.canRedo(), bytes: ed.undoBytes(), changed: ed.changed(), seams: [...ed.session.seams].sort() });
    snap('open');
    snap('pick', ed.pick(0.3, 0.6, 0.05));
    snap('pickAdd', ed.pick(0.8, 0.2, 0.05, true));
    snap('transform', ed.transform({ move: [0.1, 0.05], turn: 20, scale: [1.2, 0.9] }));
    snap('flipU', ed.flip('u'));
    ed.setMode('vertex');
    snap('pickV', ed.pick(1, 1, 0.1));
    ed.begin();
    ed.drag({ move: [0.2, 0.1] });
    ed.drag({ move: [0.3, -0.1] });
    snap('dragEnd', ed.end());
    ed.setMode('edge');
    snap('boxE', ed.box(-0.1, -0.1, 1.1, 0.5));
    snap('seamsOn', ed.seams(true));
    snap('undoSeams', ed.undo());
    snap('redoSeams', ed.redo());
    ed.setMode('island');
    snap('boxI', ed.box(0, 0, 0.6, 0.6));
    snap('unwrap', ed.unwrap());
    snap('pack', ed.pack({ margin: 0.03 }));
    ed.clear();
    snap('projectCyl', ed.project('cylinder', 'y'));
    snap('projectBox', ed.project('box'));
    snap('projectZ', ed.project('z'));
    snap('fit', ed.fit());
    snap('density', ed.density(128, 128));
    snap('setDensity', ed.setDensity(32, 128, 128));
    ed.setMode('face');
    ed.selectAll();
    snap('selectAll');
    snap('undo1', ed.undo());
    snap('undo2', ed.undo());
    snap('redo1', ed.redo());
    out.push({ name, log, result: hashMesh(ed.result()) });
  }
  // the undo's byte bound: a tight one keeps only the latest step
  const ed = ue.createUvEdit(MESHES.grid, { workerFactory: null, undoBytes: 2000 });
  ed.transform({ move: [0.1, 0] });
  ed.transform({ move: [0.1, 0] });
  ed.transform({ move: [0.1, 0] });
  out.push({ name: 'bytes', log: [{ undo: ed.canUndo(), bytes: ed.undoBytes(), changed: ed.changed(), undos: [ed.undo(), ed.undo()] }] });
  return out;
}

function worker() {
  const out = [];
  let got = null;
  uw.handleUnwrap({ t: 'mesh', mesh: MESHES.sphere }, () => {});
  uw.handleUnwrap({ t: 'unwrap', id: 1, faces: Int32Array.from({ length: 50 }, (_, i) => i * 2), seams: Int32Array.from([0, 1, 1, 2]) }, (m) => (got = m));
  out.push({ corners: [...got.corners], uvs: [...got.uvs], pieces: got.pieces, triangles: got.triangles });
  return out;
}

function edits() {
  const quats = [[0, 0, 0, 1], [0.3, 0.1, -0.2, 0.9], [0.7071068, 0, 0, 0.7071068], [0, 0.7071068, 0, 0.7071068], [0.5, 0.5, 0.5, 0.5], [0.5, -0.5, 0.5, 0.5], [-0.2, 0.4, 0.1, -0.8]];
  const eulers = [[0, 0, 0], [10, 20, 30], [90, 45, 0], [-90, 10, 5], [359.99, 180, 270.5], [45, 405, -30]];
  const places = [];
  const at = (px, py, x, z, y = 0) => ({ px, py, x, z, y, ground: 'snap', r: [0, 0, 0, 1], s: 1 });
  for (const [p, d] of [[at(10, 20, 5, 7), [3.123456, 1, -4]], [at(10, 20, 819, 0.5), [0.3, 0, 0]], [at(-3, 4, 0.01, 0.02), [-1, 5000, -1]], [at(8191, -8191, 800, 1), [99999, 0, -99999]], [at(0, 0, 819.19995, 819.19996), [0.00001, 0, 0.00002]]]) {
    const q = structuredClone(p);
    pe.movePlace(q, d);
    const r = structuredClone(p);
    pe.rotatePlace(r, [0, 1, 0], 37.5);
    pe.rotatePlace(r, [1, 0.5, 0], -12);
    const s = structuredClone(p);
    pe.scalePlace(s, 1.2345678);
    places.push({ p, d, moved: q, turned: r, sized: s, metres: pe.mapMetresOf(p) });
  }
  const place = { px: 1, py: 2, x: 3, z: 4, y: 5, r: pe.quatOfEuler([10, 50, 0]), s: 2 };
  const part = { key: 'a', t: [1, 2, 3], r: [0, 0, 0, 1], s: [1, 1, 1] };
  const parts = [];
  for (const d of [[1, 0, 0], [0.5, -0.25, 2]]) {
    const q = structuredClone(part);
    pe.movePart(place, q, d);
    pe.rotatePart(place, q, [0, 0, 1], 30);
    pe.scalePart(q, [2, -0.5, 0.0001]);
    parts.push({ d, part: q, worldQuat: pe.partWorldQuat(place, q), worldOffset: pe.partWorldOffset(place, q), toPlace: pe.worldToPlace(place, d) });
  }
  const doc = { parts: [{ key: 'tower' }, { key: 'tower-2' }, { key: 'part' }] };
  const keys = ['Tower', 'Café Noir', '  --Hello__World!! ', '', 'part', 'ÀÉÎÕÜ ñ', 'x'.repeat(40), '9lives', '_under'].map((w) => ({ w, k: pe.uniqueKey(doc, w) }));
  const names = ['  a\tb\n c  ', 'x'.repeat(70), 'a\u0007b c‮d', `${'y'.repeat(63)}\u{1F600}`, '  spaced ﻿'].map((n) => ({ n, out: pe.lawName(n) }));
  const newPart = pe.newPart({ parts: [{ key: 'crate' }] }, { mesh: 'abc', submeshes: 2, name: 'Crate', materials: [{ alpha: 'blend' }], t: [1.23456789, 0, -2], r: [0, 0.3, 0, 0.9], s: [1, 2, 3] });
  const newDoc = pe.newPoiDoc({ id: 'poi-x', px: 5, py: 6, x: 900, z: -10, y: 2.00004, name: ' My  POI ' });
  // the working set: a script of steps
  let n = 0;
  const ed = pe.createPoiEdit({ rand: (b) => b.map(() => (n = (n * 37 + 11) & 255)) });
  const log = [];
  const snap = (op, r) => log.push({ op, r: r ?? null, ids: ed.ids(), sel: ed.selection(), undo: ed.canUndo(), redo: ed.canRedo(), undoLabel: ed.undoLabel(), redoLabel: ed.redoLabel(), dirty: ed.ids().map((id) => ed.dirty(id)), docs: ed.ids().map((id) => ed.docOf(id)), entries: ed.ids().map((id) => { const e = ed.entryOf(id); return { saved: e.saved !== null, base: e.base, rev: e.rev, state: e.state }; }), dragging: ed.dragging() });
  ed.open('poi-live', { doc: newDoc, base: 7, rev: 7 });
  snap('open');
  const id = ed.create({ px: 1, py: 1, x: 10, z: 10, name: 'New' }, (d) => d.parts.push(pe.newPart(d, { mesh: 'm', submeshes: 1 })));
  snap('create', id);
  snap('edit', ed.edit(id, 'move', (d) => pe.movePlace(d.place, [5, 1, 5]), { id, part: 'part', light: null }));
  snap('editNothing', ed.edit(id, 'nothing', () => {}));
  ed.begin('poi-live', 'drag');
  ed.preview((d) => pe.movePlace(d.place, [1, 0, 0]));
  ed.preview((d) => pe.movePlace(d.place, [2, 0, 0]));
  snap('dragging');
  snap('commit', ed.commit());
  snap('undo', ed.undo());
  snap('undo2', ed.undo());
  snap('redo', ed.redo());
  ed.markSaved(id, { rev: 3, state: 'draft' });
  snap('saved');
  snap('remove', ed.remove(id));
  snap('undoRemove', ed.undo());
  snap('undoCreate', ed.undo());
  snap('undoCreate2', ed.undo());
  snap('redoCreate', ed.redo());
  ed.select({ id: 'poi-live', part: 'gone', light: 3 });
  snap('selectGone');
  ed.close('poi-live');
  snap('close');
  return {
    tidyQuats: quats.map((q) => pe.tidyQuat(q)),
    eulerOf: quats.map((q) => pe.eulerOfQuat(pe.tidyQuat(q))),
    quatOf: eulers.map((e) => pe.quatOfEuler(e)),
    roundTrip: eulers.map((e) => pe.eulerOfQuat(pe.quatOfEuler(e))),
    places, parts, keys, names, newPart, newDoc, newLight: pe.newLight([0.123456789, 2, -1]), log,
  };
}

function gizmos() {
  const rng = (() => { let s = 7; return () => ((s = (s * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff); })();
  const views = [[0, -0.3, 1], [0.6, -0.6, 0.5], [0, -1, 0.001], [1, 0, 0], [0.0001, 0.02, -1]].map((v) => { const l = Math.hypot(...v); return v.map((c) => c / l); });
  const axes = [[[1, 0, 0], [0, 1, 0], [0, 0, 1]], [[0.8, 0.6, 0], [-0.6, 0.8, 0], [0, 0, 1]]];
  const c = [2, 1, 3];
  const out = { sizes: [], shapes: [], picks: [], drags: [] };
  out.sizes = views.map((v) => gz.gizmoSize([0, 2, -5], v, c, 1.0471975511965976, 720));
  for (const mode of ['move', 'turn', 'size'])
    for (const v of views)
      for (const ax of axes) {
        const L = gz.gizmoSize([0, 2, -5], v, c, 1.0471975511965976, 720);
        const shape = gz.gizmoShape(mode, c, ax, L, v);
        out.shapes.push({ mode, v, ax, L, shape: shape.map((s) => ({ handle: s.handle, kind: s.kind, hidden: !!s.hidden, segs: s.segs.flat(2) })) });
        const g = { mode, c, axes: ax, L, viewDir: v, pxWorld: gz.gizmoSize([0, 2, -5], v, c, 1.0471975511965976, 720, 1) };
        for (let k = 0; k < 12; k++) {
          const target = [c[0] + (rng() - 0.5) * L * 2.4, c[1] + (rng() - 0.5) * L * 2.4, c[2] + (rng() - 0.5) * L * 2.4];
          const o = target.map((t, i) => t - v[i] * 6);
          const h = gz.pickHandle(g, o, v);
          out.picks.push({ mode, v, ax, o, d: v, handle: h });
          for (const handle of gz.GIZMO_HANDLES[mode]) {
            if (k > 1) break;
            const s = gz.beginGizmoDrag(g, handle, o, v);
            const o2 = o.map((x, i) => x + [0.37, -0.21, 0.15][i] * L);
            out.drags.push({
              mode, v, ax, handle, o, o2, L,
              begun: !!s,
              free: s ? gz.dragResult(s, o2, v) : null,
              snapped: s ? gz.dragResult(s, o2, v, { move: 0.25, turn: 15, size: 0.1 }) : null,
            });
          }
        }
      }
  out.rayPlane = [gz.rayPlane([0, 0, 0], [0, 0, 1], [0, 0, 5], [0, 0, 1]), gz.rayPlane([0, 0, 0], [0, 0, 1], [0, 0, -5], [0, 0, 1]), gz.rayPlane([0, 0, 0], [1, 0, 0], [0, 0, 5], [0, 0, 1])];
  out.raySegment = [gz.raySegment([0, 0, 0], [0, 0, 1], [1, -1, 5], [1, 1, 5]), gz.raySegment([0, 0, 0], [0, 0, 1], [1, 0, -5], [1, 0, -3]), gz.raySegment([0, 0, 0], [0, 0, 1], [1, 0, 2], [1, 0, 8])];
  return out;
}

function thumbs() {
  const pic = { width: 4, height: 4, data: Uint8Array.from({ length: 64 }, (_, i) => (i * 53 + 17) & 255) };
  const cubeM = MESHES.cube;
  const pieces = [
    { mesh: cubeM, t: [0, 0, 0], r: [0, 0, 0, 1], s: [1, 1, 1], materials: [{ color: [0.8, 0.4, 0.2, 1] }] },
    { mesh: cubeM, t: [1.4, 0.2, 0], r: pe.quatOfEuler([10, 35, 5]), s: [0.6, 1.2, 0.6], materials: [{ color: [1, 1, 1, 1], picture: pic, wrap: ['repeat', 'mirror'], uv: { offset: [0.1, 0.2], scale: [2, 1.5], rotation: 0.3 } }] },
    { mesh: MESHES.split, t: [-1, -0.6, 0.5], r: [0, 0, 0, 1], s: [0.3, 0.3, -0.3], materials: [{ color: [0.2, 0.9, 0.3, 0.5], alpha: 'blend', twoSided: true }, { color: [1, 1, 1, 1], picture: pic, alpha: 'cutout', cutoff: 0.4, wrap: ['clamp', 'clamp'] }] },
  ];
  const out = [];
  for (const size of [16, 48]) {
    const img = th.renderThumb(pieces, { size });
    out.push({ size, data: fnv(img.data), alphaSum: img.data.reduce((a, b, i) => (i % 4 === 3 ? a + b : a), 0), png: fnv(th.encodePng(img)), pngBytes: th.encodePng(img).length });
  }
  const empty = th.renderThumb([], { size: 8 });
  const eye = th.thumbEye();
  const tiny = th.encodePng({ width: 3, height: 2, data: Uint8Array.from({ length: 24 }, (_, i) => i * 10) });
  return { renders: out, empty: fnv(empty.data), eye, key: th.THUMB_KEY, fill: th.THUMB_FILL, tinyPng: [...tiny], tiles: plainMesh(MESHES.split).submeshes };
}

export default async function () {
  return {
    meshes: Object.fromEntries(Object.entries(MESHES).map(([k, m]) => [k, plainMesh(m)])),
    sessions: sessions(),
    tools: tools(),
    hulls: hulls(),
    uvEdit: uvEditScript(),
    worker: worker(),
    edits: edits(),
    gizmos: gizmos(),
    thumbs: thumbs(),
  };
}
