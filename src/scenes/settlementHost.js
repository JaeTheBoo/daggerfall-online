// @ts-check
// THE SETTLEMENTS, WHERE THEY STAND - the streaming
// world's pool on the yards' shape (merchantYardsHost.js). Each built pixel whose worker laid out a settlement
// (`p.settlement`, settlement/settlementStand.js) is dressed here from its row and that layout, its ground and buildings
// made models (settlement/settlementModels.js, a model family the pipeline uploads), drawn at the pixel's translation,
// filed with the collider, and its doors handed to the modes with each building's record and its generated rooms.
// THE FOUR HOSTS: scenes/world.js WIRED; scenes/worldModes.js WIRED through world.js's doorTargets and
// buildingDataForDoor (no line of its own); scenes/exterior.js and scenes/dungeonContext.js FLAGGED: they stream no pixel.
import { registerCustomModelFamily, forgetFamilyModel } from '../world/customModels.js';
import { installFabricDoors } from '../world/imperialFabricBuildings.js';   // the doors' models: the Imperial City installs them only when it builds
import { SETTLEMENT_ROWS, settlementInput } from '../world/settlement/settlementPlaces.js';
import { dressSettlement } from '../world/settlement/settlementGen.js';
import { groundModel, yardMesh, buildingPiece, buildingInterior, buildingRecord, groundModelId, buildingModelId, featuresModelId, isSettlementModelId, SETTLEMENT_MODEL_RUN, SETTLEMENT_SLOTS } from '../world/settlement/settlementModels.js';
import { featuresModel, featureSolids } from '../world/settlement/settlementFeatures.js';
import { onFloatingFrame, floatingFrameOf } from '../player/collider.js';
import { localAabb, transformedAabb } from '../render/frustum.js';
import { DECOR_DRAW, DECOR_SHADOW, DECOR_SKIP, castOnly } from './decor/decorRoom.js';
import { regionOfTheatre } from '../formats/mapsTables.js';
import { theatreAt } from '../world/worldWide/worldGrid.js';
import { townLookBase } from '../world/urban/townLook.js';
import { INTERIOR_SEASON, applyClimate } from '../world/climateSwaps.js';
import { remapSubMeshes } from '../world/texRemap.js';   // its pictures by its pixel's climate table
import { tileWaters } from '../world/settlement/settlementStand.js';
import { trs } from '../world/mat4.js';
import { stampStreets } from '../world/road/roadLine.js';   // its streets drawn by its pixel's lines
import { cobbledIn } from '../world/settlement/settlementStyles.js';   // a village's streets earth, a town's cobbled
import { roadEdgesOn } from '../render/roadEdgeGlsl.js';   // whether the ground draws its roads by their lines
import { pageHas } from '../systems/pageQuery.js';
import { isResidence } from '../world/buildingNames.js';

/** The models the family answers, by id: made when a settlement is stood, dropped when it goes. */
const _models = new Map();
let _family = false;
/** The family, once a page (world/customModels.js): solid, its pictures the capitals' own, swapped by its pixel's climate
 *  table (askSeason); and the fabric's doors. */
export function installSettlementModels() {
  if (_family) return;
  _family = true;
  installFabricDoors();
  registerCustomModelFamily({ owns: isSettlementModelId, build: (id) => _models.get(id) ?? null, keep: 4096, climateFree: false });
}

/**
 * A model of a town asked of its built pixel's climate table (world/portWinter.js: a roof's and a ground's snow in
 * winter), each model once a table. The table's recipe keeps it, so the snow's re-skin of the pixel asks it again in
 * the new season (scenes/pixelBuild.js reskinPixelNow); a pixel built again brings a new table, asked afresh. Answers
 * the table to draw it by, or null before its pixel stands.
 * @param {any} town @param {number} id @param {any} gpuMesh @param {any} pipeline the pipeline its pixel's hold falls back on
 */
export function askSeason(town, id, gpuMesh, pipeline) {
  const entry = town.entry, table = entry?.texRemap ?? null;
  if (!table) return null;
  if (town.table !== table) [town.table, town.asked] = [table, new Set()];
  if (town.asked.has(id)) return table;
  const deps = entry.placeHold ?? pipeline;
  if (!gpuMesh?.subMeshes || !deps?.getTexture) return table;
  town.asked.add(id);
  const climate = entry.townClimate, season = entry.season;
  remapSubMeshes(gpuMesh.subMeshes, table, (archive, record) => applyClimate(archive, record, climate, season), deps, climate).catch(() => town.asked.delete(id));
  return table;
}

/** Each house's yard frame (scenes/pixelBuild.js homeFrames' shape: its place, its box and its footprint's rect,
 *  pixel-local), filed on its pixel's own map so the yards stand round it. @param {any} town @param {any} frames */
export function fileHomeFrames(town, frames) {
  if (!(frames instanceof Map)) return;
  town.homeFrames = frames;
  for (const [i, x] of town.pieces.entries()) {
    const b = town.plan.buildings[i], record = x.record;
    if (!isResidence(record.buildingType) || frames.has(record.buildingKey)) continue;
    const easts = b.footprint.map((point) => point[0]), norths = b.footprint.map((point) => point[1]), floor = x.piece.frame[13];
    const rect = [Math.min(...easts), Math.min(...norths), Math.max(...easts), Math.max(...norths)];
    frames.set(record.buildingKey, { at: [b.at[0], floor, b.at[1]], box: [rect[0], floor, rect[1], rect[2], floor + HOUSE_HEIGHT, rect[3]], rects: [rect], grounds: [], type: record.buildingType, faction: record.factionId ?? 0, parts: [], terraced: false });
    town.homeKeys.push(record.buildingKey);
  }
}
/** How high a house's yard box reaches over its floor, metres - two storeys and a roof. */
export const HOUSE_HEIGHT = 9;
/** The settlement's ground (its streets' paving, its links, its decks) and its yards drawn toward the eye by this many
 *  depth steps (polygonOffset's units): a fixed lift parts two surfaces only while the depth buffer's step is finer than
 *  it, about 450 m for the streets' 6 cm, and a town is drawn out to the far plane. So a street wins over its yard and a
 *  yard over the carved ground under it at every range, by two steps each. */
export const GROUND_DEPTH_STEPS = -4, YARD_DEPTH_STEPS = -2;
/** Whether a built pixel draws its ground at full resolution at any range: a settlement's does. The far ring's
 *  every-fourth-sample chords stand up to 3 m over its pads, whose yards and paving are drawn at their own heights.
 *  @param {any} entry a built pixel's */
export const fullResGround = (entry) => !!entry?.settlement;
/** A draw made `steps` depth steps toward the eye, the state put back. @param {WebGL2RenderingContext|null|undefined} gl
 *  @param {number} steps @param {() => any} draw */
function toward(gl, steps, draw) {
  if (!gl) return draw();
  gl.enable(gl.POLYGON_OFFSET_FILL);
  gl.polygonOffset(0, steps);
  try { return draw(); } finally { gl.disable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(0, 0); }
}

/** The model runs a settlement takes, published or grown, from a free list oldest-let-go first: a run comes round again
 *  only after every other was let go, its meshes long settled, and never while a settlement stands on it. */
export { SETTLEMENT_SLOTS };
const _free = Array.from({ length: SETTLEMENT_SLOTS }, (_, i) => i);
/** A free run, or -1 when every run stands. */
export const takeSlot = () => _free.shift() ?? -1;
/** How many runs are free. */
export const slotsFree = () => _free.length;
/** A run let go, to come round last. @param {number} slot */
export const releaseSlot = (slot) => {
  if (slot >= 0 && slot < SETTLEMENT_SLOTS && !_free.includes(slot)) _free.push(slot);
};
/** Settlements stood in one frame at most: a stand is tens of milliseconds of dressing and meshing. */
export const STANDS_PER_FRAME = 1;
const IDENTITY = trs(0, 0, 0, 0, 0, 0);

/**
 * A settlement on its built pixel, dressed: its plan, its pieces and its doors, pixel-local. Pure but for the model map.
 * a grown town's outskirts carry their own input and job (world/settlement/townGrowth.js); every settlement takes `slot`'s run.
 * @param {{ px: number, py: number, tilemap?: Uint8Array, roadLine?: Uint32Array|null, settlement: { ordinal: number, layout: any, growth?: boolean, input?: any, job?: any } }} pixel
 * @param {any} blocksFile @param {number} [slot] @param {boolean} [lines] whether the ground draws its roads by their lines
 */
export function standSettlement(pixel, blocksFile, slot = -1, lines = roadEdgesOn()) {
  const held = pixel.settlement, row = held.growth ? null : SETTLEMENT_ROWS[held.ordinal];
  if (!(slot >= 0 && slot < SETTLEMENT_SLOTS) || (held.growth ? !(held.input && held.job) : !row)) return null;
  const input = held.growth ? held.input : settlementInput(row, pixel.px, pixel.py), layout = held.layout;
  const name = held.growth ? held.job.name : row.name, style = held.growth ? held.job.style : row.style, run = slot;
  const cobbled = cobbledIn(held.growth ? held.job.type : row.type);
  const { plan } = dressSettlement(input, layout, { check: false });   // its plan held to the contract where it is made and published
  const town = { place: input.place, name, regionIndex: held.growth ? held.job.regionIndex : regionOfTheatre(theatreAt(pixel.px, pixel.py)), blocks: held.growth ? held.job.blocks ?? 1 : 1 };
  const floorOf = new Map(plan.pads.map((pad) => [pad.id, layout.datum + pad.y]));
  // its yards, the terrain's own ground over each dry pad, its paving left off them; a pad on its pixel's water stays
  // paved whole (a quay's)
  const dry = dryOn(pixel.tilemap);
  // where the ground draws its roads by their lines, its streets on its dry cut pads are stamped into them -
  // drawn on its yards by the terrain with their own soft edge - and its ground model lays no street quad
  const lined = !!lines && !!pixel.roadLine;
  if (lined) stampPlanStreets(plan, /** @type {Uint32Array} */ (pixel.roadLine), dry, cobbled);
  const pieces = plan.buildings.map((b, i) => {
    const piece = buildingPiece(plan, b, /** @type {number} */ (floorOf.get(b.pad)) + (b.lift ?? 0), style);
    const record = buildingRecord(town, b, piece.area);
    let interior = null;
    const dfBlock = { name: `SETTLE${input.place}.${b.key}`, index: -1, rmbBlock: { subRecords: [{ get interior() { return (interior ??= buildingInterior(input.place, b, piece, blocksFile)); } }] } };
    return { id: buildingModelId(run, i), piece, record, dfBlock };
  });
  if (pieces.length >= SETTLEMENT_MODEL_RUN - 1) return null;   // its features keep the run's last id
  return {
    yard: yardMesh(plan, layout.datum, dry),
    row, name, plan, town, datum: layout.datum, groundId: groundModelId(run), ground: groundModel(plan, layout.datum, new Map(layout.cells.map((cell) => [cell.id, cell])), style, dry, !lined, cobbled), lined, cobbled, roadLine: pixel.roadLine ?? null,
    featuresId: featuresModelId(run), features: featuresModel(plan, layout.datum, style), solids: featureSolids(plan), pieces, climateBase: townLookBase(style) ?? 300,
  };
}

/** Whether a pad stands dry on its pixel's tiles (none read, every pad). @param {Uint8Array|undefined} tilemap */
function dryOn(tilemap) {
  const wet = tilemap ? tileWaters(tilemap) : null;
  return (/** @type {any} */ pad) => !wet || !padSpots(pad.poly).some(([e, n]) => wet(e, n));
}
/** A plan's streets on its dry cut pads stamped into its pixel's road lines, each in its own pad.
 *  @param {any} plan @param {Uint32Array} roadLine @param {(pad: any) => boolean} dry @param {boolean} cobbled */
function stampPlanStreets(plan, roadLine, dry, cobbled) {
  const padOf = new Map(plan.pads.map((/** @type {any} */ pad) => [pad.id, pad])), shift = (/** @type {readonly (readonly number[])[]} */ ring) => ring.map(([e, n]) => [e + plan.origin.east, n + plan.origin.north]);
  const onDryCut = (/** @type {any} */ street) => { const pad = padOf.get(street.pad); return pad && !pad.legacy && pad.base !== 'raised' && dry(pad); };
  stampStreets(roadLine, plan.streets.filter(onDryCut).map((/** @type {any} */ street) => ({ width: street.width, earth: !cobbled, path: shift(street.path), within: shift(padOf.get(street.pad).poly) })));
}

/**
 * @param {{ renderer?: any, pipeline?: any, collider?: () => any, built: () => Iterable<any>, translation: (px: number, py: number, out?: number[]) => number[],
 *   blocksFile?: () => any, feet?: () => (number[]|null), exterior?: () => boolean, lines?: () => boolean }} deps
 */
export function createSettlementHost({ renderer = null, pipeline = null, collider = () => null, built, translation, blocksFile = () => null, feet = () => null, exterior = () => true, lines = roadEdgesOn }) {
  installSettlementModels();
  /** @type {Map<string, any>} */ const stood = new Map();
  const broken = new WeakSet();   // a plan whose stand threw: tried once, its run given back
  let doorsGen = 0;   // moved as a settlement stands or goes: the modes' door picks are cached by it
  let yardsDrawn = 0;   // a probe's count: the yards drawn since the page began
  const shift = [0, 0, 0];
  const mesh = (town, id) => {
    const src = town.hold ?? pipeline;
    if (town.meshes.has(id) || !src?.getGpuMesh) return;
    town.meshes.set(id, null);
    Promise.resolve(src.getGpuMesh(id)).then((gpuMesh) => town.meshes.set(id, gpuMesh ?? null), () => {});   // one taken down meanwhile is no one's
  };
  function stand(pixel, key) {
    const slot = takeSlot();
    /** @type {any} */ let made = null;
    /** @type {any} */ let town = null;
    try {
      made = standSettlement(pixel, blocksFile(), slot, lines());   // its streets the lines' where the ground draws them
      if (!made) { releaseSlot(slot); return; }
      _models.set(made.groundId, made.ground);
      _models.set(made.featuresId, made.features);
      for (const x of made.pieces) _models.set(x.id, x.piece.model);
      // Its meshes held through its own hold, let go as it goes (scenes/dataPipeline.js holdPlace)
      const hold = pipeline?.holdPlace?.('settlement', key) ?? null;
      town = { key, px: pixel.px, py: pixel.py, slot, src: pixel.settlement, ...made, hold, meshes: new Map(), colAt: false, scene: null, homeFrames: null, homeKeys: [], at: [0, 0, 0], ride: null, entry: pixel, table: null, asked: new Set(),
        boxes: { ground: localAabb(made.ground.positions), features: made.features.indices.length ? localAabb(made.features.positions) : null, pieces: made.pieces.map((x) => localAabb(x.piece.model.positions)) } };
      // its collider rides the floating frame as a pixel's own buckets do: filed once, never again as the origin moves
      town.ride = onFloatingFrame(floatingFrameOf(translation), () => translation(town.px, town.py, town.at));
      fileHomeFrames(town, pixel.homeFrames);   // Its houses' yards (scenes/homeYards.js reads a built pixel's homeFrames)
      stood.set(key, town);
      doorsGen++;
      mesh(town, town.groundId);
      mesh(town, town.featuresId);
      for (const x of town.pieces) { mesh(town, x.id); mesh(town, x.piece.doorId); }
    } catch (e) {
      // a plan that cannot stand is let go whole - its slot, its hold, its models - and not asked again each frame
      broken.add(pixel.settlement);
      console.warn('[settlements]', e?.message ?? e);
      if (town) takeDown(town);
      else {
        if (made) for (const id of [made.groundId, made.featuresId, ...made.pieces.map((/** @type {any} */ x) => x.id)]) _models.delete(id);
        releaseSlot(slot);
      }
    }
  }
  /** A pixel built again in place swaps its entry with no frame between: the same plan files its yards on the new entry,
   *  another (roads landed under a grown town) is taken down and stood again - when this frame may stand one (answers so). */
  function restand(town, entry, mayStand) {
    const same = (a, b) => JSON.stringify(a.layout) === JSON.stringify(b.layout) && JSON.stringify(a.input ?? null) === JSON.stringify(b.input ?? null);
    if (town.src !== entry.settlement && town.alikeOf !== entry.settlement) [town.alikeOf, town.alike] = [entry.settlement, same(town.src, entry.settlement)];   // asked once an entry, not each frame it waits
    if (town.src !== entry.settlement && !town.alike) {
      if (!mayStand) return false;   // the old plan stands a frame longer
      takeDown(town);
      stand(entry, town.key);
      return true;
    }
    town.src = entry.settlement;
    // the new entry draws its roads by its own lines: its streets stamped in, its texture written again on the next draw
    if (town.lined && entry.roadLine && entry.roadLine !== town.roadLine) {
      stampPlanStreets(town.plan, entry.roadLine, dryOn(entry.tilemap), town.cobbled);
      [town.roadLine, town.linesWritten] = [entry.roadLine, false];
    }
    if (town.homeFrames === (entry.homeFrames ?? null)) return false;
    for (const k of town.homeKeys) town.homeFrames?.delete(k);
    town.homeKeys = [];
    fileHomeFrames(town, entry.homeFrames);
    return false;
  }
  function takeDown(town) {
    stood.delete(town.key);
    if (town.yardSurface) town.yardOwner?.destroyMesh?.(town.yardSurface);
    town.yardSurface = null;
    doorsGen++;
    releaseSlot(town.slot);
    town.hold?.release?.();
    for (const k of town.homeKeys) town.homeFrames?.delete(k);
    collider()?.removeBucket?.(`settlement:${town.key}`);
    // its ids come again (a row's run, a slot round again): their kept models go with it
    for (const id of [town.groundId, town.featuresId, ...town.pieces.map((x) => x.id)]) { _models.delete(id); forgetFamilyModel(id); }
  }
  /** Its scene matrices and doors, made again when the floating origin moves. */
  function scene(town) {
    translation(town.px, town.py, shift);
    if (town.scene && town.scene.t[0] === shift[0] && town.scene.t[1] === shift[1] && town.scene.t[2] === shift[2]) return town.scene;
    const at = (matrix) => { const moved = Float32Array.from(matrix); moved[12] += shift[0]; moved[13] += shift[1]; moved[14] += shift[2]; return moved; };
    const ground = trs(shift[0], shift[1], shift[2], 0, 0, 0);
    const pieces = town.pieces.map((x, i) => { const frame = at(x.piece.frame); return { id: x.id, frame, doorId: x.piece.doorId, doorFrame: at(x.piece.doorFrame), box: transformedAabb(town.boxes.pieces[i], frame) }; });
    const doors = town.pieces.map((x, i) => x.piece.doors?.[0] && ({
      door: { ...x.piece.doors[0], matrix: pieces[i].doorFrame }, localDoor: x.piece.doors[0], dfBlock: x.dfBlock, recordIndex: 0,
      climateBase: town.climateBase, season: INTERIOR_SEASON, settlement: x.record,
    })).filter(Boolean);
    const groundBox = transformedAabb(town.boxes.ground, ground), featuresBox = town.boxes.features && transformedAabb(town.boxes.features, ground);
    return (town.scene = { t: [shift[0], shift[1], shift[2]], ground, groundBox, featuresBox, pieces, doors });
  }
  /** Its collider: the ground, its features and every building, filed once in the pixel's frame; held back while feet stand
   *  inside a wall, a building's or a feature's (a fort's wall, a tower, a well). */
  function standCollider(town) {
    const col = collider();
    if (!col?.addMesh || town.colAt) return;
    const feetNow = feet(), origin = translation(town.px, town.py, town.at);
    if (feetNow && [...town.plan.buildings.map((b) => b.footprint), ...town.solids].some((ring) => inside(ring, feetNow[0] - origin[0], feetNow[2] - origin[2]))) return;
    const bucket = `settlement:${town.key}`;
    col.removeBucket?.(bucket);
    col.addMesh(bucket, town.ground.positions, town.ground.indices, IDENTITY, town.ride);
    if (town.yard.indices.length) col.addMesh(bucket, town.yard.positions, town.yard.indices, IDENTITY, town.ride);   // its yards' floor: their paving is left off
    if (town.features.indices.length) col.addMesh(bucket, town.features.positions, town.features.indices, IDENTITY, town.ride);
    for (const x of town.pieces) col.addMesh(bucket, x.piece.model.positions, x.piece.model.indices, x.piece.frame, town.ride);
    town.colAt = true;
  }
  // a shot-mode probe's view (tools/settlementWorldProbe.mjs): each stood settlement, its middle in the scene, its doors
  if (typeof window !== 'undefined' && pageHas('shot')) {
    /** @type {any} */ (window).__settlementView = () => [...stood.values()].map((town) => {
      const townScene = scene(town), plaza = town.plan.pads.find((pad) => pad.id === 'plaza') ?? town.plan.pads[0];
      const mid = plaza.poly.reduce((a, point) => [a[0] + point[0] / plaza.poly.length, a[1] + point[1] / plaza.poly.length], [0, 0]);
      return { key: town.key, name: town.name, buildings: town.plan.buildings.length, ready: [...town.meshes.values()].filter(Boolean).length, meshes: town.meshes.size, yards: { tris: (town.yard?.indices.length ?? 0) / 3, drawn: yardsDrawn, made: !!town.yardSurface },
        plan: town.plan.buildings.map((b) => ({ key: b.key, anchor: b.anchor, type: b.type, access: b.access, at: b.at, yaw: b.yaw })),   // what a protected key names, for tools/settlementRevise.mjs's ground to be held to
        mid: [townScene.t[0] + mid[0], townScene.t[1] + town.datum + plaza.y, townScene.t[2] + mid[1]],
        doors: townScene.doors.slice(0, 3).map((door) => ({ at: [door.door.matrix[12], door.door.matrix[13], door.door.matrix[14]], facing: town.plan.buildings.find((b) => b.key === door.settlement.buildingKey)?.entrances[0].facing, type: door.settlement.buildingType })) };
    });
  }
  return {
    /** Stand what the built pixels hold, take down what left. A throw is warned here, so the world's frame calls it bare. */
    frame() {
      try {
        const live = new Set();
        let stands = STANDS_PER_FRAME;
        for (const pixel of built()) {
          if (!pixel?.settlement) continue;
          const key = `${pixel.px},${pixel.py}`;
          live.add(key);
          const town = stood.get(key);
          if (town) town.entry = pixel;   // its pixel's own table, a rebuilt pixel's new one
          if (!town) { if (stands > 0 && !broken.has(pixel.settlement)) { stands--; stand(pixel, key); } }
          else if ((town.src !== pixel.settlement || town.homeFrames !== (pixel.homeFrames ?? null)) && restand(town, pixel, stands > 0)) stands--;
        }
        for (const town of [...stood.values()]) if (!live.has(town.key)) takeDown(town);
        for (const town of stood.values()) standCollider(town);
      } catch (e) { console.warn('[settlements]', e?.message ?? e); }
    },
    /** Each settlement's ground, features and buildings; `cull` the street's view test (world.js yardCull), asked of each
     *  piece's box: in view drawn, off screen in a shadow's reach cast alone, else neither. Answers how many it drew. */
    draw(target = renderer, cull = null) {
      if (!target?.drawMesh || !exterior()) return 0;
      let n = 0;
      const one = (town, id, matrix, box) => {
        const verdict = cull && box ? cull(box) : DECOR_DRAW, mesh = town.meshes.get(id);
        if (!mesh || verdict === DECOR_SKIP) return 0;
        (verdict === DECOR_SHADOW ? castOnly(target) : target).drawMesh(mesh, matrix, askSeason(town, id, mesh, pipeline));
        return verdict === DECOR_DRAW ? 1 : 0;
      };
      for (const town of stood.values()) {
        const townScene = scene(town);
        n += toward(target.gl, GROUND_DEPTH_STEPS, () => one(town, town.groundId, townScene.ground, townScene.groundBox)) + one(town, town.featuresId, townScene.ground, townScene.featuresBox);
        for (const x of townScene.pieces) n += one(town, x.id, x.frame, x.box) + one(town, x.doorId, x.doorFrame, x.box);
      }
      return n;
    },
    /** A built pixel's settlement's yards, drawn in the ground's own pass right after its pixel (world.js, the ground drawn last) with
     *  its pixel's tile array, tilemap, ecotone and snow - so a yard wears what the land round it wears: the climate's, the
     *  land's dress, the season's and a ground mod's. Made on its first draw by the renderer that draws it. Answers whether. */
    drawYards(drawer, pixel, arrayTex, eco = null, snow = null) {
      if (!pixel?.settlement || !exterior() || !drawer?.createTerrainDecal || !pixel.tilemapTex || !pixel._pixelMatrix) return false;
      const town = stood.get(`${pixel.px},${pixel.py}`);
      if (!town?.yard?.indices.length) return false;
      if (!town.yardSurface) { town.yardOwner = drawer; town.yardSurface = drawer.createTerrainDecal(town.yard.positions, town.yard.normals, town.yard.indices); }
      if (town.lined && !town.linesWritten && drawer.writeTilemapTexture) { drawer.writeTilemapTexture(pixel.tilemapTex, pixel._dwBytes ?? pixel.tilemapBytes, 128); town.linesWritten = true; }   // its streets into its pixel's texture
      toward(drawer.gl, YARD_DEPTH_STEPS, () => drawer.drawTerrain(town.yardSurface, pixel._pixelMatrix, arrayTex, pixel.tilemapTex, 6.4, false, eco, snow));
      yardsDrawn++;
      return true;
    },
    /** The modes' doors: each building's, in the scene, its record (`settlement`) and its rooms (`dfBlock`) riding along. */
    doorTargets() {
      const out = [];
      if (exterior()) for (const town of stood.values()) out.push(...scene(town).doors);
      return out;
    },
    /** The plan stood on a pixel, or null (a probe's, a test's). */
    planAt: (px, py) => stood.get(`${px},${py}`)?.plan ?? null,
    /** The run and model ids a pixel's settlement stands on, or null (a probe's, a test's). */
    doorsGen: () => doorsGen,
    idsAt: (px, py) => { const town = stood.get(`${px},${py}`); return town ? { slot: town.slot, ground: town.groundId, features: town.featuresId } : null; },
    count: () => stood.size,
    destroyAll() { for (const town of [...stood.values()]) takeDown(town); },
  };
}

/** A pad's corners, its edges' middles and its middle: where it is asked whether it stands on water. @param {any} poly */
function padSpots(poly) {
  const mid = poly.reduce((sum, point) => [sum[0] + point[0] / poly.length, sum[1] + point[1] / poly.length], [0, 0]);
  return [...poly, ...poly.map((point, i) => { const next = poly[(i + 1) % poly.length]; return [(point[0] + next[0]) / 2, (point[1] + next[1]) / 2]; }), mid];
}

/** Is a pixel-local point (x east, z north) inside a footprint? @param {any} footprint @param {number} x @param {number} z */
function inside(footprint, x, z) {
  let crossed = false;
  for (let i = 0, j = footprint.length - 1; i < footprint.length; j = i++) {
    const a = footprint[i], b = footprint[j];
    if ((a[1] > z) !== (b[1] > z) && x < ((b[0] - a[0]) * (z - a[1])) / (b[1] - a[1]) + a[0]) crossed = !crossed;
  }
  return crossed;
}
