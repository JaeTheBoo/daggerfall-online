// @ts-check
// A DRESSED SETTLEMENT AS MODELS. Its ground: each cut
// pad paved with a retaining wall down its rim (the terrain is carved under it - settlementGround.js), its streets paved
// over it, each raised pad a deck on posts, each link a stair, ramp or bridge between its pads' heights. Its yards: each
// cut pad again a hand over its paving, drawn by the terrain with its pixel's own ground (yardMesh). Its buildings: the Imperial City fabric's
// mesher (imperialFabricModels.js buildPlot) over each footprint in its style's walls and roof, its door the fabric's door
// model on its front wall, and its rooms the fabric's interior (fabricBuildingInterior) - no RMB block anywhere. Models in
// the pixel's frame (x east, y up, z north, metres): the host draws them at the pixel's translation. Pure.
import { MeshBuilder } from '../detStandIns.js';
import { buildPlot } from '../imperialFabricModels.js';
import { STOREY } from '../imperialFabric.js';
import { art, topArt, CAPITAL_ART } from '../capitalShapes.js';
import { fabricDoorModel, fabricDoorModelId, fabricDonorOf, fabricBuildingInterior, FABRIC_DONORS } from '../imperialFabricBuildings.js';
import { getStaticDoors } from '../staticDoors.js';
import { trs } from '../mat4.js';
import { hash32 } from '../blockHash.js';
import { BUILDING_TYPES as T, generateBuildingName } from '../buildingNames.js';
import { SETTLEMENT_STYLES } from './settlementStyles.js';
import { ringArea2, pointInRing, flightOf } from './settlementGeometry.js';
import { flightRun } from './settlementLimits.js';

/** The model ids of a settlement's pieces: a run of 4,096 a settlement past the Imperial City's (7,000,000 to 7,200,052),
 *  SETTLEMENT_SLOTS runs (scenes/settlementHost.js takes and gives them back), all under World 2.0's lane (SETTLE2_SHELL_MODEL). */
export const SETTLEMENT_MODEL_BASE = 7_600_000;
export const SETTLEMENT_MODEL_RUN = 4096;
export const SETTLEMENT_SLOTS = 512;
/** A settlement's ground's model id, and a building's. */
export const groundModelId = (/** @type {number} */ ordinal) => SETTLEMENT_MODEL_BASE + ordinal * SETTLEMENT_MODEL_RUN;
export const buildingModelId = (/** @type {number} */ ordinal, /** @type {number} */ i) => groundModelId(ordinal) + 1 + i;
/** Its features' model id: the run's last, past every building a plan can stand (the host stands none with more). */
export const featuresModelId = (/** @type {number} */ ordinal) => groundModelId(ordinal) + SETTLEMENT_MODEL_RUN - 1;
export const isSettlementModelId = (/** @type {number} */ id) => id >= SETTLEMENT_MODEL_BASE && id < SETTLEMENT_MODEL_BASE + SETTLEMENT_SLOTS * SETTLEMENT_MODEL_RUN;
/** How far a retaining wall reaches down from its pad, and a deck's rim, metres. */
export const WALL_DROP = 8;
export const DECK_RIM = 0.35;
/** A texture repeats this many metres. */
const TILE = 3.2;
/** How far over its pad a yard is drawn, and a street's paving over the yard, metres. A pad with a yard draws no paving of
 *  its own under it (groundModel's `bare`), so nothing lies coplanar with it; a street stands clear of it by more than the
 *  depth buffer's step at the farthest a town is seen (a 24-bit buffer from 0.2 m: under a centimetre at 130 m). */
export const YARD_LIFT = 0, STREET_LIFT = 0.06;
const PAVING = art(CAPITAL_ART.bridgeStone), WALL = art(CAPITAL_ART.wallStone), PLANK = art(CAPITAL_ART.timber);
/** The same on a face turned up: the snow lies on them in winter (world/portWinter.js), never on a rim or a riser. */
const PAVING_TOP = topArt(CAPITAL_ART.bridgeStone), PLANK_TOP = topArt(CAPITAL_ART.timber);

/** A simple ring's triangles by ear clipping (indices into it). @param {any} ring */
export function earClip(ring) {
  const idx = ring.map((_, i) => i);
  if (ringArea2(ring) < 0) idx.reverse();
  const out = [];
  const cross = (a, b, third) => (b[0] - a[0]) * (third[1] - a[1]) - (b[1] - a[1]) * (third[0] - a[0]);
  let guard = idx.length * idx.length;
  while (idx.length > 3 && guard-- > 0) {
    let cut = false;
    for (let i = 0; i < idx.length; i++) {
      const a = ring[idx[(i + idx.length - 1) % idx.length]], b = ring[idx[i]], third = ring[idx[(i + 1) % idx.length]];
      if (cross(a, b, third) <= 1e-9) continue;
      const ear = /** @type {any} */ ([a, b, third]);
      if (idx.some((j) => { const point = ring[j]; return point !== a && point !== b && point !== third && pointInRing(point, ear); })) continue;
      out.push([idx[(i + idx.length - 1) % idx.length], idx[i], idx[(i + 1) % idx.length]]);
      idx.splice(i, 1);
      cut = true;
      break;
    }
    if (!cut) break;
  }
  if (idx.length === 3) out.push([idx[0], idx[1], idx[2]]);
  return out;
}

/** A wall face from a to b (plan points), from y0 up to y1, facing n. */
function wall(builder, tex, a, b, y0, y1, n) {
  const len = Math.hypot(b[0] - a[0], b[1] - a[1]);
  builder.quad(tex, [a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]], [n[0], 0, n[1]], [[0, y0 / TILE], [len / TILE, y0 / TILE], [len / TILE, y1 / TILE], [0, y1 / TILE]]);
}
/** The outward normal of a ring's edge from i to i + 1 (plan frame). */
function outward(ring, i) {
  const a = ring[i], b = ring[(i + 1) % ring.length], turn = Math.sign(ringArea2(ring)) || 1, len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
  return [((b[1] - a[1]) / len) * turn, (-(b[0] - a[0]) / len) * turn];
}

/**
 * The ground's model: paving and retaining walls, decks and posts, stairs, ramps and bridges.
 * @param {import('./settlementContract.js').SettlementPlan} plan @param {number} datum @param {Map<string, { natural: number, low?: number }>} cells
 * @param {string} [style] its style's key: its terraces' paving (settlementStyles.js `ground`)
 * @param {(pad: import('./settlementContract.js').Pad) => boolean} [bare] a pad whose top is its yard (yardMesh): no paving
 * @param {boolean} [streets] its streets' quads laid @param {boolean} [cobbled] its streets its style's paving, else packed earth (a village's)
 */
export function groundModel(plan, datum, cells, style = 'IliacBay', bare = () => false, streets = true, cobbled = true) {
  const builder = new MeshBuilder(), padLevel = new Map(plan.pads.map((pad) => [pad.id, datum + pad.y]));
  const ground = topArt(CAPITAL_ART[SETTLEMENT_STYLES[style]?.ground] ?? CAPITAL_ART.bridgeStone);   // its style's paving, a face turned up
  const way = cobbled ? ground : topArt(CAPITAL_ART.earth);   // its streets'
  for (const pad of plan.pads) {
    if (pad.legacy) continue;   // A core's ground is its town's own tiles
    const y = /** @type {number} */ (padLevel.get(pad.id)), raised = pad.base === 'raised', top = raised ? PLANK_TOP : ground;
    if (raised || !bare(pad)) for (const [i, j, k] of earClip(pad.poly)) {
      const triangle = [pad.poly[i], pad.poly[j], pad.poly[k]];
      builder.tri(top, [triangle[0][0], y, triangle[0][1]], [triangle[1][0], y, triangle[1][1]], [triangle[2][0], y, triangle[2][1]], [0, 1, 0], [triangle[0][0] / TILE, triangle[0][1] / TILE], [triangle[1][0] / TILE, triangle[1][1] / TILE], [triangle[2][0] / TILE, triangle[2][1] / TILE]);
    }
    // a wall where the rim is one, or under a top drawn over the ground; a graded yard is the land's own, its edge none
    const low = raised ? y - DECK_RIM : y - WALL_DROP;
    if (raised || pad.rim === 'wall' || !bare(pad)) pad.poly.forEach((a, i) => wall(builder, raised ? PLANK : WALL, a, pad.poly[(i + 1) % pad.poly.length], low, y, outward(pad.poly, i)));
    if (raised) {
      const cell = cells.get(pad.id), foot = (cell?.low ?? cell?.natural ?? y) - 0.5;   // the deck's lowest ground, metres as its heights are
      pad.poly.forEach((corner, i) => { if (i % 3 === 0) builder.box(PLANK, [corner[0], (foot + y) / 2, corner[1]], [0.3, Math.max(0.5, y - foot), 0.3], 1); });
    }
  }
  const padById = new Map(plan.pads.map((pad) => [pad.id, pad]));
  // each street's band paved over its pad's yard: a quad a stretch, overlapping at a bend (one picture, laid by the world's
  // axes, so the overlap shows no seam) by no more than the stretch it meets runs, so no end overhangs its path; never on a
  // deck, whose planks are its street
  for (const street of streets ? plan.streets ?? [] : []) {
    const pad = padById.get(street.pad);
    if (!pad || pad.legacy || pad.base === 'raised') continue;
    const y = /** @type {number} */ (padLevel.get(pad.id)) + STREET_LIFT, half = street.width / 2, path = street.path;
    for (let i = 1; i < path.length; i++) {
      const a = path[i - 1], b = path[i], len = Math.hypot(b[0] - a[0], b[1] - a[1]);
      if (len < 1e-6) continue;
      const along = [(b[0] - a[0]) / len, (b[1] - a[1]) / len], side = [-along[1] * half, along[0] * half];
      const stretch = (j) => Math.hypot(path[j][0] - path[j - 1][0], path[j][1] - path[j - 1][1]);
      const back = i > 1 ? Math.min(half, stretch(i - 1)) : 0, on = i < path.length - 1 ? Math.min(half, stretch(i + 1)) : 0;   // a bend's joint filled from both stretches
      const from = [a[0] - along[0] * back, a[1] - along[1] * back], to = [b[0] + along[0] * on, b[1] + along[1] * on];
      const corners = [[from[0] - side[0], from[1] - side[1]], [to[0] - side[0], to[1] - side[1]], [to[0] + side[0], to[1] + side[1]], [from[0] + side[0], from[1] + side[1]]];
      if (ringArea2(/** @type {any} */ (corners)) < 0) corners.reverse();
      builder.quad(way, ...corners.map(([e, n]) => [e, y, n]), [0, 1, 0], corners.map(([e, n]) => [e / TILE, n / TILE]));
    }
  }
  for (const link of plan.links) {
    const fromY = /** @type {number} */ (padLevel.get(link.from)), toY = /** @type {number} */ (padLevel.get(link.to)), from = padById.get(link.from), to = padById.get(link.to);
    // drawn from its higher pad's rim back onto its lower (flightOf): its top meets the rim level, no ledge under it
    const lowFirst = fromY <= toY, way = from && to && Math.abs(toY - fromY) > 1e-6 ? flightOf(lowFirst ? link.a : link.b, lowFirst ? link.b : link.a, (lowFirst ? to : from).poly, (lowFirst ? from : to).poly) : null;
    const reach = way ? Math.min(flightRun(link.kind, toY - fromY, way.enter), way.room - 0.05) : 0;
    const start = way ? [way.top[0] + way.dir[0] * reach, way.top[1] + way.dir[1] * reach] : link.a, end = way ? way.top : link.b;
    // a flat link (its pads at one level) paved a street's lift over them, so it never ties with a yard in the depth
    // buffer; between two decks, planks on posts, never a stone slab in the air
    const decks = from?.base === 'raised' && to?.base === 'raised', lift = way ? 0 : STREET_LIFT;
    const y0 = (way ? Math.min(fromY, toY) : fromY) + lift, y1 = (way ? Math.max(fromY, toY) : toY) + lift;
    const dx = end[0] - start[0], dz = end[1] - start[1], len = Math.hypot(dx, dz) || 1, halfSide = [(-dz / len) * link.width / 2, (dx / len) * link.width / 2];
    const tex = link.kind === 'bridge' || decks ? PLANK : PAVING;
    if (decks && !way && len > 2) {
      const foot = Math.min(...[link.from, link.to].map((id) => { const cell = cells.get(id), level = /** @type {number} */ (padLevel.get(id)); return (cell?.low ?? cell?.natural ?? level) - 0.5; }));
      for (const sign of [-1, 1]) builder.box(PLANK, [start[0] + dx / 2 + sign * halfSide[0] * 0.8, (foot + y0) / 2, start[1] + dz / 2 + sign * halfSide[1] * 0.8], [0.3, Math.max(0.5, y0 - foot), 0.3], 1);   // its posts at its middle
    }
    if (link.kind === 'stairs') { flight(builder, { a: start, width: link.width }, y0, y1, dx / len, dz / len, len, halfSide); continue; }
    const slab = [[start[0] - halfSide[0], y0, start[1] - halfSide[1]], [start[0] + halfSide[0], y0, start[1] + halfSide[1]], [end[0] + halfSide[0], y1, end[1] + halfSide[1]], [end[0] - halfSide[0], y1, end[1] - halfSide[1]]];
    const up = [-(dx / len) * (y1 - y0), len, -(dz / len) * (y1 - y0)], upLength = Math.hypot(...up);
    builder.quad(tex === PLANK ? PLANK_TOP : PAVING_TOP, slab[0], slab[1], slab[2], slab[3], [up[0] / upLength, up[1] / upLength, up[2] / upLength], [[0, 0], [link.width / TILE, 0], [link.width / TILE, len / TILE], [0, len / TILE]]);
    for (const [edgeStart, edgeEnd, sign] of /** @type {Array<[number[], number[], number]>} */ ([[slab[0], slab[3], -1], [slab[1], slab[2], 1]])) {
      const n = [sign * halfSide[0], sign * halfSide[1]], normalLength = Math.hypot(n[0], n[1]) || 1;
      builder.quad(tex, edgeStart, edgeEnd, [edgeEnd[0], edgeEnd[1] - 1, edgeEnd[2]], [edgeStart[0], edgeStart[1] - 1, edgeStart[2]], [n[0] / normalLength, 0, n[1] / normalLength]);
    }
  }
  return builder.build();
}

/**
 * A settlement's yards: each cut pad (none on a deck, none of a legacy core's, none `keep` refuses) a hand over its paving,
 * for the terrain to draw with its pixel's own ground (scenes/settlementHost.js drawYards) - the climate's, the land's
 * dress, the season's and a ground mod's, as the land round it wears them. Faces up; the pixel's frame.
 * @param {import('./settlementContract.js').SettlementPlan} plan @param {number} datum
 * @param {(pad: import('./settlementContract.js').Pad) => boolean} [keep]
 */
export function yardMesh(plan, datum, keep = () => true) {
  const positions = [], indices = [];
  for (const pad of plan.pads) {
    if (pad.legacy || pad.base === 'raised' || !keep(pad)) continue;
    const y = datum + pad.y + YARD_LIFT, base = positions.length / 3;
    for (const [e, n] of pad.poly) positions.push(e, y, n);
    for (const [i, j, k] of earClip(pad.poly)) {
      const one = pad.poly[i], two = pad.poly[j], three = pad.poly[k];
      const up = (two[1] - one[1]) * (three[0] - one[0]) - (two[0] - one[0]) * (three[1] - one[1]) > 0;   // its normal up: (two - one) x (three - one) along +y
      indices.push(base + i, base + (up ? j : k), base + (up ? k : j));
    }
  }
  const normals = new Float32Array(positions.length);
  for (let i = 1; i < normals.length; i += 3) normals[i] = 1;
  return { positions: Float32Array.from(positions), normals, indices: Uint32Array.from(indices) };
}

/** A stair's most rise a step, metres: well under the walker's step (its collider's stepOffset, 0.5). */
export const FLIGHT_STEP = 0.18;
/**
 * A stair as its steps: from its lower pad's end a riser and a tread at a time, each tread level, each riser facing down
 * the flight, each step's sides skirted below it. @param {any} mesh @param {any} link @param {number} fromY @param {number} toY
 * @param {number} dirE @param {number} dirN @param {number} len @param {number[]} side half its width across, east and north
 */
function flight(mesh, link, fromY, toY, dirE, dirN, len, side) {
  const steps = Math.max(2, Math.ceil(Math.abs(toY - fromY) / FLIGHT_STEP)), rise = (toY - fromY) / steps, facing = rise > 0 ? -1 : 1;
  const at = (/** @type {number} */ share, /** @type {number} */ height, /** @type {number} */ across) => [link.a[0] + dirE * len * share + side[0] * across, height, link.a[1] + dirN * len * share + side[1] * across];
  const wide = link.width / TILE, tread = len / steps, sideLen = Math.hypot(side[0], side[1]) || 1;
  for (let i = 0; i < steps; i++) {
    const from = i / steps, to = (i + 1) / steps, below = fromY + i * rise, top = fromY + (i + 1) * rise;
    mesh.quad(PAVING_TOP, at(from, top, -1), at(from, top, 1), at(to, top, 1), at(to, top, -1), [0, 1, 0], [[0, 0], [wide, 0], [wide, tread / TILE], [0, tread / TILE]]);
    mesh.quad(PAVING, at(from, below, -1), at(from, below, 1), at(from, top, 1), at(from, top, -1), [dirE * facing, 0, dirN * facing], [[0, 0], [wide, 0], [wide, Math.abs(rise) / TILE], [0, Math.abs(rise) / TILE]]);
    for (const across of [-1, 1]) mesh.quad(PAVING, at(from, top, across), at(to, top, across), at(to, top - 1 - Math.abs(rise), across), at(from, top - 1 - Math.abs(rise), across), [(side[0] / sideLen) * across, 0, (side[1] / sideLen) * across]);
  }
}

/** The fabric's pool and donor for a building's type (its rooms and its keeper): the first donor of the type, a house's else. */
export function interiorPoolOf(type) {
  const donor = FABRIC_DONORS.find((x) => x.type === type);
  return donor ? donor.pool : type === T.Palace ? 'house4' : 'house1';
}

/** A BUILDING'S OWN LOOK within its style's, drawn from its key so it is the same on every machine and at every stand:
 *  its wall and its roof's picture (the style's own the most often), its gable's pitch, whether its roof is hipped, and
 *  on an upper storey a ledge and a balcony or two. The look alone: no plan, key or door moves.
 *  @param {any} row its style (settlementStyles.js) @param {{ key: number, storeys?: number }} b */
export function buildingLook(row, b) {
  const roll = (/** @type {number} */ salt) => hash32(b.key >>> 0, salt) / 4294967296, pick = (/** @type {readonly string[]} */ list, /** @type {number} */ salt) => list[hash32(b.key >>> 0, salt) % list.length];
  const upper = (b.storeys ?? 1) >= 2, [lo, hi] = row.pitches ?? [row.pitch, row.pitch];
  return {
    wall: row.walls?.length && roll(1) >= LOOK_OWN ? pick(row.walls, 2) : row.wall,
    roof: row.roofs?.length && roll(3) >= LOOK_OWN ? pick(row.roofs, 4) : row.roofArt,
    pitch: row.pitch <= 0 ? 0 : lo + (hi - lo) * roll(5),
    hip: roll(6) < (row.hips ?? 0),
    ledge: upper && roll(7) < 0.5,
    balcony: upper && roll(8) < 0.3 ? (roll(9) < 0.4 ? 2 : 1) : 0,
  };
}
/** The share of a style's buildings in its own wall and roof. */
export const LOOK_OWN = 0.6;

/**
 * A building's model, frame and door: its walls and roof in its style (buildPlot over its footprint, its front its street's),
 * at its floor; its door model and the door the game opens.
 * @param {import('./settlementContract.js').SettlementPlan} plan @param {import('./settlementContract.js').Building} b
 * @param {number} floor metres @param {any} style its name, or the style itself
 */
export function buildingPiece(plan, b, floor, style) {
  const styleRow = (style && typeof style === 'object' ? style : SETTLEMENT_STYLES[style]) ?? SETTLEMENT_STYLES.IliacBay;   // a style's name, or the style itself
  const [centreEast, centreNorth] = b.at, footprint = /** @type {any} */ (b.footprint);
  const localRing = footprint.map(([e, n]) => [e - centreEast, -(n - centreNorth)]);   // buildPlot's frame: x east, z south, about its middle
  const wallTop = (b.storeys ?? 1) * STOREY;
  const front = Math.hypot(footprint[1][0] - footprint[0][0], footprint[1][1] - footprint[0][1]), deep = Math.hypot(footprint[3][0] - footprint[0][0], footprint[3][1] - footprint[0][1]);
  const flat = styleRow.pitch <= 0, look = buildingLook(styleRow, b);
  const across = Math.min(front, deep), roof = flat ? 'flat' : front >= deep ? 'gableS' : 'gableT';
  const shop = b.type !== T.House1 && b.type !== T.House2 && b.type !== T.House3 && b.type !== T.House4;
  const plot = {
    q: localRing, out: 1, sw: [4, 0, 0, 0], h: wallTop, roof, hip: !flat && look.hip, ridge: flat ? wallTop : wallTop + (across / 2) * Math.tan((look.pitch * Math.PI) / 180), wall: look.wall,
    ground: shop ? 'groundShop' : look.wall, roofTex: look.roof, ledge: look.ledge, balcony: look.balcony, tower: false, key: b.key,
  };
  const builder = new MeshBuilder();
  buildPlot(builder, plot);
  const pool = interiorPoolOf(b.type), area = Math.abs(ringArea2(footprint)) / 2, donor = fabricDonorOf(pool, b.key, area);
  const e = b.entrances[0], doorYaw = e.facing + 180;   // the door model faces south at its origin: turned to face out
  const doorFrame = trs(e.at[0], floor, e.at[1], 0, doorYaw, 0);
  const doorModel = fabricDoorModel(fabricDoorModelId(donor));
  return {
    model: builder.build(), frame: trs(centreEast, floor, centreNorth, 0, 0, 0), doorId: fabricDoorModelId(donor), doorModel, doorFrame,
    doors: doorModel ? getStaticDoors(doorModel, -1, 0, doorFrame) : null, pool, donor, area,
    plot: { q: footprint.map(([pointEast, pointNorth]) => [pointEast, -pointNorth]), h: wallTop }, door: { at: [e.at[0], -e.at[1]], n: [Math.sin((e.facing * Math.PI) / 180), -Math.cos((e.facing * Math.PI) / 180)] },
  };
}

/** A building's rooms: the fabric's interior over its footprint and door, filed under its own place and key.
 *  @param {number} place @param {import('./settlementContract.js').Building} b @param {ReturnType<typeof buildingPiece>} piece @param {any} blocksFile */
export function buildingInterior(place, b, piece, blocksFile) {
  return fabricBuildingInterior({ key: hash32(place >>> 0, b.key), cacheKey: interiorCacheKey(place, b), pool: piece.pool, donor: piece.donor, party: 0, plot: piece.plot, door: piece.door }, blocksFile);
}

/** The rooms' cache name: its place and key, and its kind and footprint, so a plan that retypes or reshapes a building
 *  under its key (roads landed under a grown town) never hands it the rooms it had. @param {number} place @param {any} building */
export function interiorCacheKey(place, building) {
  const shape = hash32(building.type >>> 0, ...(building.footprint ?? []).flat().map((metres) => Math.round(metres * 100) >>> 0));
  return `settlement:${place >>> 0}.${building.key}.${shape}`;
}

/** A building as the game's doors, shops and talk read it (systems/talk/talkTopics.js buildingDataForDoor's shape).
 *  @param {{ place: number, name: string, regionIndex: number, blocks?: number }} town @param {import('./settlementContract.js').Building} b @param {number} area */
export function buildingRecord(town, b, area) {
  return Object.freeze({
    buildingType: b.type, factionId: b.factionId, quality: b.quality, nameSeed: b.nameSeed, buildingKey: b.key, hasInterior: true,
    footprintM2: Math.round(area), regionIndex: town.regionIndex, townMapId: town.place >>> 0, townBlocks: town.blocks ?? 1, townName: town.name,
    name: generateBuildingName(b.nameSeed, b.type, { locationName: town.name, factionId: b.factionId }), settlement: true,
  });
}
