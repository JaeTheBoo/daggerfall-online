// @ts-check
// The ground's tile sets: the twelve terrain archives (four climates, each with its winter and its rain set), 56
// records a set. A record is known by the ground classes at its corners (the marching-squares rule the tile map is
// built by: records 5-7 and 48 are dirt meeting water, 10-12 and 51 grass meeting dirt, and so on, the higher class at
// the top left), by an island of one class in another, or as a town's ground (paving, a ploughed field). Each class
// is painted by its climate's painter in its climate's palette runs; where land meets water the shore runs through a
// band of wet ground, and where land meets land the two scatter into each other texel by texel.
import { Surface } from '../procSurface.js';
import { materials } from '../procRamps.js';
import { fbm, hash01, smooth, stream, speckle, worley, wrap } from '../procNoise.js';
import { blendOf, MEET_BINS, ISLE_RING } from './procGroundBlend.js';
import { mottle, water, dirt, grass, rubble, snow } from '../procMaterials.js';
import { finish } from '../procFinish.js';

export const WATER = 0,
  DIRT = 1,
  GRASS = 2,
  STONE = 3;
// the four classes, then the stones (K) and weed (V) a shore has, which no plain record shows
const CLASS = 'WDGSKV';
const PEBBLE = 4,
  REED = 5,
  // a texel of the place's own class, darker than its plain record ever is: a rock at a snowy shore
  DEEP = 6;

/** Each transition record's classes at its top left, top right, bottom left and bottom right. */
export const CORNERS = Object.freeze({
  0: 'WWWW', 1: 'DDDD', 2: 'GGGG', 3: 'SSSS',
  5: 'DWWW', 6: 'DWDW', 7: 'DDDW', 48: 'DWWD',
  10: 'GDDD', 11: 'GDGD', 12: 'GGGD', 51: 'GDDG',
  15: 'SGGG', 16: 'SGSG', 17: 'SSSG', 53: 'SGGS',
  20: 'GWWW', 21: 'GWGW', 22: 'GGGW', 49: 'GWWG',
  25: 'SDDD', 26: 'SDSD', 27: 'SSSD', 52: 'SDDS',
  30: 'SWWW', 31: 'SWSW', 32: 'SSSW', 50: 'SWWS',
  34: 'DWGW', 35: 'GWSW', 36: 'DWSW', 37: 'DGDW', 38: 'DSDW', 39: 'DSDG',
  40: 'GDGW', 41: 'GSGW', 42: 'GSGD', 43: 'SDSW', 44: 'SGSW', 45: 'SGSD',
});
/** Each island record's surrounding class and the class of its island. */
export const ISLES = Object.freeze({
  4: 'WD', 8: 'DW', 9: 'DG', 13: 'GD', 14: 'GS', 18: 'SG', 19: 'WG', 23: 'GW', 24: 'DS', 28: 'SD', 29: 'WS', 33: 'SW',
});
/** A town's ground: paving, ground with paving across its lower right, and a ploughed field. */
export const TOWN = Object.freeze({ 46: 'paving', 47: 'pavedDirt', 54: 'field', 55: 'pavedGrass' });

const STD_WATER = { kind: 'water', runs: [[6, 5, 11], [8, 6, 12, 0.03]] };
const RAIN_WATER = { kind: 'water', runs: [[6, 6, 12], [8, 7, 13, 0.03]] };
const SNOW_GREY = { kind: 'snow', runs: [[7, 0, 2], [5, 0, 1]] };

/**
 * Each terrain archive's four classes - a painter `kind` and its palette runs ([run, lightest, darkest, share?], the
 * share marking an accent) - its shore band and its town paving. Climates: desert 2-4, mountain 102-104, temperate
 * 302-304, swamp 402-404; the first of each three the plain set, then winter, then rain.
 */
export const CLIMATES = Object.freeze({
  2: {
    classes: [STD_WATER, { kind: 'sand', runs: [[4, 2, 7], [2, 1, 3, 0.08]] }, { kind: 'sand', runs: [[4, 2, 9], [2, 1, 3, 0.07], [3, 2, 7, 0.02]], dark: 0.06 }, { kind: 'gravel', runs: [[4, 4, 11], [2, 6, 8, 0.18]] }],
    shore: [[7, 8, 12], [5, 8, 11], [3, 4, 8, 0.08]],
    weed: [[10, 5, 8]],
    paving: [[4, 4, 12], [2, 5, 10, 0.15]],
  },
  3: {
    classes: [STD_WATER, { kind: 'sand', runs: [[4, 2, 7], [2, 1, 3, 0.08]] }, { kind: 'sand', runs: [[4, 2, 12], [2, 1, 13, 0.1], [14, 0, 4, 0.05]], dark: 0.1 }, { kind: 'gravel', runs: [[2, 6, 15], [4, 6, 15]] }],
    shore: [[7, 7, 12], [5, 11, 14]],
    weed: [[10, 4, 9]],
    paving: [[4, 4, 12], [2, 5, 10, 0.15]],
  },
  4: {
    classes: [RAIN_WATER, { kind: 'sand', runs: [[4, 2, 8], [2, 3, 3, 0.07]] }, { kind: 'sand', runs: [[4, 2, 10], [2, 3, 7, 0.06], [3, 3, 8, 0.02]], dark: 0.06 }, { kind: 'gravel', runs: [[4, 5, 12], [2, 5, 10, 0.19]] }],
    shore: [[7, 9, 13], [5, 8, 12], [3, 10, 14, 0.06]],
    weed: [[10, 5, 9]],
    paving: [[4, 5, 13], [2, 6, 11, 0.15]],
  },
  102: {
    classes: [STD_WATER, { kind: 'earth', runs: [[4, 10, 14], [12, 11, 14, 0.12], [2, 13, 15, 0.06], [10, 7, 15, 0.05]] }, { kind: 'sward', runs: [[10, 8, 14], [4, 11, 14], [7, 10, 14], [12, 11, 14]] }, { kind: 'gravel', runs: [[7, 10, 13], [5, 11, 14, 0.1], [10, 8, 11, 0.08], [4, 10, 14, 0.07]] }],
    shore: [[5, 8, 12], [7, 9, 12, 0.2]],
    weed: [[10, 8, 12]],
    paving: [[7, 8, 15], [13, 8, 12, 0.15]],
  },
  103: {
    classes: [STD_WATER, SNOW_GREY, SNOW_GREY, { kind: 'snow', runs: [[5, 0, 1], [7, 0, 3], [8, 0, 1, 0.02]] }],
    shore: [[7, 2, 7], [5, 1, 6], [8, 3, 8, 0.2]],
    paving: [[7, 2, 9], [5, 1, 6]],
  },
  104: {
    classes: [{ kind: 'water', runs: [[6, 7, 14], [8, 8, 13, 0.03]] }, { kind: 'earth', runs: [[2, 13, 15], [10, 9, 15, 0.18], [4, 11, 15, 0.16]] }, { kind: 'sward', runs: [[10, 10, 14], [2, 13, 15, 0.26], [7, 12, 15, 0.11]] }, { kind: 'gravel', runs: [[7, 12, 15], [3, 12, 15, 0.15], [5, 13, 15, 0.09], [10, 10, 14, 0.09]] }],
    shore: [[5, 7, 12], [7, 11, 14, 0.2]],
    paving: [[7, 10, 15], [13, 8, 12, 0.15]],
  },
  302: {
    classes: [
      { ...STD_WATER, tune: { base: 0.37, amp: 0.72, fine: 0.16, texel: 0.14 } },
      { kind: 'earth', runs: [[4, 4, 11]], tune: { amp: 0.14, fine: 0.11, bump: 0.16, stones: 13, specks: 9 } },
      { kind: 'sward', runs: [[12, 9, 12], [10, 7, 14]], tune: { amp: 0.27, cells: 5, texel: 0.35, bump: 0.47, blades: 1.9, dark: 0.19, light: 0.09 } },
      { kind: 'gravel', runs: [[7, 7, 15], [5, 11, 14], [4, 10, 14, 0.04]], tune: { base: 0.66, amp: 0.36, cells: 12, fine: 0.13, texel: 0.15, bump: 4.6, pebbles: 0.26 } },
    ],
    shore: [[7, 9, 12], [5, 8, 11], [3, 6, 10, 0.05]],
    weed: [[10, 5, 8]],
    paving: [[7, 3, 12], [5, 4, 11, 0.2]],
  },
  303: {
    classes: [STD_WATER, SNOW_GREY, SNOW_GREY, SNOW_GREY],
    shore: [[7, 2, 7], [5, 1, 6], [8, 3, 8, 0.2]],
    weed: [[10, 3, 9]],
    paving: [[7, 2, 9], [5, 1, 6]],
  },
  304: {
    classes: [RAIN_WATER, { kind: 'earth', runs: [[4, 5, 12]] }, { kind: 'sward', runs: [[10, 8, 14], [12, 10, 11, 0.11]] }, { kind: 'gravel', runs: [[7, 8, 14], [5, 12, 15], [2, 13, 15, 0.03]] }],
    shore: [[5, 5, 11], [7, 10, 13]],
    weed: [[10, 5, 9]],
    paving: [[7, 4, 13], [5, 5, 12, 0.2]],
  },
  402: {
    classes: [STD_WATER, { kind: 'mud', runs: [[12, 12, 14], [10, 8, 15], [6, 14, 15, 0.17], [8, 11, 14, 0.14]] }, { kind: 'marsh', runs: [[2, 10, 15], [12, 10, 15], [10, 8, 15, 0.12], [4, 10, 15, 0.11]] }, { kind: 'moss', runs: [[12, 10, 15], [10, 9, 15]] }],
    shore: [[5, 6, 13], [7, 11, 14, 0.2]],
    weed: [[10, 4, 7]],
    paving: [[7, 3, 12], [5, 4, 11, 0.2]],
  },
  403: {
    classes: [
      STD_WATER,
      // patchy snow: drifts lying on bare grey ground
      { kind: 'snow', runs: [[7, 0, 10], [5, 0, 9], [10, 2, 7, 0.07]], tune: { amp: 0.6, cells: 6, octaves: 3, fine: 0.04, texel: 0.03, bump: 1.6 } },
      { kind: 'snow', runs: [[7, 0, 4], [5, 0, 2]] },
      // snow with dark shrubs standing out of it in tufts
      { kind: 'snow', runs: [[7, 0, 11], [5, 0, 4], [10, 0, 14, 0.1]], tune: { blades: 2.4, clumps: 1, spread: 4, lean: [0.2, 1], dark: 0.6, light: 0, length: 3 } },
    ],
    shore: [[7, 3, 9], [5, 2, 8], [8, 3, 8, 0.2]],
    paving: [[7, 2, 9], [5, 1, 6]],
  },
  404: null,
});
const climateOf = (archive) => CLIMATES[archive] ?? CLIMATES[archive - 2] ?? CLIMATES[302];

/** How every ground set is finished: its light, shadows and how far its shades spread (a climate may set its own). */
export const GROUND_FINISH = { strength: 0.55, cast: 0.2, ao: 0.15, contrast: 0.42, spread: 0.9, hsoft: 0.6 };

/** The archives this module paints. */
export const TERRAIN_ARCHIVES = Object.freeze([2, 3, 4, 102, 103, 104, 302, 303, 304, 402, 403, 404]);

/** How much of each class the place (x, y) of a record is, before noise: by its corners, its island, or its town plan. */
export function classWeights(record, x, y, fullW = 64) {
  const relU = (x + 0.5) / fullW,
    relV = (y + 0.5) / fullW;
  const w = [0, 0, 0, 0];
  const corners = CORNERS[record];
  if (corners) {
    const cell = [...corners].map((cellH) => CLASS.indexOf(cellH));
    w[cell[0]] += (1 - relU) * (1 - relV);
    w[cell[1]] += relU * (1 - relV);
    w[cell[2]] += (1 - relU) * relV;
    w[cell[3]] += relU * relV;
    return w;
  }
  const isle = ISLES[record];
  if (isle) {
    const [opts, i] = [...isle].map((cellH) => CLASS.indexOf(cellH));
    const dist = Math.hypot(relU - 0.5, relV - 0.5) / 0.42;
    // an island of land in land is thin, its middle still flecked with what surrounds it
    const full = i === WATER || opts === WATER ? 1 : 0.72;
    const inner = (1 - smooth(0.35, 1.5, dist)) * full;
    w[i] += inner;
    w[opts] += 1 - inner;
    return w;
  }
  w[DIRT] = 1;
  return w;
}

/**
 * Each painter kind's settings: the mottle's level (`base`), swing (`amp`) and size (`cells`), its grain in clumps
 * (`fine`) and texel by texel (`texel`), its relief (`bump`), and the pebbles or blades laid over it. A climate's
 * class may override any of them (`tune`).
 */
export const KINDS = Object.freeze({
  water: { base: 0.45, amp: 0.45, cells: 3, fine: 0.1, texel: 0.22, bump: 0 },
  earth: { base: 0.5, amp: 0.12, cells: 4, fine: 0.05, texel: 0.12, bump: 0.3, stones: 5, specks: 3 },
  mud: { base: 0.5, amp: 0.16, cells: 4, fine: 0.08, texel: 0.3, bump: 0.6, pebbles: 0.08 },
  sand: { base: 0.55, amp: 0.14, cells: 3, fine: 0.08, texel: 0.26, bump: 0.5, pebbles: 0.05 },
  gravel: { base: 0.58, amp: 0.26, cells: 6, fine: 0.1, texel: 0.4, bump: 1.2, pebbles: 0.14 },
  moss: { base: 0.55, amp: 0.24, cells: 6, fine: 0.1, texel: 0.36, bump: 1.2, pebbles: 0.1 },
  sward: { base: 0.45, amp: 0.1, cells: 4, fine: 0.06, texel: 0.22, bump: 0.4, blades: 3, lean: [0.35, 1.1], dark: 0.22, light: 0.2 },
  marsh: { base: 0.5, amp: 0.16, cells: 4, fine: 0.08, texel: 0.3, bump: 0.4, blades: 3.2 },
  snow: { base: 0.55, amp: 0.1, cells: 2, fine: 0.05, texel: 0.06, bump: 1.4 },
});

/** Paint one class over the places `mask` holds, by its kind and its climate's settings for it. */
function paintClass(surf, mat, kind, mask, seed, opt) {
  const tune = { ...KINDS[kind], ...(opt.tune ?? {}) };
  const base = tune.base - (opt.dark ?? 0);
  if (kind === 'water') {
    water(surf, { mat, mask, seed, amp: tune.amp, fine: tune.fine, base });
    surf.each((x, y, i) => mask(x, y) && (surf.tone[i] += (hash01(seed + 9, x, y) - 0.5) * 2 * tune.texel));
    return;
  }
  mottle(surf, { mat, base, amp: tune.amp, bump: tune.bump, cells: tune.cells, octaves: tune.octaves, seed, mask, fine: tune.fine, texel: tune.texel });
  if (tune.blades) {
    const { lean, dark, light, clumps, spread } = tune;
    grass(surf, { mat, seed: seed + 5, density: tune.blades, mask, noBase: true, lean, dark, light, clumps, spread, length: tune.length });
  }
  if (tune.pebbles || tune.stones || tune.specks)
    dirt(surf, { mat, mask, seed: seed + 1, pebbles: tune.pebbles ?? 0, stones: tune.stones, specks: tune.specks, noBase: true });
}

/** Paving: flat stones of irregular outline with thin pale joints between them. */
function paving(surf, mat, joint, mask, seed) {
  rubble(surf, { mat, mortar: joint, cx: 8, cy: 8, warp: 1.2, flat: true, gap: 0.55, bevel: 0.5, relief: 0.6, seed, base: 0.55, toneVar: 0.04, amp: 0.28, mortarTone: 0.97, mask });
  // rubble paints every place; take back what lies outside the mask
  return mask;
}

/**
 * Paint terrain record `record` of archive `archive` (64 x 64, tiling): each texel's class drawn from the set's
 * measured mix for its place (procGroundBlend.js), in clumps; each class painted by its climate; stones and weed where
 * land meets water. Answers the picture.
 */
export function paintTerrain(archive, record) {
  const fullW = 64;
  const clim = climateOf(archive);
  const names = ['water', 'dirt', 'grass', 'stone', 'shore', 'paving', 'joint', 'weed', 'murk', 'field'];
  // a set measured from the player's files gives its classes' runs and their counts; else the climate's own runs
  const blend = blendOf(archive) ?? blendOf(302);
  const plain = [0, 1, 2, 3].map((k) => blend?.plain?.[CLASS[k]] ?? null);
  const classRuns = clim.classes.map((cell, k) => plain[k]?.runs ?? cell.runs);
  // the town's paving and field, and the shore's stones and weed, measured, are drawn in their own shades; the
  // paving's joints are its lightest
  const paved = blend?.plain?.P ?? null,
    field = blend?.plain?.F ?? null,
    stones = blend?.plain?.K ?? null,
    reeds = blend?.plain?.V ?? null;
  const counts = names.map((_, k) => (k < 4 ? (plain[k]?.counts ?? null) : null));
  counts[4] = stones?.counts ?? null;
  counts[5] = paved?.counts ?? null;
  counts[7] = reeds?.counts ?? null;
  counts[9] = field?.counts ?? null;
  const runs = [
    ...classRuns,
    stones?.runs ?? clim.shore,
    paved?.runs ?? clim.paving,
    clim.paving.map(([rad, lo]) => [rad, Math.max(0, lo - 3), lo]),
    reeds?.runs ?? clim.weed ?? clim.classes[GRASS].runs,
    clim.murk ?? MURK_RUNS,
    field?.runs ?? classRuns[DIRT],
  ];
  const seed = archive * 131 + record * 7 + 3;
  const town = TOWN[record];
  const PAVE = 9,
    FIELD = 10;
  const layout = town ? null : layClasses(blend, record, seed, classRuns);
  // a class reaching into another can lie outside its own shades (mud under water): its runs moved by whole shades
  const moved = layout ? [...new Set(layout.moved.filter(Boolean))] : [];
  for (const key of moved) {
    const [k, by] = key.split(':').map(Number);
    names.push(key);
    const move = (shade) => Math.min(15, Math.max(0, shade + by));
    runs.push(runs[k].map(([run, lo, hi, share]) => (share === undefined ? [run, move(lo), move(hi)] : [run, move(lo), move(hi), share])));
    const out = counts[k] ? {} : null;
    for (const [idx, n] of Object.entries(counts[k] ?? {})) {
      const at = (Number(idx) & 0xf0) | move(Number(idx) & 15);
      out[at] = (out[at] ?? 0) + n;
    }
    counts.push(out);
  }
  const mats = materials(names.map((n, k) => [n, RAMP_OF[Math.min(k, RAMP_OF.length - 1)], runs[k], counts[k] ?? undefined]));
  const surf = new Surface(fullW, fullW);
  const cls = new Uint8Array(surf.gw * surf.gh);
  surf.each((x, y, i) => {
    if (town === 'paving') cls[i] = PAVE;
    else if (town === 'pavedDirt' || town === 'pavedGrass') {
      // the paving's edge runs from the bottom left to the top right, ragged by the stones that make it
      const edge = (x + 0.5) / fullW + (y + 0.5) / fullW - 1 + (fbm(seed + 9, x, y, fullW, fullW, { cells: 6, octaves: 2 }) - 0.5) * 0.18;
      cls[i] = edge > 0.06 ? PAVE : town === 'pavedDirt' ? DIRT : GRASS;
    } else if (town === 'field') cls[i] = FIELD;
    else cls[i] = layout.cls[texelOf(x, y, fullW)];
  });
  const mask = (k) => (x, y) => cls[surf.idx(x, y)] === k;
  for (let k = 0; k < 4; k++) paintClass(surf, mats[names[k]], clim.classes[k].kind, mask(k), seed + k * 101, clim.classes[k]);
  if (town) {
    const pave = mask(PAVE);
    const keep = [];
    surf.each((x, y, i) => (pave(x, y) ? null : keep.push([i, surf.mat[i], surf.tone[i], surf.height[i]])));
    paving(surf, mats.paving, paved ? mats.paving : mats.joint, pave, seed + 600);
    for (const [i, matIdx, frac, hgt] of keep) {
      surf.mat[i] = matIdx;
      surf.tone[i] = frac;
      surf.height[i] = hgt;
    }
    if (town === 'field') {
      paintClass(surf, mats.field, 'earth', mask(FIELD), seed + 700, {});
      furrows(surf, seed);
    }
  } else dressClumps(surf, mats, layout, seed);
  return finish(surf, mats, { archive, record, ...GROUND_FINISH, ...(clim.finish ?? {}) });
}

/** The texel a place lies in, wrapped onto the tile. */
const texelOf = (x, y, fullW) => wrap(Math.floor(y + 0.5), fullW) * fullW + wrap(Math.floor(x + 0.5), fullW);

/** Each class's clumps where it reaches into another: their size in texels, how much they follow slow noise, and how
 * much each texel is its own. */
const CLUMP = [
  { size: 2.2, smooth: 0.5, grain: 0.15 },
  { size: 2.2, smooth: 0.4, grain: 0.15 },
  { size: 1.8, smooth: 0.3, grain: 0.2 },
  { size: 3.6, smooth: 0.35, grain: 0.08 },
  { size: 3.2, smooth: 0.35, grain: 0.1 },
  { size: 1.8, smooth: 0.3, grain: 0.2 },
  { size: 2, smooth: 0.3, grain: 0.25 },
];
const SHORE = 1,
  WEED = 2,
  MURK = 3,
  ROCK = 4;
/** Water reaching into land: dark teal, flecked with the water's own deep blue. */
const MURK_RUNS = [
  [8, 8, 14],
  [6, 10, 14, 0.3],
];

/**
 * Lay a record's classes texel by texel. Each texel reads its mix from the set's measured shares - by how far the
 * weightier class leads (a corner record) or by its ring (an island) - and draws its class against clump fields, one
 * per class, each spread evenly over 0..1 so a share is met. Answers the classes, the shore roles, and the shade
 * each texel's own class shifts by.
 */
function layClasses(blend, record, seed, classRuns) {
  const fullW = 64;
  const count = fullW * fullW;
  const fields = CLUMP.map((clump, k) => evenField(seed + 401 + k * 17, clump, fullW));
  const cls = new Uint8Array(count);
  const role = new Uint8Array(count);
  const shift = new Float32Array(count);
  const moved = new Array(count).fill('');
  const isle = ISLES[record];
  const order = [DEEP, STONE, PEBBLE, GRASS, REED, DIRT, WATER];
  const shadeSpan = classRuns.map((list) => Math.max(...list.filter((run) => run[3] === undefined).map((run) => run[2] - run[1] + 1)));
  for (let y = 0; y < fullW; y++)
    for (let x = 0; x < fullW; x++) {
      const i = y * fullW + x;
      const mix = isle ? isleMix(blend, isle, x, y, seed) : meetMix(blend, record, x, y, seed, fullW);
      let own = mix.own,
        left = 1;
      for (const k of order) {
        const share = mix.shares[k];
        if (!share || k === mix.own) continue;
        if (fields[k][i] < share / left) {
          own = k;
          break;
        }
        left = Math.max(1e-6, left - share);
      }
      if (own === DEEP) {
        cls[i] = mix.own;
        role[i] = ROCK;
        if (mix.own < PEBBLE) moved[i] = `${mix.own}:${Math.round(mix.reach[DEEP])}`;
        continue;
      }
      cls[i] = own;
      if (own === mix.own) shift[i] = mix.shift / shadeSpan[own];
      else if (own < PEBBLE && Math.abs(mix.reach[own]) >= 0.8) moved[i] = `${own}:${Math.round(mix.reach[own])}`;
      // a third class in a pair with water is the shore's own stones and weed, not that class's ground
      const third = own !== mix.own && own !== mix.other;
      if ((mix.wet && third && own === STONE) || own === PEBBLE) role[i] = SHORE;
      if ((mix.wet && third && own === GRASS) || own === REED) role[i] = WEED;
      if (own === WATER && mix.own !== WATER && mix.shares[WATER] < 0.5) role[i] = MURK;
    }
  return { cls, role, shift, moved };
}

/**
 * A clump field over the tile's texels, ranked so it is even on 0..1: cells of `size` texels, eased by slow noise
 * (`smooth`), each texel jittered on its own (`grain`) so a clump's edge is ragged and specks fall inside it.
 */
function evenField(seed, clump, fullW) {
  const cells = Math.max(2, Math.round(fullW / clump.size));
  const raw = new Float32Array(fullW * fullW);
  const cellShare = 1 - clump.smooth - clump.grain;
  for (let y = 0; y < fullW; y++)
    for (let x = 0; x < fullW; x++) {
      const cell = worley(seed, x + 0.5, y + 0.5, fullW, fullW, cells, cells);
      const slow = fbm(seed + 2, x, y, fullW, fullW, { cells: 6, octaves: 3 });
      raw[y * fullW + x] = cellShare * hash01(seed + 1, cell.id) + clump.smooth * slow + clump.grain * hash01(seed + 3, x, y);
    }
  const rank = [...raw.keys()].sort((a, b) => raw[a] - raw[b]);
  const out = new Float32Array(raw.length);
  rank.forEach((at, k) => (out[at] = (k + 0.5) / raw.length));
  return out;
}

/** A row's value between its bins, at `pos` bins from the first bin's middle. */
function binAt(row, pos) {
  const lo = Math.max(0, Math.min(row.length - 1, Math.floor(pos)));
  const hi = Math.min(row.length - 1, lo + 1);
  const frac = Math.max(0, Math.min(1, pos - lo));
  return row[lo] + (row[hi] - row[lo]) * frac;
}

/** The mix at texel (x, y) of a corner record: its two weightiest classes, the lead wandering with slow noise. */
function meetMix(blend, record, x, y, seed, fullW) {
  const w = classWeights(record, x, y, fullW);
  const fade = smooth(0, 12, Math.min(x, fullW - 1 - x, y, fullW - 1 - y));
  const score = w.map((weight, k) => (weight > 0 ? weight + (fbm(seed + k * 31, x, y, fullW, fullW, { cells: 3, octaves: 4 }) - 0.5) * 0.5 * fade : -9));
  const ranked = [0, 1, 2, 3].sort((a, b) => score[b] - score[a]);
  const [first, second] = ranked;
  const shares = [0, 0, 0, 0, 0, 0, 0],
    reach = [0, 0, 0, 0, 0, 0, 0];
  if (score[second] < -1) return { own: first, other: first, shares, reach, shift: 0, wet: false };
  const row = blend.meet[CLASS[first] + CLASS[second]];
  if (!row) return { own: first, other: second, shares, reach, shift: 0, wet: false };
  const pos = Math.max(0, Math.min(1, score[first] - score[second])) * MEET_BINS - 0.5;
  readRow(row, pos, shares, reach);
  return { own: first, other: second, shares, reach, shift: row.t ? binAt(row.t, pos) : 0, wet: first === WATER || second === WATER };
}

/** Fill a mix's shares at `pos` from a measured row, and each invading class's shade shift. */
function readRow(row, pos, shares, reach) {
  for (const [key, values] of Object.entries(row)) {
    const k = key[0] === 'X' ? DEEP : CLASS.indexOf(key[0]);
    if (k < 0) continue;
    if (key.length === 1) shares[k] = binAt(values, pos);
    else reach[k] = values[0];
  }
}

/** The mix at texel (x, y) of an island record: by its ring from the middle, the shore wandering a few texels. */
function isleMix(blend, isle, x, y, seed) {
  const own = CLASS.indexOf(isle[1]),
    other = CLASS.indexOf(isle[0]);
  const shares = [0, 0, 0, 0, 0, 0, 0],
    reach = [0, 0, 0, 0, 0, 0, 0];
  const row = blend.isle[isle];
  if (!row) return { own, other, shares, reach, shift: 0, wet: false };
  const ring = Math.hypot(x + 0.5 - 32, y + 0.5 - 32) + (fbm(seed + 7, x, y, 64, 64, { cells: 4, octaves: 3 }) - 0.5) * 9;
  const pos = ring / ISLE_RING - 0.5;
  readRow(row, pos, shares, reach);
  return { own, other, shares, reach, shift: row.t ? binAt(row.t, pos) : 0, wet: isle.includes('W') };
}

/**
 * Give the laid classes their relief: a class's own texels take their measured shade shift (wet ground darkens by the
 * water); stones by the water become lit pebbles of the shore's own runs, weed there tufts of the weed's; a stone
 * reaching into land is domed as a pebble too.
 */
function dressClumps(surf, mats, layout, seed) {
  surf.each((x, y, i) => {
    const at = texelOf(x, y, surf.w);
    surf.tone[i] -= layout.shift[at];
    if (layout.moved[at] && (!layout.role[at] || layout.role[at] === ROCK)) surf.mat[i] = mats[layout.moved[at]];
    const cls = layout.cls[at];
    if (layout.role[at] === MURK) {
      surf.mat[i] = mats.murk;
      surf.tone[i] = 0.25 + hash01(seed + 4, x, y) * 0.5;
      return;
    }
    if (cls !== STONE && !layout.role[at]) return;
    // a stone's dome follows the very clump it was drawn from
    const clump = layout.role[at] === ROCK ? DEEP : cls === PEBBLE ? PEBBLE : STONE;
    const cells = Math.max(2, Math.round(surf.w / CLUMP[clump].size));
    const cell = worley(seed + 401 + clump * 17, x + 0.5, y + 0.5, surf.w, surf.h, cells, cells);
    const dome = Math.max(0, 1 - (cell.d1 / (CLUMP[clump].size * 0.62)) ** 2);
    if (layout.role[at] === SHORE) {
      surf.mat[i] = mats.shore;
      surf.tone[i] = 0.22 + hash01(seed + 5, cell.id) * 0.2 + hash01(seed + 6, x, y) * 0.35 + dome * 0.2;
      surf.height[i] += dome * 1.8;
    } else if (layout.role[at] === WEED) {
      surf.mat[i] = mats.weed;
      surf.tone[i] = 0.32 + hash01(seed + 8, x, y) * 0.4;
      surf.height[i] += 0.5;
    } else surf.height[i] += dome * 1.2;
  });
}

/** A ploughed field: furrows down the tile, each ridge lit on its left and shadowed on its right. */
function furrows(surf, seed) {
  const rng = stream(seed + 77);
  const period = 6 + rng.int(2);
  surf.each((x, y, i) => {
    const relU = ((x + 0.5 + (fbm(seed + 3, x, y, surf.w, surf.h, { cells: 2, octaves: 2 }) - 0.5) * 3) % period) / period;
    surf.height[i] += Math.sin(relU * Math.PI * 2) * 0.45;
    surf.tone[i] += Math.cos(relU * Math.PI * 2) * 0.015;
  });
}

/** The fallback ramps drawn in when no palette is loaded: the classes, shore, paving, joint, weed, murk and field. */
const RAMP_OF = [
  [[6, 14, 36], [22, 50, 104], [54, 100, 170], [140, 176, 220]],
  [[36, 22, 11], [108, 74, 40], [176, 134, 82], [206, 166, 110]],
  [[12, 26, 7], [37, 67, 18], [75, 110, 36], [134, 160, 74]],
  [[14, 14, 16], [58, 58, 62], [116, 116, 120], [190, 190, 194]],
  [[40, 44, 46], [70, 76, 76], [100, 106, 104], [132, 136, 132]],
  [[50, 50, 54], [100, 100, 106], [150, 150, 156], [200, 200, 206]],
  [[120, 120, 126], [170, 170, 176], [220, 220, 226]],
  [[30, 56, 24], [66, 106, 50], [120, 156, 84]],
  [[8, 30, 34], [20, 64, 70], [44, 100, 110]],
  [[60, 40, 20], [130, 96, 56], [200, 160, 104]],
];
