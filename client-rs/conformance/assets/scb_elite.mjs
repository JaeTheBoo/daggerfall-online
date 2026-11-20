// The Elite Breach's display side on this screen against the JS: src/scenes/eliteGates/egSpan.js (the span pieces'
// models and colliders, the plank's look, a Drift's hang), egOcclude.js, egPieceBatch.js, egWreckLook.js, egOrrery.js,
// egSwap.js and egFight.js (colours, words, stamps, the palette's look, a body's act, a lord's look). Reads no game
// data: every model is made in code. Read by crates/dfo-hosts/tests/scb_elite.rs.
import { fnv } from './_util.mjs';

const S = await import('../../../src/scenes/eliteGates/egSpan.js');
const O = await import('../../../src/scenes/eliteGates/egOcclude.js');
const B = await import('../../../src/scenes/eliteGates/egPieceBatch.js');
const W = await import('../../../src/scenes/eliteGates/egWreckLook.js');
const R = await import('../../../src/scenes/eliteGates/egOrrery.js');
const F = await import('../../../src/scenes/eliteGates/egFight.js');
const P = await import('../../../src/world/eliteGates/egCircleParts.js');
const L = await import('../../../src/net/eliteGates/egLords.js');
const BA = await import('../../../src/world/eliteGates/egBandArt.js');
const TG = await import('../../../src/render/gate/gateTelegraph.js');

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const f32 = (a) => fnv(new Float32Array(a));
const u32 = (a) => fnv(new Uint32Array(a));
const model = (m) => ({
  p: f32(m.positions),
  n: f32(m.normals),
  uv: f32(m.uvs),
  i: u32(m.indices),
  subs: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

function span() {
  const sizes = [[3, 2.4], [1.5, 6], [4.2, 4.2]];
  const out = {};
  out.slab = sizes.map(([w, d]) => ({ w, d, m: model(S.egSlabModel(w, d)), t: f32(S.egSlabTris(w, d).positions) }));
  out.drop = sizes.map(([w, d]) => ({ w, d, m: model(S.egDropModel(w, d)), t: f32(S.egDropTris(w, d).positions), m2: model(S.egDropModel(w, d, 4)), t2: f32(S.egDropTris(w, d, 4).positions) }));
  out.pend = model(S.egPendModel());
  out.crust = sizes.map(([w, d]) => model(S.egSlagCrustModel(w, d)));
  out.molten = sizes.map(([w, d]) => model(S.egSlagMoltenModel(w, d)));
  out.lid = sizes.map(([w, d]) => model(S.tubeLidModel(w, d, 3.5)));
  out.seal = [
    [[10, 0, 4], 1, 0, null],
    [[-3, 2, 7.5], -1, 2, null],
    [[1, -1, 2], 1, -1, [0.6, 0.8]],
    [[4, 0.5, -2], -1, 0.5, [-0.8, 0.6]],
  ].map(([door, side, y, along]) => {
    const s = S.sealParts(door, side, y, along);
    return { door, side, y, along, m: model(s.model), t: f32(s.tris) };
  });
  out.bridge = [[6, 1.6, 0], [9.5, 2, 1.2], [4, 1, -0.8]].map(([len, w, dy]) => ({ len, w, dy, m: model(S.egBridgeModel(len, w, dy)), t: f32(S.egBridgeTris(len, w, dy).positions) }));
  const q = { from: 1000, until: 9000 };
  out.look = [0, 999, 1000, 1100, 1250, 1300, 5000, 7999, 8000, 8200, 8300, 8600, 8999, 9000, 12000].flatMap((ms) =>
    [false, true].map((still) => ({ ms, still, ...S.egBridgeLook(q, ms, still) })),
  );
  const spec = {
    discs: [{ x: 0, z: 0, r: 6, y: 16 }, { x: 30, z: 5, r: 4 }, { x: -2, z: 1, r: 2, y: 3 }],
    bands: [{ x: 10, halfW: 2, z0: -5, z1: 5, y: 14 }],
    lanes: [{ ax: -20, az: -3, bx: -12, bz: 3, hw: 1.5, y: 18 }],
    ramps: [{ ax: 40, az: 0, bx: 48, bz: 0, hw: 1.2, y0: 12, y1: 20 }],
    heroes: [{ floors: [{ poly: [[60, -2], [64, -2], [64, 2], [60, 2]], y: 13 }], box: [70, 10, -3, 76, 16, 3] }],
    caves: [{ x: 90, halfW: 3, z0: -10, z1: 10, y: 0, height: 5, open: false }],
  };
  const drifts = [
    { x: 0, y: 0, z: 0, amp: 2 }, { x: 10, y: 0, z: 0 }, { x: -16, y: 2, z: 0, amp: 1 }, { x: 44, y: 0, z: 0 },
    { x: 62, y: 0, z: 0 }, { x: 73, y: 0, z: 0 }, { x: 90, y: 0, z: 0 }, { x: 200, y: 0, z: 0 }, { x: 30, y: 0, z: 5 },
  ];
  out.reach = drifts.flatMap((s) => [0, 1, 2, 3].map((band) => ({ s, band, ...S.egHangReach(spec, s, band) })));
  out.spec = spec;
  out.hang = [0, 1, 2, 3].flatMap((band) => [[18, 6], [9.4, 2.1], [2.4, 0.3]].map(([len, over]) => ({ band, len, over, arch: BA.egBandArchive(band), m: model(S.egHangModel(band, len, over)) })));
  return out;
}

function occlude() {
  const r = rng(7);
  const T = new Float32Array(9 * 40);
  for (let i = 0; i < T.length; i++) T[i] = (r() - 0.5) * 20;
  const tri = [], box = [];
  for (let k = 0; k < 200; k++) {
    const o = [(r() - 0.5) * 24, (r() - 0.5) * 24, (r() - 0.5) * 24];
    const d0 = [r() - 0.5, r() - 0.5, r() - 0.5], l = Math.hypot(...d0), d = d0.map((x) => x / l), len = r() * 30;
    const t = k % 40;
    tri.push({ o, d, len, t, hit: O.egSegTri(o, d, len, T, t) });
    const b = [r() * 10 - 5, r() * 10 - 5, r() * 10 - 5];
    const bb = [...b, b[0] + r() * 6, b[1] + r() * 6, b[2] + r() * 6];
    box.push({ o, d, len, b: bb, hit: O.egSegBox(o, d, len, bb) });
  }
  // the axis case: a ray along x through and beside a box
  for (const o of [[-10, 1, 1], [-10, 5, 1]]) box.push({ o, d: [1, 0, 0], len: 30, b: [0, 0, 0, 2, 2, 2], hit: O.egSegBox(o, [1, 0, 0], 30, [0, 0, 0, 2, 2, 2]) });
  // a model of slabs: each an occluder of its own runs
  const slabs = [[0, 0, 5], [0, 0, 9], [3, 0, 14], [-4, 1, 7]];
  const parts = slabs.map(([x, y, z], i) => ({ m: S.egSlabModel(2 + i, 2), at: [x, y, z] }));
  const positions = [], normals = [], uvs = [], indices = [], subMeshes = [], occluders = [];
  let v = 0;
  for (const [i, p] of parts.entries()) {
    const m = p.m, start = indices.length;
    for (let k = 0; k < m.positions.length; k += 3) positions.push(m.positions[k] + p.at[0], m.positions[k + 1] + p.at[1], m.positions[k + 2] + p.at[2]);
    normals.push(...m.normals);
    uvs.push(...m.uvs);
    for (const ix of m.indices) indices.push(ix + v);
    v += m.positions.length / 3;
    subMeshes.push({ textureArchive: 9, textureRecord: i, startIndex: start, primitiveCount: m.indices.length / 3 });
    const half = Math.floor(m.indices.length / 6) * 3;
    const b = [p.at[0] - 3, p.at[1] - 1, p.at[2] - 2, p.at[0] + 3, p.at[1] + 0.1, p.at[2] + 2];
    occluders.push({ b, r: [[i, start, half / 3], [i, start + half, (m.indices.length - half) / 3]] });
  }
  const M = { positions: new Float32Array(positions), normals: new Float32Array(normals), uvs: new Float32Array(uvs), indices: new Uint32Array(indices), subMeshes, occluders };
  const views = [];
  const renderer = {
    meshView: (mesh, subs) => ({ subMeshes: subs }),
    setDissolve: (k) => views.push(['dissolve', k]),
    drawMesh: (v) => views.push(['draw', v.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount])]),
    recordShadowMesh: () => views.push(['shadow']),
  };
  const occ = O.createEgOccluders({ renderer });
  const n = occ.set({}, M);
  occ.stand({ object: { matrix: null } });
  const frames = [];
  const script = [
    [[0, -0.2, -6], [[0, -0.2, 20]], 0.05], [[0, -0.2, -6], [[0, -0.2, 20]], 0.05], [[0, -0.2, -6], [[0, -0.2, 20]], 0.1],
    [[0, -0.2, -6], [[0, -0.2, 20], [3, -0.3, 16]], 0.1], [null, null, 0.05], [[20, 3, 0], [[20, 0, 30]], 0.08], [null, null, 0.3],
  ];
  for (const [eye, points, dt] of script) {
    views.length = 0;
    const d = occ.frame({ eye, points, dt });
    occ.draw();
    frames.push({ eye, points, dt, n: d, shares: occ.shares(), views: views.slice() });
  }
  const ranges = [[[0], false], [[0, 1], true], [[1, 3], false], [[0, 1, 2, 3], true]].map(([ids, cut]) => ({
    ids, cut, out: O.egOccludeRanges(subMeshes, occluders, ids, cut).map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
  }));
  const ease = [[1, true, 0.05], [0.4, true, 0.1], [0.25, false, 0.05], [0.9, false, 0.2], [0.5, true, -1]].map(([k, h, dt]) => ({ k, h, dt, out: O.egOccludeEase(k, h, dt) }));
  return { tri, box, model: { positions, normals, uvs, indices, subMeshes: subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]), occluders }, n, frames, ranges, ease };
}

function batch() {
  const A = S.egSlabModel(2, 3), Bm = S.egPendModel(), C = S.egSlagCrustModel(1.5, 1.5);
  const meshes = [];
  const renderer = { createMesh: (m) => (meshes.push(model(m)), { id: meshes.length }), updateMeshVertices: () => {} };
  const pb = B.createEgPieceBatch({ renderer });
  const mk = () => ({ object: { matrix: new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]) }, hidden: false });
  const slots = { a: [mk(), mk(), mk(), mk()], t: [mk(), mk()] };
  pb.add('a', A, slots.a[0]); pb.add('a', A, slots.a[1]); pb.add('a', Bm, slots.a[2]); pb.add('a', A, slots.a[3]);
  pb.add('t', C, slots.t[0], { turns: true }); pb.add('t', Bm, slots.t[1]);
  pb.build([]);
  // planes: x in [-20, 20], y in [-20, 20], z in [-20, 20]
  const planes = new Float32Array([1, 0, 0, 20, -1, 0, 0, 20, 0, 1, 0, 20, 0, -1, 0, 20, 0, 0, 1, 20, 0, 0, -1, 20]);
  const moves = [
    () => { slots.a[0].object.matrix.set([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 3, 1, -2, 1]); slots.a[1].hidden = true; },
    () => { slots.a[2].object.matrix.set([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 40, 0, 0, 1]); const c = Math.cos(0.7), s = Math.sin(0.7); slots.t[0].object.matrix.set([c, 0, -s, 0, 0, 1, 0, 0, s, 0, c, 0, 2, 3, 4, 1]); },
    () => { slots.a[3].object.matrix.fill(0); slots.t[1].object.matrix.set([1, 0, 0, 0, 0, 0.5, 0.2, 0, 0, -0.2, 1, 0, -5, 0, 1, 1]); },
    () => {},
    () => { slots.a[1].hidden = false; slots.t[0].hidden = true; },
  ];
  const frames = [];
  for (const [i, mv] of moves.entries()) {
    mv();
    const drawn = pb.cull(i === 3 ? null : planes);
    const k = pb.kinds();
    frames.push({
      drawn,
      stats: pb.stats(),
      slots: { a: slots.a.map((s) => [...s.object.matrix, s.hidden]), t: slots.t.map((s) => [...s.object.matrix, s.hidden]) },
      verts: k.flatMap(({ key, copies }) => Array.from({ length: copies }, (_, c) => [0, 5, 11].map((p) => pb.copyVertex(key, c, p)))),
    });
  }
  return { planes: [...planes], frames, kinds: pb.kinds(), built: meshes };
}

function wreck() {
  const wings = [
    { model: S.egSlabModel(3, 2), at: [10, 4, -30], court: [12, 5, -40], spin: 0.3, tilt: 0.2 },
    { model: S.egPendModel(), at: [-20, 8, 15], spin: 0, tilt: -0.4 },
    { model: S.egSlagCrustModel(2, 5), at: [0, -6, 50], court: [1, 1, 1], spin: -0.12, tilt: 0 },
  ];
  const b = W.egWreckBatch(wings);
  const out = { at0: model(b.model), turns: b.turns, lays: [] };
  for (const [t, court] of [[1.5, false], [10.25, true], [123.75, false]]) {
    W.egWreckLay(b, t, court);
    out.lays.push({ t, court, p: f32(b.model.positions), n: f32(b.model.normals) });
  }
  return out;
}

function orrery() {
  const spots = [{ x: 3, y: 120, z: 4 }, { x: -2, z: 9 }, { x: 7, y: -40, z: -3 }, { x: 0, y: 0, z: 0 }, { x: 1, y: 300, z: 2 }, { x: -5, z: -5 }];
  const spec = { x0: 120 };
  return spots.map((q, j) => {
    const d = R.egStoneShift(spec, q, j);
    return { q: [q.x, Number.isFinite(q.y) ? q.y : null, q.z], j, d, f: R.egStoneHandleBox(d, j, 1), b: R.egStoneHandleBox(d, j, -1), solids: f32(R.egStoneSolidTris(d, j)) };
  });
}

function fight() {
  const out = {};
  out.told = [
    [{ s: [['a'], ['d', 3, 4, 5]] }, [1, 2]], [{ s: [['h'], ['x', 1, 2]] }, [7, 8]], [{ s: [['c', NaN, 2, 0, 5, 90], ['r', 1, 2, 3, 4]] }, null],
    [{ s: [] }, null], [{ s: [['l', -1, -2, 3, 4, 2]] }, null],
  ].map(([bl, feet]) => ({ s: bl.s, feet, out: F.egToldAt(bl, feet) }));
  const co = [['s1', 'Mira', 3], ['s2', 'Odo', 1], ['s3', '', 2]];
  out.given = [[[3]], [[1]], [[2]], [[5]], [[1, 3]], [[9, 2]]].map(([ns]) => ({ ns, out: F.egGivenWords(ns, co) }));
  out.co = co.map((c) => [c[1], c[2]]);
  out.say = Object.keys(F.EG_SAY).flatMap((k) => [['', ''], ['Mira', 'ward'], ['', L.EG_DUEL_OPEN]].map(([n, t]) => ({ k, n, t, out: F.EG_SAY[k](n, t) })));
  const spec = { discs: [{ role: 'pillar', x: 0, z: 0, r: 2, y: 6 }, { role: 'plate', x: 10, z: 0, r: 5, y: 9 }, { role: 'pillar', x: 20, z: 0, r: 1 }], ramps: [{ ax: 30, az: 0, bx: 40, bz: 0, hw: 1, y0: 0, y1: 5 }] };
  out.plate = { spec, cases: [[0, 1], [10, 0], [20, 0.5], [33, 0.5], [35, 2], [41, 0], [50, 50]].map((p) => ({ p, y: F.egPlateY(spec, { plate: p }) })) };
  const slotOf = () => ({ kind: 0, origin: [0, 0], yaw: 0, r: 0, halfArc: 0, body: 0, end: [0, 0], halfW: 0, r0: 0, r1: 0, points: [], n: 0 });
  out.stamps = [['d', 1, 2, 3], ['l', 1, 2, 5, 6, 3], ['c', 0, 0, 1.2, 8, 90], ['c', 1, 1, 0.3, 4, 240], ['r', 2, 3, 4, 6], ['a'], ['h'], ['q', 1]].map((s) => {
    const sh = slotOf();
    const ok = F.fillStamp(sh, s);
    return { s, ok, kind: sh.kind, origin: sh.origin, yaw: sh.yaw, r: sh.r, halfArc: sh.halfArc, body: sh.body, end: sh.end, halfW: sh.halfW, r0: sh.r0, r1: sh.r1 };
  });
  const DAGON = TG.TELEGRAPH_EDGE_DAGON, SAFE = TG.TELEGRAPH_EDGE_SAFE, GOLD = [1.0, 0.82, 0.38], WHITE = [0.95, 0.95, 1.0];
  const pal = { key: 'test', danger: [0.9, 0.1, 0.6], safety: [0.1, 0.8, 0.9], hazard: [1, 1, 0], keyline: 2, hatch: true };
  const shapes = () => [
    { edge: DAGON, color: GOLD, pool: 0, mine: false, cut: false }, { edge: DAGON, color: WHITE, pool: 0, mine: true, cut: true },
    { edge: DAGON, color: GOLD, pool: 1, mine: false, cut: false }, { edge: SAFE, color: GOLD, pool: 0, mine: false, cut: false },
    { edge: SAFE, color: [0.1, 0.2, 0.3], pool: 2, mine: false, cut: false }, { edge: [0, 0, 0], color: WHITE, pool: 1, mine: false, cut: false },
  ];
  out.lookShapes = { pal, cases: [['trial', 0.7], ['rest', 1]].map(([stage, fill]) => ({ stage, fill, input: shapes(), out: F.egLookShapes(shapes(), { palette: pal, fill }, stage).map((s) => ({ edge: s.edge, color: s.color, pool: s.pool, look: s.look ?? 0, fillK: s.fillK ?? 1, fogFloor: s.fogFloor })) })) };
  const bodies = [
    [{ role: 1, born: 900 }, 1200, 7, null, 0], [{ role: 1, born: 0 }, 5000, 7, { at: 5400, wu: 800 }, 0], [{ role: 1 }, 5000, 7, { at: 5300, wu: 800 }, 0],
    [{ role: 0 }, 5000, 29, { at: 4800, wu: 600 }, 6], [{ role: 1, hurtAt: 4900 }, 5100, 7, null, 0], [{ role: 1, goneAt: 4000, w: 2 }, 4700, 7, null, 0],
    [{ role: 1, goneAt: 4000 }, 5300, 7, null, 0], [{ role: 0 }, 12345, 31, null, 0], [{ role: 0 }, 12345, 29, null, 4], [{ role: 1 }, 777, 3, null, 0],
  ];
  out.acts = bodies.map(([b, now, mobile, blow, hover]) => {
    const a = F.egBodyAct(b, now, mobile, blow, hover);
    return { b, now, mobile, blow, hover, act: a.act, frame: a.frame, loop: a.loop, sink: a.sink, fps: a.anims?.[0]?.fps ?? null };
  });
  out.presence = ['kynreeve', 'markynaz', 'ilthys', 'morvayn', 'twins', 'hound', 'nobody'].map((k) => ({ k, out: F.egPresenceOf(k) }));
  out.looks = [
    { role: 0, k: 0, pt: 0, fl: 0 }, { role: 0, k: 3, pt: 0, fl: 8 }, { role: 0, k: 5, pt: 1, fl: 8 | 16384 }, { role: 0, k: 7, pt: 0, fl: 64, sz: 1.4 },
    { role: 0, k: 99, pt: 0, fl: 8 }, { role: 1, k: 2, fl: 0 }, { role: 1, k: 4, fl: 8 }, { role: 2, k: 1, fl: 0 },
  ].flatMap((b) => [0, 2].map((band) => ({ b, band, out: F.egLookOf(b, band) })));
  out.phase = ['spellmaster', 'garoth', 'hound', 'kynreeve', 'ilthys'].flatMap((k) => [1, 2, 3].flatMap((ph) => [1, 4].map((c) => ({ k, ph, c, out: F.egPhaseCard(k, ph, c) }))));
  out.dark = [[5000, 4000, 3000], [5000, 4900, 3000], [5000, 3100, 3000], [5000, 6000, 3000], [5000, 2000, -Infinity]].map(([u, t, fr]) => ({ u, t, from: Number.isFinite(fr) ? fr : null, out: F.egDarkAt(u, t, fr) }));
  out.rails = [[0, 0], [3.5, -7]].map(([x, z]) => ({ x, z, out: F.egRailsAt(x, z) }));
  out.wind = [0, 64, 8, 72].map((fl) => ({ fl, out: F.egWindGraceMs(fl) }));
  out.colors = { obj: F.EG_OBJ_COLORS };
  return out;
}

export default async function () {
  return {
    span: span(),
    occlude: occlude(),
    batch: batch(),
    wreck: wreck(),
    orrery: orrery(),
    key: [[1, 2, 0], [4294967295, 7, 1], [-1, 3, undefined]].map(([s, c, g]) => ({ s: s >>> 0, c, g: g || 0, out: P.egCircleKey(s, c, g) })),
  fight: fight(),
  };
}
