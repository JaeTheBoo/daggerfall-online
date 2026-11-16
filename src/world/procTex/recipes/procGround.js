// @ts-check
// The ground's tile sets: the twelve terrain archives (four climates, each with its winter and its rain set), 56
// records a set. A record is known by the ground classes at its corners (the marching-squares rule the tile map is
// built by: records 5-7 and 48 are dirt meeting water, 10-12 and 51 grass meeting dirt, and so on, the higher class at
// the top left), by an island of one class in another, or as a town's ground (paving, a ploughed field). Each class
// is painted by its climate's painter in its climate's palette runs; where land meets water the shore runs through a
// band of wet ground, and where land meets land the two scatter into each other texel by texel.
import { Surface } from '../procSurface.js';
import { materials } from '../procRamps.js';
import { fbm, hash01, smooth, stream, speckle } from '../procNoise.js';
import { mottle, water, dirt, grass, rubble, snow } from '../procMaterials.js';
import { ellipse } from '../procSurface.js';
import { finish } from '../procFinish.js';

export const WATER = 0,
  DIRT = 1,
  GRASS = 2,
  STONE = 3;
const CLASS = 'WDGS';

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
    shore: [[4, 7, 11], [7, 8, 11], [10, 6, 9, 0.2]],
    paving: [[4, 4, 12], [2, 5, 10, 0.15]],
  },
  3: {
    classes: [STD_WATER, { kind: 'sand', runs: [[4, 2, 7], [2, 1, 3, 0.08]] }, { kind: 'sand', runs: [[4, 2, 12], [2, 1, 13, 0.1], [14, 0, 4, 0.05]], dark: 0.1 }, { kind: 'gravel', runs: [[2, 6, 15], [4, 6, 15]] }],
    shore: [[4, 7, 11], [7, 8, 11], [10, 6, 9, 0.2]],
    paving: [[4, 4, 12], [2, 5, 10, 0.15]],
  },
  4: {
    classes: [RAIN_WATER, { kind: 'sand', runs: [[4, 2, 8], [2, 3, 3, 0.07]] }, { kind: 'sand', runs: [[4, 2, 10], [2, 3, 7, 0.06], [3, 3, 8, 0.02]], dark: 0.06 }, { kind: 'gravel', runs: [[4, 5, 12], [2, 5, 10, 0.19]] }],
    shore: [[4, 8, 12], [7, 9, 12], [10, 7, 10, 0.2]],
    paving: [[4, 5, 13], [2, 6, 11, 0.15]],
  },
  102: {
    classes: [STD_WATER, { kind: 'earth', runs: [[4, 10, 14], [12, 11, 14, 0.12], [2, 13, 15, 0.06], [10, 7, 15, 0.05]] }, { kind: 'sward', runs: [[10, 8, 14], [4, 11, 14], [7, 10, 14], [12, 11, 14]] }, { kind: 'gravel', runs: [[7, 10, 13], [5, 11, 14, 0.1], [10, 8, 11, 0.08], [4, 10, 14, 0.07]] }],
    shore: [[7, 9, 12], [5, 8, 11], [10, 5, 8, 0.3]],
    paving: [[7, 8, 15], [13, 8, 12, 0.15]],
  },
  103: {
    classes: [STD_WATER, SNOW_GREY, SNOW_GREY, { kind: 'snow', runs: [[5, 0, 1], [7, 0, 3], [8, 0, 1, 0.02]] }],
    shore: [[7, 2, 7], [5, 1, 6], [8, 3, 8, 0.2]],
    paving: [[7, 2, 9], [5, 1, 6]],
  },
  104: {
    classes: [{ kind: 'water', runs: [[6, 7, 14], [8, 8, 13, 0.03]] }, { kind: 'earth', runs: [[2, 13, 15], [10, 9, 15, 0.18], [4, 11, 15, 0.16]] }, { kind: 'sward', runs: [[10, 10, 14], [2, 13, 15, 0.26], [7, 12, 15, 0.11]] }, { kind: 'gravel', runs: [[7, 12, 15], [3, 12, 15, 0.15], [5, 13, 15, 0.09], [10, 10, 14, 0.09]] }],
    shore: [[7, 11, 14], [5, 10, 13], [10, 8, 11, 0.3]],
    paving: [[7, 10, 15], [13, 8, 12, 0.15]],
  },
  302: {
    classes: [STD_WATER, { kind: 'earth', runs: [[4, 4, 11]] }, { kind: 'sward', runs: [[12, 9, 12], [10, 7, 14]] }, { kind: 'gravel', runs: [[7, 7, 15], [5, 11, 14], [4, 10, 14, 0.04]] }],
    shore: [[7, 9, 12], [5, 8, 11], [10, 5, 8, 0.3]],
    paving: [[7, 3, 12], [5, 4, 11, 0.2]],
  },
  303: {
    classes: [STD_WATER, SNOW_GREY, SNOW_GREY, SNOW_GREY],
    shore: [[7, 2, 7], [5, 1, 6], [8, 3, 8, 0.2]],
    paving: [[7, 2, 9], [5, 1, 6]],
  },
  304: {
    classes: [RAIN_WATER, { kind: 'earth', runs: [[4, 5, 12]] }, { kind: 'sward', runs: [[10, 8, 14], [12, 10, 11, 0.11]] }, { kind: 'gravel', runs: [[7, 8, 14], [5, 12, 15], [2, 13, 15, 0.03]] }],
    shore: [[7, 10, 13], [5, 9, 12], [10, 6, 9, 0.3]],
    paving: [[7, 4, 13], [5, 5, 12, 0.2]],
  },
  402: {
    classes: [STD_WATER, { kind: 'mud', runs: [[12, 12, 14], [10, 8, 15], [6, 14, 15, 0.17], [8, 11, 14, 0.14]] }, { kind: 'marsh', runs: [[2, 10, 15], [12, 10, 15], [10, 8, 15, 0.12], [4, 10, 15, 0.11]] }, { kind: 'moss', runs: [[12, 10, 15], [10, 9, 15]] }],
    shore: [[10, 9, 14], [12, 11, 14], [8, 10, 13, 0.25]],
    paving: [[7, 3, 12], [5, 4, 11, 0.2]],
  },
  403: {
    classes: [STD_WATER, { kind: 'snow', runs: [[7, 0, 10], [5, 0, 9], [10, 2, 7, 0.07]] }, { kind: 'snow', runs: [[7, 0, 4], [5, 0, 2]] }, { kind: 'snow', runs: [[7, 0, 11], [5, 0, 4], [10, 0, 14, 0.1]] }],
    shore: [[7, 3, 9], [5, 2, 8], [8, 3, 8, 0.2]],
    paving: [[7, 2, 9], [5, 1, 6]],
  },
  404: null,
});
const climateOf = (archive) => CLIMATES[archive] ?? CLIMATES[archive - 2] ?? CLIMATES[302];

/** The archives this module paints. */
export const TERRAIN_ARCHIVES = Object.freeze([2, 3, 4, 102, 103, 104, 302, 303, 304, 402, 403, 404]);

/** How much of each class the place (x, y) of a record is, before noise: by its corners, its island, or its town plan. */
function classWeights(record, x, y, fullW) {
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

/** Paint one class over the places `mask` holds, by its kind. */
function paintClass(surf, mat, kind, mask, seed, opt) {
  if (kind === 'water') {
    water(surf, { mat, mask, seed, amp: 0.55, fine: 0.12, base: 0.45 });
    return;
  }
  if (kind === 'snow') {
    snow(surf, { mat, mask, seed, base: 0.55 });
    surf.each((x, y, i) => mask(x, y) && (surf.tone[i] += speckle(seed + 1, x, y) * 0.08));
    return;
  }
  if (kind === 'sward' || kind === 'marsh') {
    mottle(surf, { mat, base: 0.5, amp: 0.18, bump: 0.4, cells: 4, seed, mask, fine: 0.2 });
    grass(surf, { mat, seed: seed + 5, density: kind === 'marsh' ? 3.2 : 2.6, mask, base: 0.5 });
    return;
  }
  if (kind === 'sand') {
    mottle(surf, { mat, base: 0.55 - (opt.dark ?? 0), amp: 0.16, bump: 0.5, cells: 3, seed, mask, fine: 0.14 });
    dirt(surf, { mat, mask, seed: seed + 1, pebbles: 0.05, base: 0.55 - (opt.dark ?? 0) });
    return;
  }
  if (kind === 'gravel' || kind === 'moss') {
    mottle(surf, { mat, base: 0.6, amp: 0.3, bump: 1.2, cells: 6, seed, mask, fine: 0.2 });
    dirt(surf, { mat, mask, seed: seed + 4, pebbles: 0.14, base: 0.6 });
    return;
  }
  // earth and mud: a fine grain with pebbles, each lit with its own highlight and shadow
  mottle(surf, { mat, base: 0.5, amp: 0.16, bump: 0.6, cells: 4, seed, mask, fine: 0.16 });
  dirt(surf, { mat, mask, seed: seed + 1, pebbles: kind === 'mud' ? 0.08 : 0.16, base: 0.5 });
}

/** Paving: flat stones of irregular outline with thin pale joints between them. */
function paving(surf, mat, joint, mask, seed) {
  rubble(surf, { mat, mortar: joint, cx: 5, cy: 5, flat: true, gap: 0.9, bevel: 0.6, relief: 0.4, seed, base: 0.45, toneVar: 0.08, mortarTone: 0.75, mask });
  // rubble paints every place; take back what lies outside the mask
  return mask;
}

/**
 * Paint terrain record `record` of archive `archive` (64 x 64, tiling): its classes laid by the corner rule with a
 * wide, noisy border, each painted by its climate, shores banded, land meeting land scattered. Answers the picture.
 */
export function paintTerrain(archive, record) {
  const fullW = 64;
  const clim = climateOf(archive);
  const names = ['water', 'dirt', 'grass', 'stone', 'shore', 'paving', 'joint'];
  const runs = [...clim.classes.map((cell) => cell.runs), clim.shore, clim.paving, clim.paving.map(([rad, lo]) => [rad, Math.max(0, lo - 3), lo])];
  const mats = materials(names.map((n, k) => [n, RAMP_OF[k], runs[k]]));
  const surf = new Surface(fullW, fullW);
  const seed = archive * 131 + record * 7 + 3;
  const town = TOWN[record];
  const cls = new Uint8Array(surf.gw * surf.gh);
  const zone = new Float32Array(surf.gw * surf.gh);
  const PAVE = 5;
  surf.each((x, y, i) => {
    if (town === 'paving') {
      cls[i] = PAVE;
      return;
    }
    if (town === 'pavedDirt' || town === 'pavedGrass') {
      // the paving's edge runs from the bottom left to the top right, ragged by the stones that make it
      const edge = (x + 0.5) / fullW + (y + 0.5) / fullW - 1 + (fbm(seed + 9, x, y, fullW, fullW, { cells: 6, octaves: 2 }) - 0.5) * 0.18;
      cls[i] = edge > 0.06 ? PAVE : town === 'pavedDirt' ? DIRT : GRASS;
      return;
    }
    if (town === 'field') {
      cls[i] = DIRT;
      return;
    }
    const w = classWeights(record, x, y, fullW);
    const fade = smooth(0, 12, Math.min(x, fullW - 1 - x, y, fullW - 1 - y));
    let best = 0,
      top = -9,
      second = -9;
    for (let k = 0; k < 4; k++) {
      if (w[k] <= 0) continue;
      const low = (fbm(seed + k * 31, x, y, fullW, fullW, { cells: 3, octaves: 3 }) - 0.5) * 0.6 * fade;
      // one class meets another in a scatter: a texel's own chance, in clumps of two; water's is the wider
      const scatter = ((hash01(seed + k, x, y) - 0.5) * 0.6 + (hash01(seed + k + 7, Math.floor((x + 0.5) / 2), Math.floor((y + 0.5) / 2)) - 0.5) * 0.4) * (k === WATER ? 0.8 : 0.55);
      const score = w[k] + low + scatter;
      if (score > top) {
        second = top;
        top = score;
        best = k;
      } else if (score > second) second = score;
    }
    cls[i] = best;
    zone[i] = second < -1 ? 1 : top - second;
  });
  const mask = (k) => (x, y) => cls[surf.idx(x, y)] === k;
  for (let k = 0; k < 4; k++) paintClass(surf, mats[names[k]], clim.classes[k].kind, mask(k), seed + k * 101, clim.classes[k]);
  if (town) {
    const pave = mask(PAVE);
    const keep = [];
    surf.each((x, y, i) => (pave(x, y) ? null : keep.push([i, surf.mat[i], surf.tone[i], surf.height[i]])));
    paving(surf, mats.paving, mats.joint, pave, seed + 600);
    for (const [i, matIdx, frac, hgt] of keep) {
      surf.mat[i] = matIdx;
      surf.tone[i] = frac;
      surf.height[i] = hgt;
    }
    if (town === 'field') furrows(surf, seed);
  }
  // the shore: land within a few texels of water darkens and turns to the shore's runs, the water beside it shallows
  const near = (x, y, k, dist) => {
    for (let j = -dist; j <= dist; j++) for (let place = -dist; place <= dist; place++) if (cls[surf.idx(x + place, y + j)] === k) return true;
    return false;
  };
  surf.each((x, y, i) => {
    const cell = cls[i];
    if (cell > STONE) return;
    const landNear = cell === WATER && (near(x, y, DIRT, 3) || near(x, y, GRASS, 3) || near(x, y, STONE, 3));
    const waterNear = cell !== WATER && near(x, y, WATER, 3);
    if (!landNear && !waterNear) return;
    // through the blend the ground goes to silt and weed, and the water shallows over it
    const close = cell === WATER ? (near(x, y, DIRT, 1) || near(x, y, GRASS, 1) || near(x, y, STONE, 1) ? 1 : 0.5) : near(x, y, WATER, 1) ? 1 : 0.55;
    if (hash01(seed + 99, x, y) < close * (cell === WATER ? 0.35 : 0.6)) {
      surf.mat[i] = mats.shore;
      surf.tone[i] = 0.3 + hash01(seed + 98, x, y) * 0.45;
    } else surf.tone[i] += cell === WATER ? 0.1 * close : -0.12 * close;
  });
  return finish(surf, mats, { archive, record, strength: 0.55, cast: 0.2, ao: 0.15, contrast: 0.42, spread: 0.75, hsoft: 0.6 });
}

/** A ploughed field: furrows down the tile, each ridge lit on its left and shadowed on its right. */
function furrows(surf, seed) {
  const rng = stream(seed + 77);
  const period = 6 + rng.int(2);
  surf.each((x, y, i) => {
    const relU = ((x + 0.5 + (fbm(seed + 3, x, y, surf.w, surf.h, { cells: 2, octaves: 2 }) - 0.5) * 3) % period) / period;
    surf.height[i] += Math.sin(relU * Math.PI * 2) * 1.6;
    surf.tone[i] += Math.cos(relU * Math.PI * 2) * 0.06;
  });
}

/** The fallback ramps the classes are drawn in when no palette is loaded (water, dirt, grass, stone, shore, paving). */
const RAMP_OF = [
  [[6, 14, 36], [22, 50, 104], [54, 100, 170], [140, 176, 220]],
  [[36, 22, 11], [108, 74, 40], [176, 134, 82], [206, 166, 110]],
  [[12, 26, 7], [37, 67, 18], [75, 110, 36], [134, 160, 74]],
  [[14, 14, 16], [58, 58, 62], [116, 116, 120], [190, 190, 194]],
  [[40, 44, 46], [70, 76, 76], [100, 106, 104], [132, 136, 132]],
  [[50, 50, 54], [100, 100, 106], [150, 150, 156], [200, 200, 206]],
  [[120, 120, 126], [170, 170, 176], [220, 220, 226]],
];
void ellipse;
