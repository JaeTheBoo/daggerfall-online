// @ts-check
// The painting surface every procedural picture is made on: each place a material, a tone, a height and an alpha.
// A classic texture reads as a painting reduced to its size - soft edges of in-between shades, smooth light across
// each stone, flat runs of one shade - so a surface paints finer than it draws, `ss` sub-texels a side, and is lit
// there; render() averages each texel's sub-texels into the nearest palette shade. Painters work in texel units: a
// sub-texel comes to them as a fractional place, and `x + 0.5` is still the middle of where they paint.
import { clamp01, wrap, hash01, valueNoise } from './procNoise.js';

let _ss = 1;
/** The sub-texels a side every surface made from now on paints with (1 paints texel for texel). */
export function paintScale(sub) {
  _ss = Math.max(1, Math.round(sub));
}
/** The sub-texels a side surfaces are made with now. */
export const currentPaintScale = () => _ss;

export class Surface {
  /**
   * @param {number} w - texels across
   * @param {number} hgt - texels down
   * @param {{ tile?: boolean, clear?: boolean, ss?: number }} [opts] `tile` wraps every read and write at the edges (a
   *   wall or a floor); `clear` starts every texel transparent (a flat); `ss` the sub-texels a side (paintScale's).
   */
  constructor(w, hgt, { tile = true, clear = false, ss: sub = _ss } = {}) {
    this.w = w;
    this.h = hgt;
    this.ss = sub;
    this.gw = w * sub;
    this.gh = hgt * sub;
    this.tile = tile;
    const n = this.gw * this.gh;
    this.mat = new Uint8Array(n);
    this.tone = new Float32Array(n).fill(0.5);
    this.height = new Float32Array(n);
    this.shade = new Float32Array(n);
    this.alpha = new Uint8Array(n).fill(clear ? 0 : 255);
    this.flat = new Uint8Array(n);
  }
  /** The sub-texel holding the place (x + 0.5, y + 0.5), wrapped on a tiling surface, or -1 off a flat's edge. */
  idx(x, y) {
    const gridX = Math.floor((x + 0.5) * this.ss),
      gridY = Math.floor((y + 0.5) * this.ss);
    if (this.tile) return wrap(gridY, this.gh) * this.gw + wrap(gridX, this.gw);
    if (gridX < 0 || gridY < 0 || gridX >= this.gw || gridY >= this.gh) return -1;
    return gridY * this.gw + gridX;
  }
  /** A sub-texel's index from its grid place, wrapped on a tiling surface, or -1 off a flat's edge. */
  grid(gridX, gridY) {
    if (this.tile) return wrap(gridY, this.gh) * this.gw + wrap(gridX, this.gw);
    if (gridX < 0 || gridY < 0 || gridX >= this.gw || gridY >= this.gh) return -1;
    return gridY * this.gw + gridX;
  }
  /** Lay one place: any of `mat`, `tone`, `height` (set), `bump` (added), `shade` (added light), `alpha`, `flat`. */
  put(x, y, pic) {
    const i = this.idx(x, y);
    if (i < 0) return;
    if (pic.mat !== undefined) this.mat[i] = pic.mat;
    if (pic.tone !== undefined) this.tone[i] = pic.tone;
    if (pic.height !== undefined) this.height[i] = pic.height;
    if (pic.bump !== undefined) this.height[i] += pic.bump;
    if (pic.shade !== undefined) this.shade[i] += pic.shade;
    if (pic.alpha !== undefined) this.alpha[i] = pic.alpha;
    if (pic.flat !== undefined) this.flat[i] = pic.flat;
  }
  /** Move a place's tone by `d`. */
  nudge(x, y, dist) {
    const i = this.idx(x, y);
    if (i >= 0) this.tone[i] += dist;
  }
  /** Visit every sub-texel of a box (texel units, x0..x1, y0..y1 exclusive): `fn(x, y, i)`, x and y its place. */
  each(fn, x0 = 0, y0 = 0, x1 = this.w, y1 = this.h) {
    const sub = this.ss;
    for (let gridY = Math.floor(y0 * sub); gridY < Math.ceil(y1 * sub); gridY++)
      for (let gridX = Math.floor(x0 * sub); gridX < Math.ceil(x1 * sub); gridX++) {
        const i = this.grid(gridX, gridY);
        if (i >= 0) fn((gridX + 0.5) / sub - 0.5, (gridY + 0.5) / sub - 0.5, i);
      }
  }
  /** The height at (x, y); off a flat's edge the ground is 0. */
  heightAt(x, y) {
    const i = this.idx(x, y);
    return i < 0 || this.alpha[i] === 0 ? 0 : this.height[i];
  }
  /** The height of a grid place; off a flat's edge or where clear, 0. */
  heightGrid(gridX, gridY) {
    const i = this.grid(gridX, gridY);
    return i < 0 || this.alpha[i] === 0 ? 0 : this.height[i];
  }
}

/**
 * Light the surface: each place's shade from the normal of its height field against a light from the top left and in
 * front (`dir`), less what a flat place would take, plus whatever shade the painters laid. `strength` scales it; a
 * `flat` place takes only the painted shade. A slope facing the light gains up to about +0.5, one facing away loses
 * as much again, so a domed stone runs from highlight to shadow across its face. `cast` lays the shadow a raised
 * part throws away from the light, `reach` texels at most, the light falling `slope` a texel. Heights are in texels.
 */
export function light(surf, { strength = 1, dir = [-0.5, -0.62, 0.6], cast = 0, reach = 6, slope = 0.5 } = {}) {
  const len = Math.hypot(dir[0], dir[1], dir[2]);
  const lightX = dir[0] / len,
    lightY = dir[1] / len,
    lightZ = dir[2] / len;
  const sub = surf.ss;
  const out = new Float32Array(surf.gw * surf.gh);
  const flatLen = Math.hypot(lightX, lightY) || 1;
  const towardX = lightX / flatLen,
    towardY = lightY / flatLen;
  for (let gridY = 0; gridY < surf.gh; gridY++)
    for (let gridX = 0; gridX < surf.gw; gridX++) {
      const i = gridY * surf.gw + gridX;
      if (!surf.alpha[i]) continue;
      let shade = surf.shade[i];
      if (!surf.flat[i]) {
        const dx = (surf.heightGrid(gridX + 1, gridY) - surf.heightGrid(gridX - 1, gridY)) * 0.5 * sub;
        const dy = (surf.heightGrid(gridX, gridY + 1) - surf.heightGrid(gridX, gridY - 1)) * 0.5 * sub;
        const n = Math.hypot(dx, dy, 1);
        shade += ((-dx * lightX - dy * lightY + lightZ) / n - lightZ) * strength;
      }
      if (cast > 0) {
        const baseH = surf.height[i];
        let block = 0;
        for (let frac = 1; frac <= reach * sub; frac++) {
          const rise = surf.heightGrid(Math.round(gridX - towardX * frac), Math.round(gridY - towardY * frac)) - baseH - (frac / sub) * slope;
          if (rise > block) block = rise;
        }
        shade -= Math.min(1, block / 2) * cast;
      }
      out[i] = shade;
    }
  surf.shade.set(out);
}

/** A box blur of a grid layer over `r` sub-texels each way (separable, wrapping on a tiling surface). */
function boxBlur(surf, src, span2) {
  if (wholeTile(surf)) return boxBlurTile(surf, src, span2);
  const pass = (from, horizontal) => {
    const out = new Float32Array(from.length);
    for (let gridY = 0; gridY < surf.gh; gridY++)
      for (let gridX = 0; gridX < surf.gw; gridX++) {
        let sum = 0,
          n = 0;
        for (let frac = -span2; frac <= span2; frac++) {
          const j = horizontal ? surf.grid(gridX + frac, gridY) : surf.grid(gridX, gridY + frac);
          if (j < 0 || !surf.alpha[j]) continue;
          sum += from[j];
          n++;
        }
        out[gridY * surf.gw + gridX] = n ? sum / n : from[gridY * surf.gw + gridX];
      }
    return out;
  };
  return pass(pass(src, true), false);
}

/** Whether a surface wraps and every place on it is opaque: then a blur reads every neighbour, and can run fast. */
const wholeTile = (surf) => surf.tile && surf.alpha.every((value) => value !== 0);

/** boxBlur over a whole tile: a running sum along each row, then each column, the window wrapping as the tile does. */
function boxBlurTile(surf, src, span2) {
  const wide = surf.gw,
    tall = surf.gh;
  const n = 2 * span2 + 1;
  const rows = new Float32Array(src.length),
    out = new Float32Array(src.length);
  for (let gridY = 0; gridY < tall; gridY++) {
    const row = gridY * wide;
    let sum = 0;
    for (let k = -span2; k <= span2; k++) sum += src[row + wrap(k, wide)];
    for (let gridX = 0; gridX < wide; gridX++) {
      rows[row + gridX] = sum / n;
      sum += src[row + wrap(gridX + span2 + 1, wide)] - src[row + wrap(gridX - span2, wide)];
    }
  }
  for (let gridX = 0; gridX < wide; gridX++) {
    let sum = 0;
    for (let k = -span2; k <= span2; k++) sum += rows[wrap(k, tall) * wide + gridX];
    for (let gridY = 0; gridY < tall; gridY++) {
      out[gridY * wide + gridX] = sum / n;
      sum += rows[wrap(gridY + span2 + 1, tall) * wide + gridX] - rows[wrap(gridY - span2, tall) * wide + gridX];
    }
  }
  return out;
}

/** Darken places in hollows: a place lower than the mean height within `r` texels, by `amount` per texel of depth. */
export function occlude(surf, { r: span2 = 2, amount = 0.35 } = {}) {
  const mean = boxBlur(surf, surf.height, Math.max(1, Math.round(span2 * surf.ss)));
  for (let i = 0; i < mean.length; i++) {
    const dist = surf.height[i] - mean[i];
    if (dist < 0 && surf.alpha[i]) surf.shade[i] += dist * amount;
  }
}

/** Every place of a flat within a texel of a clear one darkened by `amount` - the outline a sprite's edge carries. */
export function outline(surf, amount = 0.18, sides = 'all') {
  const sub = surf.ss;
  const open = (gridX, gridY) => {
    const j = surf.grid(gridX, gridY);
    return j < 0 || !surf.alpha[j];
  };
  const hit = [];
  for (let gridY = 0; gridY < surf.gh; gridY++)
    for (let gridX = 0; gridX < surf.gw; gridX++) {
      const i = gridY * surf.gw + gridX;
      if (!surf.alpha[i]) continue;
      let lower = false,
        upper = false;
      for (let frac = 1; frac <= sub; frac++) {
        lower = lower || open(gridX + frac, gridY) || open(gridX, gridY + frac);
        upper = upper || open(gridX - frac, gridY) || open(gridX, gridY - frac);
      }
      if (lower || (sides === 'all' && upper)) hit.push(i, lower ? amount : amount * 0.5);
    }
  for (let k = 0; k < hit.length; k += 2) surf.tone[hit[k]] -= hit[k + 1];
}

/**
 * Soften a layer (`height` or `tone`) with a small Gaussian of `radius` texels, wrapping on a tiling surface and
 * reading only opaque places on a flat.
 */
export function soften(surf, layer, radius = 0.8) {
  if (radius <= 0) return;
  const src = surf[layer];
  const rad = radius * surf.ss;
  const span2 = Math.ceil(rad * 2.5);
  const k = [];
  for (let i = -span2; i <= span2; i++) k.push(Math.exp(-(i * i) / (2 * rad * rad)));
  if (wholeTile(surf)) {
    src.set(softenTile(surf, src, k, span2));
    return;
  }
  const pass = (from, horizontal) => {
    const out = new Float32Array(from.length);
    for (let gridY = 0; gridY < surf.gh; gridY++)
      for (let gridX = 0; gridX < surf.gw; gridX++) {
        const i = gridY * surf.gw + gridX;
        if (!surf.alpha[i]) {
          out[i] = from[i];
          continue;
        }
        let sum = 0,
          wsum = 0;
        for (let frac = -span2; frac <= span2; frac++) {
          const j = horizontal ? surf.grid(gridX + frac, gridY) : surf.grid(gridX, gridY + frac);
          if (j < 0 || !surf.alpha[j]) continue;
          sum += from[j] * k[frac + span2];
          wsum += k[frac + span2];
        }
        out[i] = wsum ? sum / wsum : from[i];
      }
    return out;
  };
  src.set(pass(pass(src, true), false));
}

/** soften over a whole tile: every neighbour is read, so each pass takes the kernel `k` over wrapped indices. */
function softenTile(surf, src, k, span2) {
  const wide = surf.gw,
    tall = surf.gh;
  const total = k.reduce((a, b) => a + b, 0);
  const across = Int32Array.from({ length: wide + 2 * span2 }, (_, i) => wrap(i - span2, wide));
  const down = Int32Array.from({ length: tall + 2 * span2 }, (_, i) => wrap(i - span2, tall));
  const rows = new Float32Array(src.length),
    out = new Float32Array(src.length);
  for (let gridY = 0; gridY < tall; gridY++) {
    const row = gridY * wide;
    for (let gridX = 0; gridX < wide; gridX++) {
      let sum = 0;
      for (let tap = 0; tap < k.length; tap++) sum += src[row + across[gridX + tap]] * k[tap];
      rows[row + gridX] = sum / total;
    }
  }
  for (let gridX = 0; gridX < wide; gridX++)
    for (let gridY = 0; gridY < tall; gridY++) {
      let sum = 0;
      for (let tap = 0; tap < k.length; tap++) sum += rows[down[gridY + tap] * wide + gridX] * k[tap];
      out[gridY * wide + gridX] = sum / total;
    }
  return out;
}

/** The normal distribution's quantile (Acklam's rational approximation). */
function probit(pic) {
  pic = Math.min(1 - 1e-6, Math.max(1e-6, pic));
  const a = [-39.69683028665376, 220.9460984245205, -275.9285104469687, 138.357751867269, -30.66479806614716, 2.506628277459239];
  const b = [-54.47609879822406, 161.5858368580409, -155.6989798598866, 66.80131188771972, -13.28068155288572];
  const cell = [-0.007784894002430293, -0.3223964580411365, -2.400758277161838, -2.549732539343734, 4.374664141464968, 2.938163982698783];
  const dist = [0.007784695709041462, 0.3224671290700398, 2.445134137142996, 3.754408661907416];
  const tail = (place) => (((((cell[0] * place + cell[1]) * place + cell[2]) * place + cell[3]) * place + cell[4]) * place + cell[5]) / ((((dist[0] * place + dist[1]) * place + dist[2]) * place + dist[3]) * place + 1);
  if (pic < 0.02425) return tail(Math.sqrt(-2 * Math.log(pic)));
  if (pic > 1 - 0.02425) return -tail(Math.sqrt(-2 * Math.log(1 - pic)));
  const place = pic - 0.5,
    span2 = place * place;
  return ((((((a[0] * span2 + a[1]) * span2 + a[2]) * span2 + a[3]) * span2 + a[4]) * span2 + a[5]) * place) / (((((b[0] * span2 + b[1]) * span2 + b[2]) * span2 + b[3]) * span2 + b[4]) * span2 + 1);
}

/**
 * Places ranked darkest first, laid over a material's shades in the proportions `weights` gives them: the darkest
 * share of places on the darkest shade, and so on, each place set inside its shade by where it ranks there.
 */
function matchCounts(list, weights, pos) {
  let total = 0;
  for (const weight of weights) total += weight;
  let shade = 0,
    below = 0;
  list.forEach((i, rank) => {
    const quantile = ((rank + 0.5) / list.length) * total;
    while (shade < weights.length - 1 && below + weights[shade] < quantile) below += weights[shade++];
    pos[i] = shade - 0.5 + (quantile - below) / (weights[shade] || 1);
  });
}

/**
 * Each place's position among its material's shades (0 the darkest): its tone, or with `spread` its tone's rank,
 * spread normally about the material's mean over that share of its shades (the middle 90% of them), or laid over
 * them in the proportions the palette's `weights` give a material. `spread` may be one share for all, or per
 * material index with a `default`; null leaves a material's tones as painted.
 */
function shadePositions(surf, frac, palette, spread) {
  const shades = palette.shades;
  const pos = new Float32Array(frac.length);
  const groups = new Map();
  for (let i = 0; i < frac.length; i++) {
    if (!surf.alpha[i]) continue;
    const len = shades[surf.mat[i]]?.length ?? 0;
    if (!spread) {
      pos[i] = frac[i] * Math.max(0, len - 1);
      continue;
    }
    // materials sharing one set of counts (a stone and its mortar in one archive's greys) are ranked as one
    const key = palette.weights?.[surf.mat[i]] ?? surf.mat[i];
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(i);
  }
  for (const [key, list] of groups) {
    const mats = surf.mat[list[0]];
    const len = shades[mats]?.length ?? 0;
    if (!len) continue;
    const share = typeof spread === 'number' ? spread : spread[mats] === undefined ? (spread.default ?? 0.6) : spread[mats];
    // a material given no spread (null) keeps its painted tones as they are - a fire's white core stays white
    if (share === null) {
      for (const i of list) pos[i] = frac[i] * (len - 1);
      continue;
    }
    list.sort((a, b) => frac[a] - frac[b] || a - b);
    const weights = palette.weights?.[mats];
    if (weights) {
      matchCounts(list, weights, pos);
      continue;
    }
    let mean = 0;
    for (const i of list) mean += frac[i];
    mean /= list.length;
    const sigma = (share * (len - 1)) / 3.29;
    list.forEach((i, span2) => {
      pos[i] = mean * (len - 1) + probit((span2 + 0.5) / list.length) * sigma;
    });
  }
  return pos;
}

/**
 * The surface as a picture: each place's colour off its material at its tone moved by its light (`contrast`) - its
 * palette shades as a smooth run with `palette` (procRamps.js paletteShades), else its ramp. `spread` ranks a material's
 * places by tone and spreads them over that share of its shades about their mean. A texel is the mean of its
 * sub-texels, then with a palette the nearest of its materials' shades (accents at their share), so an edge between
 * materials takes the in-between shades a reduced painting has; it is clear when most of its sub-texels are.
 * Answers `{ width, height, data }`, RGBA, the top row first.
 */
export function render(surf, ramps, { contrast = 0.55, palette = null, seed = 1, spread = null } = {}) {
  const n = surf.gw * surf.gh;
  const frac = new Float32Array(n);
  for (let i = 0; i < n; i++) frac[i] = clamp01(surf.tone[i] + surf.shade[i] * contrast);
  const pos = palette ? shadePositions(surf, frac, palette, spread) : null;
  const sub = surf.ss;
  const data = new Uint8Array(surf.w * surf.h * 4);
  const lerpShade = (shades, place2) => {
    const a = Math.max(0, Math.min(shades.length - 1, Math.floor(place2)));
    const b = Math.min(shades.length - 1, a + 1);
    const relU = clamp01(place2 - a);
    const shadeA = shades[a] * 3,
      shadeB = shades[b] * 3;
    return [
      palette.rgb[shadeA] * (1 - relU) + palette.rgb[shadeB] * relU,
      palette.rgb[shadeA + 1] * (1 - relU) + palette.rgb[shadeB + 1] * relU,
      palette.rgb[shadeA + 2] * (1 - relU) + palette.rgb[shadeB + 2] * relU,
    ];
  };
  const counts = new Map();
  for (let y = 0; y < surf.h; y++)
    for (let x = 0; x < surf.w; x++) {
      let span2 = 0,
        grainV = 0,
        b = 0,
        k = 0;
      counts.clear();
      for (let j = 0; j < sub; j++)
        for (let i = 0; i < sub; i++) {
          const place = (y * sub + j) * surf.gw + x * sub + i;
          if (!surf.alpha[place]) continue;
          const shades = palette?.shades[surf.mat[place]];
          const cell = shades?.length ? lerpShade(shades, pos[place]) : rampAt(ramps[surf.mat[place]] ?? ramps[0], frac[place]);
          span2 += cell[0];
          grainV += cell[1];
          b += cell[2];
          k++;
          counts.set(surf.mat[place], (counts.get(surf.mat[place]) ?? 0) + 1);
        }
      if (k * 2 < sub * sub || k === 0) continue;
      span2 /= k;
      grainV /= k;
      b /= k;
      const opts = (y * surf.w + x) * 4;
      data[opts + 3] = 255;
      if (!palette) {
        data[opts] = span2;
        data[opts + 1] = grainV;
        data[opts + 2] = b;
        continue;
      }
      // the nearest shade among this texel's materials, weighed toward the material most of it is
      let best = -1,
        bestDist = Infinity,
        major = -1,
        most = 0;
      for (const [mats, cell] of counts) {
        if (cell > most) {
          most = cell;
          major = mats;
        }
        for (const idx of palette.shades[mats] ?? []) {
          const dist = (palette.rgb[idx * 3] - span2) ** 2 + (palette.rgb[idx * 3 + 1] - grainV) ** 2 + (palette.rgb[idx * 3 + 2] - b) ** 2;
          if (dist < bestDist) {
            bestDist = dist;
            best = idx;
          }
        }
      }
      if (best < 0) {
        const cell = rampAt(ramps[major] ?? ramps[0], 0.5);
        [data[opts], data[opts + 1], data[opts + 2]] = cell;
        continue;
      }
      // an accent run takes the texel at its share, its shade nearest in light
      const acc = palette.accents?.[major];
      if (acc?.length) {
        // accents come in small patches, as a classic painter's second run does, not texel by texel; about three texels
        // a patch, a whole number of them across each side so the picture still tiles
        const across = Math.max(1, Math.round(surf.w / 3)),
          down = Math.max(1, Math.round(surf.h / 3));
        const patch = valueNoise(seed + 5, (x * across) / surf.w, (y * down) / surf.h, across, down);
        let roll = clamp01((patch - 0.5) * 1.6 + 0.5) * 0.75 + hash01(seed + 3, x, y) * 0.25;
        for (const a of acc) {
          if (roll < a.share) {
            const lum2 = palette.lum(best);
            let pick = a.shades[0],
              pickDist = Infinity;
            a.lum.forEach((relV, j) => {
              if (Math.abs(relV - lum2) < pickDist) {
                pickDist = Math.abs(relV - lum2);
                pick = a.shades[j];
              }
            });
            best = pick;
            break;
          }
          roll -= a.share;
        }
      }
      data[opts] = palette.rgb[best * 3];
      data[opts + 1] = palette.rgb[best * 3 + 1];
      data[opts + 2] = palette.rgb[best * 3 + 2];
    }
  return { width: surf.w, height: surf.h, data };
}

/** A ramp's colour at t in [0, 1]: its stops spread evenly, darkest first, blended between the two around t. */
export function rampAt(ramp, frac) {
  const n = ramp.length - 1;
  const place2 = clamp01(frac) * n;
  const k = Math.min(n - 1, Math.floor(place2));
  const relU = place2 - k;
  const a = ramp[k],
    b = ramp[k + 1] ?? a;
  return [a[0] + (b[0] - a[0]) * relU, a[1] + (b[1] - a[1]) * relU, a[2] + (b[2] - a[2]) * relU];
}

// ---- shapes: each calls `fn(x, y, u, v)` for every place it covers (sub-texels on a fine surface), u and v the place
// inside the shape in [0, 1] (or -1..1 across, where said). They step by the current paint scale. ---------------------

/** The places along one axis from a to b (texel units) at the current paint scale, as texel-unit places. */
function* span(a, b) {
  const sub = _ss;
  for (let grainV = Math.floor(a * sub); grainV < Math.ceil(b * sub); grainV++) yield (grainV + 0.5) / sub - 0.5;
}

/** An axis box. */
export function box(x0, y0, x1, y1, fn) {
  const w = x1 - x0,
    hgt = y1 - y0;
  for (const y of span(y0, y1)) for (const x of span(x0, x1)) fn(x, y, (x - x0 + 0.5) / w, (y - y0 + 0.5) / hgt);
}

/** An ellipse centred at (cx, cy); u and v run -1..1 across it. */
export function ellipse(midX, midY, radX, radY, fn) {
  for (const y of span(midY - radY - 0.5, midY + radY + 0.5))
    for (const x of span(midX - radX - 0.5, midX + radX + 0.5)) {
      const relU = (x + 0.5 - midX) / radX,
        relV = (y + 0.5 - midY) / radY;
      if (relU * relU + relV * relV <= 1) fn(x, y, relU, relV);
    }
}

/** A thick line from (x0, y0) to (x1, y1), its width tapering from w0 to w1; u runs along it, v across (-1..1). */
export function stroke(x0, y0, x1, y1, width0, width1, fn) {
  const len = Math.hypot(x1 - x0, y1 - y0) || 1;
  const normX = (x1 - x0) / len,
    normY = (y1 - y0) / len;
  const pad = Math.max(width0, width1) / 2 + 1;
  for (const y of span(Math.min(y0, y1) - pad, Math.max(y0, y1) + pad))
    for (const x of span(Math.min(x0, x1) - pad, Math.max(x0, x1) + pad)) {
      const px = x + 0.5 - x0,
        py = y + 0.5 - y0;
      const along = px * normX + py * normY;
      if (along < -0.5 || along > len + 0.5) continue;
      const relU = clamp01(along / len);
      const half = (width0 + (width1 - width0) * relU) / 2;
      const across = -px * normY + py * normX;
      if (Math.abs(across) <= Math.max(0.5, half)) fn(x, y, relU, across / Math.max(0.5, half));
    }
}

/** A filled polygon (even-odd); u and v are the place's position in the polygon's bounding box. */
export function polygon(points, fn) {
  const xList = points.map((pic) => pic[0]),
    yList = points.map((pic) => pic[1]);
  const x0 = Math.min(...xList),
    x1 = Math.max(...xList),
    y0 = Math.min(...yList),
    y1 = Math.max(...yList);
  for (const y of span(y0 - 0.5, y1 + 0.5))
    for (const x of span(x0 - 0.5, x1 + 0.5)) {
      const px = x + 0.5,
        py = y + 0.5;
      let inside = false;
      for (let i = 0, j = points.length - 1; i < points.length; j = i++) {
        const [edgeXi, edgeYi] = points[i],
          [edgeXj, edgeYj] = points[j];
        if (edgeYi > py !== edgeYj > py && px < ((edgeXj - edgeXi) * (py - edgeYi)) / (edgeYj - edgeYi) + edgeXi) inside = !inside;
      }
      if (inside) fn(x, y, (px - x0) / (x1 - x0 || 1), (py - y0) / (y1 - y0 || 1));
    }
}

/** Paint a part on its own flat surface (`w` x `h` texels) and lay its opaque places on `s`, its top left at (x, y). */
export function compose(surf, x, y, w, hgt, paint) {
  const part = new Surface(Math.max(1, Math.round(w)), Math.max(1, Math.round(hgt)), { tile: false, clear: true, ss: surf.ss });
  paint(part);
  const offX = Math.round(x) * surf.ss,
    offY = Math.round(y) * surf.ss;
  for (let j = 0; j < part.gh; j++)
    for (let i = 0; i < part.gw; i++) {
      const k = j * part.gw + i;
      if (!part.alpha[k]) continue;
      const dist = surf.grid(offX + i, offY + j);
      if (dist < 0) continue;
      surf.mat[dist] = part.mat[k];
      surf.tone[dist] = part.tone[k];
      surf.height[dist] = part.height[k];
      surf.shade[dist] = part.shade[k];
      surf.flat[dist] = part.flat[k];
      surf.alpha[dist] = 255;
    }
}
