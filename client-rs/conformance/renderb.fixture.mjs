// Display ports of fork B's files, as the JS answers them: the Aura Armory's poses (src/render/armoryPose.js) on two
// painted test figures and a few rigs. Writes fixtures/renderb/*.json; crates/dfo-render/tests/renderb.rs reads them.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as AP from '../../src/render/armoryPose.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'renderb');
mkdirSync(out, { recursive: true });

/** A test figure: rectangles [x0, x1, r0, r1, color32] (inclusive, rows bottom-up) on a w by h picture. */
export const FIGURES = [
  {
    w: 60,
    h: 120,
    rects: [
      [22, 26, 0, 48, 0xff404040],
      [33, 37, 0, 48, 0xff404040],
      [20, 39, 48, 86, 0xff808080],
      [14, 19, 50, 86, 0xff2040c0],
      [40, 45, 50, 86, 0xff2040c0],
      [27, 32, 86, 91, 0xff808080],
      [25, 34, 91, 104, 0xffc0a080],
      [50, 51, 0, 110, 0xff00ff00],
    ],
  },
  {
    w: 64,
    h: 128,
    rects: [
      [20, 41, 0, 30, 0xff303030],
      [22, 40, 30, 86, 0xff909090],
      [12, 17, 52, 86, 0xffa02020],
      [45, 50, 52, 86, 0xffa02020],
      [18, 21, 80, 86, 0xff909090],
      [41, 44, 80, 86, 0xff909090],
      [28, 34, 86, 91, 0xff909090],
      [26, 35, 91, 106, 0xffc0a080],
      [55, 57, 40, 70, 0xff00ffff],
    ],
  },
];

export function paint({ w, h, rects }) {
  const px = new Uint32Array(w * h);
  for (const [x0, x1, r0, r1, c] of rects) for (let r = r0; r <= r1; r++) for (let x = x0; x <= x1; x++) px[r * w + x] = c;
  return px;
}

const plain = (p) => ({ ...p, pts: Array.from(p.pts), dx: Array.from(p.dx) });
const cases = [];
for (const f of FIGURES) {
  const px = paint(f);
  for (const arms of [true, false])
    for (const art of [1, 1.25]) {
      const marks = AP.spriteMarks(px, f.w, f.h, { arms, art });
      const poses = [];
      for (const beast of [false, true])
        for (const shift of [undefined, 0.05]) {
          const p = AP.newPose();
          AP.poseFromFigure({ base: 0.1, mpp: 0.017, beast, marks, shift }, p);
          poses.push({ beast, shift: shift ?? null, pose: plain(p) });
        }
      cases.push({ fig: FIGURES.indexOf(f), arms, art, marks, poses });
    }
}
const B = AP.ARMORY_BONES;
const rig = (drop = []) =>
  Object.fromEntries(
    B.map((n, i) => [n, drop.includes(n) ? null : [Math.sin(i * 1.7) * 0.3, 1.8 - i * 0.1, Math.cos(i * 0.9) * 0.05]]),
  );
const rigs = [];
for (const drop of [[], ['bip01 neck', 'bip01 spine2', 'bip01 l hand', 'bip01 pelvis', 'bip01 r calf'], ['bip01 head']])
  for (const beast of [false, true]) {
    const p = AP.newPose();
    const ok = AP.poseFromBones(rig(drop), p, beast);
    const bones = B.map((n) => rig(drop)[n]);
    rigs.push({ bones, beast, ok, pose: plain(p) });
  }
const rests = [];
for (const [crouch, mounted] of [[1, false], [0.7, true], [0.1, false], [NaN, true]]) {
  const p = AP.poseAtRest(AP.newPose(), crouch, mounted);
  const w = AP.poseWorld(p, 'waR', [10, 2, -4], 0.6, [0], 0, [0.8, 0, 0.6]);
  rests.push({ crouch: Number.isNaN(crouch) ? null : crouch, mounted, pose: plain(p), waR: Array.from(w) });
}
writeFileSync(join(out, 'armory_pose.json'), JSON.stringify({ figures: FIGURES, cases, rigs, rests }));

// The Ghostfence's glow (src/render/ghostfenceGlow.js): its meshes and its ground on a small made frame.
{
  const GG = await import('../../src/render/ghostfenceGlow.js');
  const n = 12,
    cx = 30000.3,
    cy = 40000.7,
    pts = new Float64Array(2 * n),
    tan = new Float64Array(2 * n);
  for (let i = 0; i < n; i++) {
    const a = (i / n) * 2 * Math.PI;
    pts[2 * i] = cx + Math.cos(a) * 300 + i * 0.37;
    pts[2 * i + 1] = cy + Math.sin(a) * 300;
    tan[2 * i] = -Math.sin(a);
    tan[2 * i + 1] = Math.cos(a);
  }
  const frame = { cx, cy, n, pts, tan, gate: 3 };
  const m = GG.glowMeshes(frame);
  const [px, py] = [m.px, m.py];
  const ringSide = 6,
    ringR = 2,
    positions = new Float32Array(ringSide * ringSide * 3).map((_, i) => (i % 3 === 1 ? 100 + Math.sin(i) * 20 : 0));
  const ring = { baseX: px, baseY: py, radius: ringR, side: ringSide, positions };
  const sub = 4,
    midR = 2,
    midSide = (2 * midR + 1) * sub + 1;
  const mid = { heights: new Float32Array(midSide * midSide).map((_, i) => 50 + Math.cos(i * 0.7) * 9), baseX: px, baseY: py, radius: midR, sub };
  const feetMap = new Map([
    ['a', { frame, idx: [0, 5], seats: [7.5, 8.25], points: [0, 1, 40], heights: [3.5, 4.5, 5.5] }],
    ['b', { frame: {}, idx: [1], seats: [99], points: [2], heights: [99] }],
    ['c', { frame, idx: [5], seats: [9.75], points: [], heights: [] }],
  ]);
  const built = new Set(['a', 'c']);
  const grounds = [
    { name: 'all', g: GG.fenceGround(frame, { feet: { map: feetMap }, built, mid, ring }) },
    { name: 'ring', g: GG.fenceGround(frame, { ring }) },
    { name: 'none', g: GG.fenceGround(frame, {}) },
  ];
  const plainLay = (l) => ({ fine: Array.from(l.fine), coarse: Array.from(l.coarse), kind: Array.from(l.kind) });
  writeFileSync(
    join(out, 'ghostfence_glow.json'),
    JSON.stringify({
      frame: { cx, cy, n, pts: Array.from(pts), tan: Array.from(tan), gate: 3 },
      ring: { ...ring, positions: Array.from(positions) },
      mid: { ...mid, heights: Array.from(mid.heights) },
      mesh: { px, py, curtain: Array.from(m.curtain), curtainOf: Array.from(m.curtainOf), halo: Array.from(m.halo), haloOf: Array.from(m.haloOf) },
      grounds: grounds.map(({ name, g }) => ({ name, pylons: plainLay(g.pylons), points: plainLay(g.points) })),
      cell: [[1, 2, 3, 4, 0.3, 0.6], [1, 2, 3, 4, 0.7, 0.2], [5, -1, 2, 8, 0.5, 0.5]].map((a) => GG.cellHeight(...a)),
    }),
  );
}

// The far landmarks (src/render/farLandmarks.js): a box's mesh, made normals and the painter's order.
{
  const FL = await import('../../src/render/farLandmarks.js');
  const boxes = [
    { x: 100, z: 200, w: 30, d: 12, y: 40.5, h: 22 },
    { x: 400.25, z: 600, w: 8, d: 8, y: 10, h: 90, color: [10, 20, 30] },
  ].map((b) => FL.landmarkBox(b));
  const positions = new Float32Array([...boxes[0].positions, ...boxes[1].positions]);
  const indices = new Uint16Array([...boxes[0].indices, ...Array.from(boxes[1].indices, (i) => i + 8)]);
  const normals = Array.from(FL.landmarkNormals(positions, indices));
  // the painter's order as reorder() writes it, without GL
  const fake = { tris: indices, positions, px: 3, py: 7, order: new Uint16Array(indices.length), vao: 1, _orderKey: '' };
  const gl = { bindVertexArray() {}, bindBuffer() {}, bufferData() {} };
  fake.gl = gl;
  const orders = [];
  for (const [cx, cy] of [[3, 7], [0, 0], [5, 9], [-2, 30]]) {
    FL.FarLandmark.prototype.reorder.call(fake, cx, cy);
    orders.push({ cur: [cx, cy], order: Array.from(fake.order) });
  }
  writeFileSync(
    join(out, 'far_landmarks.json'),
    JSON.stringify({
      boxes: boxes.map((b) => ({ positions: Array.from(b.positions), indices: Array.from(b.indices), colors: Array.from(b.colors) })),
      normals,
      orders,
      dist: FL.landmarkDistance(3, 7, -1.5, 2.25),
    }),
  );
}

// The Dynamic Skies bridge (src/render/dynamicSkiesBridge.js): the moons off the mod's own state through a night
// and a day, on the vendored presets (conformance/assets/dynskies.mjs's runtime and seed).
{
  const { readFileSync, readdirSync } = await import('node:fs');
  const R = await import('../../src/systems/dynamicSkies/dynamicSkiesRuntime.js');
  const B = await import('../../src/render/dynamicSkiesBridge.js');
  const vendor = join(here, '../../vendor/dynamic-skies');
  const readDir = (sub) =>
    Object.fromEntries(
      readdirSync(join(vendor, sub))
        .filter((f) => f.endsWith('.json'))
        .map((f) => [f.slice(0, -5), readFileSync(join(vendor, sub, f), 'utf8')]),
    );
  const assets = {
    presets: readDir('SkyboxSettings'),
    fogPresets: readDir('FogSettings'),
    lightCurve: readFileSync(join(vendor, 'LightCurveSettings/LightCurve.json'), 'utf8'),
  };
  const rng = (seed) => {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  };
  const BASE = 209433600 + 400 * 518400 + 17 * 1440;
  const sky = new R.DynamicSkies(assets, {}, rng(99), { classicMinutes: BASE });
  const frames = [];
  for (let i = 0; i < 12; i++) {
    const minuteOfDay = 30 + i * 125.5;
    const frame = { minuteOfDay, classicMinutes: BASE + Math.floor(minuteOfDay), weather: i < 6 ? 'sunny' : 'cloudy', seconds: 3 + i, dt: 0.1, weatherScale: 1, playerPos: null };
    sky.tick(frame);
    const cover = (i % 4) * 0.3;
    frames.push({ frame, cover, moons: B.dynamicMoonState(sky, minuteOfDay, cover) });
  }
  writeFileSync(join(out, 'dynskies_bridge.json'), JSON.stringify({ base: BASE, seed: 99, frames }));
}
