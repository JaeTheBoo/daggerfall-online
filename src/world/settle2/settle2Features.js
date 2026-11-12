// @ts-check
// A WORLD 2.0 TOWN'S FEATURES - its wall and gates, its yards' low walls and its doors' paths,
// its terraces' retaining walls and stairs, its well and stalls, its docks, bridges and stilt platforms, and its culture's
// props (settle2DressModels.js) - as models of the shells' lane (settle2Shell.js): kind 1 to 6 in the id's top bits, the
// shape in the rest, so a model is a pure function of its shape. Each kind's fields are the generator's
// (gen2/settle/settlementGen.js, stage G), read and never changed. A feature's frame is a building's: -z its `dir`, y up
// from its anchor. Daggerfall's own pictures: the city walls' stone (TEXTURE.117, swapped by climate), the planks of
// TEXTURE.171, a roof of TEXTURE.169 and a stall's cloth, the culture's.
import { MeshBuilder } from '../detStandIns.js';
import { registerCustomModelFamily } from '../customModels.js';
import { SETTLE2_SHELL_MODEL, SETTLE2_CODE_BITS, SETTLE2_KINDS, SETTLE2_STEP_M, SHELL_ROOF, isShellId, shellModel } from './settle2Shell.js';
import { TERRAIN_SIZE } from '../terrain/terrainSampler.js';
import { PAD_MARGIN_M, STAIR_M } from '../gen2/padLaw.js';
import { dressShapeOf, dressModel, STYLE_FEATURE_LOOK, STALL_CLOTH } from './settle2DressModels.js';

const PIXEL_M = TERRAIN_SIZE, STEP = SETTLE2_STEP_M, KIND = 1 << SETTLE2_CODE_BITS;
/** The feature kinds' places in the lane. */
export const FEATURE_KIND = Object.freeze({ wall: 1, gate: 2, retaining: 3, stairs: 4, prop: 5, deck: 6 });
const PROP = Object.freeze({ well: 0, stall: 1, dress: 2 }), DECK = Object.freeze({ dock: 0, bridge: 1, platform: 2, path: 3 }), LOW = 1 << 15;
const STONE = Object.freeze([117, 0]), SLIT = Object.freeze([117, 1]), DARK = Object.freeze([117, 2]), PLANK = Object.freeze([171, 3]), WATER = Object.freeze([0, 79]);
/** A wall's thickness, a gate's opening and its towers' side, a stair's tread and width, metres. */
export const FEATURE_M = Object.freeze({ wall: 1.2, yard: 0.5, path: 1.4, opening: 4.5, tower: 3, tread: STAIR_M.tread, rise: STAIR_M.rise, stair: 1.6, foot: 1, clear: 4.2 });

const stepsOf = (metres, max) => Math.max(0, Math.min(max, Math.round(metres / STEP)));
const signed = (metres, step, half) => Math.max(-half + 1, Math.min(half - 1, Math.round(metres / step))) + half;
const idOf = (kind, code) => SETTLE2_SHELL_MODEL + kind * KIND + code;
/** A wall's length and height; `low`, a yard's wall: no merlons, half as thick. */
export const wallId = (len, tall, low = false) => idOf(FEATURE_KIND.wall, stepsOf(len, 255) | (stepsOf(tall, 127) << 8) | (low ? LOW : 0));
/** A gate's height and the clear height under its lintel. */
export const gateId = (tall, clear) => idOf(FEATURE_KIND.gate, stepsOf(tall, 127) | (stepsOf(clear, 63) << 7));
/** A terrace's retaining ring: its pad's width and depth and the drop it holds; `flush`, its front drawn back to its
 *  building's face, where its door's stair needs the margin's room. */
export const retainingId = (w, depth, drop, flush = false) => idOf(FEATURE_KIND.retaining, stepsOf(w, 127) | (stepsOf(depth, 127) << 7) | (stepsOf(drop, 63) << 14) | ((flush ? 1 : 0) << 20));
/** A stair: its rise (signed, sixteenths of a metre - up away from the door where the street stands higher), its treads
 *  (0: as many as its rise asks), whether it starts at its sill (a plinth's door) or past a terrace's pad, and its tread
 *  (centimetres): the generator's own count and run, so the stair's foot is where its path begins. */
export const stairsId = (rise, treads = 0, start = PAD_MARGIN_M, tread = FEATURE_M.tread) =>
  idOf(FEATURE_KIND.stairs, signed(rise, 1 / 16, 1024) | (Math.max(0, Math.min(127, treads)) << 11) | ((start > 0 ? 0 : 1) << 18) | (Math.max(0, Math.min(63, Math.round(tread * 100))) << 19));
/** A prop: a well (its roof's picture) or a stall (its cloth's, STALL_CLOTH). */
export const propId = (sub, roofRec = 0) => idOf(FEATURE_KIND.prop, sub | ((roofRec & 3) << 2));
/** A culture's prop (settle2DressModels.js dressCode: its kind, footing and variant), the prop's third sub. */
export const dressId = (code) => idOf(FEATURE_KIND.prop, PROP.dress | (code << 2));
/** A deck: a dock, a bridge or a platform - its length, width, rise end to end and its piles' depth. */
export const deckId = (sub, len, wide, rise, piles) => idOf(FEATURE_KIND.deck, sub | (stepsOf(len, 255) << 2) | (stepsOf(wide, 63) << 10) | (signed(rise, 0.25, 64) << 16) | (stepsOf(piles, 31) << 23));
/** Every model of the lane: a shell or a feature. @param {number} id */
export const isSettle2ModelId = (id) => id >= SETTLE2_SHELL_MODEL && id < SETTLE2_SHELL_MODEL + SETTLE2_KINDS * KIND;
/** A feature id's kind and shape, or null. @param {number} id */
export function featureShapeOf(id) {
  if (!isSettle2ModelId(id) || isShellId(id)) return null;
  const k = Math.floor((id - SETTLE2_SHELL_MODEL) / KIND), code = id - SETTLE2_SHELL_MODEL - k * KIND;
  if (k === FEATURE_KIND.wall) return { kind: code & LOW ? 'yard' : 'wall', len: (code & 255) * STEP, tall: ((code >> 8) & 127) * STEP };
  if (k === FEATURE_KIND.gate) return { kind: 'gate', tall: (code & 127) * STEP, clear: ((code >> 7) & 63) * STEP };
  if (k === FEATURE_KIND.retaining) return { kind: 'retaining', w: (code & 127) * STEP, d: ((code >> 7) & 127) * STEP, drop: ((code >> 14) & 63) * STEP, flush: ((code >> 20) & 1) === 1 };
  if (k === FEATURE_KIND.stairs) return { kind: 'stairs', rise: ((code & 2047) - 1024) / 16, treads: (code >> 11) & 127, sill: ((code >> 18) & 1) === 1, tread: ((code >> 19) & 63) / 100 };
  if (k === FEATURE_KIND.prop) return (code & 3) === PROP.dress ? dressShapeOf(code >> 2) : { kind: (code & 3) === PROP.well ? 'well' : 'stall', roofRec: (code >> 2) & 3 };
  const sub = ['dock', 'bridge', 'platform', 'path'][code & 3];
  return { kind: sub, len: ((code >> 2) & 255) * STEP, wide: ((code >> 10) & 63) * STEP, rise: (((code >> 16) & 127) - 64) * 0.25, piles: ((code >> 23) & 31) * STEP };
}

/** A box from (x0, y0, z0) to (x1, y1, z1): its faces out, its pictures a 1.6 x 3.2 m wall's (TEXTURE's 64 x 128). */
function slab(builder, tex, x0, y0, z0, x1, y1, z1, top = tex) {
  const toU = (a) => a / 1.6, toV = (a) => a / 3.2, point = (x, y, z) => [x, y, z];
  const uv = (w, height) => [[0, -toV(height)], [toU(w), -toV(height)], [toU(w), 0], [0, 0]];
  builder.quad(tex, point(x1, y0, z0), point(x0, y0, z0), point(x0, y1, z0), point(x1, y1, z0), [0, 0, -1], uv(x1 - x0, y1 - y0));
  builder.quad(tex, point(x0, y0, z1), point(x1, y0, z1), point(x1, y1, z1), point(x0, y1, z1), [0, 0, 1], uv(x1 - x0, y1 - y0));
  builder.quad(tex, point(x1, y0, z1), point(x1, y0, z0), point(x1, y1, z0), point(x1, y1, z1), [1, 0, 0], uv(z1 - z0, y1 - y0));
  builder.quad(tex, point(x0, y0, z0), point(x0, y0, z1), point(x0, y1, z1), point(x0, y1, z0), [-1, 0, 0], uv(z1 - z0, y1 - y0));
  builder.quad(top, point(x0, y1, z0), point(x0, y1, z1), point(x1, y1, z1), point(x1, y1, z0), [0, 1, 0], [[0, 0], [0, toU(z1 - z0)], [toU(x1 - x0), toU(z1 - z0)], [toU(x1 - x0), 0]]);
}
/** A plank deck from z 0 at y 0 to z -len at y rise, `wide` across, a hand thick; its rails where `rails`. */
function deck(builder, len, wide, rise, rails) {
  const half = wide / 2, thick = 0.3, n = [0, len, rise], length = Math.sqrt(len * len + rise * rise), up = [0, n[1] / length, n[2] / length];
  builder.quad(PLANK, [-half, 0, 0], [half, 0, 0], [half, rise, -len], [-half, rise, -len], up, [[0, 0], [wide / 1.6, 0], [wide / 1.6, len / 1.6], [0, len / 1.6]]);
  builder.quad(PLANK, [half, -thick, 0], [-half, -thick, 0], [-half, rise - thick, -len], [half, rise - thick, -len], [0, -up[1], -up[2]], [[0, 0], [wide / 1.6, 0], [wide / 1.6, len / 1.6], [0, len / 1.6]]);
  for (const x of [-half, half]) builder.quad(PLANK, [x, -thick, 0], [x, -thick, -len], [x, rise, -len], [x, 0, 0], [Math.sign(x), 0, 0], [[0, 0], [len / 1.6, 0], [len / 1.6, -0.1], [0, -0.1]]);
  if (rails) for (const x of [-half, half - 0.15]) for (let k = 0; k < Math.max(1, Math.round(len / 3)); k++) {
    const z0 = -(len * k) / Math.max(1, Math.round(len / 3)), z1 = -(len * (k + 1)) / Math.max(1, Math.round(len / 3)), y = (rise * -z0) / len;
    slab(builder, PLANK, x, y, z1, x + 0.15, y + 0.9, z0);
  }
}
/** Piles every few metres along a deck's sides, from under it to `deep` below its start. */
function piles(builder, len, wide, rise, deep) {
  const n = Math.max(1, Math.round(len / 4));
  for (let k = 0; k <= n; k++) for (const x of [-wide / 2 + 0.2, wide / 2 - 0.2]) {
    const z = -(len * k) / n, y = (rise * k) / n;
    slab(builder, PLANK, x - 0.15, -deep - 0.5, z - 0.15, x + 0.15, y - 0.3, z + 0.15);
  }
}
/** A stair down (or up) `rise` metres from y 0 at z `from`, out along -z, every tread under a body's step.
 *  @param {any} mb @param {readonly number[]} tex @param {number} rise @param {number} from @param {number} [wide] */
/** A stair's treads down from `from` (-z out from its door). @param {any} builder @param {any} tex @param {number} rise @param {number} from @param {number} [wide] @param {number} [treads] @param {number} [tread] */
function stair(builder, tex, rise, from, wide = FEATURE_M.stair, treads = 0, tread = FEATURE_M.tread) {
  const n = Math.max(1, treads, Math.ceil(Math.abs(rise) / FEATURE_M.rise)), riseEach = rise / n, low = Math.min(0, -rise) - 0.5, run = tread > 0 ? tread : FEATURE_M.tread;
  for (let i = 1; i <= n; i++) slab(builder, tex, -wide / 2, low, from - i * run, wide / 2, -riseEach * i, from - (i - 1) * run);
}

/** A feature's model (dfMeshToModel's shape, metres), or null. @param {number} id */
export function featureModel(id) {
  const shape = featureShapeOf(id);
  if (!shape) return null;
  if (shape.kind === 'dress') return dressModel(/** @type {any} */ (shape));
  const builder = new MeshBuilder(), sizes = FEATURE_M;
  if (shape.kind === 'wall') {   // a length along x, its base at y 0, merlons on its top
    const half = shape.len / 2, halfThick = sizes.wall / 2;
    slab(builder, STONE, -half, 0, -halfThick, half, shape.tall, halfThick, DARK);
    for (let x = -half + 0.5; x + 1 <= half; x += 2) slab(builder, STONE, x, shape.tall, -halfThick, x + 1, shape.tall + 0.8, halfThick, DARK);
  } else if (shape.kind === 'yard') {   // a yard's low wall: a length along x, its base at y 0, a dark coping
    slab(builder, STONE, -shape.len / 2, 0, -sizes.yard / 2, shape.len / 2, shape.tall, sizes.yard / 2, DARK);
  } else if (shape.kind === 'path') {   // a door's path: flags from z 0 at y 0 out to z -len at y rise, its skirt to `piles` down
    const half = shape.wide / 2, slope = Math.sqrt(shape.len * shape.len + shape.rise * shape.rise), up = [0, shape.len / slope, shape.rise / slope], low = Math.min(0, shape.rise) - shape.piles;
    builder.quad(STONE, [-half, 0, 0], [half, 0, 0], [half, shape.rise, -shape.len], [-half, shape.rise, -shape.len], up, [[0, 0], [shape.wide / 1.6, 0], [shape.wide / 1.6, shape.len / 1.6], [0, shape.len / 1.6]]);
    for (const x of [-half, half]) builder.quad(DARK, [x, low, 0], [x, low, -shape.len], [x, shape.rise, -shape.len], [x, 0, 0], [Math.sign(x), 0, 0], [[0, 0], [shape.len / 1.6, 0], [shape.len / 1.6, 1], [0, 1]]);
    builder.quad(DARK, [half, low, -shape.len], [-half, low, -shape.len], [-half, shape.rise, -shape.len], [half, shape.rise, -shape.len], [0, 0, -1], [[0, 0], [shape.wide / 1.6, 0], [shape.wide / 1.6, 1], [0, 1]]);
  } else if (shape.kind === 'gate') {   // two towers either side of an opening along z, a lintel over it
    const halfOpening = sizes.opening / 2, w = sizes.tower, halfTower = w / 2;
    for (const side of [-1, 1]) slab(builder, SLIT, side > 0 ? halfOpening : -halfOpening - w, 0, -halfTower, side > 0 ? halfOpening + w : -halfOpening, shape.tall + 1.5, halfTower, DARK);
    slab(builder, STONE, -halfOpening, shape.clear, -halfTower, halfOpening, shape.tall, halfTower, DARK);
  } else if (shape.kind === 'retaining') {   // a ring at the pad's edge, its top the pad's, open before the door
    const halfW = shape.w / 2, halfD = shape.d / 2, thick = 0.4, gap = sizes.stair / 2 + 0.2, y0 = -shape.drop - 0.5, front = shape.flush ? -halfD + PAD_MARGIN_M : -halfD;
    slab(builder, DARK, -halfW - thick, y0, halfD, halfW + thick, 0, halfD + thick);
    slab(builder, DARK, halfW, y0, front - thick, halfW + thick, 0, halfD);
    slab(builder, DARK, -halfW - thick, y0, front - thick, -halfW, 0, halfD);
    slab(builder, DARK, -halfW, y0, front - thick, -gap, 0, front);
    slab(builder, DARK, gap, y0, front - thick, halfW, 0, front);
  } else if (shape.kind === 'stairs') {
    stair(builder, DARK, shape.rise, shape.sill ? 0 : -PAD_MARGIN_M, FEATURE_M.stair, shape.treads, shape.tread);
  } else if (shape.kind === 'well') {   // a stone ring with its water, two posts and a roof
    builder.cylinderY(STONE, [0, -0.3, 0], 1.1, 1.2, 8, 1.6);
    builder.quad(WATER, [-0.7, 0.92, -0.7], [-0.7, 0.92, 0.7], [0.7, 0.92, 0.7], [0.7, 0.92, -0.7], [0, 1, 0]);
    for (const x of [-1, 0.85]) slab(builder, PLANK, x, 0.9, -0.08, x + 0.15, 2.6, 0.08);
    for (const side of [-1, 1]) builder.quad([SHELL_ROOF, shape.roofRec], [-1.3, 2.4, side * 1.3], [1.3, 2.4, side * 1.3], [1.3, 3.1, 0], [-1.3, 3.1, 0], [0, 0.88, side * 0.47]);
  } else if (shape.kind === 'stall') {   // a counter facing -z, four posts and an awning
    slab(builder, PLANK, -1.2, 0, -0.5, 1.2, 1, 0.4);
    for (const [x, z] of [[-1.2, -0.6], [1.05, -0.6], [-1.2, 1.2], [1.05, 1.2]]) slab(builder, PLANK, x, 0, z, x + 0.15, 2.4, z + 0.15);
    builder.sheet(STALL_CLOTH[shape.roofRec], [-1.4, 2.2, -0.9], [1.4, 2.2, -0.9], [1.4, 2.6, 1.5], [-1.4, 2.6, 1.5], [0, 0.99, -0.16], [[0, 0], [2, 0], [2, 1.5], [0, 1.5]]);
  } else if (shape.kind === 'platform') {   // a stilt house's deck under its footprint and out before its door, legs, a stair down
    const halfW = shape.wide / 2, halfD = shape.len / 2, out = 1.2;
    slab(builder, PLANK, -halfW, -0.25, -halfD - out, halfW, 0, halfD + 0.2);
    const legsX = Math.max(2, Math.round(shape.wide / 3) + 1), legsZ = Math.max(2, Math.round(shape.len / 3) + 1);
    for (let i = 0; i < legsX; i++) for (let j = 0; j < legsZ; j++) {
      if (i > 0 && i < legsX - 1 && j > 0 && j < legsZ - 1) continue;
      const x = -halfW + 0.15 + ((shape.wide - 0.3) * i) / (legsX - 1), z = -halfD + (shape.len * j) / (legsZ - 1);
      slab(builder, PLANK, x - 0.15, -shape.piles - 0.3, z - 0.15, x + 0.15, -0.25, z + 0.15);
    }
    stair(builder, PLANK, shape.piles, -halfD - out, 1.4);
  } else {   // a dock or a bridge: its deck from its anchor out along -z, piles under it, a bridge's rails
    deck(builder, shape.len, shape.wide, shape.rise, shape.kind === 'bridge');
    piles(builder, shape.len, shape.wide, shape.rise, shape.piles);
  }
  return builder.build();
}
/** Every model of the lane, a shell's or a feature's. @param {number} id */
export const settle2Model = (id) => (isShellId(id) ? shellModel(id) : featureModel(id));
let _installed = false;
/** The lane's family, once: solid, its pictures swapped for the climate as a block's are. */
export function installSettle2Models() {
  if (_installed) return;
  _installed = true;
  registerCustomModelFamily({ owns: isSettle2ModelId, build: settle2Model, keep: 384, climateFree: false });
}

const unit = (vector) => { const length = Math.sqrt(vector[0] * vector[0] + vector[1] * vector[1]) || 1; return [vector[0] / length, vector[1] / length]; };
const dist2 = (a, b) => (a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]);
/**
 * A TOWN'S FEATURES PLACED: each `{ kind, id, at: [x, y] world pixels, z: metres over the sea, dir: map }` - the model's
 * anchor and its frame's -z - and each field's four corners (`fields`, world pixels: its long side along `dir`). The wall runs ring point to ring point,
 * cut where a gate stands; a gate, a retaining ring, a stair and a platform take their building's level and way; a dock
 * and a bridge stand over the water, their piles to its bed. `ground(x, y)` and `water(x, y)` the town's region's.
 * @param {any} town @param {(x: number, y: number) => number} ground @param {(x: number, y: number) => any} water
 */
export function settle2Features(town, ground, water) {
  const out = [], fields = [], at = (b) => `${b.at.x},${b.at.y}`, byAt = new Map(town.buildings.map((b) => [at(b), b]));
  const byDoor = new Map(town.buildings.filter((b) => b.doors[0]).map((b) => [`${b.doors[0].x},${b.doors[0].y}`, b]));
  const gates = town.features.filter((feature) => feature.kind === 'gate'), metresBetween = (a, b) => Math.sqrt(dist2(a, b)) * PIXEL_M;
  const look = STYLE_FEATURE_LOOK[town.style] ?? { wellRoof: 0, cloth: 0 };   // its culture's well roof and stall cloth
  for (const feature of town.features) {
    if (feature.kind === 'wall') {
      for (let i = 0; i < feature.pts.length - (feature.closed === false ? 1 : 0); i++) {   // a run left open at the water ends there
        const a = feature.pts[i], b = feature.pts[(i + 1) % feature.pts.length], len = metresBetween(a, b), runDirection = unit([b[0] - a[0], b[1] - a[1]]);
        // the run's pieces between the gates on it (each gate cut its towers' width, less a hand the towers overlap)
        const cut = [];
        for (const gate of gates) {
          const along = ((gate.at[0] - a[0]) * runDirection[0] + (gate.at[1] - a[1]) * runDirection[1]) * PIXEL_M, off = Math.abs((gate.at[0] - a[0]) * -runDirection[1] + (gate.at[1] - a[1]) * runDirection[0]) * PIXEL_M;
          if (off < 8 && along > -6 && along < len + 6) cut.push([along - FEATURE_M.opening / 2 - FEATURE_M.tower + 0.5, along + FEATURE_M.opening / 2 + FEATURE_M.tower - 0.5]);
        }
        let from = 0;
        for (const [cutFrom, cutTo] of [...cut.sort((cutA, cutB) => cutA[0] - cutB[0]), [len, len]]) {
          if (cutFrom - from > 0.5) out.push(wallPiece(a, runDirection, from, Math.min(cutFrom, len), feature.height, ground));
          from = Math.max(from, cutTo);
        }
      }
    } else if (feature.kind === 'yard') {
      for (let i = 0; i + 1 < feature.pts.length; i++) {
        const a = feature.pts[i], b = feature.pts[i + 1];
        out.push(wallPiece(a, unit([b[0] - a[0], b[1] - a[1]]), 0, metresBetween(a, b), feature.height, ground, true));
      }
    } else if (feature.kind === 'path') {
      const span = [0, 0.5, 1].map((k) => ground(feature.at[0] + (feature.dir[0] * feature.length * k) / PIXEL_M, feature.at[1] + (feature.dir[1] * feature.length * k) / PIXEL_M));
      out.push({ kind: 'path', id: deckId(DECK.path, feature.length, FEATURE_M.path, feature.rise, feature.level - Math.min(...span) + 0.3), at: feature.at, z: feature.level, dir: feature.dir });
    } else if (feature.kind === 'gate') {
      const across = [-feature.dir[1], feature.dir[0]], towerReach = (FEATURE_M.opening / 2 + FEATURE_M.tower) / PIXEL_M, groundHeights = [-1, 0, 1].map((k) => ground(feature.at[0] + across[0] * towerReach * k, feature.at[1] + across[1] * towerReach * k));
      const base = Math.min(...groundHeights) - FEATURE_M.foot, wall = town.features.find((w) => w.kind === 'wall')?.height ?? 6;
      out.push({ kind: 'gate', id: gateId(Math.max(...groundHeights) + wall - base, groundHeights[1] - base + FEATURE_M.clear), at: feature.at, z: base, dir: feature.dir });
    } else if (feature.kind === 'retaining') {
      const b = byAt.get(`${feature.at[0]},${feature.at[1]}`);
      if (b) out.push({ kind: 'retaining', id: retainingId(b.footprint[0] + 2 * PAD_MARGIN_M, b.footprint[1] + 2 * PAD_MARGIN_M, feature.height, !!feature.flush), at: feature.at, z: b.ground.level, dir: feature.dir });
    } else if (feature.kind === 'stairs') {
      const b = byDoor.get(`${feature.at[0]},${feature.at[1]}`);
      if (b) out.push({ kind: 'stairs', id: stairsId(feature.rise, feature.treads ?? 0, feature.start ?? PAD_MARGIN_M, feature.tread ?? FEATURE_M.tread), at: feature.at, z: b.ground.level, dir: feature.dir });
    } else if (feature.kind === 'platform') {
      const b = byAt.get(`${feature.at[0]},${feature.at[1]}`);
      if (b) out.push({ kind: 'platform', id: deckId(DECK.platform, feature.size[1], feature.size[0] + 0.4, 0, feature.stilts), at: feature.at, z: feature.level, dir: b.at.dir });
    } else if (feature.kind === 'well') {
      out.push({ kind: 'well', id: propId(PROP.well, look.wellRoof), at: feature.at, z: feature.level, dir: [0, 1] });
    } else if (feature.kind === 'stall') {
      out.push({ kind: 'stall', id: propId(PROP.stall, look.cloth), at: feature.at, z: ground(feature.at[0], feature.at[1]), dir: feature.dir });
    } else if (feature.kind === 'dock') {
      const span = [0, 6, 12, 18, feature.length].map((metres) => [feature.at[0] + (feature.dir[0] * metres) / PIXEL_M, feature.at[1] + (feature.dir[1] * metres) / PIXEL_M]);
      const level = Math.max(ground(feature.at[0], feature.at[1]), ...span.map((point) => (water(point[0], point[1])?.surface ?? -Infinity) + 0.6)), bed = Math.min(...span.map((point) => ground(point[0], point[1])));
      out.push({ kind: 'dock', id: deckId(DECK.dock, feature.length, 3, 0, level - bed + 0.5), at: feature.at, z: level, dir: feature.dir });
    } else if (feature.kind === 'bridge') {
      const len = metresBetween(feature.from, feature.to), dir = unit([feature.to[0] - feature.from[0], feature.to[1] - feature.from[1]]), mid = [(feature.from[0] + feature.to[0]) / 2, (feature.from[1] + feature.to[1]) / 2];
      const over = (water(mid[0], mid[1])?.surface ?? -Infinity) + 0.6, z0 = Math.max(ground(feature.from[0], feature.from[1]), over), z1 = Math.max(ground(feature.to[0], feature.to[1]), over);
      const road = town.roads.reduce((best, candidate) => { const nearest = Math.min(...candidate.pts.map((point) => dist2(point, mid))); return nearest < best.d ? { d: nearest, r: candidate } : best; }, { d: Infinity, r: null }).r;
      out.push({ kind: 'bridge', id: deckId(DECK.bridge, len + 1, (road?.width ?? 3) + 1, z1 - z0, Math.max(z0, z1) - ground(mid[0], mid[1]) + 0.5), at: [feature.from[0] - (dir[0] * 0.5) / PIXEL_M, feature.from[1] - (dir[1] * 0.5) / PIXEL_M], z: z0, dir });
    } else if (feature.kind === 'field') {
      const [dx, dy] = feature.dir ?? [1, 0], halfW = feature.size[0] / 2 / PIXEL_M, halfD = feature.size[1] / 2 / PIXEL_M;
      fields.push([[1, 1], [1, -1], [-1, -1], [-1, 1]].flatMap(([a, b]) => [feature.at[0] + dx * a * halfW - dy * b * halfD, feature.at[1] + dy * a * halfW + dx * b * halfD]));
    }
  }
  return { placed: out, fields };
}
/** A piece of a wall's run from `t0` to `t1` metres along it: a box on its middle, its base a stride under its lower end's
 *  ground and its top `height` over its higher end's (its pieces step with the land), a hand longer either end. */
function wallPiece(a, direction, fromM, toM, height, ground, low = false) {
  const start = [a[0] + (direction[0] * fromM) / PIXEL_M, a[1] + (direction[1] * fromM) / PIXEL_M], end = [a[0] + (direction[0] * toM) / PIXEL_M, a[1] + (direction[1] * toM) / PIXEL_M];
  const startGround = ground(...start), endGround = ground(...end), base = Math.min(startGround, endGround) - FEATURE_M.foot * (low ? 0.4 : 1);
  return { kind: low ? 'yard' : 'wall', id: wallId(toM - fromM + (low ? FEATURE_M.yard : 0.6), Math.max(startGround, endGround) + height - base, low), at: [(start[0] + end[0]) / 2, (start[1] + end[1]) / 2], z: base, dir: [-direction[1], direction[0]] };
}
