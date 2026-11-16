// @ts-check
// Seeded noise for the procedural textures. Every field here is periodic: a lattice wraps at its period, so a picture
// made from it tiles with no seam. Nothing here keeps state; the same seed and place always give the same value.

/**
 * A 32-bit hash of up to four integers. A fractional argument is a painter's place (texel k spans k - 0.5 .. k + 0.5
 * on a fine surface) and hashes as the texel it lies in, so a choice made per texel is made once for all its
 * sub-texels.
 */
export function hash4(a, b = 0, cell = 0, dist = 0) {
  a = Math.floor(a + 0.5);
  b = Math.floor(b + 0.5);
  cell = Math.floor(cell + 0.5);
  dist = Math.floor(dist + 0.5);
  let hgt = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b);
  hgt ^= Math.imul(b + 0x632be5ab, 0xc2b2ae35);
  hgt = Math.imul(hgt ^ (hgt >>> 13), 0x27d4eb2f);
  hgt ^= Math.imul(cell + 0x5bd1e995, 0x165667b1);
  hgt = Math.imul(hgt ^ (hgt >>> 15), 0x2c1b3c6d);
  hgt ^= Math.imul(dist + 0x7f4a7c15, 0x9e3779b1);
  hgt = Math.imul(hgt ^ (hgt >>> 12), 0x297a2d39);
  hgt ^= hgt >>> 15;
  return hgt >>> 0;
}

/** A hash as a number in [0, 1). */
export const hash01 = (a, b = 0, cell = 0, dist = 0) => hash4(a, b, cell, dist) / 4294967296;

/** A seed from a name, so a recipe's parts can each take their own stream. */
export function seedOf(text, base = 0) {
  let hgt = base ^ 0x811c9dc5;
  for (let i = 0; i < text.length; i++) hgt = Math.imul(hgt ^ text.charCodeAt(i), 0x01000193);
  return hgt >>> 0;
}

/** A small seeded stream (mulberry32): `next()` in [0, 1), `range(a, b)`, `int(n)`, `pick(list)`. */
export function stream(seed) {
  let surf = seed >>> 0;
  const next = () => {
    surf = (surf + 0x6d2b79f5) >>> 0;
    let frac = surf;
    frac = Math.imul(frac ^ (frac >>> 15), frac | 1);
    frac ^= frac + Math.imul(frac ^ (frac >>> 7), frac | 61);
    return ((frac ^ (frac >>> 14)) >>> 0) / 4294967296;
  };
  return {
    next,
    range: (a, b) => a + (b - a) * next(),
    int: (n) => Math.floor(next() * n),
    pick: (list) => list[Math.floor(next() * list.length)],
    chance: (pic) => next() < pic,
  };
}

const mod = (a, n) => ((a % n) + n) % n;
const fade = (frac) => frac * frac * frac * (frac * (frac * 6 - 15) + 10);

/**
 * A few recent lattices' hashed values, so a field read texel by texel hashes each lattice point once. Each holds
 * exactly the values the hash gives, so a picture is the same whether its lattice was kept or not.
 */
const KEPT = 12;
const MOST_POINTS = 4096;
const VALUE = 0,
  CELLS = 1;
const kept = [];
function keptLattice(kind, seed, px, py) {
  for (let k = 0; k < kept.length; k++) {
    const one = kept[k];
    if (one.seed === seed && one.px === px && one.py === py && one.kind === kind) return one.values;
  }
  if (px * py > MOST_POINTS) return null;
  const values = new Float64Array(px * py * (kind === CELLS ? 2 : 1));
  for (let i = 0; i < px * py; i++) {
    const latX = i % px,
      latY = Math.floor(i / px);
    if (kind === VALUE) values[i] = hash01(seed, latX, latY);
    else {
      values[i * 2] = hash01(seed, latX, latY, 1);
      values[i * 2 + 1] = hash01(seed, latX, latY, 2);
    }
  }
  kept.unshift({ kind, seed, px, py, values });
  if (kept.length > KEPT) kept.pop();
  return values;
}

/** Value noise in [0, 1) at (x, y), on a lattice that wraps every `px` by `py` cells. */
export function valueNoise(seed, x, y, px, py) {
  const x0 = Math.floor(x),
    y0 = Math.floor(y);
  const fracX = fade(x - x0),
    fracY = fade(y - y0);
  const latA = mod(x0, px),
    latB = mod(x0 + 1, px),
    latAY = mod(y0, py),
    by = mod(y0 + 1, py);
  const lattice = keptLattice(VALUE, seed, px, py);
  const v00 = lattice ? lattice[latAY * px + latA] : hash01(seed, latA, latAY),
    v10 = lattice ? lattice[latAY * px + latB] : hash01(seed, latB, latAY),
    v01 = lattice ? lattice[by * px + latA] : hash01(seed, latA, by),
    v11 = lattice ? lattice[by * px + latB] : hash01(seed, latB, by);
  const top = v00 + (v10 - v00) * fracX,
    bottom = v01 + (v11 - v01) * fracX;
  return top + (bottom - top) * fracY;
}

/**
 * Fractal noise in about [0, 1] over a picture `w` x `h` texels: `cells` lattice cells across the width at the first
 * octave, each further octave twice as fine and `gain` as strong. It wraps at the picture's edges.
 */
export function fbm(seed, x, y, w, hgt, { cells = 4, octaves = 4, gain = 0.5, aspect = null } = {}) {
  const midX = Math.max(1, Math.round(cells));
  const midY = Math.max(1, Math.round(aspect ?? (cells * hgt) / w));
  let sum = 0,
    amp = 1,
    norm = 0;
  for (let octave = 0; octave < octaves; octave++) {
    const fracX = midX << octave,
      fracY = midY << octave;
    sum += amp * valueNoise(seed + octave * 1013, (x / w) * fracX, (y / hgt) * fracY, fracX, fracY);
    norm += amp;
    amp *= gain;
  }
  return sum / norm;
}

/** Ridged fractal noise in [0, 1]: thin bright creases, as veins in marble or cracks in rock. */
export function ridged(seed, x, y, w, hgt, opts = {}) {
  const relV = fbm(seed, x, y, w, hgt, opts);
  return 1 - Math.abs(relV * 2 - 1);
}

/**
 * Cellular noise over a picture `w` x `h` with `cx` by `cy` cells, one jittered point a cell, wrapping at the edges.
 * Answers the nearest and second-nearest distances in texels and the nearest cell's id and point.
 */
export function worley(seed, x, y, w, hgt, midX, midY, jitter = 0.85) {
  const cellW = w / midX,
    cellH = hgt / midY;
  const points = keptLattice(CELLS, seed, midX, midY);
  const gridX = Math.floor(x / cellW),
    gridY = Math.floor(y / cellH);
  let nearest = Infinity,
    second = Infinity,
    id = 0,
    px = 0,
    py = 0;
  for (let j = -1; j <= 1; j++)
    for (let i = -1; i <= 1; i++) {
      const cxi = gridX + i,
        cyj = gridY + j;
      const warpX = mod(cxi, midX),
        warpY = mod(cyj, midY);
      const at = warpY * midX + warpX;
      const offX = (0.5 + ((points ? points[at * 2] : hash01(seed, warpX, warpY, 1)) - 0.5) * jitter) * cellW;
      const offY = (0.5 + ((points ? points[at * 2 + 1] : hash01(seed, warpX, warpY, 2)) - 0.5) * jitter) * cellH;
      const wrapX = cxi * cellW + offX,
        wrapY = cyj * cellH + offY;
      // squared: the order is the same, and one square root at the end is exact in every engine
      const dist = (x - wrapX) * (x - wrapX) + (y - wrapY) * (y - wrapY);
      if (dist < nearest) {
        second = nearest;
        nearest = dist;
        id = warpY * midX + warpX;
        px = wrapX;
        py = wrapY;
      } else if (dist < second) second = dist;
    }
  return { d1: Math.sqrt(nearest), d2: Math.sqrt(second), id, px, py };
}

/**
 * The fine speckle every classic surface carries, in [-1, 1]: a third the texel's own and two thirds its 2 x 2
 * block's, so the grain comes in clumps as a classic wall's does rather than as single texels.
 */
export const speckle = (seed, x, y) =>
  (hash01(seed, x, y, 7) * 0.34 + hash01(seed, Math.floor((x + 0.5) / 2), Math.floor((y + 0.5) / 2), 8) * 0.66) * 2 - 1;

export const clamp01 = (relV) => (relV < 0 ? 0 : relV > 1 ? 1 : relV);
export const smooth = (a, b, relV) => {
  const frac = clamp01((relV - a) / (b - a));
  return frac * frac * (3 - 2 * frac);
};
export const lerp = (a, b, frac) => a + (b - a) * frac;
export const wrap = mod;
