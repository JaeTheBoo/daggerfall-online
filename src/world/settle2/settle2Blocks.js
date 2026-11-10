// @ts-check
// A WORLD 2.0 TOWN'S BLOCKS - one a cell of its
// pixel's 8 x 8 grid, made when first read (a family on the world-data door, formats/worldData/worldDataReplacement.js
// registerPortBlockFamily). Each building is the subrecord its slot names - its shell (settle2Shell.js) and Daggerfall's
// door (world/imperialFabricBuildings.js fabricDoorModel) laid with its door at its record's door, facing its way - and the
// record the game reads (its type, quality, faction and name seed). Its interior is made from Daggerfall's own kit to its
// footprint and storeys, a donor's people stood in it (world/interior/fabricInterior.js). Roads and the plaza paint the
// ground; the town map's bytes are its buildings, and outside its footprint the walkers' grid is shut.
import { settle2TownOf, settle2BlockName, settle2BlockOf, settle2BlockIndex, settle2BlockAt, settle2Base, sceneOf, settle2LocationType } from './settle2Towns.js';
import { cobbledIn } from '../settlement/settlementStyles.js';
import { shellModelId, SHELL_ROOFS } from './settle2Shell.js';
import { PREFABS, STALL_FOOT, STALL_BACK } from '../gen2/settle/settlementGen.js';
import { settle2Features, installSettle2Models, featureShapeOf, FEATURE_M } from './settle2Features.js';
import { FABRIC_DONORS, fabricDonorOf, fabricDoorModelId, installFabricDoors, automapByteOf } from '../imperialFabricBuildings.js';
import { fabricInteriorGrid, fabricInteriorPlan, fabricInteriorRecord } from '../interior/fabricInterior.js';
import { portBlockJson, startMarkerAt, CAPITAL_NO_GROUND, CAPITAL_CLOSED_BYTE } from '../tamrielCapitals.js';
import { blockFromJson, registerPortBlockFamily } from '../../formats/worldData/worldDataReplacement.js';
import { ROTATION_DIVISOR, RMB_DIMENSION } from '../../formats/blocksFile.js';
import { GLOBAL_SCALE } from '../meshReader.js';
import { hash32, BLOCK_M } from '../blockHash.js';
import { TERRAIN_SIZE } from '../terrain/terrainSampler.js';
import { PROPS_OFFSET_Y } from '../rmbLayout.js';
import { BLOCK_FLATS_OFFSET_Y } from '../rmbFlats.js';
import { CROP_ARCHIVE, SOWN_RECORD } from '../flatFields.js';
import { townPlants } from './settle2Crops.js';
import { settle2Dressing } from './settle2Dressing.js';
import { PAD_MARGIN_M as PAD_MARGIN } from '../gen2/padLaw.js';
import { GUILD_FACTION_IDS } from '../../systems/guild/guildFactions.js';
import { atan2Exact } from '../gen2/exact.js';   // a gameplay field's angle: the same to the bit on every engine

const SALT = 0x5e72, BLOCK = BLOCK_M, PIXEL_M = TERRAIN_SIZE, TILE = BLOCK / 16, AUTO = BLOCK / 64;
/** Ground records: Daggerfall's stone, dirt and its farms' furrowed crop ground (the climate's own set). */
/** Each style's look (styles.json `roof` read as forms): its wall set and the other a house may wear (settle2Shell.js
 *  SHELL_WALLS), the roof forms its houses wear (SHELL_ROOFS, one by each house's key), and its roof pictures
 *  (TEXTURE.169's records: thatch, moss, tile, shingle). */
const FORM = SHELL_ROOFS;
export const STYLE_LOOK = Object.freeze({
  redguard: { wall: 0, alt: 0, forms: [FORM.flat], roofs: [2] }, khajiit: { wall: 0, alt: 0, forms: [FORM.flat], roofs: [2] },
  dunmer: { wall: 0, alt: 0, forms: [FORM.dome, FORM.flat, FORM.dome], roofs: [1, 2] }, nord: { wall: 0, alt: 1, forms: [FORM.steep], roofs: [3, 1] },
  breton: { wall: 1, alt: 0, forms: [FORM.gable, FORM.gable, FORM.hip], roofs: [3, 2] }, imperial: { wall: 0, alt: 1, forms: [FORM.gable, FORM.hip], roofs: [2, 3] },
  altmer: { wall: 0, alt: 0, forms: [FORM.hip, FORM.hip, FORM.gable], roofs: [2] }, argonian: { wall: 1, alt: 1, forms: [FORM.steep], roofs: [0, 1] },
  bosmer: { wall: 1, alt: 1, forms: [FORM.gable, FORM.steep], roofs: [0, 1] },
});
/** The share of a style's houses in its other wall. */
export const ALT_WALL_SHARE = 0.25;
/** A building's shell look: its wall (a tavern's and a temple's their own), its roof form (a prefab's own spire or court,
 *  else one of its style's by its key) and its roof picture by its key - the look alone, no record moved. */
export function shellLook(style, b, key) {
  const look = STYLE_LOOK[style] ?? STYLE_LOOK.imperial, prefab = PREFABS.find((one) => one.id === b.prefab), pick = (/** @type {number[]} */ list, salt) => list[hash32(key, salt) % list.length];
  const wall = b.role === 'tavern' ? 2 : b.role === 'temple' ? 3 : hash32(key, 1) % 1000 < ALT_WALL_SHARE * 1000 ? look.alt : look.wall;
  const roof = prefab?.source?.roof === 'spire' ? FORM.spire : prefab?.source?.courtyard ? FORM.court : pick(look.forms, 2);
  return { wall, roof, roofRec: pick(look.roofs, 3) };
}
/** The interiors' pools by role (FABRIC_DONORS'): a home's by its floor, as the fabric's (m2 under its roof). */
const ROLE_POOL = Object.freeze({ tavern: 'tavern', shop: 'general', store: 'general', temple: 'temple', smith: 'weaponsmith', bank: 'bank', guild: 'fighters', barracks: 'house1' });
const HOMES = Object.freeze([[80, 'house3'], [150, 'house2'], [240, 'house1'], [Infinity, 'house4']]);
export const settle2PoolOf = (role, area) => ROLE_POOL[role] ?? /** @type {[number, string]} */ (HOMES.find(([max]) => area < max))[1];

/**
 * A DOOR'S SUBRECORD in its block (rmbLayout.js layoutRmbBlock: T(XPos, 0, RMBDimension - ZPos) * GlobalScale, R(0,
 * -YRotation / RotationDivisor, 0)): placed at the door (`x`, `y` world pixels, its block cell's) and turned so its frame's
 * -z faces `dir` (map: x east, y south). trs turns a local (x, z) by f to (x cos f + z sin f, -x sin f + z cos f), so -z
 * goes to (-sin f, -cos f) east and north: f = atan2(-dir.x, dir.y).
 * @param {{ x: number, y: number, dir: number[] }} door @param {number} px @param {number} py @param {number} blockX @param {number} blockY
 */
export function settle2SubRecordFrame(door, px, py, blockX, blockY) {
  const east = (door.x - px) * PIXEL_M - blockX * BLOCK, north = (py + 1 - door.y) * PIXEL_M - blockY * BLOCK;
  const degrees = (atan2Exact(-door.dir[0], door.dir[1]) * 180) / Math.PI;
  return { xPos: Math.round(east / GLOBAL_SCALE), zPos: Math.round(RMB_DIMENSION - north / GLOBAL_SCALE), yRotation: Math.round(-degrees * ROTATION_DIVISOR) };
}

/** A building's footing below its floor (metres): down to the lowest ground the stream draws under it - the region's at
 *  every node of its kernel's grid (128 a pixel) about its footprint, which the drawn ground runs between - so neither a
 *  plinth nor a terrace (its pad narrower than the grid can hold) shows a gap under its walls. */
function footOf(b, groundAt, px, py) {
  const [w, depth] = b.footprint, n = b.at.dir, across = [-n[1], n[0]], cornerXs = [], cornerYs = [];
  for (const [side, k] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { cornerXs.push(b.at.x + (across[0] * side * w / 2 + n[0] * k * depth / 2) / PIXEL_M); cornerYs.push(b.at.y + (across[1] * side * w / 2 + n[1] * k * depth / 2) / PIXEL_M); }
  let low = Infinity;
  for (let i = Math.floor((Math.min(...cornerXs) - px) * 128); i <= Math.ceil((Math.max(...cornerXs) - px) * 128); i++) {
    for (let j = Math.floor((py + 1 - Math.max(...cornerYs)) * 128); j <= Math.ceil((py + 1 - Math.min(...cornerYs)) * 128); j++) {
      const height = groundAt(px + i / 128, py + 1 - j / 128);
      if (Number.isFinite(height) && height < low) low = height;
    }
  }
  return Math.max(0.5, Number.isFinite(low) ? b.at.z - low + 0.3 : 0.5);
}

/**
 * A BUILDING AS ITS BLOCK HOLDS IT: its record (type, quality, faction, name seed), its interior's pool, donor and seed, its
 * shell's id, its door's subrecord frame and its models' height over the location's plane (YPos). The seed is its town's
 * ordinal and its slot, so it is the same building on every client.
 * @param {{ town: any, region: any, px: number, py: number }} at @param {any} b
 */
export function settle2Record(at, b) {
  const { town, px, py } = at, [blockX, blockY, rec] = b.slot, [w, depth] = b.footprint, area = w * depth;
  const key = hash32(SALT, town.ordinal, blockX, blockY, rec), pool = settle2PoolOf(b.role, area), donor = fabricDonorOf(pool, key, area);
  const look = shellLook(town.style, b, key);
  const stilts = b.ground?.kind === 'stilts', foot = stilts ? 0 : footOf(b, (x, y) => at.region.heightAt(x, y), px, py);   // a stilt house's legs its platform's
  const shell = shellModelId({ w, d: depth, storeys: Math.max(1, b.storeys | 0), roof: look.roof, wall: look.wall, roofRec: look.roofRec, foot, stilts });
  const door = b.doors[0] ?? { x: b.at.x + (b.at.dir[0] * depth) / 2 / PIXEL_M, y: b.at.y + (b.at.dir[1] * depth) / 2 / PIXEL_M, z: b.at.z, dir: b.at.dir };
  const factionId = b.role === 'temple' ? FABRIC_DONORS[donor].faction : b.role === 'guild' ? GUILD_FACTION_IDS.FightersGuild : 0;
  return Object.freeze({
    id: b.id, slot: b.slot, type: b.type, role: b.role, w, d: depth, storeys: Math.max(1, b.storeys | 0), key, pool, donor, shell, factionId,
    quality: 6 + (hash32(SALT, key, 2) % 9), nameSeed: (hash32(SALT, key, 3) % 65535) + 1, door,
    frame: settle2SubRecordFrame(door, px, py, blockX, blockY), yPos: -Math.round((sceneOf(door.z) - settle2Base(town)) / GLOBAL_SCALE),
  });
}

/** A town's buildings' records (settle2Record's), in its buildings' order - made once. @param {{ town: any, region: any, px: number, py: number }} at */
export const settle2TownRecords = (at) => townPlan(at).records;
/** Pixel-local metres (x east, z north from the pixel's south-west) of a world point. */
const localOf = (px, py, x, y) => [(x - px) * PIXEL_M, (py + 1 - y) * PIXEL_M];
const _plans = new WeakMap();
/** A town's plan, made once: its buildings' records and footprints, its roads' segments and its outline, pixel-local. */
function townPlan(at) {
  let plan = _plans.get(at.town);
  if (plan) return plan;
  const { town, px, py } = at, toLocal = (x, y) => localOf(px, py, x, y), raised = town.style === 'argonian' || town.style === 'bosmer';
  const records = town.buildings.map((b) => settle2Record(at, b));
  const rects = town.buildings.map((b, i) => {
    const centre = toLocal(b.at.x, b.at.y), n = [b.at.dir[0], -b.at.dir[1]];
    return { c: centre, n, t: [-n[1], n[0]], hw: b.footprint[0] / 2, hd: b.footprint[1] / 2, byte: automapByteOf(records[i].type) };
  });
  // its ways on the pixel's tiles (road/townWays.js): a street, a lane, the plaza and a field, worn by the terrain
  const toTiles = (x, y) => toLocal(x, y).map((metres) => metres / TILE), ways = { streets: [], lanes: [], squares: [], fields: [] };
  for (const road of town.roads) {
    if (road.kind === 'boardwalk') continue;   // a deck over the water, never its ground
    const list = raised || road.kind === 'lane' ? ways.lanes : ways.streets, half = road.width / 2 / TILE;
    for (let i = 0; i + 1 < road.pts.length; i++) list.push([...toTiles(road.pts[i][0], road.pts[i][1]), ...toTiles(road.pts[i + 1][0], road.pts[i + 1][1]), half]);
  }
  ways.squares.push([...toTiles(town.plaza.x, town.plaza.y), town.plaza.r / TILE, cobbledIn(settle2LocationType(town)) ? 1 : 0]);   // a town's plaza paved, a village's earth
  // its features (settle2Features.js) - each a misc model at its anchor - its fields' crop ground, and the walkers kept off
  // a terrace's edge (but at its stair) and off the well and the stalls
  const feats = settle2Features(town, (x, y) => at.region.heightAt(x, y), (x, y) => at.region.waterAt(x, y));
  // and its culture's props (settle2Dressing.js), each kept clear of every feature before it
  feats.placed.push(...settle2Dressing(town, (x, y) => at.region.heightAt(x, y), (x, y) => at.region.waterAt(x, y), feats.placed));
  // its start markers: on its plaza and in from each way in, each the first spot on the way clear of every building (a
  // stilt house's deck with it), of every wall, gate, well and stall, and of the water, at the region's ground over the
  // plane - an arrival's floor its own, never a lintel or a wall's top
  const base = settle2Base(town), ground = (x, y) => sceneOf(at.region.heightAt(x, y)) - base;
  const markers = townArrivals(at, feats.placed).map(([x, y]) => [...toLocal(x, y), ground(x, y)]);
  const features = feats.placed.map((feature) => ({ ...feature, c: toLocal(feature.at[0], feature.at[1]), h: sceneOf(feature.z) - base }));
  // its fields' plants (settle2Crops.js), each on the region's ground, pixel-local
  const crops = townPlants(town, (x, y) => at.region.waterAt(x, y)).map(([x, y]) => [...toLocal(x, y), ground(x, y)]);
  for (const field of feats.fields) ways.fields.push([0, 2, 4, 6].flatMap((k) => toTiles(field[k], field[k + 1])));
  for (const feature of features) rects.push(...featureClosed(feature, town.buildings.find((b) => b.at.x === feature.at[0] && b.at.y === feature.at[1])));
  const outline = town.footprint.map(([x, y]) => toLocal(x, y));
  plan = { records, rects, ways, rect: waysRect(ways, outline), markers, features, crops, outline, raised };
  _plans.set(at.town, plan);
  return plan;
}
/** The first spot from `p` along `d` (map), `m0` metres on and then every two to forty, that stands clear of every
 *  building by a stride and a half (a stilt house's deck out before its door with it), clear of every feature that stands
 *  over the ground (`placed`: settle2Features.js) and over no water; or null. */
/** A town's arrivals (map points): on its plaza and in from each way in, each the first spot on its way clear of every
 *  building, of the features `placed` (settle2Features.js) and of the water. @param {any} at @param {any[]} placed */
export function townArrivals(at, placed) {
  const town = at.town, arrivals = [[[town.plaza.x, town.plaza.y], [1, 0], town.plaza.r / 3], ...town.entrances.map((e) => [e.at, [-e.dir[0], -e.dir[1]], 6])];
  return arrivals.map(([from, direction, startM]) => clearSpot(at, from, direction, startM, placed)).filter(Boolean);
}
function clearSpot(at, from, direction, startM, placed = []) {
  const near = (x, y) => at.town.buildings.some((b) => {
    const dx = (x - b.at.x) * PIXEL_M, dy = (y - b.at.y) * PIXEL_M, n = b.at.dir, deck = b.ground?.kind === 'stilts' ? 1.2 : 0;
    return Math.abs(dx * -n[1] + dy * n[0]) < b.footprint[0] / 2 + 1.5 && Math.abs(dx * n[0] + dy * n[1]) < b.footprint[1] / 2 + 1.5 + deck;
  });
  for (let metres = startM; metres <= 40; metres += 2) {
    const x = from[0] + (direction[0] * metres) / PIXEL_M, y = from[1] + (direction[1] * metres) / PIXEL_M;
    if (!near(x, y) && !at.region.waterAt(x, y) && placed.every((feature) => clearOf(feature, x, y))) return [x, y];
  }
  return null;
}
/** Whether a spot (map) stands a stride and a half clear of a feature's model: off a wall's or a yard's line, out of a
 *  gate's towers and from under its lintel, off a well and a stall. Sums, products and Math.sqrt alone. */
function clearOf(feature, x, y) {
  const dx = (x - feature.at[0]) * PIXEL_M, dy = (y - feature.at[1]) * PIXEL_M, off = Math.sqrt(dx * dx + dy * dy);
  if (feature.kind === 'wall' || feature.kind === 'yard') {
    const along = [feature.dir[1], -feature.dir[0]], half = /** @type {any} */ (featureShapeOf(feature.id)).len / 2, reach = dx * along[0] + dy * along[1];
    const at = reach < -half ? -half : reach > half ? half : reach, offX = dx - along[0] * at, offY = dy - along[1] * at;
    return Math.sqrt(offX * offX + offY * offY) > FEATURE_M.wall / 2 + 1.5;
  }
  if (feature.kind === 'gate') return off > FEATURE_M.opening / 2 + FEATURE_M.tower + 1.5;
  if (feature.kind === 'well' || feature.kind === 'stall') return off > 3;
  if (feature.kind === 'dress') { const [w, depth] = /** @type {any} */ (featureShapeOf(feature.id)).size; return off > Math.sqrt(w * w + depth * depth) / 2 + 1.5; }
  return true;
}
/** The walkers' grid shut under a feature (the town map's closed byte): a terrace's ring but its stair's gap, a yard's wall, a
 *  well, a stall.
 *  A ring's band is a cell's half-diagonal either side of its line, so every cell the line crosses is shut (a cell is read
 *  at its middle) and no walker slips a diagonal gap. */
export function featureClosed(feature, b) {
  const n = [feature.dir[0], -feature.dir[1]], across = [-n[1], n[0]], closedByte = CAPITAL_CLOSED_BYTE, band = AUTO * Math.SQRT1_2, closedRect = (centre, halfWidth, halfDepth) => ({ c: centre, n, t: across, hw: halfWidth, hd: halfDepth, byte: closedByte });
  const off = (point, a, k) => [point[0] + a[0] * k, point[1] + a[1] * k];
  if (feature.kind === 'well') return [closedRect(feature.c, 1.3, 1.3)];
  if (feature.kind === 'dress') {   // a prop's footprint, and the cell it stands in however small it is
    const shape = /** @type {any} */ (featureShapeOf(feature.id)), cell = feature.c.map((metres) => (Math.floor(metres / AUTO) + 0.5) * AUTO);
    return shape.hung ? [] : [closedRect(feature.c, shape.size[0] / 2, shape.size[1] / 2), closedRect(cell, AUTO / 4, AUTO / 4)];
  }
  if (feature.kind === 'stall') return [closedRect(off(feature.c, n, -STALL_BACK), STALL_FOOT[0] / 2, STALL_FOOT[1] / 2)];
  if (feature.kind === 'yard') return [closedRect(feature.c, /** @type {any} */ (featureShapeOf(feature.id)).len / 2, band)];
  if (feature.kind !== 'retaining' || !b) return [];
  const halfWidth = b.footprint[0] / 2 + PAD_MARGIN, halfDepth = b.footprint[1] / 2 + PAD_MARGIN, stairGap = 1.2, front = /** @type {any} */ (featureShapeOf(feature.id))?.flush ? halfDepth - PAD_MARGIN : halfDepth;
  return [closedRect(off(feature.c, n, -halfDepth), halfWidth + band, band), closedRect(off(off(feature.c, n, (front - halfDepth) / 2), across, halfWidth), band, (halfDepth + front) / 2), closedRect(off(off(feature.c, n, (front - halfDepth) / 2), across, -halfWidth), band, (halfDepth + front) / 2),
    closedRect(off(off(feature.c, n, front), across, (halfWidth + stairGap) / 2), (halfWidth - stairGap) / 2, band), closedRect(off(off(feature.c, n, front), across, -(halfWidth + stairGap) / 2), (halfWidth - stairGap) / 2, band)];
}
/** The tiles a town's ground holds (its outline, its ways and its fields, two tiles round) - the trees' clearing and the
 *  rect the roads stop at; `own`, a town that lays its ways itself. Its outline is in metres, its ways in tiles. */
function waysRect(ways, outline) {
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  const take = (x, y, radius = 0) => { x0 = Math.min(x0, x - radius); x1 = Math.max(x1, x + radius); y0 = Math.min(y0, y - radius); y1 = Math.max(y1, y + radius); };
  for (const [x, y] of outline) take(x / TILE, y / TILE);
  for (const segment of [...ways.streets, ...ways.lanes]) { take(segment[0], segment[1], segment[4]); take(segment[2], segment[3], segment[4]); }
  for (const [x, y, radius] of ways.squares) take(x, y, radius);
  for (const field of ways.fields) for (let k = 0; k < 8; k += 2) take(field[k], field[k + 1]);
  const clamp = (value) => Math.max(0, Math.min(127, value));
  return { xMin: clamp(Math.floor(x0) - 2), xMax: clamp(Math.ceil(x1) + 2), yMin: clamp(Math.floor(y0) - 2), yMax: clamp(Math.ceil(y1) + 2), own: true };
}
/** A town's ground for the terrain: its ways (road/townWays.js) and the rect it holds. @param {{ town: any, region: any, px: number, py: number }} at */
export const settle2TownGround = (at) => { const plan = townPlan(at); return { ways: plan.ways, rect: plan.rect }; };
/** Which of a row of `n` cells (side `side`, the first's middle at x0 + side / 2) at height z lie inside a polygon: its
 *  edges' crossings of the row, even-odd. */
function rowInside(poly, z, x0, side, n, out, at) {
  const crossings = [];
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const a = poly[i], b = poly[j];
    if ((a[1] > z) !== (b[1] > z)) crossings.push(a[0] + ((b[0] - a[0]) * (z - a[1])) / (b[1] - a[1]));
  }
  crossings.sort((a, b) => a - b);
  for (let k = 0; k < n; k++) {
    const x = x0 + (k + 0.5) * side;
    let crossed = 0;
    while (crossed < crossings.length && crossings[crossed] <= x) crossed++;
    out[at + k] = crossed & 1;
  }
}
const inRect = (rect, x, z) => { const dx = x - rect.c[0], dz = z - rect.c[1]; return Math.abs(dx * rect.t[0] + dz * rect.t[1]) <= rect.hw && Math.abs(dx * rect.n[0] + dz * rect.n[1]) <= rect.hd; };

const EMPTY_DATA = Object.freeze({ Header: Object.freeze({ Num3dObjectRecords: 0, NumFlatObjectRecords: 0, NumSection3Records: 0, NumPeopleRecords: 0, NumDoorRecords: 0 }), Block3dObjectRecords: [], BlockFlatObjectRecords: [], BlockSection3Records: [], BlockPeopleRecords: [], BlockDoorRecords: [] });
/** A sown plant as its block's flat, its foot `height` over the plane (rmbFlats.js collectMiscFlats' law read back). */
const sownAt = (x, z, height) => ({ Position: 0, XPos: Math.round(x / GLOBAL_SCALE), YPos: BLOCK_FLATS_OFFSET_Y - Math.round(height / GLOBAL_SCALE), ZPos: Math.round(z / GLOBAL_SCALE) - RMB_DIMENSION,
  TextureArchive: CROP_ARCHIVE, TextureRecord: SOWN_RECORD, FactionID: 0, Flags: 0 });
const model = (id, yPos) => ({ ModelId: String(id), ModelIdNum: id, ObjectType: 0, XPos: 0, YPos: yPos, ZPos: 0, XRotation: 0, YRotation: 0, ZRotation: 0 });
/** A feature as its block's misc model (rmbLayout.js miscModelMatrix: x, (-y + PROPS_OFFSET_Y), z + RMBDimension), turned as a
 *  subrecord is (settle2SubRecordFrame's law). */
function miscAt(feature, originX, originZ) {
  const yRotation = Math.round(((atan2Exact(-feature.dir[0], feature.dir[1]) * 180) / Math.PI) * -ROTATION_DIVISOR);
  return { ModelId: String(feature.id), ModelIdNum: feature.id, ObjectType: 0, XPos: Math.round((feature.c[0] - originX) / GLOBAL_SCALE), YPos: -Math.round(feature.h / GLOBAL_SCALE) + PROPS_OFFSET_Y,
    ZPos: Math.round((feature.c[1] - originZ) / GLOBAL_SCALE) - RMB_DIMENSION, XRotation: 0, YRotation: yRotation, ZRotation: 0 };
}

/**
 * A TOWN'S BLOCK AT CELL (bx, by) as the world-data door's JSON: its ground (its roads and its plaza, the land's own
 * elsewhere), its town map (its buildings' bytes, shut outside its outline), its start markers, and a subrecord and a
 * record for each building whose slot is this cell - at its slot's record, a gap an empty one.
 * @param {{ town: any, region: any, px: number, py: number }} at @param {number} blockX @param {number} blockY
 */
export function settle2BlockJson(at, blockX, blockY) {
  const plan = townPlan(at), originX = blockX * BLOCK, originZ = blockY * BLOCK, x0 = originX - 40, x1 = originX + BLOCK + 40, z0 = originZ - 40, z1 = originZ + BLOCK + 40;
  const rects = plan.rects.filter((rect) => rect.c[0] > x0 && rect.c[0] < x1 && rect.c[1] > z0 && rect.c[1] < z1);
  // no ground of its own: its ways are worn into the land's (townWays.js) - the outline an automap cell, a row at a time
  const inside = new Uint8Array(64 * 64);
  for (let cellRow = 0; cellRow < 64; cellRow++) rowInside(plan.outline, originZ + (cellRow + 0.5) * AUTO, originX, AUTO, 64, inside, cellRow * 64);
  const tile = () => CAPITAL_NO_GROUND;
  const closed = (x, z) => !inside[Math.floor(z / AUTO) * 64 + Math.floor(x / AUTO)];
  const inBlock = ([x, z]) => x >= originX && x < originX + BLOCK && z >= originZ && z < originZ + BLOCK;
  const flats = [...plan.markers.filter(inBlock).map(([x, z, height]) => startMarkerAt(x - originX, z - originZ, height)), ...plan.crops.filter(inBlock).map(([x, z, height]) => sownAt(x - originX, z - originZ, height))];
  const models = plan.features.filter(({ c: centre }) => centre[0] >= originX && centre[0] < originX + BLOCK && centre[1] >= originZ && centre[1] < originZ + BLOCK).map((feature) => miscAt(feature, originX, originZ));
  const json = portBlockJson(settle2BlockName(at.town.ordinal, blockX, blockY), { tile, closed, flats, models });
  const auto = json.RmbBlock.FldHeader.AutoMapData;
  for (let mapRow = 0; mapRow < 64; mapRow++) for (let mapColumn = 0; mapColumn < 64; mapColumn++) {
    const cellX = originX + (mapColumn + 0.5) * AUTO, cellZ = originZ + (63 - mapRow + 0.5) * AUTO, rect = rects.find((candidate) => inRect(candidate, cellX, cellZ));
    if (rect) auto[mapRow * 64 + mapColumn] = rect.byte;
  }
  const here = plan.records.filter((record) => record.slot[0] === blockX && record.slot[1] === blockY);
  const n = here.reduce((most, record) => Math.max(most, record.slot[2] + 1), 0), list = [], subs = [];
  for (let i = 0; i < n; i++) {
    const record = here.find((candidate) => candidate.slot[2] === i);
    list.push({ NameSeed: record?.nameSeed ?? 0, FactionId: record?.factionId ?? 0, Sector: blockY * 8 + blockX, LocationId: 0, BuildingType: record ? record.type : -1, Quality: record?.quality ?? 0 });
    const exterior = record ? { ...EMPTY_DATA, Header: { ...EMPTY_DATA.Header, Num3dObjectRecords: 2 }, Block3dObjectRecords: [model(record.shell, record.yPos), model(fabricDoorModelId(record.donor), record.yPos)] } : EMPTY_DATA;
    subs.push({ XPos: record?.frame.xPos ?? 0, ZPos: record?.frame.zPos ?? 0, YRotation: record?.frame.yRotation ?? 0, Exterior: exterior, Interior: EMPTY_DATA });
  }
  json.RmbBlock.FldHeader.BuildingDataList = list;
  json.RmbBlock.SubRecords = subs;
  return { json, records: Array.from({ length: n }, (_, i) => here.find((candidate) => candidate.slot[2] === i) ?? null) };
}

/** The records a made interior makes when one of them is first read (world/imperialFabricBuildings.js's). */
const MADE_RECORDS = Object.freeze(['header', 'block3dObjectRecords', 'blockFlatObjectRecords', 'blockSection3Records', 'blockPeopleRecords', 'blockDoorRecords']);
const NO_FILE = Object.freeze({});
let _casts = new WeakMap(), _made = new WeakMap();
const MADE_KEEP = 512;
/** A donor's interior from the player's BLOCKS.BSA, read once a file: the cast a building's own interior takes. */
function castOf(blocksFile, donor) {
  if (!blocksFile) return null;
  let cache = _casts.get(blocksFile);
  if (!cache) _casts.set(blocksFile, (cache = new Map()));
  const k = `${donor.block}#${donor.record}`;
  if (!cache.has(k)) cache.set(k, blocksFile.getBlockByName?.(donor.block)?.rmbBlock?.subRecords?.[donor.record]?.interior ?? null);
  return cache.get(k);
}
/** A building's interior plan: its footprint's grid in its door's frame (the frame its subrecord stands it in), its pool,
 *  its storeys and its seed. @param {{ w: number, d: number, key: number, pool: string, storeys: number }} record */
export function settle2InteriorPlan(record) {
  const corners = [[-record.w / 2, 0], [record.w / 2, 0], [record.w / 2, record.d], [-record.w / 2, record.d]], grid = fabricInteriorGrid(corners, [0, 0], [0, -1], 0);
  return fabricInteriorPlan({ key: record.key, pool: record.pool, cells: grid.cells, blind: grid.blind, storeys: record.storeys });
}
/**
 * A BUILDING'S OWN INTERIOR: a MADE interior (world/interior/interiorLayout.js interiorCast) whose records are made when one
 * is first read, `cast` its donor's. The same object for the same building and BLOCKS.BSA while kept (an LRU by its id -
 * the fabric's own keeps by a plot's key, which a town's building does not have).
 * @param {any} building settle2Record's @param {any} blocksFile
 */
export function settle2Interior(building, blocksFile) {
  const host = blocksFile ?? NO_FILE;
  let byId = _made.get(host);
  if (!byId) _made.set(host, (byId = new Map()));
  let out = byId.get(building.id);
  if (out) { byId.delete(building.id); byId.set(building.id, out); return out; }
  const cast = castOf(blocksFile, FABRIC_DONORS[building.donor]);
  /** @type {any} */
  let made = null;
  const record = () => (made ??= fabricInteriorRecord(settle2InteriorPlan(building), cast));
  out = { made: true, cast };
  for (const k of MADE_RECORDS) Object.defineProperty(out, k, { get: () => record()[k], enumerable: true });
  out = Object.freeze(out);
  byId.set(building.id, out);
  if (byId.size > MADE_KEEP) byId.delete(byId.keys().next().value);
  return out;
}

/** A town's block of a name, read as the door reads every block, each building's interior its own; null for none of ours or
 *  a town not installed. @param {string} name @param {any} blocksFile */
export function settle2Block(name, blocksFile) {
  const cell = settle2BlockOf(name), at = cell ? settle2TownOf(cell.ordinal) : null;
  if (!cell || !at) return null;
  const { json, records } = settle2BlockJson(at, cell.bx, cell.by);
  const block = blockFromJson(json, settle2BlockIndex(cell.ordinal, cell.bx, cell.by));
  block.rmbBlock.subRecords.forEach((sub, i) => {
    const record = records[i];
    if (!record) return;
    Object.defineProperty(sub, 'interior', { get: () => settle2Interior(record, blocksFile), enumerable: true, configurable: true });
    sub.footprintM2 = record.w * record.d;   // Its ground, m2 - a house's price (net/onlineHomes.js)
  });
  block.ownNamedBuildings = true;
  return block;
}

/** The family's laws: a name's index (an installed town's alone) and an index's name. */
export const settle2FamilyIndexOf = (name) => { const cell = settle2BlockOf(name); return cell && settle2TownOf(cell.ordinal) ? settle2BlockIndex(cell.ordinal, cell.bx, cell.by) : -1; };
export const settle2FamilyNameOf = (index) => { const cell = settle2BlockAt(index); return cell && settle2TownOf(cell.ordinal) ? settle2BlockName(cell.ordinal, cell.bx, cell.by) : null; };
let _installed = false;
/** The towns' blocks, shells and doors on their doors, once (before the first build reads a town). */
export function installSettle2() {
  if (_installed) return;
  _installed = true;
  installSettle2Models();
  installFabricDoors();
  registerPortBlockFamily({ indexOf: settle2FamilyIndexOf, nameOf: settle2FamilyNameOf, make: settle2Block, keep: 192 });
}
/** Test seam: install again (after the door's reset), the interiors made again. */
export function _resetSettle2() { _installed = false; _casts = new WeakMap(); _made = new WeakMap(); }
