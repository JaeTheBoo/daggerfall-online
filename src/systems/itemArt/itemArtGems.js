// @ts-check
// The new gems painted: each stone its own cut and each grade its own size and finish, so a Chipped Ruby is told from
// a Perfect one at a glance. A clear stone is cut in facets, each lit by which way it faces; an opaque one is a polished
// dome. A chipped stone is a broken shard, a flawed one a rough cut with a crack through it.
import { rng } from '../../world/superDungeon/sdPixelKit.js';
import { canvas, E, P, I, X, lump, sphere, rough, rings, plus, path, N } from './itemArtKit.js';
import { RAMPS } from './itemArtRamps.js';

/** @typedef {[number, number]} Pt */

/** Which way the light comes from in the picture's plane, as an angle. */
const LIGHT = Math.atan2(-1, -0.8);
/** A facet's shade from the direction it faces: lit toward the light, dark away, `jitter` either way. */
const facing = (a, jitter = 0) => 0.5 + 0.38 * Math.cos(a - LIGHT) + jitter;
/** A shade snapped to one of a five-step ramp's steps, so a facet is one flat colour and its edges stay crisp. */
const flat = (t) => Math.round(Math.max(0, Math.min(1, t)) * 4) / 4;

/** The outline of a cut: its corners round (cx, cy). */
function outline(cut, cx, cy, rx, ry) {
  /** @type {Pt[]} */
  const pts = [];
  if (cut === 'step') {
    const c = Math.min(rx, ry) * 0.35;
    return [
      [cx - rx + c, cy - ry],
      [cx + rx - c, cy - ry],
      [cx + rx, cy - ry + c],
      [cx + rx, cy + ry - c],
      [cx + rx - c, cy + ry],
      [cx - rx + c, cy + ry],
      [cx - rx, cy + ry - c],
      [cx - rx, cy - ry + c],
    ];
  }
  const n = cut === 'oval' ? 10 : cut === 'brilliant' ? 12 : 8;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2 - Math.PI / 2 + (cut === 'cushion' ? Math.PI / 8 : 0);
    const k = cut === 'cushion' ? (i % 2 ? 0.9 : 1.04) : 1;
    pts.push([cx + Math.cos(a) * rx * k, cy + Math.sin(a) * ry * k]);
  }
  return pts;
}

/** A clear stone cut in facets: a ring of facets round a table, each lit by its own facing. */
function facets(k, stone, cut, cx, cy, rx, ry, { table = 0.5, steps = 1, seed = 1, dull = 0 } = {}) {
  const ramp = RAMPS[stone];
  const r = rng(seed);
  const outer = outline(cut, cx, cy, rx, ry);
  const rings = [outer];
  for (let s = 1; s <= steps; s++) {
    const f = 1 - (1 - table) * (s / steps);
    rings.push(outer.map(([x, y]) => /** @type {Pt} */ ([cx + (x - cx) * f, cy + (y - cy) * f])));
  }
  for (let s = 0; s < steps; s++) {
    const a = rings[s],
      b = rings[s + 1];
    for (let i = 0; i < a.length; i++) {
      const j = (i + 1) % a.length;
      const mx = (a[i][0] + a[j][0]) / 2 - cx,
        my = (a[i][1] + a[j][1]) / 2 - cy;
      const t = facing(Math.atan2(my, mx), (r() - 0.5) * 0.14 + (s % 2 ? -0.06 : 0.04)) * (1 - dull) + dull * 0.45;
      k.fill(P([a[i], a[j], b[j], b[i]]), ramp, flat(t), { rim: 0 });
    }
  }
  k.fill(P(rings[steps]), ramp, flat(0.78 - dull * 0.25), { rim: 0 });
  return P(outer);
}

/** A shard broken off a stone: a few facets meeting at a point off its middle. */
function shard(k, stone, cx, cy, size, seed, { opaque = false } = {}) {
  const r = rng(seed);
  const n = 5;
  /** @type {Pt[]} */
  const pts = [];
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2 + r() * 0.5;
    const d = size * (0.7 + r() * 0.45);
    pts.push([cx + Math.cos(a) * d * 1.15, cy + Math.sin(a) * d * 0.85]);
  }
  const apex = /** @type {Pt} */ ([cx - size * 0.2, cy - size * 0.2]);
  for (let i = 0; i < n; i++) {
    const a = pts[i],
      b = pts[(i + 1) % n];
    const ang = Math.atan2((a[1] + b[1]) / 2 - cy, (a[0] + b[0]) / 2 - cx);
    k.fill(P([apex, a, b]), RAMPS[stone], flat(opaque ? 0.35 + facing(ang) * 0.4 : facing(ang, (r() - 0.5) * 0.1)), { rim: 0 });
  }
  return P(pts);
}

/** A crack across a stone, dark, wandering. */
function crack(k, stone, within, cx, cy, len, seed) {
  const r = rng(seed);
  /** @type {Pt[]} */
  const pts = [[cx - len / 2, cy - len * 0.2]];
  for (let i = 1; i <= 3; i++) pts.push([cx - len / 2 + (len * i) / 3, cy - len * 0.2 + (r() - 0.3) * len * 0.35 + i * len * 0.1]);
  k.fill(I(within, path(pts, 0.45)), RAMPS[stone], 0, { rim: 0 });
}

/** A sparkle: a bright cross of four arms off the stone's lit shoulder. */
function sparkle(k, x, y, arm = 2) {
  const s = RAMPS.diamond;
  k.dot(x, y, s, 1);
  for (let d = 1; d <= arm; d++) {
    const t = d === arm ? 0.75 : 1;
    k.dot(x + d, y, s, t);
    k.dot(x - d, y, s, t);
    k.dot(x, y + d, s, t);
    k.dot(x, y - d, s, t);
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
  const [rx, ry] = SIZE[grade];
  const cx = 14,
    cy = 12;
  if (grade === 'chipped') {
    shard(k, stone, cx, cy, rx, seed);
    k.dot(cx - 2, cy - 2, RAMPS[stone], 1);
    return k.picture();
  }
  if (grade === 'flawed') {
    const shape = facets(k, stone, 'rough', cx, cy, rx * 1.05, ry, { table: 0.55, seed, dull: 0.35 });
    crack(k, stone, shape, cx, cy, rx * 1.3, seed + 1);
    return k.picture();
  }
  facets(k, stone, grade === 'perfect' && cut === 'round' ? 'brilliant' : cut, cx, cy, rx, ry, {
    table: cut === 'step' ? 0.45 : 0.52,
    steps: cut === 'step' ? 2 : 1,
    seed,
  });
  k.dot(cx - Math.round(rx * 0.3), cy - Math.round(ry * 0.35), RAMPS[stone], 1);
  if (grade === 'perfect') sparkle(k, Math.round(cx - rx * 0.6), Math.round(cy - ry * 0.7), 2);
  return k.picture();
}

/**
 * An opaque gem: a broken chip, a tumbled lump, a polished cabochon. `pattern` what runs through it (bands, matrix
 * veins, an inner glow).
 */
export function opaqueGem({ stone, grade, pattern = null, seed }) {
  const k = canvas(28, 24);
  const [rx, ry] = SIZE[grade];
  const cx = 14,
    cy = 12;
  const S = RAMPS[stone];
  if (grade === 'chipped') {
    shard(k, stone, cx, cy, rx, seed, { opaque: true });
    return k.picture();
  }
  const body = grade === 'flawed' ? lump(cx, cy, rx * 1.05, ry * 0.95, seed, 0.25) : E(cx, cy, rx, ry);
  const lit = sphere(cx - 0.5, cy - 0.5, rx, ry, 0.5, grade === 'flawed' ? 0.35 : 0.55);
  const shade =
    pattern === 'bands'
      ? plus(lit, rings(cx + rx * 0.4, cy + ry * 0.6, 1.8, 0, 0.22))
      : pattern === 'glow'
        ? plus(lit, sphere(cx + 0.5, cy + 1, rx * 0.8, ry * 0.8, 0, 0.3))
        : grade === 'flawed'
          ? rough(lit, seed, 0.1, 6)
          : lit;
  k.fill(body, S, shade, { rim: grade === 'flawed' ? 0.1 : 0.06 });
  if (pattern === 'matrix') k.fill(I(body, X(N(seed, 0.6, 7, 28, 24), N(seed, 0.64, 7, 28, 24))), RAMPS.darkRock, 0.55, { rim: 0 });
  if (pattern === 'glow' && grade === 'perfect') k.dot(cx + 1, cy + 1, RAMPS.ink, 0.9);
  if (grade === 'flawed') crack(k, stone, body, cx, cy, rx * 1.2, seed + 1);
  else {
    k.fill(E(cx - rx * 0.38, cy - ry * 0.42, rx * 0.22, ry * 0.16, -0.5), S, 1, { rim: 0 });
    if (grade === 'perfect') sparkle(k, Math.round(cx - rx * 0.7), Math.round(cy - ry * 0.75), 2);
  }
  return k.picture();
}

/** A great stone cut round and broken through, smoked by the fire that cracked it. */
export function crackedGem({ stone, seed }) {
  const k = canvas(28, 24);
  const shape = facets(k, stone, 'brilliant', 14, 12, 9.4, 7.6, { table: 0.5, seed, dull: 0.2 });
  k.fill(I(shape, path([[5, 9], [10, 11], [13, 8], [17, 13], [22, 12], [24, 16]], 0.6)), RAMPS.ink, 0.2, { rim: 0 });
  k.fill(I(shape, path([[13, 8], [12, 4]], 0.45)), RAMPS.ink, 0.2, { rim: 0 });
  return k.picture();
}

