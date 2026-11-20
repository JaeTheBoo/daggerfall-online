// Ship and prop display data against the JS: Come Sail Away's waves (src/systems/comeSailAway/comeSailAwayWaves.js)
// over stub worlds in and past the Bay, its frames' mip chains, and its boats' meshes and material slots read back
// from vendor/come-sail-away/Models (comeSailAwayModels.js); the harness's ropes (systems/wagon/wagonRopes.js); the
// hip lantern's swing (systems/lanternSwing.js); a ship's flag, sailcloth, deck fittings and gun deck
// (systems/naval/); the travel view's dungeon models (systems/travel/travelDungeonModels.js); the lockpick's picture
// (systems/lockpick/lockpickArt.js); and the studio's name reading (systems/studioArt/studioArt.js). Read by
// crates/dfo-scene/tests/props.rs. Meshes and pictures are hashed (_util.mjs fnv), never stored.
import './_worldpins.mjs';
import { readFileSync } from 'node:fs';
import { fnv } from './_util.mjs';

const root = new URL('../../../', import.meta.url);
const waves = await import('../../../src/systems/comeSailAway/comeSailAwayWaves.js');
const models = await import('../../../src/systems/comeSailAway/comeSailAwayModels.js');
const ropes = await import('../../../src/systems/wagon/wagonRopes.js');
const lantern = await import('../../../src/systems/lanternSwing.js');
const flag = await import('../../../src/systems/naval/shipFlag.js');
const sail = await import('../../../src/systems/naval/sailCloth.js');
const deck = await import('../../../src/systems/naval/deckFittings.js');
const guns = await import('../../../src/systems/naval/galleonGunDeck.js');
const travel = await import('../../../src/systems/travel/travelDungeonModels.js');
const lockpick = await import('../../../src/systems/lockpick/lockpickArt.js');
const studio = await import('../../../src/systems/studioArt/studioArt.js');

const f32 = (a) => fnv(Float32Array.from(a));
const u32 = (a) => fnv(Uint32Array.from(a));

// ---- the waves ------------------------------------------------------------------------------------------------------

/** The stub world (props.rs stub_world has the same): a height map value by pixel, and a ray that meets ground at a
 *  height by the 300 m cell it falls in, or nothing. */
export const hmv = (x, y) => (((x * 31 + y * 17) % 11) + 11) % 11;
export function raycast(o) {
  const c = ((((Math.floor(o[0] / 300) * 7 + Math.floor(o[2] / 300) * 3) % 5) + 5) % 5);
  return c === 4 ? null : { point: [o[0], c * 0.5 - 0.5, o[2]] };
}
const WAVE_CASES = [
  { mapPixel: { X: 520, Y: 250 }, worldCompensation: [0, 0, 0], waveDistance: 2, waterLevel: 0, wodTerrain: false },
  // past the Bay (TAMRIEL-WIDE): a pixel of the world's own grid east and south of the Bay's 1000 x 500
  { mapPixel: { X: 1830, Y: 1210 }, worldCompensation: [0, 0.5, 0], waveDistance: 3, waterLevel: 1.7, wodTerrain: false },
  { mapPixel: { X: 7, Y: 3 }, worldCompensation: [0, 3.25, 0], waveDistance: 1, waterLevel: -0.4, wodTerrain: true },
  { mapPixel: { X: 300, Y: 90 }, worldCompensation: [0, 0, 0], waveDistance: 0, waterLevel: 0, wodTerrain: false },
];
const waveMeshes = WAVE_CASES.map((c) => {
  const r = waves.buildWaveMesh({ ...c, heightMapValue: hmv, raycast: (o) => raycast(o) });
  return {
    case: c,
    position: r.position,
    neighbors: r.neighbors ?? null,
    mesh: r.mesh && {
      count: r.mesh.vertices.length / 3,
      vertices: fnv(r.mesh.vertices),
      uvs: fnv(r.mesh.uvs),
      indices: fnv(r.mesh.indices),
      normals: fnv(r.mesh.normals),
    },
  };
});

/** A made picture (props.rs made_picture): bytes by a little LCG, every eighth texel the key colour. */
export function madePicture(w, h, seed) {
  const data = new Uint8Array(w * h * 4);
  let s = seed >>> 0;
  for (let i = 0; i < data.length; i++) {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    data[i] = s >>> 24;
  }
  for (let t = 0; t < w * h; t += 8) data.set([255, 0, 255, 255], t * 4);
  return { width: w, height: h, data };
}
const levelsOf = (ls) => ls.map((l) => [l.width, l.height, fnv(l.data)]);
const PICS = [
  [8, 8, 1],
  [640, 8, 2],
  [5, 3, 3],
  [7, 1, 4],
  [64, 32, 5],
  [10, 6, 6],
];
const boxLevels = PICS.map(([w, h, seed]) => {
  const p = madePicture(w, h, seed);
  return { size: [w, h, seed], rgba: levelsOf(waves.boxLevels(w, h, 4, p.data)), one: levelsOf(waves.boxLevels(w, h, 1, p.data.subarray(0, w * h))) };
});
const paintLevels = PICS.map(([w, h, seed]) => {
  const p = madePicture(w, h, seed);
  const mean = waves.wavePictureMean(p);
  return { size: [w, h, seed], mean, levels: levelsOf(waves.wavePaintLevels(p, mean)) };
});
const SPEEDS = [0, 50, 99, 100, 150, 200, 250, -50];
const frameTimes = SPEEDS.map((s) => waves.waveFrameTimeOf(s));
const dithers = [
  [1, 0.5],
  [3.3, 0.25],
  [0, 1],
  [7.77, 0.1],
].map(([l, f]) => waves.waveDitherOf(l, f));
const frameSteps = [];
{
  let index = 0,
    timer = 0;
  const ft = waves.waveFrameTimeOf(100);
  for (let i = 0; i < 80; i++) {
    const day = i % 37 < 20;
    const r = waves.stepWaveFrame(index, timer, ft, 1 / 30 + (i % 3) * 0.01, waves.WAVE_FRAME_COUNT, day);
    index = r.index;
    timer = r.timer;
    frameSteps.push([index, timer, r.changed]);
  }
}

// ---- the boats' models ----------------------------------------------------------------------------------------------

const modelsDir = new URL('vendor/come-sail-away/Models/', root);
const meshesJson = JSON.parse(readFileSync(new URL('meshes.json', modelsDir), 'utf8'));
const binBuf = readFileSync(new URL('meshes.bin', modelsDir));
const bin = new Uint8Array(binBuf.buffer, binBuf.byteOffset, binBuf.byteLength);
const prefabs = JSON.parse(readFileSync(new URL('prefabs.json', modelsDir), 'utf8'));
const meshRows = {};
for (const [key, entry] of Object.entries(meshesJson)) {
  const g = models.decodeMeshGeometry(entry, bin);
  meshRows[key] = {
    positions: fnv(g.positions),
    normals: fnv(g.normals),
    uvs: fnv(g.uvs),
    indices: fnv(g.indices),
    subMeshes: g.subMeshes.map((s) => [s.startIndex, s.primitiveCount]),
    blend: g.blendIndices ? fnv(g.blendIndices) : null,
    bind: g.bindPoses ? f32(g.bindPoses.flatMap((m) => [...m])) : null,
  };
}
/** Every prefab node with its components resolved, ApplyMaterials run over it, and each mesh renderer's model. */
const slotRow = (s) => (s == null ? null : models.isDfMaterial(s) ? [s.archive, s.record] : s.bundle);
const runtime = [];
for (const [id, tree] of Object.entries(prefabs.prefabs)) {
  const walk = (n, path) => {
    const node = { components: n.components.map((i) => structuredClone(prefabs.components[i])) };
    const written = models.applyRuntimeMaterials(node);
    const r = node.components.find((c) => c.type === 'MeshRenderer');
    if (r) {
      const mf = node.components.find((c) => c.type === 'MeshFilter');
      const mesh = mf?.m_Mesh?.mesh ?? null;
      const g = mesh && meshesJson[mesh] ? models.decodeMeshGeometry(meshesJson[mesh], bin) : null;
      const m = g ? models.rendererModel(g, r.materials) : null;
      runtime.push({
        path,
        written,
        slots: r.materials.map(slotRow),
        mesh,
        key: models.rendererModelKey(mesh ?? '', r.materials),
        drawn: m ? m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]) : null,
      });
    }
    n.children.forEach((c, i) => walk(c, `${path}/${i}`));
  };
  walk(tree, id);
}
const NAMES = ['067_8', '000_76', ' 12_3 ', '12_3x', '_5', '5_', '+7_-2', '12', '1_2_3', '0012_0003', '７_1'];
const gameTextures = NAMES.map((n) => {
  const m = models.gameTextureFromName(n);
  return m ? [m.archive, m.record] : null;
});
const matrices = [
  [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
  [0.1, -0.2, 0.3, 0, 1e-8, 2.5, -7, 0, 0, 0, 1, 0, 3.3, 4.4, 5.5, 1],
].map((m) => [...models.matrixFromUnityRows(m)]);

// ---- the ropes ------------------------------------------------------------------------------------------------------

const ropeRuns = [];
for (const [kind, scale] of [
  ['trace', 1],
  ['rein', 1],
  ['trace', 2.5],
]) {
  const rope = ropes.newRope(kind);
  const trace = [];
  const tubeP = new Float32Array(ropes.tubeVertexCount(2) * 3),
    tubeN = new Float32Array(ropes.tubeVertexCount(2) * 3);
  for (let i = 0; i < 90; i++) {
    const t = i / 30;
    const a = [((t * 0.37) % 1) * 0.8, 1.2 + 0.05 * ((t * 1.3) % 1), t * 1.5];
    const b = [0.4 + ((t * 0.21) % 1), 1.0, t * 1.5 + 2.2 + (i === 60 ? 9 : 0)];
    const dt = i === 40 ? 0.2 : i === 41 ? 0 : 1 / 60 + (i % 4) * 0.004;
    ropes.stepRope(rope, a, b, dt, scale);
    trace.push(fnv(Float64Array.from(rope.p)));
  }
  ropes.tubeInto(rope, 1, ropes.ROPE[kind].radius * scale, tubeP, tubeN);
  ropeRuns.push({ kind, scale, trace, tubeP: fnv(tubeP), tubeN: fnv(tubeN) });
}
const tube = ropes.tubeModel(3, 1, 2);
const tubeModel = { uvs: fnv(tube.uvs), indices: fnv(tube.indices) };
const sags = [
  [0, 1.02],
  [2.5, 1.02],
  [3.1, 1.06],
  [1, 0.9],
].map(([d, s]) => ropes.restSag(d, s));

// ---- the hip lantern ------------------------------------------------------------------------------------------------

const swingRuns = [];
{
  const s = lantern.createLanternSwing();
  const trace = [];
  for (let i = 0; i < 240; i++) {
    const fwd = i < 60 ? 5 : i < 120 ? 0 : i < 180 ? -3.2 : 1.1;
    const motion = { forward: fwd, side: i % 50 < 10 ? 2 : 0, yawRate: i > 200 ? 12 : i % 70 < 5 ? 3 : 0, stride: i < 200 ? (i / 40) % 1 : null };
    lantern.stepLanternSwing(s, i === 100 ? 0.6 : 1 / 60 + (i % 5) * 0.003, motion);
    trace.push([s.fore, s.side, s.foreVel, s.sideVel, s.vFore, s.vSide]);
  }
  swingRuns.push({ trace, down: lantern.lanternSwingDown(s), matrix: [...lantern.lanternSwingMatrix(s)] });
}
const hipRuns = [];
{
  const hip = lantern.createHipLantern();
  const rot = new Float32Array(9);
  const out = [];
  for (let i = 0; i < 150; i++) {
    const cam = {
      yaw: (((i * 7) % 23) / 23) * 3 - 1.5 + (i > 100 ? i * 0.4 : 0),
      move: i % 60 < 45 ? { forward: i % 30 < 20 ? 1 : 0, strafe: i % 25 < 8 ? -1 : 0, speed: 6.3 } : null,
    };
    hip.step(cam, 1 / 60, (i / 35) % 1, rot, i > 80 ? 0.6 : 0);
    out.push(fnv(rot));
  }
  hipRuns.push(out);
}

// ---- the naval dressing --------------------------------------------------------------------------------------------

const FLAGS = [
  {},
  { shape: 'swallowtail', field: 'crimson', division: 'pale', field2: 'gold', border: 'sable', device: 'wolf', charge: 'argent' },
  { field: 'gold', device: 'anchor' },
  { field: 'azure', division: 'quarterly', field2: 'azure' },
  { field: 'azure', border: 'azure' },
  { field: 'vert', charge: 'gold' },
  { shape: 'burgee', field: 'sable', device: 'skull', guild: true },
  { field: 'argent', division: 'saltire', field2: 'sable', device: 'swords' },
  { shape: 'kite', field: 'azure' },
  { field: 'mauve' },
  { field: 'teal', division: 'bend', field2: 'rose', border: 'umber', device: 'ship', charge: 'teal' },
  { field: 'sable', division: 'fess', field2: 'argent', device: 'eye' },
];
const ARMS = [
  { field: 'sable', border: 'gold', device: 'dragon' },
  { field: 'ash', border: 'gold', device: 'dragon' },
  { field: 'azure', border: 'gold', device: 'wolf', division: 'pale', field2: 'crimson', charge: 'argent' },
  { field: 'azure', border: 'gold', device: 'wolf', charge: 'gold' },
];
const flagView = (f) =>
  f && [f.shape, f.field, f.division, f.field2, f.border, f.device, f.charge, f.guild];
const flags = FLAGS.map((raw) => ({
  raw,
  door: flagView(flag.shipFlagOf(raw)),
  fit: flagView(flag.fitFlag(raw)),
  key: flag.flagKey(raw),
  code: flag.flagCode(raw),
  back: flagView(flag.flagOfCode(flag.flagCode(flag.fitFlag(raw)))),
  flown: ARMS.map((a) => flagView(flag.flownFlag({ ...flag.fitFlag(raw), guild: true }, a))),
}));
const CODES = [
  [0, 0, 0, -1, -1, -1, -1],
  [3, 15, 7, 4, 2, 39, 3],
  [0, 0, 0, -1, -1, 3, -1],
  [0, 0, 0, -1, -1, -1, 2],
  [0, 16, 0, -1, -1, -1, -1],
  [1, 2, 1, 3, 4, 5, 6],
  [0, 0, 0, -1],
  [0, 0, 8, -1, -1, -1, -1],
];
const flagCodes = CODES.map((c) => flagView(flag.flagOfCode(c)));
const flagSizes = [0, 1, 2, 3, 4, 5].map((h) => flag.flagSizeOf(h));

const clothCodes = [];
for (let n = 0; n < 258; n++) {
  const c = sail.sailClothOfCode(n);
  clothCodes.push(c ? [c.pattern, c.second, c.arms, sail.sailClothCode(c)] : null);
}
const clothDoors = [
  { pattern: 'plain' },
  { pattern: 'plain', arms: true, second: 5 },
  { pattern: 'stripes', second: 14 },
  { pattern: 'stripes', second: 15 },
  { pattern: 'tartan' },
  { second: 3, arms: true },
].map((r) => {
  const c = sail.sailClothOf(r);
  return c && [c.pattern, c.second, c.arms];
});
const secondGrids = sail.SAIL_PATTERNS.map((p) => {
  const bits = [];
  for (let y = 0; y < 40; y++) for (let x = 0; x < 40; x++) bits.push(sail.sailSecond(p, (x + 0.5) / 40, (y + 0.5) / 37) ? 1 : 0);
  return fnv(Uint8Array.from(bits));
});
const canvas = madePicture(48, 40, 9);
for (let t = 5; t < 48 * 40; t += 13) canvas.data[t * 4 + 3] = 0;
const emblem = madePicture(16, 16, 11);
const clothPictures = sail.SAIL_PATTERNS.map((p, i) => {
  const c = { pattern: p, second: 3, arms: i % 2 === 0 };
  return fnv(sail.clothPicture(canvas, [200, 40, 30], [20, 60, 180], c, [180, 170, 150], emblem).data);
});

const FITS = [
  { m: 41815, x: 1.23, z: -4.56, yaw: 3 },
  { m: 41816, x: 1.25, z: -4.5, yaw: 1 },
  { m: 41811, x: 0, z: 39.99, yaw: -1 },
  { m: 41812, x: 30, z: 30, yaw: 2 },
  { m: 1234, x: 2, z: 2 },
  { m: 41813, x: -7.05, z: 3.15, yaw: 2.5 },
  { m: 41820, x: NaN, z: 0 },
  ...Array.from({ length: 30 }, (_, i) => ({ m: 41815 + (i % 20), x: (i % 6) * 1.1 - 3, z: Math.floor(i / 6) * 0.9, yaw: i })),
];
const fittingView = (l) => l.map((f) => [f.m, f.x, f.z, f.yaw]);
const fittings = {
  of: fittingView(deck.fittingsOf(FITS)),
  code: deck.fittingsCode(FITS),
  back: fittingView(deck.fittingsOfCode(deck.fittingsCode(FITS))),
  bad: [[1, 2, 3], [99, 0, 0, 0], [0, 10, 10, 17, 1, 0, 0, 0]].map((c) => fittingView(deck.fittingsOfCode(c))),
  key: deck.fittingsKey(FITS),
  yaw: [0, 1, 7, 15, 16, 31].map((y) => deck.yawDegrees(y)),
};

/** A boat's tree for the gun deck (props.rs gun_boat): guns and shutters by name, one gun on a carriage. */
function gunBoat() {
  const node = (name, x, carriage) => {
    const n = { name, localPosition: [x, 1, 2], comps: {} };
    if (carriage) n.comps.GunCarriage = carriage;
    if (name.startsWith('Gunport')) {
      const a = { open: false, GetBool: () => a.open, SetBool: (_, v) => (a.open = v), Play() {}, update() {} };
      n.comps.Animator = { animator: a };
    }
    n.getComponent = (k) => n.comps[k] ?? null;
    return n;
  };
  const nodes = [
    node('GunStarboard0', 3.06),
    node('GunStarboard1', 3.06, { runInX: 2.5, runOutX: 3.9 }),
    node('GunStarboard3', 3.5),
    node('GunportStarboard0', 0),
    node('GunportStarboard1', 0),
    node('GunPort0', -3.06),
    node('GunportPort0', 0),
    node('Mast', 0),
  ];
  return { GameObject: { walk: () => nodes }, nodes };
}
const gunTrace = [];
{
  const deckRig = guns.createGalleonGunDeck();
  const boat = gunBoat();
  const read = () => {
    const r = deckRig.read(boat, 0);
    return ['starboard', 'port'].map((s) => [
      boat.nodes.filter((n) => n.name.startsWith(s === 'starboard' ? 'GunStarboard' : 'GunPort')).map((n) => n.localPosition[0]),
      r[s].open,
    ]);
  };
  let now = 0;
  for (let i = 0; i < 160; i++) {
    now += i === 90 ? 0.5 : 1 / 30;
    if (i === 5) deckRig.lay(boat, 'starboard', now);
    if (i === 20) deckRig.fired(boat, 'starboard', 1, now);
    if (i === 21) deckRig.fired(boat, 'port', 0, now);
    if (i === 22) deckRig.fired(boat, 'starboard', 7, now);
    deckRig.step(i < 30 ? [boat] : [], now);
    if (i === 150) {
      deckRig.lay(boat, 'port', now);
      deckRig.step([boat], now + 0.1);
      deckRig.clear();
    }
    gunTrace.push(read());
  }
}
const recoils = [-1, 0, 0.05, 0.12, 0.5, 1.3, 2.32, 3, NaN].map((t) => guns.recoilAt(t));

// ---- the travel view's dungeon models -------------------------------------------------------------------------------

const grows = [];
for (const h of [0, -1, NaN, 0.58, 1, 2, 10, 24, 30, 100, Infinity])
  for (const b of [0, 0.25, 1, 2, NaN]) grows.push(travel.owDungeonGrow(h, b));
const LOCAL = Float32Array.from([0.9, 0.1, 0, 0, -0.1, 0.9, 0.2, 0, 0, -0.2, 1, 0, 120.5, 3.25, -88.75, 1]); // a placement, as dungeonEntranceModel hands it
const grown = [
  [[0, 0, 0, 10, 8, 6], [1, 2, 3], 2.5],
  [[-4, -1, 2, 4, 9, 7], [1500.25, -3, 920], 12],
].map(([box, at, g]) => [...travel.grownModelMatrix(LOCAL, box, at, g)]);
const SET = [
  { key: 'c', d: 5 },
  { key: 'a', d: 5 },
  { key: 'b', d: 1 },
  { key: 'z', d: 9 },
  { key: 'y', d: 0.5 },
];
const modelSet = travel.dungeonModelSet(SET, 3).map((g) => g.key);
const started = [];
const loads = travel.startDungeonLoads(travel.dungeonModelSet(SET), new Set(['y']), true, (g) => started.push(g.key), 2);
const MESHES = {
  100: { subMeshes: [{ textureArchive: 56, textureRecord: 0, planes: [] }], totalTriangles: 40 },
  101: { subMeshes: [{ textureArchive: 74, textureRecord: 1, planes: [1] }], totalTriangles: 90 },
  102: { subMeshes: [{ textureArchive: 331, textureRecord: 2, planes: [1] }], totalTriangles: 10 },
  103: { subMeshes: [{ textureArchive: 156, textureRecord: 0, planes: [1] }], totalTriangles: 120 },
  104: { subMeshes: [{ textureArchive: 456, textureRecord: 0, planes: [1] }], totalTriangles: 5 },
};
const placed = (id, x, enhancedOnly = false) => ({ modelIdNum: id, matrix: Float32Array.from([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, 0, 2, 1]), enhancedOnly });
const BLOCKS = [
  [{ originX: 0, originZ: 0, layout: { models: [placed(100, 1), placed(101, 2), placed(999, 3)] } }, { originX: 4096, originZ: 0, layout: { models: [placed(103, 4, true), placed(102, 5)] } }],
  [{ originX: 0, originZ: 4096, layout: { models: [placed(101, 1), placed(103, 2), placed(100, 3)] } }],
  [{ originX: 0, originZ: 0, layout: { models: [placed(104, 9)] } }],
];
const entrance = [];
for (const blocks of BLOCKS)
  for (const enhanced of [true, false]) {
    const e = travel.dungeonEntranceModel(blocks, 8192, -4096, (id) => MESHES[id] ?? null, enhanced);
    entrance.push(e && [e.modelIdNum, [...e.local], e.entrance]);
  }

// ---- the lockpick and the studio ------------------------------------------------------------------------------------

const pick = lockpick.lockpickArt();
const PATHS = [
  'trashBattery/wagons/38181_1-0--cart-side.png',
  'trashBattery/38181_1-0.png',
  'a/233_5-0_Iron.png',
  'a/233_5-0_Silver.png',
  'a/233_5-0_iron.PNG',
  'a/233_5-0_Iron_Normal.png',
  'a/233_5-0_Normal.png',
  'a/233_5-0_Albedo.png',
  'b/../38181_1-0.png',
  '38181_1-0.png',
  'x/38181-0.png',
  'x/38181_1-0--.png',
  'x/38181_1-0---a.png',
  'x//38181_1-0.png',
  'x/0040_007-02.png',
  'x/40_7-2_Daedric_Mask.png',
  'x/40_7-2_A_B.png',
  'x/notes.txt',
  'x/38181_1-0--a--b.png',
];
const studioFiles = PATHS.map((p) => {
  const e = studio.studioFile(p);
  return e && [e.artist, e.label, e.archive, e.record, e.frame, e.map, e.dye, e.key];
});
const studioList = studio
  .studioEntries(['z/38181_1-0.png', 'a/38181_1-0--b.png', 'm/7_1-0.png', 'b/nope.png', 'Z/7_1-0.png'])
  .map((e) => e.path);

export default function props() {
  return {
    waves: { meshes: waveMeshes, boxLevels, paintLevels, frameTimes, dithers, frameSteps },
    models: { meshes: meshRows, runtime, gameTextures, names: NAMES, matrices },
    ropes: { runs: ropeRuns, tube: tubeModel, sags, vertexCount: ropes.tubeVertexCount(3) },
    lantern: { swing: swingRuns, hip: hipRuns },
    flags: { flags, codes: flagCodes, sizes: flagSizes },
    cloth: { codes: clothCodes, doors: clothDoors, grids: secondGrids, pictures: clothPictures },
    fittings,
    guns: { trace: gunTrace, recoils },
    travel: { grows, grown, modelSet, loads, started, entrance },
    lockpick: { width: pick.width, height: pick.height, colors: fnv(pick.colors) },
    studio: { files: studioFiles, paths: PATHS, list: studioList },
  };
}
