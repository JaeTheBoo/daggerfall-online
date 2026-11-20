// The card table (dfo_scene::cards): cardMotion.js's motions swept over the clock, cardTables.js's seats and frames,
// cardTableProp.js's model and textures, cardHand.js's held cards and hit tests, cardScene.js through scripted
// evenings, cardRegulars.js's looks and chairs. Procedural. Matched by crates/dfo-scene/tests/cards.rs.
import './_worldpins.mjs';
import * as M from '../../../src/world/card/cardMotion.js';
import * as T from '../../../src/world/card/cardTables.js';
import * as P from '../../../src/world/card/cardTableProp.js';
import * as H from '../../../src/world/card/cardHand.js';
import { tablePlaces, CardScene } from '../../../src/world/card/cardScene.js';
import { regularLook, regularsToStand } from '../../../src/world/card/cardRegulars.js';
import { seatTopByte } from '../../../src/player/seatPose.js';
import { nativeHere } from '../../../src/characters/provinceFolk.js';
import { trs, multiply } from '../../../src/world/mat4.js';
import { fnv } from './_util.mjs';
import { picture, f64s } from './_mesh.mjs';

const f32 = (a) => fnv(Float32Array.from(a));
const str = (s) => fnv(new TextEncoder().encode(s));
const pose = (p) => [...p.pos, p.yaw, p.roll, p.moving ? 1 : 0, p.held ? 1 : 0];
const sweep = (m, t0) => {
  const ts = [];
  for (let k = -3; k <= 100; k++) ts.push(t0 + k * 0.013);
  ts.push(t0, m.t1 ?? t0, m.land ?? t0, Infinity);
  return f64s(ts.flatMap((t) => pose(m.at(t))));
};

export const SEEDS = [0, 1, 7, 12345, 4000000000, 0x9e3779b9];
export const DEALS = [
  { from: [0, 0.98, 0], to: [0.4, 0.8, 0.3], yaw: 0.5, t0: 1, seed: 1 },
  { from: [1, 0.98, -2], to: [0.9, 0.8, -1.7], yaw: -2.2, roll: 0, t0: 3.5, seed: 77 },
  { from: [0, 0.8, 0], to: [0, 0.8, 0], yaw: 1, t0: 0, seed: 5 },
  { from: [0.2, 0.801, 0.1], to: [-0.3, 0.802, 0.4], yaw: 3, t0: 2.25, seed: 4000000000, fromYaw: 0.4, fromRoll: 0 },
  { from: [5, 0.8, 5], to: [3, 0.8, 7], yaw: 0, roll: Math.PI, t0: 10, seed: 9, fromYaw: -1, fromRoll: Math.PI },
];
export const FLIPS = [
  { pos: [0.1, 0.8, 0.2], yaw: 0.3, t0: 1 },
  { pos: [0.1, 0.8, 0.2], yaw: 0.3, fromRoll: 0, t0: 1, pivot: 'middle' },
  { pos: [-1, 0.9, 2], yaw: -1.2, t0: 4, acrossYaw: 2.5 },
];
export const AMOUNTS = [0, 1, 4, 7, 26, 99, 131, 500, 1234, 2599, 10000, -5, 3.7];
export const BOXES = [
  { min: [-0.75, 0, -0.5], max: [0.75, 0.802, 0.5] },
  { min: [-2, 0, -0.4], max: [2, 0.8, 0.4] },
  { min: [1, 0, 3], max: [1.5, 0.8, 3.5] },
  { min: [-1.2, 2, -1.2], max: [1.2, 2.9, 1.2] },
  { min: [0, 0, 0], max: [3.1, 0.75, 1.6] },
];
// A world matrix per table (raw f32), and the world box it gives.
const MATRICES = [null, trs(10, 0, -4, 0, 30, 0), trs(-3, 1, 2, 0, -90, 0), trs(0.5, 0, 0.5, 0, 200, 0), trs(1, 0, 1, 0, 0, 0)];
const tableOf = (i) => {
  const box = BOXES[i];
  const m = MATRICES[i];
  return m ? { aabb: box, box, matrix: m } : { aabb: box };
};
const probe = (from, to) => ((Math.floor(to[0] * 7 + to[2] * 3) % 5) + 5) % 5 !== 0 || from[1] < 0;
const seatNums = (s) => [s.x, s.z, s.floorY, ...s.feet, s.top, ...s.eye, s.yaw, s.pitch];
const VIEW_EYES = [
  [0, 1.22, 0, 0, 30, 0],
  [3, 2, -1, -20, 140, 0],
  [-1, 0.9, 4, 35, -60, 5],
];
// A camera's view (any invertible matrix serves the port).
const views = VIEW_EYES.map(([x, y, z, rx, ry, rz]) =>
  multiply(trs(0, 0, 0, -rx, 0, -rz), multiply(trs(0, 0, 0, 0, -ry, 0), trs(-x, -y, -z, 0, 0, 0))),
);
const PROJ = Array.from(multiply(trs(0, 0, 0, 0, 0, 0, 1.2, 1.7, -1), trs(0, 0, 0, 0, 0, 0)));

// An evening as plain steps (the Rust reads these): events, and the pictures between them.
const VIEWS_S = [
  null,
  { seats: [{ stack: 200 }, { stack: 150 }, { stack: 75, gone: false }, { stack: 0, gone: true }], handSeats: [0, 1, 2], hand: { seats: [{ stack: 180, bet: 20, total: 20 }, { stack: 140, bet: 10, total: 10 }, { stack: 75, bet: 0, total: 0 }] } },
  { seats: [{ stack: 200 }, { stack: 150 }, { stack: 75 }, { stack: 30 }], handSeats: [0, 1, 2, 3], hand: { seats: [{ stack: 160, bet: 0, total: 40 }, { stack: 110, bet: 30, total: 40 }, { stack: 75, bet: 0, total: 0 }, { stack: 3, bet: 27, total: 27 }] } },
  { seats: [{ stack: 290 }, { stack: 110 }, { stack: 75 }, { stack: 3 }], handSeats: [], hand: null },
  { seats: [{ stack: 520 }, { stack: 2601 }], handSeats: [1, 0], hand: { seats: [{ stack: 2500, bet: 101, total: 101 }, { stack: 400, bet: 120, total: 120 }] } },
];
const poseSteps = (a, b, view, carried = [-1, 0]) => {
  const out = [];
  for (let t = a; t < b; t += 0.0625) out.push({ pose: [t, view, ...carried] });
  return out;
};
export const EVENINGS = [
  {
    table: 0,
    seatOf: [0, 1, 2, 3],
    player: 1,
    seed: 0,
    steps: [
      ...poseSteps(0, 0.5, 0),
      { hand: [500, 1, 2, [0, 1, 2], null] },
      ...poseSteps(0.5, 3.6, 1),
      { act: [3600, 0, 20, 0] },
      { act: [3700, 2, 0, 1] },
      ...poseSteps(3.7, 4.4, 1, [1, 25]),
      { street: [4400, [12, 30, 41]] },
      ...poseSteps(4.4, 7, 2),
      { act: [7000, 1, 30, 0] },
      { street: [7100, [12, 30, 41, 7]] },
      { street: [7100, [12, 30, 41, 7, 51]] },
      ...poseSteps(7.1, 9.5, 2),
      { showdown: [9500, [0, 1], [[3, 4], [5, 6]], 1, [70, 15], [85, 0]] },
      ...poseSteps(9.5, 12.5, 3),
      { hand: [12500, 2, 0, [0, 1, 3], 123456789] },
      ...poseSteps(12.5, 15, 2),
      { act: [15000, 1, 0, 1] },
      ...poseSteps(15, 16, 2),
    ],
  },
  {
    table: 1,
    seatOf: [1, 0],
    player: 0,
    seed: 4000000000,
    steps: [
      { hand: [0, 7, 1, [1, 0], null] },
      ...poseSteps(0, 2.5, 4, [0, 99]),
      { act: [2500, 1, 120, 0] },
      { act: [2600, 0, 0, 1] },
      ...poseSteps(2.6, 3.5, 4),
      { showdown: [3500, [1, 0], [null, [8, 9]], 0, [240], [0, 240]] },
      ...poseSteps(3.5, 5.5, 4),
      { hand: [5500, 8, 0, [0, 1], 3] },
      ...poseSteps(5.5, 7, 0),
      { street: [7000, [1, 2, 3]] },
      ...poseSteps(7, 9, 4),
      { showdown: [9000, [0, 1], [[10, 11], [12, 13]], 1, [100, 100], [100, 100]] },
      ...poseSteps(9, 12, 4),
    ],
  },
];
const eventOf = (s) => {
  if (s.hand) {
    const [at, hand, button, seats, seed] = s.hand;
    return { t: 'hand', at, hand, button, seats, seed: seed ?? undefined };
  }
  if (s.act) {
    const [at, seat, paid, fold] = s.act;
    return { t: 'act', at, seat, paid, type: fold ? 'fold' : 'call' };
  }
  if (s.street) return { t: 'street', at: s.street[0], board: s.street[1] };
  const [at, seats, holes, shown, pots, payouts] = s.showdown;
  return { t: 'showdown', at, seats, holes, result: { shown: !!shown, pots: pots.map((amount) => ({ amount })), payouts } };
};
const tableSeats = (i) => T.cardTableSeats(tableOf(i), () => true);
const picOf = (p) => ({
  cards: f64s(p.cards.flatMap((c) => [c.card, ...c.pos, c.yaw, c.roll, c.seat ?? 99, c.settled === undefined ? -1 : c.settled ? 1 : 0])),
  ids: str(p.cards.map((c) => c.id ?? '').join('|')),
  chips: f64s(p.chips.flatMap((c) => [c.value, ...c.pos])),
  n: [p.cards.length, p.chips.length],
});
const evening = (e) => {
  const frame = T.tableFrame(tableOf(e.table));
  const places = tablePlaces(frame, tableSeats(e.table), e.seatOf);
  const scene = new CardScene({ places, playerSeat: e.player, tableSeed: e.seed });
  const out = [];
  for (const s of e.steps) {
    if (s.pose) {
      const [t, v, cs, ca] = s.pose;
      out.push(picOf(scene.poses(t, VIEWS_S[v], cs >= 0 ? { seat: cs, amount: ca } : null)));
    } else {
      scene.onEvent(eventOf(s), (seat, r) => 10 * seat + r + 1);
      out.push(scene.settledAt());
    }
  }
  return out;
};
const placeNums = (pl) => [
  ...pl.seats.flatMap((s) => [s.yaw, ...s.holes[0], ...s.holes[1], ...s.bet, ...s.stack, ...s.deal, ...s.deck]),
  ...pl.board.flat(),
  pl.boardYaw,
  ...pl.burn,
  ...pl.muck,
  ...pl.pot,
];

const lookStr = (l) =>
  `${l.race}|${l.gender}|${l.faceIndex}|${l.items.map((i) => [i.templateIndex, i.group, i.equipSlot, i.variant].join(',')).join(';')}`;

export default async function () {
  const seats = BOXES.map((_, i) => T.cardTableSeats(tableOf(i), probe));
  const frames = BOXES.map((_, i) => T.tableFrame(tableOf(i)));
  const feltTex = P.paintFelt();
  const held = [];
  for (const v of views)
    for (const [n, peek, lift, fit] of [[2, 0, 0, 1], [2, 1, 0.05, 1], [3, 0.4, 0.2, 1.6], [1, -1, -1, 0.5], [5, 0.7, 0.01, 1.25]])
      held.push(f32(H.heldMatrices(v, n, peek, lift, fit).flatMap((m) => Array.from(m))));
  const blendSrc = [...H.heldMatrices(views[0], 2, 0), ...H.heldMatrices(views[1], 3, 1, 0.03, 1.3), ...MATRICES.slice(1)];
  const blends = [];
  for (let i = 0; i < blendSrc.length; i++)
    for (const u of [-0.5, 0, 0.3, 0.5, 0.99, 1, 2]) blends.push(...H.blendMatrix(blendSrc[i], blendSrc[(i + 3) % blendSrc.length], u));
  const pts = [[0, 0.8, 0], [0.3, 0.8, 0.2], [0.74, 0.8, 0.49], [0.76, 0.8, 0], [-0.2, 0.8, -0.6], [10.3, 0.8, -3.6], [0, 0.8, 0.9]];
  const places = tablePlaces(frames[0], tableSeats(0), [0, 1, 2, 3]);
  const regs = new Map([
    ['Ada', { seed: 11, bank: 0, gender: 1 }],
    ['Bran', { seed: 4000000000, bank: 7, gender: 0 }],
    ['Cyr', { seed: 99, bank: 6, gender: 1 }],
  ]);
  const session = {
    seats: [
      { kind: 'patron', name: 'Ada' },
      { kind: 'player', name: 'Me' },
      { kind: 'patron', name: 'Bran' },
      { kind: 'patron', name: 'Cyr', gone: true },
      { kind: 'patron', name: 'Nobody' },
    ],
  };
  const stands = regularsToStand({ session, seats: tableSeats(1), seatOf: [0, 1, 2, 3, 4], regulars: regs, key: 'T1' });
  const looks = [];
  for (const seed of SEEDS)
    for (let bank = 0; bank <= 10; bank++)
      for (const gender of [0, 1]) for (const native of [null, 'Argonian']) looks.push(lookStr(regularLook(seed, bank, gender, native)));
  return {
    hashSeed: [[], [0], [1, 2, 3], [4000000000, 5, 0, 1], [-1, 90], [123456789, 2, 3, 100], [7, 8, 200]].map((xs) => M.hashSeed(...xs)),
    seedUnits: f64s(SEEDS.flatMap((s) => M.seedUnits(s, 5))),
    deals: DEALS.map((d) => {
      const m = M.dealMotion(d);
      return [f64s([m.t0, m.land, m.t1, ...m.rest]), sweep(m, d.t0)];
    }),
    flips: FLIPS.map((f) => {
      const m = M.flipMotion(f);
      return [f64s([m.t0, m.t1]), sweep(m, f.t0)];
    }),
    flipShift: f64s([0, 1, -2.5, 4].flatMap((y) => M.flipShift([0.3, 0.8, -0.2], y))),
    chipStacks: AMOUNTS.map((a) => M.chipStacks(a).flatMap((s) => [s.value, s.count])),
    chipDiscs: AMOUNTS.map((a, i) => f64s(M.chipDiscs(a, [0.1 * i, 0.8, -0.05 * i], i * 0.7 - 2, i % 2 === 1).flatMap((c) => [c.value, ...c.pos]))),
    pushAt: f64s([-0.1, 0, 0.1, 0.2, 0.225, 0.3, 0.44, 0.45, 1].flatMap((dt) => [...M.pushAt([0, 0.8, 0], [0.3, 0.81, -0.2], 2, 2 + dt), ...M.pushAt([1, 0.8, 1], [0, 0.8, 0], 2, 2 + dt, M.SCOOP_LIFT)])),
    gather: [
      sweep(M.gatherMotion({ from: { pos: [0.1, 0.9, 0.2], yaw: 2, roll: 0 }, to: [0, 0.8, 0], yaw: -1, t0: 3 }), 3),
      sweep(M.gatherMotion({ from: { pos: [-2, 0.8, 1], yaw: -3, roll: Math.PI }, to: [1, 0.85, 0], yaw: 0.5, t0: 0 }), 0),
    ],
    riffle: [0, 0.4, 1.3].map((yaw) => {
      const ts = [];
      for (let k = -2; k <= 70; k++) ts.push(5 + k * 0.0123);
      return f64s(ts.flatMap((t) => M.riffleAt(t, 5, [0.2, 0.8, -0.1], yaw).flatMap((c) => [c.card, ...c.pos, c.yaw, c.roll])));
    }),
    seatFloorOk: [0, 0.66, 0.67, 1, 2, 2.01, Infinity, NaN, -1].map((d) => T.seatFloorOk(d)),
    yawToward: f64s([[0, 0, 1, 1], [0, 0, -1, 0], [2, 3, 2, 3], [1, -1, -4, 5]].map((a) => T.yawToward(...a))),
    spots: BOXES.map((b) => {
      const s = T.seatSpots(b);
      return [f64s(s.flatMap((p) => [p.lx, p.lz, p.nx, p.nz])), s.map((p) => p.side).join(',')];
    }),
    seats: seats.map((s) => [f64s(s.flatMap(seatNums)), s.map((p) => p.side).join(',')]),
    allSeats: BOXES.map((_, i) => f64s(tableSeats(i).flatMap(seatNums))),
    frames: f64s(frames.flatMap((f) => [...f.centre, f.axisYaw, f.halfLong, f.halfShort])),
    taken: T.takenSeats(tableSeats(0), [[0.9, 0, 0.1], [-1.1, 0.8, 0], [0, 0, 0]]),
    nearest: [[0, 0], [1, 0.1], [-3, 2], [0, -1]].map(([x, z]) => [T.nearestFreeSeat(tableSeats(0), x, z), T.nearestFreeSeat(tableSeats(0), x, z, [0, 2])]),
    prop: [P.cardTablePropModel(), P.cardTablePropModel({ felt: P.GOLD_FELT_RECORD })].map((m) => ({
      positions: f32(m.positions),
      normals: f32(m.normals),
      uvs: f32(m.uvs),
      indices: fnv(Uint32Array.from(m.indices)),
      vertices: m.positions.length / 3,
      subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
    })),
    felt: picture(feltTex),
    goldFelt: picture(P.paintFelt(P.GOLD_FELT_RGB)),
    wood: picture(P.paintWood()),
    texelNoise: f64s([[0, 0, 1], [63, 63, 3], [-5, 7, 2], [1000, -3, 1]].map(([x, y, s]) => P.texelNoise(x, y, s))),
    faceTheEye: f32(H.FACE_THE_EYE),
    views: views.map((v) => Array.from(Float32Array.from(v))),
    held,
    blends: f32(blends),
    heldFit: f64s([0, 0.5, 0.79, 0.8, 1.7, -1].map(H.heldFit)),
    heldLift: f64s([[500, 450, 600, 1], [500, 520, 600, 1], [700, 400, 800, 2], [700, 400, 0, 1], [900, 100, 800, 3]].map(([b, p, h, f]) => H.heldLift(b, p, h, PROJ, f))),
    proj: PROJ,
    tablePoint: [[0, -1, 0], [0.3, -0.5, 0.2], [0, 0.2, 1], [0.1, -1e-7, 0], null].map((d) => {
      const p = H.tablePoint([0, 1.22, 0], d, 0.8);
      return p ? f64s(p) : null;
    }),
    tablePointAbove: H.tablePoint([0, 0.5, 0], [0, -1, 0], 0.8),
    hits: pts.map((p) => [
      H.onStack(p, places.seats[1]),
      H.onTable(p, frames[0]),
      H.onTable(p, frames[1], 0.1),
      H.inBetZone(p, places.seats[0]),
      H.inBetZone(p, places.seats[2], frames[0]),
    ]),
    gestures: [
      [[100, 100], [101, 102], 120, 800],
      [[100, 100], [101, 102], 400, 800],
      [[100, 500], [110, 380], 600, 800],
      [[100, 500], [300, 380], 600, 800],
      [[100, 100], [100, 120], 100, 0],
    ].map(([a, b, ms, h]) => H.handGesture(a, b, ms, h)),
    squeezes: f64s([[0, 5], [0, 9.6], [0, 50], [0, 200], [0, -40]].map((d) => H.squeezeOf([0, d[0]], [0, d[1]], 800) ?? -1)),
    squeezeMatrix: f32([-0.5, 0, 0.4, 1, 3].flatMap((s) => Array.from(H.squeezeMatrix(H.heldMatrices(views[1], 2, 0.5)[1], s)))),
    places: f64s(placeNums(places)),
    placesTurned: [1, 2, 3, 4].map((i) => {
      const n = tableSeats(i).length;
      return f64s(placeNums(tablePlaces(frames[i], tableSeats(i), Array.from({ length: n }, (_, k) => n - 1 - k))));
    }),
    evenings: EVENINGS.map(evening),
    script: { evenings: EVENINGS, views: VIEWS_S, matrices: MATRICES.map((m) => (m ? Array.from(m) : null)) },
    nativeHere: nativeHere(),
    looks,
    stands: [stands.map((s) => `${s.key}|${s.res.id}|${s.res.name}|${lookStr(s.res.look)}|${s.st}`), f64s(stands.flatMap((s) => [...s.feet, s.yaw]))],
    seatTopByte: [0, 0.01, 0.025, 0.8, 1.234, 2, 3, NaN, -1].map(seatTopByte),
  };
}
