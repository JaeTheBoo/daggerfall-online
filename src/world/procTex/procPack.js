// @ts-check
// THE PACK: every picture Daggerfall Online paints for itself - each record of each archive the forged world wears (the
// Prop Forge, the Building Forge, the Room Kit and the Forge's dungeons name it, or a climate or season swaps one of
// theirs for it) and the ground's twelve sets - painted by the recipes, never read from the game. `paintPackPicture`
// paints one; `installPack` puts them all on the texture door, painted when an archive is first asked for
// (procPackWorker.js, off the main thread).
import { PROP_TABLE } from '../props/propTable.js';
import { BUILDING_TABLE } from '../buildings/buildingTable.js';
import { KIT_TABLE } from '../kit/kitTable.js';
import { FORGE_STYLE_SETS, FORGE_ROLE, FORGE_EXIT_TEXTURE } from '../forge/forgePictures.js';
import { ALTERNATE_VALID_ARCHIVES } from '../dungeon/dungeonTexturePool.js';
import { applyClimate, SEASON, getClimateTextureInfo, CLIMATE_SET_NAMES } from '../climateSwaps.js';
import { catalogRecords } from './procCatalog.js';
import { paintScale, currentPaintScale } from './procSurface.js';
import { finish } from './procFinish.js';
import { shadeSpec, RAMPS } from './procRamps.js';
import { hash01 } from './procNoise.js';
import { paintTerrain, TERRAIN_ARCHIVES } from './recipes/procGround.js';
import { paintWall, winterOver, wallSeed, WALL_FAMILIES, SPECIAL_SUMMER } from './recipes/procWalls.js';
import { paintRoom, paintPainting } from './recipes/procRooms.js';
import { paintThing } from './recipes/procThings.js';

/** The paint scale the pack paints at: sub-texels a texel side, averaged down as a reduced painting is. */
export const PACK_SCALE = 2;
const CLIMATE_BASES = [0, 100, 300, 400];
const SIDE = ['wall', 'wall', 'ceiling', 'floor', 'wall', 'wall'];

/** Every picture the forges name, `archive.record` to the uses it is named for (wall, roof, floor, door...). */
function forgedUses() {
  const uses = new Map();
  const note = (look, use) => {
    if (!look) return;
    const key = `${look[0]}.${look[1]}`;
    if (!uses.has(key)) uses.set(key, new Set());
    uses.get(key).add(use);
  };
  for (const piece of Object.values(PROP_TABLE)) {
    piece.looks.forEach((look) => note(look, 'prop'));
    note(piece.doorLook, 'door');
    note(piece.bedding, 'cloth');
  }
  for (const building of Object.values(BUILDING_TABLE)) {
    building.walls.forEach((look) => note(look, 'wall'));
    building.roofs.forEach((look) => note(look, 'roof'));
    note(building.glass, 'window');
    note(building.doorLook, 'door');
  }
  for (const piece of Object.values(KIT_TABLE)) {
    for (const face of piece.faces) note(piece.pictures[face[6]], SIDE[face[0]]);
    for (const tri of piece.sloped ?? []) note(piece.pictures[tri[0]], 'slope');
  }
  note([67, 0], 'prop');
  // the Forge's dungeons: every set a style wears and every set a dungeon's texture table may draw in its place, each
  // record by the role its faces take, and the way out's door
  for (const set of new Set([...Object.values(FORGE_STYLE_SETS).flat(), ...ALTERNATE_VALID_ARCHIVES]))
    for (const [role, record] of Object.entries(FORGE_ROLE)) note([set, record], role === 'floor' || role === 'ceiling' ? role : 'wall');
  note(FORGE_EXIT_TEXTURE, 'door');
  // each named picture's every climate and season, its uses carried to them
  const wanted = new Map();
  for (const [key, use] of uses) {
    const [archive, record] = key.split('.').map(Number);
    if (CLIMATE_SET_NAMES[getClimateTextureInfo(archive).textureSet] === 'Exterior_Terrain') continue;
    for (const base of CLIMATE_BASES)
      for (const season of Object.values(SEASON)) {
        const at = `${applyClimate(archive, record, base, season)}.${record}`;
        if (!wanted.has(at)) wanted.set(at, new Set());
        use.forEach((one) => wanted.get(at).add(one));
      }
  }
  return wanted;
}

let _uses = null;
/** The uses of every picture the pack paints, `archive.record` to its set of uses (empty for a record unnamed). */
export function packUses() {
  return (_uses ??= forgedUses());
}

/** Every archive the pack paints whole (the ground's sets aside), each that the catalog holds. */
export function packArchives() {
  const out = new Set();
  for (const key of packUses().keys()) {
    const archive = Number(key.split('.')[0]);
    if (catalogRecords(archive)) out.add(archive);
  }
  return [...out].sort((a, b) => a - b);
}

/** A winter archive's summer one: the exterior set it is the snowed turn of, or null. */
export function summerOf(archive) {
  if (archive >= 500 || archive % 100 === 2 || archive % 100 === 3 || archive % 100 === 4) return null;
  const below = getClimateTextureInfo(archive - 1);
  const summer = archive - 1;
  return below.supportsWinter && (WALL_FAMILIES[summer] || SPECIAL_SUMMER.includes(summer) || isRoofSet(summer)) ? summer : null;
}
const isRoofSet = (archive) => archive < 500 && archive % 100 === 69;

/** The record's recipe and its context, painted at the pack's scale. */
function recipeFor(ctx) {
  const set = ctx.archive % 100;
  if (ctx.archive < 500 && set === 48) return paintPainting(ctx);
  return paintWall(ctx) ?? paintRoom(ctx) ?? paintThing(ctx);
}

/**
 * THE PICTURE for `archive`'s `record` (frame `frame`): `{ width, height, data, glass }` - RGBA top row first, and
 * a window's glass texels (1 a pane), null for a picture with no window - or null where the pack paints nothing. The
 * same every time it is asked.
 * @param {number} archive @param {number} record @param {number} [frame]
 */
export function paintPackPicture(archive, record, frame = 0) {
  const size = catalogRecords(archive)?.[record];
  if (!size) return null;
  const was = currentPaintScale();
  paintScale(PACK_SCALE);
  try {
    if (TERRAIN_ARCHIVES.includes(archive)) return { ...paintTerrain(archive, record), glass: null };
    const summer = summerOf(archive);
    const own = summer ?? archive;
    const ctx = {
      archive: own,
      record,
      frame,
      frames: size.frames,
      width: size.width,
      height: size.height,
      seed: wallSeed(own, record),
      winter: summer !== null,
      uses: packUses().get(`${archive}.${record}`) ?? packUses().get(`${own}.${record}`) ?? new Set(),
    };
    const job = recipeFor(ctx);
    if (!job) return null;
    if (job.picture) return { ...job.picture, glass: null };
    const opts = { archive: own, record, ...job.finish };
    // a winter wall is its summer picture with the snow's texels laid over it, so the two differ only where the
    // snow lies: a face drawn in shade proportions would otherwise shift its shades round the snow
    const under = summer !== null && !isRoofSet(own) ? finish(copySurface(job.surf), job.mats, opts) : null;
    if (summer !== null) {
      if (isRoofSet(own)) blanket(job, ctx.seed);
      else winterOver(job.surf, job.mats, ctx.seed, job.snow);
    }
    const picture = finish(job.surf, job.mats, opts);
    if (under) keepUnderSnow(picture, under, job.surf, job.mats);
    return { ...picture, glass: job.window ? glassOf(job.surf, job.mats) : null };
  } finally {
    paintScale(was);
  }
}

/** A surface's copy, every layer its own. */
function copySurface(surf) {
  const copy = Object.create(Object.getPrototypeOf(surf));
  for (const [key, value] of Object.entries(surf)) copy[key] = ArrayBuffer.isView(value) ? /** @type {any} */ (value).slice() : value;
  return copy;
}

/** A winter picture's texels that are not mostly snow or ice, put back as its summer picture painted them. */
function keepUnderSnow(picture, under, surf, mats) {
  const snowy = new Set([mats.snow, mats.ice].filter((k) => k !== undefined));
  const sub = surf.ss;
  for (let y = 0; y < surf.h; y++)
    for (let x = 0; x < surf.w; x++) {
      let n = 0;
      for (let j = 0; j < sub; j++) for (let i = 0; i < sub; i++) if (snowy.has(surf.mat[(y * sub + j) * surf.gw + x * sub + i])) n++;
      if (n * 2 > sub * sub) continue;
      const at = (y * surf.w + x) * 4;
      for (let k = 0; k < 4; k++) picture.data[at + k] = under.data[at + k];
    }
}

/** Daggerfall's snowed roof: one even sheet, its palest lavender and grey dithered. */
const ROOF_SNOW = 'lav 0 .2/.2 *.51, gry 0 .2/.2 *.49';

/** A snowed roof: the whole roof under one flat sheet of snow, as Daggerfall's winter roofs lie. */
function blanket(job, seed) {
  const sheet = shadeSpec(ROOF_SNOW);
  const snow = job.mats.ramps.length;
  job.mats = { ...job.mats, ramps: [...job.mats.ramps, RAMPS.snow], runs: [...job.mats.runs, sheet.runs], counts: [...job.mats.counts, sheet.counts] };
  job.surf.each((x, y, i) => {
    job.surf.mat[i] = snow;
    job.surf.tone[i] = 0.5 + (hash01(seed, x, y) - 0.5) * 0.1;
    job.surf.height[i] = 0;
  });
}

/** The texels whose sub-texels are mostly glass, as a picture's mask (1 a pane), or null for a picture with none. */
function glassOf(surf, mats) {
  const glassy = new Set(Object.entries(mats).filter(([name, k]) => typeof k === 'number' && name.startsWith('glass')).map(([, k]) => k));
  if (!glassy.size) return null;
  const sub = surf.ss;
  const out = new Uint8Array(surf.w * surf.h);
  let any = false;
  for (let y = 0; y < surf.h; y++)
    for (let x = 0; x < surf.w; x++) {
      let n = 0;
      for (let j = 0; j < sub; j++) for (let i = 0; i < sub; i++) if (glassy.has(surf.mat[(y * sub + j) * surf.gw + x * sub + i])) n++;
      if (n * 2 > sub * sub) {
        out[y * surf.w + x] = 1;
        any = true;
      }
    }
  return any ? out : null;
}

/** The panes of every window the pack has painted, by `archive_record`, as they were painted. */
const _glass = new Map();
/** A painted window's glass in the window light's own shape - `{ colors, width, height }`, rows bottom-up, white the
 *  glass - or null for a picture with none (or not painted yet). @param {number} archive @param {number} record */
export function packGlassMask(archive, record) {
  const kept = _glass.get(`${archive}_${record}`);
  if (!kept) return null;
  const { width, height, glass } = kept;
  const colors = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) if (glass[y * width + x]) colors.fill(255, ((height - 1 - y) * width + x) * 4, ((height - 1 - y) * width + x) * 4 + 4);
  return { colors, width, height };
}
/** Keep a painted picture's glass for the window light. */
export function keepGlass(archive, record, picture) {
  if (picture?.glass) _glass.set(`${archive}_${record}`, { width: picture.width, height: picture.height, glass: picture.glass });
}
