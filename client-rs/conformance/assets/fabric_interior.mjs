// A fabric building's own interior (src/world/interior/fabricInterior.js, fabricInteriorKit.js): grids from many
// footprints (axis and turned fronts, party walls), the plan of every pool from one storey to eight, its sides, and the
// RMB-shaped record with and without a cast (a synthetic donor record, so no ARENA2 is read); and interiorGlass.js on
// synthetic window walls. Matched by crates/dfo-scene/tests/fabric_interior.rs.
import './_worldpins.mjs';
import {
  fabricInteriorGrid,
  fabricInteriorPlan,
  fabricInteriorRecord,
  fabricSideOf,
  fabricPieceBox,
  fabricTurned,
} from '../../../src/world/interior/fabricInterior.js';
import { FURNITURE } from '../../../src/world/interior/fabricInteriorKit.js';
import {
  interiorWindowOf,
  windowGlassTexels,
  interiorGlassMask,
  glassMaskFromAlpha,
  glassTexelCount,
} from '../../../src/world/interior/interiorGlass.js';
import { fnv } from './_util.mjs';

const z0 = (v) => v + 0; // -0 to 0: the hashes compare values, not the sign of a zero
const nums = (a) => fnv(Float64Array.from(a.map(z0)));

/** The footprint cases: [pool, width m, depth m, storeys, party bits, normal, key]; sd fabric_interior.rs CASES. */
export const CASES = [
  ['house1', 3.2, 3.2, 1, 0, [0, -1], 11],
  ['house2', 3.2, 3.2, 3, 0, [0, -1], 12],
  ['house3', 3.2, 16, 4, 0, [0, -1], 13],
  ['tavern', 16, 13, 3, 0, [1, 0], 14],
  ['alchemist', 9.6, 12.8, 2, 0, [0, 1], 15],
  ['bank', 12, 9, 2, 2, [-1, 0], 16],
  ['mages', 16, 16, 5, 0, [0, -1], 17],
  ['library', 19, 12, 3, 8, [0, -1], 18],
  ['temple', 13, 19, 1, 0, [0, -1], 19],
  ['fighters', 6.4, 22, 8, 0, [0, -1], 20],
  ['general', 32, 40, 2, 0, [0, -1], 21],
  ['thieves', 7, 7, 2, 10, [0, -1], 22],
  ['house4', 10, 9, 3, 5, [0.6, -0.8], 23],
  ['weaponsmith', 6.4, 6.4, 6, 0, [0, -1], 24],
  ['pawn', 8, 11, 2, 1, [0, -1], 0x9e3779b9],
  ['clothing', 4.5, 9, 3, 4, [-0.28, 0.96], 26],
  ['gems', 6.5, 6.5, 1, 0, [0, -1], 27],
  ['armorer', 3.4, 7, 2, 0, [0, -1], 28],
  ['bookseller', 13, 6.4, 4, 3, [0, -1], 29],
  ['furniture', 9, 9, 2, 0, [0.8, 0.6], 30],
  ['house1', 9.6, 9.6, 3, 0, [0, -1], 31],
  ['house2', 6.4, 3.2, 2, 0, [0, -1], 32],
  ['tavern', 6.4, 6.4, 2, 0, [0, -1], 33],
  ['house3', 12.8, 6.4, 7, 15, [0, -1], 34],
  ['mages', 3.2, 6.4, 3, 0, [0, -1], 35],
];

/** A footprint: its door at (40, 60) on its front, the rectangle `w` along it and `d` in from it. */
export function footprint(w, d, n) {
  const door = [40, 60],
    t = [n[1], -n[0]];
  const p = (a, b) => [door[0] + t[0] * a - n[0] * b, door[1] + t[1] * a - n[1] * b];
  return { q: [p(-w / 2, 0), p(w / 2, 0), p(w / 2, d), p(-w / 2, d)], door };
}

/** The synthetic donor record: lights, carried and other markers, people. */
export function castOf(seed) {
  const f = (x, y, z, a, r, faction = 0, flags = 0) => ({
    position: seed * 10 + r,
    xPos: x,
    yPos: y,
    zPos: z,
    textureArchive: a,
    textureRecord: r,
    textureBitfield: (a << 7) | r,
    factionID: faction,
    flags,
  });
  return {
    blockFlatObjectRecords: [
      f(10, -40, 300, 210, 3),
      f(-20, -40, 100, 210, 13),
      f(5, 0, 5, 199, 4),
      f(15, 0, 25, 199, 19),
      f(1, 0, 2, 199, 8),
      f(7, -129, 70, 199, 11),
      f(8, 0, 90, 199, 18),
      f(30, 0, 40, 199, 4),
      f(0, 0, 0, 210, 3),
    ].slice(0, 4 + (seed % 6)),
    blockPeopleRecords: [
      f(100, 0, 200, 182, 1, 77, 2),
      f(110, 0, 210, 184, 4, 0, 0),
      f(-50, -129, 220, 182, 3, 12, 1),
      f(0, 0, 0, 175, 0, 0, 0),
    ].slice(0, seed % 5),
  };
}

const way = (w) =>
  w ? [w.kind, w.i, w.j, w.e ?? 0, w.s ?? 0, w.t ?? 0, ...(w.q ?? [0, 0]), ...(w.top ?? [0, 0]), w.room ?? 0] : null;

function planOut(plan) {
  return {
    set: plan.set,
    kind: plan.kind,
    want: plan.want,
    storeys: plan.storeys.map((st) => ({
      k: st.k,
      rooms: st.rooms.map((r) => [r.role, nums(r.cells.flat())]),
      roomOf: nums([...st.roomOf.entries()].sort().flatMap(([k, v]) => [...k.split(',').map(Number), v])),
      doorways: nums([...st.doorways.values()].flatMap((w) => [...w.a, ...w.b, w.from, w.to])),
      up: way(st.up),
      down: way(st.down),
      exit: st.exit,
      sides: plan.cells
        .flatMap(([i, j]) => [0, 1, 2, 3].map((s) => fabricSideOf(plan, st, i, j, s)))
        .map((k) => ({ exit: 'E', doorway: 'D', window: 'O', wall: 'W' })[k] ?? '-')
        .join(''),
    })),
  };
}

function flatNums(f) {
  return [f.xPos, f.yPos, f.zPos, f.textureArchive, f.textureRecord, f.textureBitfield, f.factionID, f.flags, f.position ?? 0, ...(f.castPos ?? [-1, -1, -1])];
}

function recordOut(r) {
  const o = r.block3dObjectRecords;
  return {
    counts: [o.length, r.blockFlatObjectRecords.length, r.blockSection3Records.length, r.blockPeopleRecords.length, r.blockDoorRecords.length],
    objects: nums(o.flatMap((m) => [m.modelIdNum, m.objectType, m.xPos, m.yPos, m.zPos, m.yRotation, m.xScale ?? 0, m.yScale ?? 0, m.zScale ?? 0])),
    ids: fnv(new TextEncoder().encode(o.map((m) => m.modelId).join(','))),
    flats: nums(r.blockFlatObjectRecords.flatMap(flatNums)),
    spawns: nums(r.blockSection3Records.flatMap((s) => [s.xPos, s.yPos, s.zPos, s.unknown1, s.unknown2, s.unknown3])),
    people: nums(r.blockPeopleRecords.flatMap(flatNums)),
    doors: nums(r.blockDoorRecords.flatMap((d) => [d.xPos, d.yPos, d.zPos, d.yRotation, d.openRotation, d.doorModelIndex, d.unknown, d.nullValue1])),
  };
}

/** A synthetic window wall and twin (sd fabric_interior.rs bitmaps). */
export function bitmaps(seed, W, H) {
  let a = seed >>> 0;
  const r = () => ((a = (Math.imul(a, 1103515245) + 12345) >>> 0) / 4294967296);
  const twin = new Uint8Array(W * H).map(() => Math.floor(r() * 90));
  const win = Uint8Array.from(twin);
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const i = y * W + x;
      if (x > 4 && x < 14 && y > 3 && y < 12) win[i] = 255;
      else if (x > 18 && x < 30 && y > 5 && y < 20) win[i] = 96 + ((x + y) % 14);
      else if (x > 33 && y > 22 && r() < 0.6) win[i] = 216;
      else if (r() < 0.03) win[i] = 255;
    }
  return { win: { width: W, height: H, data: win }, twin: { width: W, height: H, data: twin } };
}

export default async function () {
  const cases = CASES.map(([pool, w, d, storeys, party, n, key], c) => {
    const { q, door } = footprint(w, d, n);
    const grid = fabricInteriorGrid(q, door, n, party);
    const plan = fabricInteriorPlan({ key, pool, cells: grid.cells, blind: grid.blind, storeys });
    return {
      grid: { cells: nums(grid.cells.flat()), blind: grid.blind, quad: nums(grid.quad.flat()), n: grid.cells.length },
      plan: planOut(plan),
      bare: recordOut(fabricInteriorRecord(plan)),
      cast: recordOut(fabricInteriorRecord(plan, castOf(c))),
    };
  });
  const boxes = [];
  for (const id of Object.keys(FURNITURE).map(Number))
    for (const turn of [0, 512, 1024, 1536, -512, 300, 2048 + 512]) boxes.push(...fabricPieceBox(id, turn, 13.5, -7));
  const turned = [];
  for (const t of [-2048, -1536, -1024, -512, -256, 0, 255, 256, 512, 768, 1024, 1536, 3072]) turned.push(...fabricTurned(t, 3, -5));
  const archives = [];
  for (let a = -1; a < 520; a++) {
    const w = interiorWindowOf(a);
    archives.push(w ? w.record * 10 + w.twin : -1);
  }
  const glass = [];
  for (const [seed, W, H] of [[1, 40, 30], [2, 64, 64], [3, 20, 16], [4, 48, 33]]) {
    const { win, twin } = bitmaps(seed, W, H);
    const t1 = windowGlassTexels(win, twin),
      t2 = windowGlassTexels(win, null),
      t3 = windowGlassTexels(win, { width: W + 1, height: H, data: twin.data });
    const mask = interiorGlassMask(116, 2, win, (rec) => (rec === 1 ? twin : null));
    const none = interiorGlassMask(116, 1, win, () => twin);
    const alpha = glassMaskFromAlpha({ width: W, height: H, colors: Uint8Array.from({ length: W * H * 4 }, (_, i) => (i * 37) & 255) });
    glass.push({
      paired: fnv(t1),
      alone: fnv(t2),
      mismatched: fnv(t3),
      mask: mask ? [fnv(Uint8Array.from(mask.colors)), glassTexelCount(mask)] : null,
      none: none === null,
      alpha: fnv(Uint8Array.from(alpha.colors)),
    });
  }
  return { cases, boxes: nums(boxes), turned: nums(turned), archives, glass };
}
