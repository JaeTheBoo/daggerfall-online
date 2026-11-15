// DRESSING: Daggerfall reuses its blocks, so 74 dungeons share a block with another and a player walks the same floor
// twice. Dressing stands a few more of the dungeon's own decorative flats in each block - its skulls, roots, stones and
// statues, never a light, a container, treasure or a person - at spots its layout left bare, so two dungeons that share
// a block look different. The set is the dungeon's own: only the decorative records its blocks already use, and only
// those its layout stands on a floor (a hanging chain or a stalactite stays where Daggerfall hung it). Dressing gives
// its flats no body, so it never blocks a way; it still keeps clear of every door, marker, mover, fire and flat, and of
// water, and it stands against a wall with the way past it open. Pure: the collider's answers are handed in.
import { RDB_SIDE } from '../rdbLayout.js';
import { isPalaceLayout, isBorderBlock, blockWaterY, enemyMarks, itemMarks, dungeonStart } from './dungeonFires.js';
import { laneRandom, dungeonLaneSeed } from './plan/seedLanes.js';

/** The archives whose flats are scenery, by their art: Art (202), Buildings (203), Death (206), Misc (211), Outdoor
 *  (212), Plants (213), cave formations (300), and the dungeon flats of 100 and the rain forest's 500. Never the
 *  lights (210), a person, an animal, containers, treasure, books, tools or anything else that reads as a thing to take. */
export const DRESS_ARCHIVES = Object.freeze([100, 202, 203, 206, 211, 212, 213, 300, 500]);
const DRESS_SET = new Set(DRESS_ARCHIVES);

/** The law's measures (m). */
export const DRESS = Object.freeze({
  perBlock: 3, // at most this many a block
  gridM: 1.6, // the candidates' grid: a quarter of Daggerfall's 6.4 m cell, so a candidate stands 0.8 m off each cell edge
  tries: 120, // spots asked a block, at most
  spacingM: 5, // between two dressings
  doorM: 3, // from every door
  markerM: 2, // from every foe, item, quest and start marker on its storey
  startM: 8, // from the way in
  fireM: 3, // from every fire
  flatM: 1.5, // from every flat the layout stands
  moverM: 1.5, // from every mover or other piece that is not the dungeon's mesh
  clearM: 0.6, // no wall nearer than this on any bearing: the flat's width stays out of the rock
  wallM: 1.6, // a wall this near on one bearing...
  wayM: 2.4, // ...and the way past it open this far on the other side
  ceilingM: 12, // a ceiling within this far: inside
  flatNy: 0.95, // a floor this flat
  dryM: 0.3, // over the block's water
  standM: 2, // a record "stands" where its flats' centres are this near the floor, and nearer it than the ceiling
  storeyM: 6,
});

const d2 = (a, b) => (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2;
const flat2 = (a, b) => (a[0] - b[0]) ** 2 + (a[2] - b[2]) ** 2;
const AXES = Object.freeze([
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
]);

/** A scenery flat of the layout's: a decorative archive, no action, not a person. */
export const isDressFlat = (f) => !!f && DRESS_SET.has(f.archive) && !f.action && !f.npc;

/**
 * The dungeon's dressing set: each decorative record its blocks use, with how often, kept only where most of its flats
 * stand - their centre within DRESS.standM over a floor and nearer it than the ceiling. `gap(p, up)` answers the
 * distance from a point to the dungeon's mesh straight down (`up` false) or up (Infinity for none). Answers
 * `[{ archive, record, n }]` in a fixed order.
 */
export function dressPalette(blocks, gap) {
  const tally = new Map();
  for (const b of blocks ?? []) {
    for (const f of b?.layout?.flats ?? []) {
      if (!isDressFlat(f)) continue;
      const key = `${f.archive}_${f.record}`;
      const t = tally.get(key) ?? { archive: f.archive, record: f.record, n: 0, stood: 0 };
      t.n++;
      const at = [f.x + b.originX, f.y, f.z + b.originZ];
      const down = gap(at, false);
      if (down <= DRESS.standM && down < gap(at, true)) t.stood++;
      tally.set(key, t);
    }
  }
  return [...tally.values()]
    .filter((t) => t.stood * 2 > t.n)
    .sort((a, b) => a.archive - b.archive || a.record - b.record)
    .map(({ archive, record, n }) => ({ archive, record, n }));
}

/** THE COLLIDER'S ANSWERS for the law: `floor(p)` the fire law's own; `gap(p, up)` dressPalette's; `wall(p, dx, dz, m)` the distance to the dungeon's
 *  mesh along a bearing at chest height (Infinity past `m`); `ceiling(p)` whether one is within DRESS.ceilingM;
 *  `pieces` the boxes of every piece that is not the dungeon's mesh. */
export function colliderDressProbe(collider, floor) {
  const only = { only: ['dungeon'] };
  return {
    floor,
    gap: (p, up) => collider.raycast(p, [0, up ? 1 : -1, 0], DRESS.ceilingM, only),
    wall: (p, dx, dz, m) => collider.raycast([p[0], p[1] + 0.9, p[2]], [dx, 0, dz], m, only),
    ceiling: (p) => Number.isFinite(collider.raycast([p[0], p[1] + 0.2, p[2]], [0, 1, 0], DRESS.ceilingM, only)),
    pieces: collider.bucketBoxes?.({ skip: ['dungeon'] }) ?? [],
  };
}

/** Does a box reach into the disc of `r` round a floor point, up to a body's height over it? */
const boxNear = (b, p, r) => {
  if (b.max[1] < p[1] - 0.25 || b.min[1] > p[1] + 2.5) return false;
  const dx = Math.max(b.min[0] - p[0], 0, p[0] - b.max[0]),
    dz = Math.max(b.min[2] - p[2], 0, p[2] - b.max[2]);
  return dx * dx + dz * dz < r * r;
};

/**
 * The dressing: for each block that may hold it (not a border block, not a palace), its storeys' grid points asked in
 * the block's own lane's order until DRESS.perBlock stand, each a record of `palette` drawn by its weight. `doors` and
 * `fires` in the dungeon's frame. Answers `[{ block, archive, record, at: [x, footY, z] }]`.
 */
export function dressingPlan({ plan, blocks, palette, probe, doors = [], fires = [] }) {
  if (!palette?.length || !probe || isPalaceLayout(blocks)) return [];
  const markers = [...enemyMarks(blocks), ...itemMarks(blocks)];
  const start = dungeonStart(blocks);
  const flats = (blocks ?? []).flatMap((b) => (b?.layout?.flats ?? []).map((f) => [f.x + b.originX, f.y, f.z + b.originZ]));
  const weight = palette.reduce((s, p) => s + p.n, 0);
  const out = [];
  (blocks ?? []).forEach((b, bi) => {
    const lay = b?.layout;
    if (!lay || lay.castleBlock || isBorderBlock(b.name)) return;
    const water = blockWaterY(lay);
    const storeys = [];
    for (const y of (lay.markers ?? []).map((m) => m.y).sort((a, c) => a - c))
      if (!storeys.length || y - storeys[storeys.length - 1] >= DRESS.storeyM) storeys.push(y);
    if (!storeys.length) storeys.push(0);
    const n = Math.floor(RDB_SIDE / DRESS.gridM),
      pad = (RDB_SIDE - (n - 1) * DRESS.gridM) / 2;
    const cands = [];
    for (const y of storeys)
      for (let gz = 0; gz < n; gz++)
        for (let gx = 0; gx < n; gx++) cands.push([b.originX + pad + gx * DRESS.gridM, y, b.originZ + pad + gz * DRESS.gridM]);
    const r = laneRandom(dungeonLaneSeed(plan, 'dressing', bi));
    for (let i = cands.length - 1; i > 0; i--) {
      const j = Math.floor(r.next() * (i + 1));
      [cands[i], cands[j]] = [cands[j], cands[i]];
    }
    const mine = [];
    for (let k = 0; k < Math.min(DRESS.tries, cands.length) && mine.length < DRESS.perBlock; k++) {
      const pos = dressSpot(cands[k], { probe, water, doors, fires, markers, start, flats, taken: [...out.map((o) => o.at), ...mine] });
      if (pos) mine.push(pos);
    }
    for (const at of mine) {
      let pick = r.next() * weight,
        p = palette[0];
      for (const q of palette) {
        p = q;
        pick -= q.n;
        if (pick < 0) break;
      }
      out.push({ block: bi, archive: p.archive, record: p.record, at });
    }
  });
  return out;
}

/** One candidate's floor spot, or null where any rule refuses it. */
export function dressSpot(at, { probe, water = -Infinity, doors = [], fires = [], markers = [], start = null, flats = [], taken = [] }) {
  const f = probe.floor(at);
  if (!f || !Number.isFinite(f.y) || !(f.ny > DRESS.flatNy)) return null;
  const pos = [at[0], f.y, at[2]];
  if (pos[1] < water + DRESS.dryM) return null;
  const near = (list, m) => list.some((q) => d2(q, pos) < m * m);
  const nearOnStorey = (list, m) => list.some((q) => flat2(q, pos) < m * m && Math.abs(q[1] - pos[1]) < DRESS.storeyM);
  if (near(doors, DRESS.doorM) || near(fires, DRESS.fireM) || nearOnStorey(markers, DRESS.markerM)) return null;
  if (start && d2(start, pos) < DRESS.startM * DRESS.startM) return null;
  if (nearOnStorey(flats, DRESS.flatM) || near(taken, DRESS.spacingM)) return null;
  if ((probe.pieces ?? []).some((b) => boxNear(b, pos, DRESS.moverM))) return null;
  if (!probe.ceiling(pos)) return null;
  if (AXES.some(([dx, dz]) => probe.wall(pos, dx, dz, DRESS.clearM) < DRESS.clearM)) return null;
  // against a wall, with the way past it open
  const against = AXES.some(([dx, dz]) => probe.wall(pos, dx, dz, DRESS.wallM) < DRESS.wallM && !(probe.wall(pos, -dx, -dz, DRESS.wayM) < DRESS.wayM));
  return against ? pos : null;
}
