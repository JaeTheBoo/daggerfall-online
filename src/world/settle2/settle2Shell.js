// @ts-check
// A WORLD 2.0 BUILDING'S SHELL - walls, roof and
// footing made from its prefab's numbers (prefabs.json's 'massing'), as a model family (world/customModels.js). The id is
// the shape, never the building: one GPU mesh serves every building of that shape. The frame is its subrecord's: the door
// at the origin facing -z, x along the front, z in from it, y up from the floor. Pictures are Daggerfall's exterior sets
// under their mountain archives, swapped to the location's climate as a block's models are. A stilt house's legs, deck
// and stair are its platform's (settle2Features.js), so its shell starts at its floor.
import { MeshBuilder } from '../detStandIns.js';

/** The first shell id: past the settlements' runs (world/settlement/settlementModels.js, 7,600,000 to 9,697,151). Both
 *  are model families, and the first registered owns an id both claim, so the lanes never meet. */
export const SETTLE2_SHELL_MODEL = 10_000_000;
/** A kind's codes (a building's shell is kind 0; settle2Features.js the rest), and the kinds the lane holds. */
export const SETTLE2_CODE_BITS = 28;
export const SETTLE2_KINDS = 7;
const CODE_BITS = SETTLE2_CODE_BITS;
/** A storey's height, metres; the step a width, a depth or a footing is kept to. */
export const SHELL_STOREY_M = 3.2;
export const SETTLE2_STEP_M = 0.5;
/** The wall sets by index: a city's stone, a village's half-timber, a tavern's, a temple's (TEXTURE.1xx). */
export const SHELL_WALLS = Object.freeze([112, 164, 158, 161]);
/** The roofs' set (TEXTURE.169: thatch, moss, tile, shingle). */
export const SHELL_ROOF = 169;
const BAY_M = 1.6;

/** A roof's forms: flat behind a parapet, a gable, a hip, a steep gable, a hip under a spire, a flat roof under a dome,
 *  and a flat roof round an open court. */
export const SHELL_ROOFS = Object.freeze({ flat: 0, gable: 1, hip: 2, steep: 3, spire: 4, dome: 5, court: 6 });
/** @typedef {{ w: number, d: number, storeys: number, roof: number, wall: number, roofRec: number, foot: number, stilts: boolean }} ShellShape */

const steps = (metres, max) => Math.max(0, Math.min(max, Math.round(metres / SETTLE2_STEP_M)));
/** A shape's model id. Widths and depths keep half metres (0.5 to 31.5: the largest prefab is 24 m), its roof a form of
 *  SHELL_ROOFS, a footing half metres up (0 to 15.5). @param {ShellShape} shape */
export function shellModelId(shape) {
  const code = Math.max(1, steps(shape.w, 63)) | (Math.max(1, steps(shape.d, 63)) << 6) | ((shape.storeys & 7) << 12) | ((shape.roof & 7) << 15)
    | ((shape.wall & 3) << 18) | ((shape.roofRec & 3) << 20) | (Math.min(31, Math.ceil(shape.foot / SETTLE2_STEP_M - 1e-9)) << 22) | ((shape.stilts ? 1 : 0) << 27);
  return SETTLE2_SHELL_MODEL + code;
}
/** Is a model id a building's shell (kind 0). @param {number} id */
export const isShellId = (id) => id >= SETTLE2_SHELL_MODEL && id < SETTLE2_SHELL_MODEL + (1 << CODE_BITS);
/** The shape a shell id holds, or null. @param {number} id @returns {ShellShape|null} */
export function shellShapeOf(id) {
  if (!isShellId(id)) return null;
  const code = id - SETTLE2_SHELL_MODEL, step = SETTLE2_STEP_M;
  return { w: (code & 63) * step, d: ((code >> 6) & 63) * step, storeys: (code >> 12) & 7, roof: (code >> 15) & 7, wall: (code >> 18) & 3, roofRec: (code >> 20) & 3, foot: ((code >> 22) & 31) * step, stilts: !!((code >> 27) & 1) };
}

/** A wall's quads, bay by bay: from corner a to corner b (x, z), its outward normal n - its footing from `base` to the
 *  floor plain, then a storey at a time up to `top`; a wall's first bay its set's corner picture, the rest plain and
 *  window in turn, the door's bay plain. A picture's top row at its storey's top (v rising up it, meshReader.js's law). */
function wall(builder, set, a, b, n, base, top, door) {
  const len = Math.sqrt((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])), bays = Math.max(1, Math.round(len / BAY_M));
  const bands = base < 0 ? [[base, 0, false]] : [];
  for (let y = 0; y < top - 1e-6; y += SHELL_STOREY_M) bands.push([y, Math.min(top, y + SHELL_STOREY_M), true]);
  for (let i = 0; i < bays; i++) {
    const bayStart = i / bays, bayEnd = (i + 1) / bays, pointAt = (fraction) => [a[0] + (b[0] - a[0]) * fraction, a[1] + (b[1] - a[1]) * fraction];
    const [x0, z0] = pointAt(bayStart), [x1, z1] = pointAt(bayEnd), mid = (x0 + x1) / 2;
    for (const [y0, y1, storey] of bands) {
      const textureV = (y1 - y0) / SHELL_STOREY_M;
      const rec = !storey ? 2 : i === 0 ? 0 : door && y0 === 0 && Math.abs(mid) < BAY_M ? 1 : i % 2 ? 3 : 1;
      builder.quad([set, rec], [x0, y0, z0], [x1, y0, z1], [x1, y1, z1], [x0, y1, z0], n, [[0, -textureV], [1, -textureV], [1, 0], [0, 0]]);
    }
  }
}
/**
 * A SHELL'S MODEL (dfMeshToModel's shape, metres): its four walls over its storeys and down its footing (none on stilts),
 * its roof - flat behind a parapet, or a gable with its ridge along the front. No door of its own: the door model stands at
 * the origin (world/imperialFabricBuildings.js).
 * @param {number} id
 */
export function shellModel(id) {
  const shape = shellShapeOf(id);
  if (!shape) return null;
  const builder = new MeshBuilder(), set = SHELL_WALLS[shape.wall], halfW = shape.w / 2, depth = shape.d, eave = Math.max(1, shape.storeys) * SHELL_STOREY_M;
  const base = shape.stilts ? 0 : -shape.foot, roofTex = [SHELL_ROOF, shape.roofRec], corners = [[-halfW, 0], [halfW, 0], [halfW, depth], [-halfW, depth]];
  const FORMS = SHELL_ROOFS, flatTop = shape.roof === FORMS.flat || shape.roof === FORMS.dome || shape.roof === FORMS.court, top = flatTop ? eave + 0.5 : eave;
  // the walls: the front (its door's bay plain), the right side, the back, the left side, each seen from outside
  wall(builder, set, corners[1], corners[0], [0, 0, -1], base, top, true);
  wall(builder, set, corners[2], corners[1], [1, 0, 0], base, top, false);
  wall(builder, set, corners[3], corners[2], [0, 0, 1], base, top, false);
  wall(builder, set, corners[0], corners[3], [-1, 0, 0], base, top, false);
  if (!flatTop) pitched(builder, shape, set, roofTex, eave);
  else if (shape.roof === FORMS.court) courtRoof(builder, shape, set, roofTex, eave, top);
  else {
    builder.quad(roofTex, [-halfW, eave, 0], [halfW, eave, 0], [halfW, eave, depth], [-halfW, eave, depth], [0, 1, 0], [[0, 0], [shape.w / 3.2, 0], [shape.w / 3.2, -depth / 3.2], [0, -depth / 3.2]]);
    parapet(builder, set, halfW, 0, depth, eave, top);
    if (shape.roof === FORMS.dome) dome(builder, roofTex, [0, eave, depth / 2], Math.min(halfW, depth / 2) * 0.62);
  }
  return builder.build();
}
/** A pitched roof - a gable, a steep gable, a hip, a hip under a spire - its ridge along the front, its eaves out a hand. */
function pitched(builder, shape, set, roofTex, eave) {
  const FORMS = SHELL_ROOFS, halfW = shape.w / 2, depth = shape.d, over = 0.4, rise = shape.roof === FORMS.steep ? Math.min(6, depth * 0.6) : Math.min(4, depth * 0.35), ridge = eave + rise, kick = over * (rise / (depth / 2));
  const x0 = -halfW - over, x1 = halfW + over, hip = shape.roof === FORMS.hip || shape.roof === FORMS.spire, inset = hip ? Math.min(depth / 2 + over, halfW + over) : 0, ridgeW = x0 + inset, ridgeE = x1 - inset;
  const slope = Math.sqrt((depth / 2 + over) * (depth / 2 + over) + (rise + kick) * (rise + kick)) / SHELL_STOREY_M, frontNormal = norm([0, depth / 2, -rise]), backNormal = norm([0, depth / 2, rise]);
  builder.quad(roofTex, [x1, eave - kick, -over], [x0, eave - kick, -over], [ridgeW, ridge, depth / 2], [ridgeE, ridge, depth / 2], frontNormal, [[0, 0], [shape.w / 3.2, 0], [shape.w / 3.2, -slope], [0, -slope]]);
  builder.quad(roofTex, [x0, eave - kick, depth + over], [x1, eave - kick, depth + over], [ridgeE, ridge, depth / 2], [ridgeW, ridge, depth / 2], backNormal, [[0, 0], [shape.w / 3.2, 0], [shape.w / 3.2, -slope], [0, -slope]]);
  if (hip) {   // its ends roofed, sloping as its sides do
    for (const [x, radiusAt, sign] of /** @type {Array<[number, number, number]>} */ ([[x0, ridgeW, -1], [x1, ridgeE, 1]])) {
      const n = norm([sign * rise, Math.abs(radiusAt - x), 0]);
      if (sign < 0) builder.tri(roofTex, [x, eave - kick, -over], [x, eave - kick, depth + over], [radiusAt, ridge, depth / 2], n, [0, 0], [(depth + 2 * over) / 3.2, 0], [(depth / 2 + over) / 3.2, -slope]);
      else builder.tri(roofTex, [x, eave - kick, depth + over], [x, eave - kick, -over], [radiusAt, ridge, depth / 2], n, [0, 0], [(depth + 2 * over) / 3.2, 0], [(depth / 2 + over) / 3.2, -slope]);
    }
  } else for (const x of [-halfW, halfW]) builder.tri([set, 1], [x, eave, 0], [x, eave, depth], [x, ridge, depth / 2], [Math.sign(x), 0, 0], [0, -rise / SHELL_STOREY_M], [depth / BAY_M, -rise / SHELL_STOREY_M], [depth / BAY_M / 2, 0]);
  if (shape.roof === FORMS.spire) {   // a tall pyramid from the ridge'shape middle
    const half = Math.max(1, Math.min(halfW, depth / 2) * 0.32), tip = ridge + Math.max(6, eave * 0.9), at = (x, z) => [x, ridge - 0.2, depth / 2 + z];
    const base = [at(-half, -half), at(half, -half), at(half, half), at(-half, half)];
    for (let i = 0; i < 4; i++) {
      const a = base[i], b = base[(i + 1) % 4], out = norm([(a[0] + b[0]) / 2, half / 2, (a[2] + b[2]) / 2 - depth / 2]);
      builder.tri(roofTex, b, a, [0, tip, depth / 2], out, [0, 0], [(2 * half) / 3.2, 0], [half / 3.2, -(tip - ridge) / 3.2]);
    }
  }
}
/** A parapet'shape inner faces round a flat roof'shape rectangle (x from -halfW to halfW, z from z0 to z1), seen from the roof. */
function parapet(builder, set, halfW, z0, z1, y0, y1) {
  const i = 0.01, uv = [[0, -0.16], [1, -0.16], [1, 0], [0, 0]];
  builder.quad([set, 1], [-halfW, y0, z0 + i], [halfW, y0, z0 + i], [halfW, y1, z0 + i], [-halfW, y1, z0 + i], [0, 0, 1], uv);
  builder.quad([set, 1], [halfW, y0, z1 - i], [-halfW, y0, z1 - i], [-halfW, y1, z1 - i], [halfW, y1, z1 - i], [0, 0, -1], uv);
  builder.quad([set, 1], [halfW - i, y0, z0], [halfW - i, y0, z1], [halfW - i, y1, z1], [halfW - i, y1, z0], [-1, 0, 0], uv);
  builder.quad([set, 1], [-halfW + i, y0, z1], [-halfW + i, y0, z0], [-halfW + i, y1, z0], [-halfW + i, y1, z1], [1, 0, 0], uv);
}
/** A dome's rings, each a share of its radius: a quarter circle's cosines at its four steps, written out (no module here
 *  calls an approximated function). */
const DOME_RINGS = Object.freeze([1, 0.9238795325112867, 0.7071067811865476, 0.3826834323650898]);
/** A low dome over a flat roof: rings of a stepped bowl, each narrower, the last a cap. */
function dome(builder, tex, at, radius) {
  const rise = (radius * 0.8) / DOME_RINGS.length;
  DOME_RINGS.forEach((share, i) => builder.cylinderY(tex, [at[0], at[1] + i * rise, at[2]], radius * share, rise, 12, 0.5, i === DOME_RINGS.length - 1));
}
/** A flat roof round an open court (a court house'shape 7 m, prefabs.json `courtyard`): the roof a ring, the court'shape walls
 *  facing in, its parapets on both rims. */
function courtRoof(builder, shape, set, roofTex, eave, top) {
  const halfW = shape.w / 2, depth = shape.d, courtHalf = Math.min(7, shape.w - 4, depth - 4) / 2, midZ = depth / 2, rings = [[-halfW, 0, halfW, midZ - courtHalf], [-halfW, midZ + courtHalf, halfW, depth], [-halfW, midZ - courtHalf, -courtHalf, midZ + courtHalf], [courtHalf, midZ - courtHalf, halfW, midZ + courtHalf]];
  for (const [westX, northZ, eastX, southZ] of rings) builder.quad(roofTex, [westX, eave, northZ], [eastX, eave, northZ], [eastX, eave, southZ], [westX, eave, southZ], [0, 1, 0], [[0, 0], [(eastX - westX) / 3.2, 0], [(eastX - westX) / 3.2, -(southZ - northZ) / 3.2], [0, -(southZ - northZ) / 3.2]]);
  parapet(builder, set, halfW, 0, depth, eave, top);
  // the court'shape own walls, floor to roof, seen from inside it
  const inner = [[[courtHalf, midZ - courtHalf], [-courtHalf, midZ - courtHalf], [0, 0, 1]], [[-courtHalf, midZ + courtHalf], [courtHalf, midZ + courtHalf], [0, 0, -1]], [[-courtHalf, midZ - courtHalf], [-courtHalf, midZ + courtHalf], [1, 0, 0]], [[courtHalf, midZ + courtHalf], [courtHalf, midZ - courtHalf], [-1, 0, 0]]];
  for (const [a, b, n] of inner) wall(builder, set, a, b, n, 0, top, false);
}
const norm = (vector) => { const length = Math.sqrt(vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]) || 1; return [vector[0] / length, vector[1] / length, vector[2] / length]; };
