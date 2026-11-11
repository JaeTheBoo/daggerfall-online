// @ts-check
// The new gems painted: each stone its own cut and each grade its own size and finish, so a Chipped Ruby is told from
// a Perfect one at a glance. A clear stone is cut in facets, each lit by which way it faces; an opaque one is a polished
// dome. A chipped stone is a broken shard, a flawed one a rough cut with a crack through it.
import { rng } from '../../world/superDungeon/sdPixelKit.js';
import { canvas, ellipse, polygon, intersect, cutOut, lump, sphere, rough, rings, plus, path, noiseMask } from './itemArtKit.js';
import { ITEM_RAMPS } from './itemArtRamps.js';

/** @typedef {[number, number]} Pt */

/** Which way the light comes from in the picture's plane, as an angle. */
const LIGHT = Math.atan2(-1, -0.8);
/** A facet's shade from the direction it faces: lit toward the light, dark away, `jitter` either way. */
const facing = (a, jitter = 0) => 0.5 + 0.38 * Math.cos(a - LIGHT) + jitter;
/** A shade snapped to one of a five-step ramp's steps, so a facet is one flat colour and its edges stay crisp. */
const flat = (shade) => Math.round(Math.max(0, Math.min(1, shade)) * 4) / 4;

/** The outline of a cut: its corners round (cx, cy). */
function outline(cut, centreX, centreY, radiusX, radiusY) {
  /** @type {Pt[]} */
  const pts = [];
  if (cut === 'step') {
    const corner = Math.min(radiusX, radiusY) * 0.35;
    return [
      [centreX - radiusX + corner, centreY - radiusY],
      [centreX + radiusX - corner, centreY - radiusY],
      [centreX + radiusX, centreY - radiusY + corner],
      [centreX + radiusX, centreY + radiusY - corner],
      [centreX + radiusX - corner, centreY + radiusY],
      [centreX - radiusX + corner, centreY + radiusY],
      [centreX - radiusX, centreY + radiusY - corner],
      [centreX - radiusX, centreY - radiusY + corner],
    ];
  }
  const n = cut === 'oval' ? 10 : cut === 'brilliant' ? 12 : 8;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2 - Math.PI / 2 + (cut === 'cushion' ? Math.PI / 8 : 0);
    const k = cut === 'cushion' ? (i % 2 ? 0.9 : 1.04) : 1;
    pts.push([centreX + Math.cos(a) * radiusX * k, centreY + Math.sin(a) * radiusY * k]);
  }
  return pts;
}

/** A clear stone cut in facets: a ring of facets round a table, each lit by its own facing. */
function facets(k, stone, cut, centreX, centreY, radiusX, radiusY, { table = 0.5, steps = 1, seed = 1, dull = 0 } = {}) {
  const ramp = ITEM_RAMPS[stone];
  const random = rng(seed);
  const outer = outline(cut, centreX, centreY, radiusX, radiusY);
  const rings = [outer];
  for (let step = 1; step <= steps; step++) {
    const share = 1 - (1 - table) * (step / steps);
    rings.push(outer.map(([x, y]) => /** @type {Pt} */ ([centreX + (x - centreX) * share, centreY + (y - centreY) * share])));
  }
  for (let step = 0; step < steps; step++) {
    const a = rings[step],
      b = rings[step + 1];
    for (let i = 0; i < a.length; i++) {
      const j = (i + 1) % a.length;
      const midX = (a[i][0] + a[j][0]) / 2 - centreX,
        midY = (a[i][1] + a[j][1]) / 2 - centreY;
      const shade = facing(Math.atan2(midY, midX), (random() - 0.5) * 0.14 + (step % 2 ? -0.06 : 0.04)) * (1 - dull) + dull * 0.45;
      k.fill(polygon([a[i], a[j], b[j], b[i]]), ramp, flat(shade), { rim: 0 });
    }
  }
  k.fill(polygon(rings[steps]), ramp, flat(0.78 - dull * 0.25), { rim: 0 });
  return polygon(outer);
}

/** A shard broken off a stone: a few facets meeting at a point off its middle. */
function shard(k, stone, centreX, centreY, size, seed, { opaque = false } = {}) {
  const random = rng(seed);
  const n = 5;
  /** @type {Pt[]} */
  const pts = [];
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2 + random() * 0.5;
    const reach = size * (0.7 + random() * 0.45);
    pts.push([centreX + Math.cos(a) * reach * 1.15, centreY + Math.sin(a) * reach * 0.85]);
  }
  const apex = /** @type {Pt} */ ([centreX - size * 0.2, centreY - size * 0.2]);
  for (let i = 0; i < n; i++) {
    const a = pts[i],
      b = pts[(i + 1) % n];
    const ang = Math.atan2((a[1] + b[1]) / 2 - centreY, (a[0] + b[0]) / 2 - centreX);
    k.fill(polygon([apex, a, b]), ITEM_RAMPS[stone], flat(opaque ? 0.35 + facing(ang) * 0.4 : facing(ang, (random() - 0.5) * 0.1)), { rim: 0 });
  }
  return polygon(pts);
}

/** A crack across a stone, dark, wandering. */
function crack(k, stone, within, centreX, centreY, len, seed) {
  const random = rng(seed);
  /** @type {Pt[]} */
  const pts = [[centreX - len / 2, centreY - len * 0.2]];
  for (let i = 1; i <= 3; i++) pts.push([centreX - len / 2 + (len * i) / 3, centreY - len * 0.2 + (random() - 0.3) * len * 0.35 + i * len * 0.1]);
  k.fill(intersect(within, path(pts, 0.45)), ITEM_RAMPS[stone], 0, { rim: 0 });
}

/** A sparkle: a bright cross of four arms off the stone's lit shoulder. */
function sparkle(k, x, y, arm = 2) {
  const white = ITEM_RAMPS.diamond;
  k.dot(x, y, white, 1);
  for (let reach = 1; reach <= arm; reach++) {
    const shade = reach === arm ? 0.75 : 1;
    k.dot(x + reach, y, white, shade);
    k.dot(x - reach, y, white, shade);
    k.dot(x, y + reach, white, shade);
    k.dot(x, y - reach, white, shade);
  }
}

/** The four grades' sizes, in half-widths. */
const SIZE = Object.freeze({ chipped: [4.6, 3.8], flawed: [6, 5], flawless: [7.5, 6], perfect: [9.4, 7.6] });

/**
 * A clear gem. `stone` its ramp, `cut` its shape when cut (cushion, step, oval, round, brilliant), `grade` which of the
 * four grades it is.
 */
export function clearGem({ stone, cut, grade, seed }) {
  const k = canvas(28, 24);
  const [radiusX, radiusY] = SIZE[grade];
  const centreX = 14,
    centreY = 12;
  if (grade === 'chipped') {
    shard(k, stone, centreX, centreY, radiusX, seed);
    k.dot(centreX - 2, centreY - 2, ITEM_RAMPS[stone], 1);
    return k.picture();
  }
  if (grade === 'flawed') {
    const shape = facets(k, stone, 'rough', centreX, centreY, radiusX * 1.05, radiusY, { table: 0.55, seed, dull: 0.35 });
    crack(k, stone, shape, centreX, centreY, radiusX * 1.3, seed + 1);
    return k.picture();
  }
  facets(k, stone, grade === 'perfect' && cut === 'round' ? 'brilliant' : cut, centreX, centreY, radiusX, radiusY, {
    table: cut === 'step' ? 0.45 : 0.52,
    steps: cut === 'step' ? 2 : 1,
    seed,
  });
  k.dot(centreX - Math.round(radiusX * 0.3), centreY - Math.round(radiusY * 0.35), ITEM_RAMPS[stone], 1);
  if (grade === 'perfect') sparkle(k, Math.round(centreX - radiusX * 0.6), Math.round(centreY - radiusY * 0.7), 2);
  return k.picture();
}

/**
 * An opaque gem: a broken chip, a tumbled lump, a polished cabochon. `pattern` what runs through it (bands, matrix
 * veins, an inner glow).
 */
export function opaqueGem({ stone, grade, pattern = null, seed }) {
  const k = canvas(28, 24);
  const [radiusX, radiusY] = SIZE[grade];
  const centreX = 14,
    centreY = 12;
  const stoneRamp = ITEM_RAMPS[stone];
  if (grade === 'chipped') {
    shard(k, stone, centreX, centreY, radiusX, seed, { opaque: true });
    return k.picture();
  }
  const body = grade === 'flawed' ? lump(centreX, centreY, radiusX * 1.05, radiusY * 0.95, seed, 0.25) : ellipse(centreX, centreY, radiusX, radiusY);
  const lit = sphere(centreX - 0.5, centreY - 0.5, radiusX, radiusY, 0.5, grade === 'flawed' ? 0.35 : 0.55);
  const shade =
    pattern === 'bands'
      ? plus(lit, rings(centreX + radiusX * 0.4, centreY + radiusY * 0.6, 1.8, 0, 0.22))
      : pattern === 'glow'
        ? plus(lit, sphere(centreX + 0.5, centreY + 1, radiusX * 0.8, radiusY * 0.8, 0, 0.3))
        : grade === 'flawed'
          ? rough(lit, seed, 0.1, 6)
          : lit;
  k.fill(body, stoneRamp, shade, { rim: grade === 'flawed' ? 0.1 : 0.06 });
  if (pattern === 'matrix') k.fill(intersect(body, cutOut(noiseMask(seed, 0.6, 7, 28, 24), noiseMask(seed, 0.64, 7, 28, 24))), ITEM_RAMPS.darkRock, 0.55, { rim: 0 });
  if (pattern === 'glow' && grade === 'perfect') k.dot(centreX + 1, centreY + 1, ITEM_RAMPS.ink, 0.9);
  if (grade === 'flawed') crack(k, stone, body, centreX, centreY, radiusX * 1.2, seed + 1);
  else {
    k.fill(ellipse(centreX - radiusX * 0.38, centreY - radiusY * 0.42, radiusX * 0.22, radiusY * 0.16, -0.5), stoneRamp, 1, { rim: 0 });
    if (grade === 'perfect') sparkle(k, Math.round(centreX - radiusX * 0.7), Math.round(centreY - radiusY * 0.75), 2);
  }
  return k.picture();
}

/** A great stone cut round and broken through, smoked by the fire that cracked it. */
export function crackedGem({ stone, seed }) {
  const k = canvas(28, 24);
  const shape = facets(k, stone, 'brilliant', 14, 12, 9.4, 7.6, { table: 0.5, seed, dull: 0.2 });
  k.fill(intersect(shape, path([[5, 9], [10, 11], [13, 8], [17, 13], [22, 12], [24, 16]], 0.6)), ITEM_RAMPS.ink, 0.2, { rim: 0 });
  k.fill(intersect(shape, path([[13, 8], [12, 4]], 0.45)), ITEM_RAMPS.ink, 0.2, { rim: 0 });
  return k.picture();
}

