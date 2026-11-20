// The land hosts' display side against the JS: src/scenes/gatherHost.js (aim, lines, labels), grahtHost.js and
// landPropsHost.js (fog reach, the packed meshes, mesh index, tints), ghostfenceBuild.js (the ground along a cut, the
// foot matrix, the cleared props), floraSeat.js (ring lifts), auroraHost.js (the door, the light), poiHost.js (rays,
// same build and stand), yardNature.js, capitalPrebuild.js, townScratch.js, townMeetsHost.js, roadsidePairs.js and
// blockAhead.js. Reads no game data: grounds and props are made in code. Read by crates/dfo-hosts/tests/scb_land.rs.
import { fnv } from './_util.mjs';

const G = await import('../../../src/scenes/gatherHost.js');
const P = await import('../../../src/net/professionLaw.js');
const GH = await import('../../../src/scenes/grahtHost.js');
const LH = await import('../../../src/scenes/landPropsHost.js');
const LM = await import('../../../src/world/lands/landPropMesh.js');
const GF = await import('../../../src/scenes/ghostfenceBuild.js');
const FS = await import('../../../src/scenes/floraSeat.js');
const AU = await import('../../../src/scenes/auroraHost.js');
const PO = await import('../../../src/scenes/poiHost.js');
const YN = await import('../../../src/scenes/yardNature.js');
const CP = await import('../../../src/scenes/capitalPrebuild.js');
const TS = await import('../../../src/scenes/townScratch.js');
const TM = await import('../../../src/scenes/townMeetsHost.js');
const RP = await import('../../../src/scenes/roadsidePairs.js');
const BA = await import('../../../src/scenes/blockAhead.js');
const LP = await import('../../../src/world/lands/landProps.js');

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

// A pixel's heightmap (129 x 129, normalised), rolling hills and a little noise.
function ground(seed) {
  const r = rng(seed), d = new Float32Array(129 * 129);
  for (let x = 0; x < 129; x++) for (let z = 0; z < 129; z++) d[x * 129 + z] = 0.05 + 0.02 * Math.sin(x / 9) * Math.cos(z / 13) + 0.004 * r();
  return d;
}

function gather() {
  const wrap = [-720, -540, -181, -180, -179.5, 0, 179.9, 180, 180.1, 359, 361, 1e3].map((d) => [d, G.wrapDeg(d)]);
  const r = rng(7);
  const aims = [];
  for (let i = 0; i < 30; i++) {
    const eye = [r() * 100, r() * 10, r() * 100], at = [r() * 100, r() * 10, r() * 100], view = { yaw: r() * 720 - 360, pitch: r() * 120 - 60 };
    aims.push({ eye, at, view, out: G.aimAt(eye, at, view) });
  }
  const profs = ['herbalism', 'mining', 'woodcutting', 'hunting', 'fishing', 'foraging'];
  const labels = profs.map((p) => ({ p, name: P.professionName(p), label: G.groupLabel(p, 7) }));
  const pointers = [['basket', false], ['basket', true], ['mine', false], ['trace', true], ['fish', true], ['ring', false]].map(([kind, gentle]) => ({ kind, gentle, out: G.actPointer({ kind, gentle }) }));
  const needs = [
    { plan: null },
    { plan: { ready: true, rest: 'x', verb: 'Mine Silver', profession: 'mining' } },
    { plan: { ready: false, rest: 'being counted', verb: 'Mine Silver', profession: 'mining' } },
    { plan: { ready: false, rest: 'needs Mining 25', verb: 'Mine Silver', profession: 'mining', needsRank: 25 } },
    { plan: { ready: false, rest: 'worked today', verb: 'Pick Red Rose', profession: 'herbalism' } },
  ].map((c) => ({ ...c, name: c.plan ? P.professionName(c.plan.profession) : '', out: G.needLine(c.plan, () => 3) }));
  const where = [[null, false], ['P', false], ['', false], ['K', true]].map(([key, carrying]) => ({ key, carrying, out: G.storesWhereLine(key, carrying) }));
  return { wrap, aims, labels, pointers, needs, where, lines: [G.ACT_STOPPED_LINE, G.KEPT_LINE, G.KEPT_SIGNED_OUT_LINE, G.LAPSED_LINE], reach: G.NODE_REACH };
}

function instanced() {
  const fog = [
    [{ _fogMode: 1, _fogRange: [0, 900] }], [{ _fogMode: 1, _fogRange: [0, 0] }], [{ _fogMode: 2, _fogDensity: 0.004 }],
    [{ _fogMode: 3, _fogDensity: 0.002 }], [{ _fogMode: 2, _fogDensity: 0 }], [{}],
  ].map(([r]) => ({ mode: r._fogMode ?? 0, density: r._fogDensity ?? 0, end: r._fogRange?.[1] ?? 0, out: GH.fogReach(r) }));
  const made = [[0, 0, 0], [2, 1, 1], [5, 2, 2]].map(([k, v, l]) => LM.landPropMesh(LM.LAND_KINDS[k], v, l));
  const packed = GH.packGrahtMeshes(made);
  const vf = new Float32Array(packed.bin.buffer, 0, packed.index.vertexBytes / 4);
  const idx = new Uint8Array(packed.bin.buffer, packed.index.vertexBytes);
  const index = [];
  for (let k = 0; k < LM.LAND_KINDS.length; k++) for (let v = 0; v < LM.LAND_VARIANTS[LM.LAND_KINDS[k]]; v++) for (let l = 0; l < 3; l++) index.push([k, v, l, LH.landMeshIndex(k, v, l)]);
  const arts = Object.keys(GHART());
  const tints = [['#c9b89a', [0.5, 0.4, 0.3]], ['#000000', [0.01, 0.5, 1]], [null, [0.5, 0.5, 0.5]], ['#ff8000', [0.2, 0.3, 0.04]]].flatMap(([hex, mean]) =>
    arts.map((pic) => ({ hex, mean, grey: !!GHART()[pic].grey, out: LH.lookTint(hex, pic, mean) })));
  return { fog, pack: { vf: fnv(vf), idx: fnv(idx), meshes: packed.index.meshes, verts: vf.length / 8 }, index, tints };
}
let _art = null;
const GHART = () => _art;

function ghostfence() {
  const s = ground(3);
  const along = [];
  const r = rng(11);
  for (let i = 0; i < 25; i++) {
    const a = [r() * 819.2, r() * 819.2, r() * 819.2, r() * 819.2];
    along.push({ seg: a, out: GF.groundAlong(s, ...a) });
  }
  along.push({ seg: [10, 10, 10, 10], out: GF.groundAlong(s, 10, 10, 10, 10) });
  const foot = [...GF.footMatrix(1, 2, 3, 0.6, 0.8)];
  const raw = new Float32Array(LP.LAND_PROP_FLOATS * 12);
  for (let i = 0; i < 12; i++) { const o = i * LP.LAND_PROP_FLOATS; raw.set([i * 60, 5, 400 - i * 30, 0.5, 0.8 + i * 0.05, i % 6, 0, 0], o); }
  const clear = (x, z, reach) => Math.hypot(x - 300, z - 200) < 80 + reach;
  const cleared = [...GF.clearedLandProps(clear, raw)];
  return { along, foot, raw: [...raw], cleared, solidTop: GF.CURTAIN_SOLID_TOP, fenceClear: GF.FENCE_CLEAR };
}

function flora() {
  const s = ground(5), r = rng(9);
  const centers = [];
  for (let i = 0; i < 40; i++) { const c = [r() * 819.2, 0, r() * 819.2]; if (i % 3) FS.standsOnGround(c); centers.push(c); }
  const on = centers.map((c, i) => i % 3 !== 0);
  const cases = [[1, false], [2, false], [4, false], [4, true]].map(([stride, carve]) => {
    const cv = carve ? Float32Array.from({ length: ((128 / stride) + 1) ** 2 }, (_, i) => (i % 7) * 0.5) : null;
    const l = FS.ringLifts(s, centers, stride, cv);
    return { stride, carve: cv ? [...cv] : null, lift: l ? [...l] : null };
  });
  const drawn = [[[1, 2, 3], 0.5, false, 4], [[1, 2, 3], 0, true, 4], [[1, 2, 3], 0, false, 4]].map(([c, lift, felled, h]) =>
    ({ c, lift, felled, h, out: FS.drawnCentre({ lift: lift ? Float32Array.of(lift) : null, size: { h } }, c, 0, felled) }));
  return { centers: centers.map((c) => [c[0], c[1], c[2]]), on, cases, drawn, seed: 5 };
}

function aurora() {
  const doors = [null, 'off', 'OFF ', 'on', '', '0.4', '7', '-2', 'abc', ' 0.25 '].map((v) => ({ v, out: AU.auroraDoor(v) }));
  const moon = { dir: [0.1, 0.9, 0.2], scale: 0.4, color: [0.5, 0.5, 0.6], ambient: [0.01, 0.02, 0.03] };
  const lights = [[null, null], [moon, null], [null, [0.1, 0.2, 0.3]], [moon, [0.1, 0.2, 0.3]]].map(([m, l]) => ({ moon: m, light: l, out: AU.withAuroraLight(m, l) }));
  return { doors, lights };
}

function poi() {
  const r = rng(13);
  const boxes = [];
  for (let i = 0; i < 40; i++) {
    const o = [r() * 10 - 5, r() * 10 - 5, r() * 10 - 5], d = [r() - 0.5, r() - 0.5, r() - 0.5];
    if (i % 7 === 0) d[i % 3] = 0;
    const b = [-1, -1, -1, 1 + r(), 1 + r(), 1 + r()], max = r() * 12;
    boxes.push({ o, d, b, max, out: PO.rayBox(o, d, b, max) });
  }
  const pos = Float32Array.from({ length: 30 }, () => r() * 4 - 2);
  const idx = Uint32Array.from([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 2, 5, 1, 4, 7]);
  const tris = [];
  for (let i = 0; i < 30; i++) {
    const o = [r() * 10 - 5, r() * 10 - 5, r() * 10 - 5], d = [-o[0] + r() - 0.5, -o[1] + r() - 0.5, -o[2] + r() - 0.5];
    tris.push({ o, d, max: 20, out: PO.rayTriangles(o, d, pos, idx, 20) });
  }
  const a = { place: { x: 1, y: 2, z: 3 }, parts: [{ key: 'a', mesh: 'm1', materials: ['x'], collide: true, shadow: true, t: [0, 0, 0], r: [0, 0, 0, 1], s: [1, 1, 1] }], lights: [] };
  const b = { ...a, name: 'moved', place: { x: 5, y: 2, z: 3 } };
  const c = { ...a, parts: [{ ...a.parts[0], mesh: 'm2' }] };
  const d = { ...a, lights: undefined };
  const docs = [a, b, c, d];
  const same = [];
  for (let i = 0; i < docs.length; i++) for (let j = 0; j < docs.length; j++) same.push({ i, j, build: PO.sameBuild(docs[i], docs[j]), stand: PO.sameStand(docs[i], docs[j]) });
  return { boxes, pos: [...pos], idx: [...idx], tris, docs: docs.map((x) => JSON.parse(JSON.stringify(x))), same };
}

function town() {
  const nature = [
    { flat: [504, 3], scale: 1 }, { flat: [504, 3], model: 7 }, { flat: [212, 1] }, { flat: [510, 2], item: {} }, {},
  ].map((p) => ({ p, out: YN.isNaturePiece(p) }));
  const flats = [500, 501, 503, 504, 505, 506, 510, 511, 300, 600].flatMap((a) => [0, 1, 2].map((s) => ({ a, s, out: YN.yardNatureFlat([a, 9], s) })));
  const yaws = [{ rot: [90] }, { rot: ['x'] }, {}, { rot: [-45.5] }].map((p) => ({ rot: p.rot?.[0] ?? null, out: YN.yardTreeYaw(p) }));
  const set = YN.yardTreeSet([{ handle: 'h1', pos: [1, 2, 3], scale: 1.1, yaw: 0.5 }, { handle: 'h2', pos: [4, 5, 6], scale: 0.9, yaw: 1 }, { handle: 'h1', pos: [7, 8, 9], scale: 1, yaw: 2 }]);
  const wanted = [[100, 100, 100, 100, null], [90, 95, 100, 100, [1, 0]], [112, 100, 100, 100, null], [100, 87, 100, 100, [0, -1]], [80, 80, 100, 100, null]].map(([x, y, px, py, h]) => ({ x, y, px, py, h, out: CP.prebuildWanted(x, y, px, py, h) }));
  const keys = [[3, 7], [4095, 1023], [4096, 0], [-1, 2], [2.5, 1]].map(([r, f]) => ({ r, f, out: TS.recordFrameKey(r, f) }));
  const meets = [
    { exterior: { exteriorData: {} }, mapTableData: { locationType: 0 } },
    { exterior: { exteriorData: {} }, mapTableData: { locationType: 2 }, capital: true },
    { exterior: { exteriorData: {} }, mapTableData: { locationType: 7 } },
    { mapTableData: { locationType: 1 } },
    { exterior: { exteriorData: {} }, mapTableData: { locationType: 1 }, spawned: true },
  ].map((l) => ({ l, out: TM.meetsTown(l) }));
  const pairs = [{ trees: [{ x: 1, z: 1 }, { x: 2, z: 2 }] }, { trees: [{ x: 5, z: 5 }, { x: 2, z: 2 }] }, { trees: [{ x: 9, z: 9 }] }];
  const kept = RP.keptPairs(pairs, (x, z) => x + z < 12).map((p) => pairs.indexOf(p));
  // blockAhead's owedOf and townsAbout over a stub world
  const names = ['A.RMB', 'B.RMB', 'WALLA.RMB', 'A.RMB', 'C.RMB', '', 'B.RMB', 'D.RMB', 'E.RMB'];
  const locs = new Map();
  for (let y = 9; y <= 11; y++) for (let x = 19; x <= 21; x++) locs.set(`${x},${y}`, (x + y) % 2 ? { k: `${x},${y}` } : null);
  const ba = BA.createBlockAhead({
    groundLocationAt: (x, y) => locs.get(`${x},${y}`) ?? null, maps: {}, blocks: { checkName: (n) => n || null },
    meets: (l) => !!l, outlineAt: () => null, outlineKept: (x) => x === 21, client: () => null,
    owed: (name) => (name === 'B.RMB' || name === 'D.RMB' ? { vendor: 'v', file: `${name}.bin` } : null), bay: (x, y) => x < 21 || y < 11,
  });
  const owed = ba.owedOf({ exterior: { exteriorData: { blockNames: names, width: 3, height: 3 } }, regionIndex: 1, locationIndex: 2 });
  const about = ba.townsAbout(20, 10).map((t) => [t.x, t.y]);
  return { nature, flats, yaws, set: { handles: set.handles, trees: [...set.trees], centers: set.centers }, wanted, keys, meets, kept, names, owed, about };
}

export default async function scbLand() {
  _art = (await import('../../../src/render/landPropArt.js')).LAND_ART;
  return { grounds: { 3: [...ground(3)], 5: [...ground(5)] }, gather: gather(), instanced: instanced(), ghostfence: ghostfence(), flora: flora(), aurora: aurora(), poi: poi(), town: town() };
}
