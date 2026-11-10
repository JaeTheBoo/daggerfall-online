// @ts-check
// The new items' goods painted: food and dishes, bottles and jars, bags and crates, tools, papers and books, and the
// stones that hold power. Each painter answers a picture (itemArtKit.js); its spec's words make each item its own.
import { rng } from '../../world/superDungeon/sdPixelKit.js';
import { canvas, E, R, P, C, U, I, X, lump, N, sphere, cyl, lin, rough, rings, bands, plus, path } from './itemArtKit.js';
import { RAMPS } from './itemArtRamps.js';

/** @typedef {[number, number]} Pt */

const flame = (k, x, y, h = 6, w = 2.4) => {
  k.fill(U(E(x, y, w, w * 1.1), P([[x - w, y], [x, y - h], [x + w, y]])), RAMPS.flame, lin(x, y + w, x, y - h, 0.45, 1), { rim: 0 });
  k.fill(E(x, y + 0.4, w * 0.45, w * 0.6), RAMPS.flame, 1, { rim: 0 });
};
const glints = (k, shape, ramp, seed, n, w = 32, h = 32) => {
  const r = rng(seed);
  for (let i = 0, got = 0; i < 300 && got < n; i++) {
    const x = Math.floor(r() * w),
      y = Math.floor(r() * h);
    if (shape(x + 0.5, y + 0.5)) {
      k.dot(x, y, ramp, 1);
      got++;
    }
  }
};

// ── food ─────────────────────────────────────────────────────────────

/** An apple: its round body dimpled at the stem, the stem, and a leaf where it has one. `blush` a second skin over it. */
export function apple({ skin, blush = null, leaf = true, seed }) {
  const k = canvas(28, 28);
  const body = U(E(11.5, 16, 7, 7), E(16.5, 16, 7, 7));
  k.fill(body, RAMPS[skin], sphere(13, 15, 10, 8.6, 0.5, 0.55), { rim: 0.08 });
  if (blush) k.fill(I(body, N(seed, 0.6, 4, 28, 28), (x) => x > 13), RAMPS[blush], sphere(13, 15, 10, 8.6, 0.45, 0.5), { rim: 0 });
  k.fill(E(14, 9.6, 2.4, 1.2), RAMPS[skin], 0.1, { rim: 0 });
  k.fill(path([[14, 10], [14.6, 6], [16, 4.5]], 0.55), RAMPS.wood, 0.4, { rim: 0 });
  if (leaf) k.fill(E(18.4, 5.4, 3.4, 1.5, -0.4), RAMPS.leaf, lin(16, 4, 21, 7, 0.85, 0.35), { rim: 0, seam: true });
  k.dot(10, 12, RAMPS[skin], 1);
  return k.picture();
}
/** Oranges, one or a pair, dimpled skin and a leaf. */
export function orange({ pair = false, seed }) {
  const k = canvas(32, 28);
  const balls = pair ? [[10, 17, 6.4], [20, 15, 6.8]] : [[15, 15, 8]];
  balls.forEach(([x, y, r], i) =>
    k.fill(E(x, y, r, r * 0.95), RAMPS.orange, rough(sphere(x, y, r, r, 0.5, 0.55), seed + i, 0.06, 14), { rim: 0.06, seam: true }),
  );
  const [lx, ly, lr] = balls[balls.length - 1];
  k.fill(E(lx + 2.6, ly - lr + 0.4, 3.2, 1.4, -0.3), RAMPS.leaf, lin(lx, ly - lr, lx + 6, ly - lr + 2, 0.85, 0.35), { rim: 0, seam: true });
  k.dot(Math.round(lx), Math.round(ly - lr + 1), RAMPS.leaf, 0.2);
  return k.picture();
}
/** A loaf: its crust domed and scored across, its floury base. */
export function bread({ seed }) {
  const k = canvas(32, 26);
  const loaf = U(E(16, 14, 12, 7), R(5, 14, 27, 19, 3));
  k.fill(loaf, RAMPS.crust, rough(sphere(15, 12, 13, 8, 0.5, 0.5), seed, 0.06, 8), { rim: 0.08 });
  for (const x of [10, 15, 20]) k.fill(I(loaf, E(x, 12, 1.2, 4, 0.5)), RAMPS.crumb, lin(x - 1, 9, x + 1, 15, 0.9, 0.3), { rim: 0 });
  k.fill(I(loaf, R(5, 18, 27, 19)), RAMPS.crust, 0.15, { rim: 0 });
  return k.picture();
}
/**
 * A fish lying on its side, head to the left: body, tail, fins and eye. `cooked` gives it grill marks; `spots` dots it
 * along its back.
 */
export function fish({ skin, cooked = false, spots = null, belly = null, seed, len = 1 }) {
  const k = canvas(36, 24);
  const s = len;
  const body = E(15, 12, 11 * s, 5);
  const tail = P([[24 * s + 1, 12], [31 * s, 6.5], [29 * s, 12], [31 * s, 17.5]]);
  const fins = U(P([[12, 7.5], [17, 4.5], [20, 8]]), P([[14, 16], [17, 19], [19, 16]]));
  k.fill(U(tail, fins), RAMPS[skin], lin(0, 5, 0, 19, 0.6, 0.3), { rim: 0.06 });
  k.fill(body, RAMPS[skin], sphere(13, 10, 12 * s, 6, 0.5, 0.5), { rim: 0.06, seam: true });
  if (belly) k.fill(I(body, E(14, 15, 9 * s, 3)), RAMPS[belly], 0.85, { rim: 0 });
  if (spots) glints(k, I(body, (x, y) => y < 12), RAMPS[spots], seed, 7, 36, 24);
  if (cooked) for (const x of [10, 15, 20]) k.fill(I(body, C(x - 1.6, 16, x + 1.6, 8, 0.6)), RAMPS.black, 0.4, { rim: 0 });
  k.fill(I(body, C(9, 7.4, 9.5, 16.6, 0.45)), RAMPS[skin], 0.12, { rim: 0 });
  k.dot(6, 11, cooked ? RAMPS.bone : RAMPS.black, cooked ? 0.6 : 0.1);
  k.dot(6, 10, RAMPS.diamond, 1);
  return k.picture();
}
/** A roast haunch on its bone. */
export function haunch({ seed }) {
  const k = canvas(32, 28);
  k.fill(U(C(18, 10, 26, 5, 1.6), E(27, 4.4, 1.7, 1.7), E(26.6, 6.6, 1.7, 1.7)), RAMPS.bone, lin(18, 4, 27, 8, 1, 0.5), { rim: 0.1 });
  const meat = E(12, 16, 9, 7, -0.5);
  k.fill(meat, RAMPS.meatCooked, rough(sphere(11, 14, 9, 7, 0.5, 0.55), seed, 0.08, 8), { rim: 0.08, seam: true });
  k.fill(I(meat, E(16, 18, 4, 3, -0.5)), RAMPS.meatRaw, 0.55, { rim: 0 });
  glints(k, meat, RAMPS.meatCooked, seed + 1, 3, 32, 28);
  return k.picture();
}
/** A traveller's rations: a cloth parcel tied with string, a hard biscuit on it. */
export function rations({ seed }) {
  const k = canvas(32, 26);
  const parcel = P([[4, 14], [20, 8], [28, 13], [12, 20]]);
  const side = P([[4, 14], [12, 20], [12, 24], [4, 18]]);
  const front = P([[12, 20], [28, 13], [28, 17], [12, 24]]);
  k.fill(parcel, RAMPS.linen, rough(0.72, seed, 0.06, 8), { rim: 0.06 });
  k.fill(side, RAMPS.linen, 0.35, { rim: 0.02 });
  k.fill(front, RAMPS.linen, 0.5, { rim: 0.02 });
  k.fill(U(C(8, 11, 24, 18, 0.6), C(14, 21, 22, 10, 0.6)), RAMPS.rope, 0.5, { rim: 0 });
  k.fill(E(19, 7, 5, 3), RAMPS.crust, plus(sphere(18, 6, 5, 3, 0.55, 0.4), rough(0, seed, 0.05, 8)), { rim: 0.06, seam: true });
  for (const [x, y] of [[17, 6], [20, 7], [19, 5]]) k.dot(x, y, RAMPS.crust, 0.15);
  return k.picture();
}
/** A wooden bowl of stew, a spoon stood in it. */
export function stewBowl({ seed }) {
  const k = canvas(32, 28);
  k.fill(C(20, 13, 26, 3, 1), RAMPS.wood, lin(20, 13, 26, 3, 0.4, 0.85), { rim: 0 });
  const bowl = I(E(15, 15, 12, 9), (x, y) => y >= 14.5);
  k.fill(bowl, RAMPS.wood, sphere(13, 13, 13, 10, 0.5, 0.5), { rim: 0.1 });
  k.fill(E(15, 15, 12, 3.8), RAMPS.wood, 0.85, { rim: 0, seam: true });
  const stew = E(15, 15.3, 10.2, 2.8);
  k.fill(stew, RAMPS.stew, rough(0.55, seed, 0.15, 10), { rim: 0 });
  /** @type {Array<[number, number, string]>} */
  const bits = [[11, 15, 'carrot'], [17, 14, 'meatCooked'], [14, 16, 'carrot'], [20, 16, 'meatCooked']];
  for (const [x, y, ramp] of bits) {
    k.dot(x, y, RAMPS[ramp], 0.8);
    k.dot(x + 1, y, RAMPS[ramp], 0.5);
  }
  k.fill(I(stew, C(19, 15, 21.5, 11, 1.1)), RAMPS.wood, 0.5, { rim: 0 });
  return k.picture();
}
/** A pewter plate with a fish on it and greens beside. */
export function supper({ seed }) {
  const k = canvas(34, 26);
  k.fill(E(17, 15, 14, 7), RAMPS.pewter, lin(5, 9, 28, 21, 0.85, 0.35), { rim: 0.06 });
  k.fill(E(17, 14.6, 11, 5.2), RAMPS.pewter, 0.55, { rim: -0.08 });
  const body = E(16, 14, 7.5, 3.2, -0.1);
  k.fill(U(body, P([[22, 13], [27, 10], [26, 14], [27, 17.5]])), RAMPS.fishCooked, sphere(15, 13, 8, 4, 0.5, 0.5), { rim: 0.06, seam: true });
  for (const x of [13, 17]) k.fill(I(body, C(x - 1, 16.5, x + 1, 11.5, 0.5)), RAMPS.black, 0.4, { rim: 0 });
  k.dot(10, 13, RAMPS.black, 0.2);
  k.fill(U(E(8, 17, 2.4, 1.4, 0.4), E(10, 18.5, 2.4, 1.3, -0.3)), RAMPS.leaf, 0.7, { rim: 0, seam: true });
  k.fill(E(25, 17.5, 1.8, 1.3), RAMPS.carrot, 0.7, { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A tart: its crust round, its fruit dark under a lattice. */
export function tart({ seed }) {
  const k = canvas(32, 24);
  k.fill(I(E(16, 13, 13, 7), (x, y) => y >= 12), RAMPS.crust, lin(0, 12, 0, 20, 0.6, 0.3), { rim: 0.06 });
  k.fill(E(16, 12, 13, 5.6), RAMPS.crust, 0.75, { rim: 0, seam: true });
  const fill = E(16, 12, 10.6, 4.2);
  k.fill(fill, RAMPS.berry, rough(0.5, seed, 0.12, 10), { rim: 0 });
  const lattice = U(...[-6, -2, 2, 6].map((d) => C(16 + d - 2.4, 8.4, 16 + d + 2.4, 15.6, 0.6)), ...[-1.6, 1.6].map((d) => C(5, 12 + d, 27, 12 + d, 0.55)));
  k.fill(I(fill, lattice), RAMPS.crust, 0.88, { rim: 0 });
  return k.picture();
}
/** A feast on a platter: a roast bird, fruit and bread round it. */
export function feast({ seed }) {
  const k = canvas(36, 28);
  k.fill(E(18, 18, 16, 7), RAMPS.pewter, lin(4, 12, 32, 25, 0.8, 0.35), { rim: 0.06 });
  k.fill(E(18, 17.5, 13, 5.2), RAMPS.pewter, 0.55, { rim: -0.08 });
  k.fill(E(8, 16, 3.4, 2.6), RAMPS.crust, sphere(7, 15, 3.4, 2.6, 0.55, 0.5), { seam: true });
  k.fill(U(E(27, 15.6, 2.4, 2.4), E(30, 17.6, 2.2, 2.2)), RAMPS.appleRed, sphere(27, 15, 4, 3, 0.55, 0.5), { seam: true });
  k.fill(U(C(23, 11, 26, 7, 1.1), C(14, 11, 11, 7.6, 1.1)), RAMPS.meatCooked, 0.6, { rim: 0.1 });
  k.fill(U(E(26.6, 6.6, 1.3, 1.3), E(10.6, 7, 1.3, 1.3)), RAMPS.bone, 0.9, { rim: 0 });
  const bird = E(18.5, 13, 7.5, 5.2);
  k.fill(bird, RAMPS.meatCooked, rough(sphere(17, 11, 8, 6, 0.5, 0.55), seed, 0.06, 8), { rim: 0.08, seam: true });
  glints(k, bird, RAMPS.meatCooked, seed, 3, 36, 28);
  return k.picture();
}
/** Mushrooms: caps lit from above, pale stems, the gills dark under them. */
export function mushrooms({ seed }) {
  const k = canvas(30, 28);
  const caps = [
    [11, 12, 7, 4.4, 11, 21],
    [20, 16, 5, 3.2, 20, 23],
  ];
  for (const [cx, cy, rx, ry, sx, sy] of caps) {
    k.fill(R(sx - 1.8, cy, sx + 1.8, sy, 1.2), RAMPS.stem, lin(sx - 2, 0, sx + 2, 0, 0.9, 0.35), { rim: 0, seam: true });
    k.fill(I(E(cx, cy + 0.6, rx, ry), (x, y) => y <= cy + 1.2), RAMPS.mushroom, sphere(cx - 1, cy - 1, rx, ry, 0.5, 0.55), { rim: 0.08, seam: true });
    k.fill(R(cx - rx + 0.6, cy + 0.6, cx + rx - 0.6, cy + 1.6), RAMPS.mushroom, 0.08, { rim: 0 });
  }
  glints(k, I(E(11, 12, 7, 4.4), (x, y) => y < 10), RAMPS.stem, seed, 3, 30, 28);
  return k.picture();
}

// ── sacks, jars and bottles ─────────────────────────────────────────

/** A sack, `open` with its grain heaped at the mouth or tied at the neck with ears of wheat in the knot. */
export function sack({ cloth, grain, open = true, seed }) {
  const k = canvas(30, 32);
  const body = U(E(15, 21, 10, 9), R(7, 12, 23, 22, 4));
  k.fill(body, RAMPS[cloth], rough(sphere(13, 18, 12, 12, 0.5, 0.5), seed, 0.08, 12), { rim: 0.08 });
  k.fill(I(body, bands(1, 1, 1.2, 0, 1)), RAMPS[cloth], 0.3, { rim: 0, over: N(seed, 0.4, 10) });
  if (open) {
    k.fill(E(15, 12, 8, 3), RAMPS[cloth], 0.25, { rim: 0, seam: true });
    k.fill(E(15, 11, 6.6, 3.6), RAMPS[grain], rough(sphere(14, 9, 7, 4, 0.55, 0.45), seed + 1, 0.15, 14), { rim: 0 });
  } else {
    k.fill(U(P([[11, 12], [15, 9], [19, 12]]), E(15, 8, 3, 2)), RAMPS[cloth], 0.55, { rim: 0.1, seam: true });
    k.fill(R(11.5, 9.6, 18.5, 11), RAMPS.rope, 0.6, { rim: 0 });
    for (const [x, y] of [[12, 3], [15, 2], [18, 3]]) {
      k.fill(C(15, 9, x, y + 2, 0.5), RAMPS[grain], 0.35, { rim: 0 });
      k.fill(E(x, y, 1, 2), RAMPS[grain], 0.8, { rim: 0 });
    }
  }
  return k.picture();
}
/** A small box of ground spice, heaped, a stick of bark across it. */
export function spiceBox({ seed }) {
  const k = canvas(30, 24);
  k.fill(P([[4, 12], [22, 8], [27, 12], [9, 17]]), RAMPS.wood, 0.3, { rim: 0 });
  k.fill(P([[4, 12], [9, 17], [9, 21], [4, 16]]), RAMPS.wood, 0.4, { rim: 0.04 });
  k.fill(P([[9, 17], [27, 12], [27, 16], [9, 21]]), RAMPS.wood, 0.6, { rim: 0.04 });
  k.fill(I(lump(15, 11, 9, 4, seed, 0.15), (x, y) => y < 14), RAMPS.spice, rough(sphere(14, 9, 9, 4, 0.55, 0.45), seed, 0.12, 14), { rim: 0.04 });
  k.fill(C(6, 9, 20, 4, 1.1), RAMPS.barkCherry, cyl(6, 9, 20, 4, 1.1, 0.5, 0.5), { rim: 0, seam: true });
  return k.picture();
}
/**
 * A bottle or a flask. `shape` round (a flask's belly), slim (a vial), bottle (a wine bottle's shoulder and neck);
 * `liquid` what it holds and how full.
 */
export function bottle({ glass, liquid = null, shape, full = 0.6, seal = 'cork', wisp = false, label = null, seed }) {
  const k = canvas(26, 34);
  const cx = 13;
  const parts = {
    round: { body: E(cx, 22, 8, 8), neck: R(cx - 2, 8, cx + 2, 15), lip: R(cx - 2.8, 7, cx + 2.8, 8.6, 0.6), top: 8, bot: 30 },
    slim: { body: R(cx - 3.4, 10, cx + 3.4, 30, 3), neck: R(cx - 1.6, 6, cx + 1.6, 11), lip: R(cx - 2.4, 5, cx + 2.4, 6.6, 0.6), top: 10, bot: 30 },
    bottle: { body: U(R(cx - 5, 16, cx + 5, 31, 1.5), E(cx, 16, 5, 3.2)), neck: R(cx - 1.8, 5, cx + 1.8, 14), lip: R(cx - 2.4, 4, cx + 2.4, 6, 0.6), top: 13, bot: 31 },
  }[shape];
  const G = RAMPS[glass];
  k.fill(U(parts.body, parts.neck), G, lin(cx - 8, 0, cx + 8, 0, 0.85, 0.3), { rim: 0.06 });
  if (liquid) {
    const level = parts.bot - (parts.bot - parts.top) * full;
    k.fill(I(parts.body, (x, y) => y >= level), RAMPS[liquid], plus(lin(cx - 8, 0, cx + 8, 0, 0.75, 0.25), lin(0, level, 0, parts.bot, 0.15, -0.1)), { rim: 0.04 });
  }
  if (label) k.fill(I(parts.body, R(cx - 5, 20, cx + 5, 26)), RAMPS[label], lin(cx - 5, 0, cx + 5, 0, 0.9, 0.4), { rim: 0, seam: true });
  if (wisp) {
    k.fill(I(parts.body, path([[cx - 3, 26], [cx + 1, 22], [cx - 1, 18], [cx + 2, 14]], 1)), RAMPS.essence, 0.95, { rim: 0 });
    glints(k, parts.body, RAMPS.essence, seed, 3, 26, 34);
  }
  k.fill(I(parts.body, C(cx - 4, 14, cx - 4.6, 26, 0.5)), G, 1, { rim: 0 });
  const lipTop = shape === 'round' ? 7 : shape === 'slim' ? 5 : 4;
  if (seal === 'cork') k.fill(R(cx - 1.6, lipTop - 3, cx + 1.6, lipTop + 0.4, 0.6), RAMPS.cork, lin(cx - 2, 0, cx + 2, 0, 0.9, 0.3), { rim: 0 });
  else if (seal === 'wax') k.fill(R(cx - 2.6, lipTop - 2, cx + 2.6, lipTop + 3, 1), RAMPS.waxRed, lin(cx - 2, 0, cx + 2, 0, 0.9, 0.3), { rim: 0, seam: true });
  k.fill(parts.lip, G, 0.7, { rim: 0.1, seam: true });
  return k.picture();
}
/** A squat tin of smelling salts, its lid off and leaned on it, its crystals white. */
export function saltsTin({ seed }) {
  const k = canvas(30, 26);
  k.fill(U(R(5, 13, 19, 21), E(12, 21, 7, 2.4)), RAMPS.pewter, lin(5, 0, 19, 0, 0.85, 0.3), { rim: 0.06 });
  k.fill(E(12, 13, 7, 2.4), RAMPS.pewter, 0.4, { rim: 0, seam: true });
  k.fill(I(lump(12, 12.4, 6, 2.6, seed, 0.2), (x, y) => y < 14.5), RAMPS.silkWhite, rough(0.75, seed, 0.2, 14), { rim: 0 });
  k.fill(E(23, 15, 3, 7.2, 0.25), RAMPS.pewter, lin(20, 8, 26, 22, 0.9, 0.35), { rim: 0.1, seam: true });
  k.fill(E(23, 15, 1.4, 4.6, 0.25), RAMPS.pewter, 0.5, { rim: 0 });
  return k.picture();
}
/** A clay jar banked with embers, their glow at its mouth. */
export function emberJar({ seed }) {
  const k = canvas(26, 30);
  const jar = U(E(13, 19, 8, 8.4), R(8, 7, 18, 14, 1));
  k.fill(jar, RAMPS.clay, sphere(11, 16, 10, 10, 0.45, 0.55), { rim: 0.08 });
  k.fill(I(jar, C(5, 18, 21, 18, 0.6)), RAMPS.clay, 0.15, { rim: 0 });
  k.fill(E(13, 7.4, 5.4, 1.8), RAMPS.clay, 0.2, { rim: 0, seam: true });
  k.fill(E(13, 7.2, 4.2, 1.3), RAMPS.ember, rough(0.75, seed, 0.25, 10), { rim: 0 });
  k.fill(U(E(11, 4.6, 1.2, 2), E(15, 4, 1, 1.7)), RAMPS.flame, lin(0, 6, 0, 2, 0.5, 1), { rim: 0 });
  return k.picture();
}
/** A brass oil can, its long spout and its handle. */
export function oilCan({ seed }) {
  const k = canvas(32, 28);
  k.fill(path([[7, 14], [3, 17], [5, 22], [8, 22]], 1), RAMPS.brass, 0.5, { rim: 0 });
  k.fill(C(19, 12, 29, 3, 0.9), RAMPS.brass, lin(19, 12, 29, 3, 0.6, 0.9), { rim: 0 });
  const can = U(E(13, 22, 9, 3.4), R(4, 13, 22, 22));
  k.fill(can, RAMPS.brass, rough(lin(4, 0, 22, 0, 0.9, 0.3), seed, 0.04, 6), { rim: 0.06 });
  k.fill(E(13, 13, 9, 3.4), RAMPS.brass, 0.75, { rim: 0, seam: true });
  k.fill(E(13, 12, 3, 1.2), RAMPS.brass, 0.35, { rim: 0.1, seam: true });
  k.fill(I(can, C(4, 17, 22, 17, 0.5)), RAMPS.brass, 0.2, { rim: 0 });
  return k.picture();
}

// ── bags, boxes, bundles ────────────────────────────────────────────

/** A leather satchel: its flap down over the front, a buckle, the strap looped over the top. */
export function satchel({ ramp, seed }) {
  const k = canvas(32, 30);
  k.fill(X(E(16, 11, 10, 8), E(16, 11, 8.4, 6.6)), RAMPS[ramp], 0.4, { rim: 0.1 });
  const bag = R(5, 11, 27, 27, 3);
  k.fill(bag, RAMPS[ramp], rough(lin(5, 11, 27, 27, 0.7, 0.3), seed, 0.06, 8), { rim: 0.1, seam: true });
  const flap = U(R(5, 11, 27, 19, 2), E(16, 19, 8, 3.4));
  k.fill(flap, RAMPS[ramp], rough(lin(5, 11, 27, 22, 0.85, 0.45), seed + 1, 0.05, 8), { rim: 0.08, seam: true });
  k.fill(R(14, 19, 18, 23, 0.5), RAMPS.brass, lin(14, 19, 18, 23, 1, 0.4), { rim: 0, seam: true });
  k.dot(16, 21, RAMPS.brass, 0.1);
  return k.picture();
}
/** A purse drawn shut at its neck, a coin before it. */
export function purse({ ramp, seed }) {
  const k = canvas(28, 28);
  k.fill(U(E(13, 19, 8, 7), P([[9, 13], [13, 9], [17, 13]])), RAMPS[ramp], rough(sphere(11, 16, 10, 10, 0.5, 0.5), seed, 0.06, 8), { rim: 0.08 });
  k.fill(U(E(10.5, 7.4, 2.2, 2.6, -0.4), E(15.5, 7.4, 2.2, 2.6, 0.4)), RAMPS[ramp], 0.6, { rim: 0.1, seam: true });
  k.fill(R(9, 11.4, 17, 12.8), RAMPS.rope, 0.6, { rim: 0 });
  k.fill(path([[17, 12], [21, 14], [22, 17]], 0.5), RAMPS.rope, 0.5, { rim: 0 });
  k.fill(E(21, 23, 3.6, 2.6), RAMPS.gold, sphere(20, 22, 3.6, 2.6, 0.55, 0.5), { rim: 0.06, seam: true });
  k.fill(E(21, 23, 1.6, 1), RAMPS.gold, 0.3, { rim: 0 });
  return k.picture();
}
/** A woven basket with its bowed handle. */
export function basket({ seed }) {
  const k = canvas(30, 30);
  k.fill(X(E(15, 15, 10, 11), E(15, 15, 8.6, 9.6)), RAMPS.wicker, 0.5, { rim: 0.1, over: (x, y) => y < 16 });
  const body = U(I(E(15, 17, 11, 10), (x, y) => y >= 17), R(4, 15, 26, 18));
  const weave = (x, y) => ((Math.floor(x / 2.4) + Math.floor(y / 2)) % 2 ? 0.12 : -0.12);
  k.fill(body, RAMPS.wicker, plus(lin(4, 0, 26, 0, 0.7, 0.35), weave), { rim: 0.08, seam: true });
  k.fill(E(15, 16, 11, 2.6), RAMPS.wicker, 0.2, { rim: 0 });
  k.fill(R(4, 15.6, 26, 17.2), RAMPS.wicker, 0.85, { rim: 0 });
  void seed;
  return k.picture();
}
/** A crate of stores: its slats, a coil of rope and a pot of pitch on its lid. */
export function crate({ seed }) {
  const k = canvas(34, 32);
  const top = P([[4, 15], [20, 11], [29, 15], [13, 19]]);
  k.fill(top, RAMPS.wood, plus(0.8, bands(1, 0.25, 4, 0, 0.1)), { rim: 0.04 });
  k.fill(P([[4, 15], [13, 19], [13, 30], [4, 26]]), RAMPS.wood, plus(0.42, bands(0, 1, 3.6, 0, 0.12)), { rim: 0.04 });
  k.fill(P([[13, 19], [29, 15], [29, 26], [13, 30]]), RAMPS.wood, plus(0.6, bands(0.25, 1, 3.6, 0, 0.12)), { rim: 0.04 });
  k.fill(U(C(14, 21, 28, 17.5, 0.5), C(14, 27, 28, 23.5, 0.5)), RAMPS.iron, 0.4, { rim: 0 });
  k.fill(X(E(12, 13, 5, 2.6), E(12, 13, 2, 1)), RAMPS.rope, plus(0.6, bands(1, 1, 1.2, 0, 0.12)), { rim: 0.1, seam: true });
  k.fill(U(R(18, 7, 24, 13), E(21, 13, 3, 1)), RAMPS.charcoal, lin(18, 0, 24, 0, 0.7, 0.2), { rim: 0.06, seam: true });
  k.fill(E(21, 7, 3, 1), RAMPS.oil, 0.6, { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A pack for the road: a rolled blanket strapped over a bag, a pot hung on it. */
export function campPack({ seed }) {
  const k = canvas(32, 32);
  k.fill(R(6, 10, 24, 28, 3), RAMPS.leather, rough(lin(6, 10, 24, 28, 0.7, 0.3), seed, 0.06, 8), { rim: 0.1 });
  k.fill(R(8, 16, 22, 21, 1), RAMPS.leather, 0.75, { rim: 0.08, seam: true });
  k.fill(C(5, 8, 25, 8, 3.4), RAMPS.wool, cyl(5, 8, 25, 8, 3.4, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(E(25, 8, 1.6, 3.4), RAMPS.wool, rings(25, 8, 1, 0.4, 0.2), { rim: 0, seam: true });
  k.fill(U(R(10, 4.4, 11.4, 11.6), R(19, 4.4, 20.4, 11.6)), RAMPS.darkLeather, 0.5, { rim: 0 });
  k.fill(U(I(E(25, 24, 5, 4), (x, y) => y >= 22), R(20, 21, 30, 22.6)), RAMPS.iron, lin(20, 21, 30, 28, 0.85, 0.3), { rim: 0.06, seam: true });
  return k.picture();
}
/** A bedroll: a blanket rolled tight, two straps round it. */
export function bedroll({ seed }) {
  const k = canvas(32, 24);
  const roll = C(6, 15, 25, 9, 5.4);
  k.fill(roll, RAMPS.wool, plus(rough(cyl(6, 15, 25, 9, 5.4, 0.5, 0.5), seed, 0.06, 10), bands(1, 0.3, 4, 0, 0.06)), { rim: 0.06 });
  k.fill(I(roll, C(4, 16.4, 27, 9.6, 1.1)), RAMPS.silkRed, cyl(6, 15, 25, 9, 5.4, 0.5, 0.45), { rim: 0 });
  k.fill(E(25, 9, 3, 5.4, -0.3), RAMPS.wool, rings(25, 9, 1.4, 0.45, 0.25), { rim: 0, seam: true });
  for (const t of [0.25, 0.7]) {
    const x = 6 + 19 * t,
      y = 15 - 6 * t;
    k.fill(I(roll, C(x - 1.8, y - 5.6, x + 1.8, y + 5.6, 0.8)), RAMPS.darkLeather, 0.5, { rim: 0 });
  }
  return k.picture();
}
/** Split firewood stacked three and two, each piece's split face pale against its bark, a cord round them. */
export function firewood({ seed }) {
  const k = canvas(32, 28);
  /** @type {Array<[number, number, number, string]>} */
  const pieces = [
    [4, 22, 22, 'oak'],
    [8, 25, 24, 'pine'],
    [6, 18, 22, 'pine'],
    [10, 21, 24, 'oak'],
    [8, 14, 21, 'oak'],
  ];
  pieces.forEach(([x, y, len, wood], i) => {
    const x1 = x + len * 0.85,
      y1 = y - len * 0.3;
    k.fill(C(x, y, x1, y1, 2.4), RAMPS.barkOak, rough(cyl(x, y, x1, y1, 2.4, 0.5, 0.5), seed + i, 0.1, 8), { rim: 0.06, seam: true });
    k.fill(I(C(x, y, x1, y1, 2.4), C(x - 0.6, y - 1.4, x1 - 0.6, y1 - 1.4, 1)), RAMPS[wood], 0.75, { rim: 0 });
    k.fill(E(x1, y1, 1.6, 2.4, -0.33), RAMPS[wood], rings(x1, y1 + 1.6, 1, 0.55, 0.2), { rim: 0, seam: true });
  });
  k.fill(C(14, 25, 20, 9, 0.7), RAMPS.rope, 0.55, { rim: 0 });
  return k.picture();
}
/** Raw wool, sheared and bundled in a fleece, tied once. */
export function fleece({ seed }) {
  const k = canvas(30, 26);
  const bundle = U(lump(15, 15, 11, 7, seed, 0.18), lump(10, 11, 6, 4, seed + 1, 0.2), lump(19, 10, 6, 4, seed + 2, 0.2));
  k.fill(bundle, RAMPS.wool, rough(sphere(13, 12, 12, 9, 0.55, 0.45), seed, 0.18, 16), { rim: 0.08 });
  k.fill(I(bundle, N(seed + 3, 0.62, 14, 30, 26)), RAMPS.wool, 0.95, { rim: 0 });
  k.fill(I(bundle, C(15, 6, 14, 22, 0.7)), RAMPS.rope, 0.5, { rim: 0 });
  return k.picture();
}
/** Silk folded in a stack, its sheen across each fold. */
export function foldedSilk({ ramps: [a, b], seed }) {
  const k = canvas(30, 26);
  const fold = (y, ramp) => {
    k.fill(P([[4, y], [20, y - 4], [27, y], [11, y + 4]]), RAMPS[ramp], plus(0.72, bands(-1, 1.2, 3, 0, 0.18)), { rim: 0.06, seam: true });
    k.fill(P([[4, y], [11, y + 4], [11, y + 7], [4, y + 3]]), RAMPS[ramp], 0.38, { rim: 0, seam: true });
    k.fill(P([[11, y + 4], [27, y], [27, y + 3], [11, y + 7]]), RAMPS[ramp], 0.55, { rim: 0, seam: true });
  };
  fold(16, a);
  fold(10, b);
  void seed;
  return k.picture();
}
/** A tusk of ivory, curved, its root dark. */
export function tusk({ seed }) {
  const k = canvas(32, 28);
  const pts = [];
  for (let i = 0; i <= 10; i++) {
    const t = i / 10;
    pts.push([4 + t * 24, 22 - Math.sin(t * Math.PI * 0.9) * 13 + t * 4]);
  }
  const shape = U(...pts.slice(1).map((p, i) => C(pts[i][0], pts[i][1], p[0], p[1], 3.6 * (1 - (i / 10) * 0.85))));
  k.fill(shape, RAMPS.ivory, plus(lin(0, 4, 0, 26, 0.85, 0.35), bands(1, 0, 3, 0, 0.05)), { rim: 0.1 });
  k.fill(I(shape, (x) => x < 7), RAMPS.ivory, 0.15, { rim: 0 });
  void seed;
  return k.picture();
}
/** A lump of amber with a light held inside it. */
export function lightAmber({ seed }) {
  const k = canvas(28, 26);
  const body = lump(14, 14, 9, 7, seed, 0.25);
  k.fill(body, RAMPS.amber, plus(sphere(13, 12, 9, 7, 0.4, 0.4), sphere(15, 15, 5, 4, 0, 0.5)), { rim: 0.08 });
  k.fill(E(15, 15, 2, 1.6), RAMPS.varla, 0.9, { rim: 0 });
  k.dot(15, 15, RAMPS.varla, 1);
  k.dot(10, 10, RAMPS.amber, 1);
  return k.picture();
}
/** A shard of dark glass with stars in it. */
export function starShard({ seed }) {
  const k = canvas(28, 30);
  const shard = P([[8, 26], [6, 14], [12, 4], [19, 9], [22, 20], [15, 27]]);
  k.fill(shard, RAMPS.void, lin(6, 4, 22, 27, 0.75, 0.15), { rim: 0.12 });
  k.fill(I(shard, P([[12, 4], [19, 9], [14, 16], [8, 12]])), RAMPS.void, 0.85, { rim: 0 });
  glints(k, shard, RAMPS.star, seed, 6, 28, 30);
  return k.picture();
}

// ── tools ───────────────────────────────────────────────────────────

/** A skinning knife: its blade curved back to the point, its wooden grip, a brass bolster. */
export function knife({ seed }) {
  const k = canvas(32, 28);
  k.fill(C(4, 24, 12, 16, 2.2), RAMPS.wood, cyl(4, 24, 12, 16, 2.2, 0.5, 0.5), { rim: 0.06 });
  k.fill(C(11.5, 16.5, 13.5, 14.5, 2.6), RAMPS.brass, 0.7, { rim: 0.06, seam: true });
  const blade = P([[13, 13], [22, 5], [28, 3], [26, 8], [17, 17]]);
  k.fill(blade, RAMPS.steel, lin(13, 5, 26, 17, 0.95, 0.35), { rim: 0.06, seam: true });
  k.fill(I(blade, C(15, 15, 27, 4, 0.6)), RAMPS.steel, 1, { rim: 0 });
  void seed;
  return k.picture();
}
/** A fishing rod: its pole, its reel at the grip, the line run to a hook. */
export function rod({ seed }) {
  const k = canvas(32, 32);
  k.fill(C(4, 28, 27, 4, 0.9), RAMPS.wood, lin(4, 28, 27, 4, 0.4, 0.85), { rim: 0 });
  k.fill(C(4, 28, 10, 22, 1.6), RAMPS.darkLeather, 0.6, { rim: 0.06 });
  k.fill(E(12, 23, 2.6, 2.6), RAMPS.brass, sphere(11, 22, 2.6, 2.6, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(path([[27, 4], [28, 12], [27, 19], [25.5, 22]], 0.35), RAMPS.silkWhite, 0.8, { rim: 0 });
  k.fill(path([[25.5, 22], [24, 25], [25.5, 26.5], [27, 25]], 0.45), RAMPS.steel, 0.9, { rim: 0 });
  void seed;
  return k.picture();
}
/** An iron skillet and its long handle. */
export function skillet({ seed }) {
  const k = canvas(34, 24);
  k.fill(C(19, 12, 31, 5, 1.4), RAMPS.iron, lin(19, 12, 31, 5, 0.45, 0.75), { rim: 0.08 });
  k.fill(E(11, 14, 9, 6), RAMPS.iron, lin(2, 8, 20, 20, 0.7, 0.25), { rim: 0.08, seam: true });
  k.fill(E(11, 13.4, 7.2, 4.4), RAMPS.iron, rough(0.28, seed, 0.06, 8), { rim: -0.1 });
  return k.picture();
}
/** A campfire: logs crossed on a ring of stones, flames up out of them. */
export function campfire({ seed }) {
  const k = canvas(32, 30);
  for (const [x, y] of [[5, 24], [10, 26], [16, 27], [22, 26], [27, 24], [8, 21], [24, 21]])
    k.fill(lump(x, y, 2.6, 2, seed + x, 0.2), RAMPS.rock, sphere(x - 0.5, y - 0.5, 2.6, 2.2, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(C(7, 24, 25, 17, 1.8), RAMPS.barkOak, cyl(7, 24, 25, 17, 1.8, 0.5, 0.45), { rim: 0.04, seam: true });
  k.fill(C(25, 24, 7, 17, 1.8), RAMPS.barkPine, cyl(25, 24, 7, 17, 1.8, 0.5, 0.45), { rim: 0.04, seam: true });
  flame(k, 16, 17, 12, 4.4);
  flame(k, 12, 18, 7, 2.4);
  flame(k, 20, 18, 8, 2.4);
  return k.picture();
}
/** A smith's repair kit: a wooden box, a hammer across its lid, files beside. */
export function repairKit({ seed }) {
  const k = canvas(32, 28);
  k.fill(P([[4, 14], [20, 10], [28, 14], [12, 18]]), RAMPS.oak, 0.78, { rim: 0.04 });
  k.fill(P([[4, 14], [12, 18], [12, 25], [4, 21]]), RAMPS.oak, 0.4, { rim: 0.04 });
  k.fill(P([[12, 18], [28, 14], [28, 21], [12, 25]]), RAMPS.oak, 0.58, { rim: 0.04 });
  k.fill(R(18, 18.4, 22, 20.4, 0.4), RAMPS.brass, 0.8, { rim: 0, seam: true });
  k.fill(C(8, 15, 21, 6, 0.9), RAMPS.wood, 0.6, { rim: 0 });
  k.fill(P([[18.4, 3.4], [24, 5.6], [22.6, 9], [17, 6.8]]), RAMPS.steel, lin(18, 3, 23, 9, 0.95, 0.35), { rim: 0.06, seam: true });
  k.fill(C(9, 11, 18, 13, 0.6), RAMPS.iron, 0.7, { rim: 0 });
  void seed;
  return k.picture();
}
/** A wagon-mender's kit: a spoked wheel, a mallet leaned on it. */
export function wheelKit({ seed }) {
  const k = canvas(32, 32);
  const [cx, cy] = [13, 15];
  k.fill(X(E(cx, cy, 11, 11), E(cx, cy, 8.6, 8.6)), RAMPS.wood, plus(sphere(cx, cy, 11, 11, 0.5, 0.45), bands(1, 1, 3, 0, 0.06)), { rim: 0.1 });
  k.fill(X(E(cx, cy, 11, 11), E(cx, cy, 10, 10)), RAMPS.iron, 0.55, { rim: 0 });
  for (let i = 0; i < 6; i++) {
    const a = (i / 6) * Math.PI * 2 + 0.3;
    k.fill(C(cx, cy, cx + Math.cos(a) * 9, cy + Math.sin(a) * 9, 0.9), RAMPS.wood, 0.6, { rim: 0.08 });
  }
  k.fill(E(cx, cy, 2.6, 2.6), RAMPS.iron, sphere(cx - 0.5, cy - 0.5, 2.6, 2.6, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(C(18, 29, 26, 17, 0.9), RAMPS.oak, 0.65, { rim: 0, seam: true });
  k.fill(P([[22, 13], [28, 10], [31, 16], [25, 19]]), RAMPS.oak, lin(22, 10, 31, 19, 0.85, 0.35), { rim: 0.08, seam: true });
  void seed;
  return k.picture();
}
/** Hand wraps: two rolls of linen strip, each wound tight, and a loose end run out across the ground. */
export function wraps({ seed }) {
  const k = canvas(32, 26);
  k.fill(path([[14, 18], [20, 21], [27, 20], [30, 23]], 1.6), RAMPS.linen, plus(0.62, bands(1, 0, 3, 0, 0.08)), { rim: 0.1 });
  for (const [x, y] of [[9, 16], [17, 11]]) {
    k.fill(C(x - 3, y + 2, x + 3, y - 2, 4.4), RAMPS.linen, cyl(x - 3, y + 2, x + 3, y - 2, 4.4, 0.5, 0.5), { rim: 0.06, seam: true });
    k.fill(I(C(x - 3, y + 2, x + 3, y - 2, 4.4), C(x - 1, y + 0.6, x + 1, y - 0.6, 4.4)), RAMPS.linen, cyl(x - 3, y + 2, x + 3, y - 2, 4.4, 0.4, 0.4), { rim: 0 });
    k.fill(E(x + 3, y - 2, 2.4, 4.4, -0.6), RAMPS.linen, rings(x + 3, y - 2, 1, 0.55, 0.3), { rim: 0, seam: true });
  }
  void seed;
  return k.picture();
}
/** A thick candle on a dish, lit. */
export function candle({ seed }) {
  const k = canvas(24, 32);
  k.fill(E(12, 27, 9, 3), RAMPS.brass, lin(3, 24, 21, 30, 0.85, 0.35), { rim: 0.06 });
  k.fill(U(R(8, 13, 16, 27), E(12, 27, 4, 1.4)), RAMPS.candle, lin(8, 0, 16, 0, 0.9, 0.35), { rim: 0.06, seam: true });
  k.fill(E(12, 13, 4, 1.4), RAMPS.candle, 0.95, { rim: 0, seam: true });
  k.fill(C(9, 14, 9, 18, 0.6), RAMPS.candle, 1, { rim: 0 });
  k.fill(C(12, 12, 12, 10, 0.4), RAMPS.ink, 0.5, { rim: 0 });
  flame(k, 12, 8, 5, 1.6);
  void seed;
  return k.picture();
}

// ── papers and books ────────────────────────────────────────────────

/** A book: its cover, the page edges along the fore-edge, a sigil set in the cover. */
export function book({ cover, sigil = null, clasp = false, cards = false, seed }) {
  const k = canvas(30, 30);
  k.fill(P([[6, 9], [22, 5], [26, 20], [10, 25]]), RAMPS.parchment, plus(0.75, bands(0, 1, 1, 0, 0.1)), { rim: 0 });
  const front = P([[4, 8], [20, 4], [24, 19], [8, 24]]);
  k.fill(front, RAMPS[cover], rough(lin(4, 4, 24, 24, 0.75, 0.3), seed, 0.05, 6), { rim: 0.12 });
  k.fill(I(front, C(5.4, 8.4, 9.4, 23.4, 1)), RAMPS[cover], 0.12, { rim: 0 });
  if (sigil === 'swirl') {
    for (let i = 0; i < 18; i++) {
      const a = i * 0.7,
        r = 0.4 + i * 0.22;
      k.dot(Math.round(14.5 + Math.cos(a) * r), Math.round(14 + Math.sin(a) * r * 0.9), RAMPS.portal, 0.85 + (i % 2) * 0.15);
    }
  } else if (sigil) k.fill(I(front, E(14.5, 14, 3.4, 3.4)), RAMPS[sigil], sphere(14, 13.4, 3.4, 3.4, 0.55, 0.5), { rim: 0, seam: true });
  if (clasp) k.fill(R(21, 11, 26, 13.6, 0.6), RAMPS.brass, 0.8, { rim: 0, seam: true });
  if (cards)
    for (const [x, y] of [[23, 6], [25, 9]]) k.fill(P([[x, y], [x + 4, y - 1], [x + 5, y + 3], [x + 1, y + 4]]), RAMPS.parchment, 0.95, { rim: 0, seam: true });
  return k.picture();
}
/** A chart: parchment curled at both ends, a dotted way across it and an X at its end. */
export function chart({ seed }) {
  const k = canvas(34, 28);
  const sheet = P([[6, 8], [28, 5], [29, 21], [7, 24]]);
  k.fill(sheet, RAMPS.parchment, rough(0.72, seed, 0.08, 6), { rim: 0.04 });
  k.fill(C(6, 8, 7, 24, 2), RAMPS.parchment, cyl(6, 8, 7, 24, 2, 0.5, 0.5), { rim: 0.04, seam: true });
  k.fill(C(28, 5, 29, 21, 2), RAMPS.parchment, cyl(28, 5, 29, 21, 2, 0.5, 0.5), { rim: 0.04, seam: true });
  k.fill(I(sheet, lump(14, 15, 5, 4, seed, 0.3)), RAMPS.green, 0.45, { rim: 0 });
  for (const [x, y] of [[11, 18], [13, 17], [15, 15], [17, 13], [19, 12], [21, 12]]) k.dot(x, y, RAMPS.ink, 0.2);
  k.fill(U(C(22, 9, 25, 12, 0.55), C(22, 12, 25, 9, 0.55)), RAMPS.waxRed, 0.75, { rim: 0 });
  return k.picture();
}
/** A sheet of music: the five lines of its staff and the notes on them. */
export function musicSheet({ seed }) {
  const k = canvas(30, 32);
  const sheet = P([[5, 5], [24, 3], [26, 27], [7, 29]]);
  k.fill(sheet, RAMPS.parchment, rough(lin(5, 3, 26, 29, 0.85, 0.6), seed, 0.05, 6), { rim: 0.06 });
  for (const y0 of [8, 18])
    for (let l = 0; l < 5; l++) k.fill(I(sheet, C(7, y0 + l * 1.6, 24, y0 + l * 1.6 - 1.4, 0.3)), RAMPS.ink, 0.6, { rim: 0 });
  const r = rng(seed);
  for (const y0 of [8, 18])
    for (let n = 0; n < 4; n++) {
      const x = 9 + n * 4 + Math.floor(r() * 2),
        y = Math.round(y0 + 1 + r() * 4 - n * 0.35);
      k.dot(x, y, RAMPS.ink, 0);
      k.dot(x + 1, y, RAMPS.ink, 0);
      k.fill(C(x + 1.5, y, x + 1.5, y - 3.4, 0.3), RAMPS.ink, 0, { rim: 0 });
    }
  return k.picture();
}
/** A playing card turned on its corner, its back's pattern. */
export function card({ seed }) {
  const k = canvas(26, 30);
  const c = P([[6, 6], [18, 3], [22, 24], [10, 27]]);
  k.fill(c, RAMPS.parchment, 0.95, { rim: 0.04 });
  const back = P([[7.6, 7], [17, 4.6], [20.6, 23], [11, 25.4]]);
  k.fill(back, RAMPS.cardBack, plus(0.45, (x, y) => ((Math.floor((x + y) / 2.4) + Math.floor((x - y + 40) / 2.4)) % 2 ? 0.12 : -0.12)), { rim: 0 });
  k.fill(I(back, E(14, 15, 3, 4, 0.25)), RAMPS.gold, sphere(13.6, 14.4, 3, 4, 0.55, 0.45), { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A pack of cards in its paper wrap, sealed, the top cards fanned out of it. */
export function cardPack({ seed }) {
  const k = canvas(30, 30);
  for (const [i, a] of [[0, -0.5], [1, -0.2], [2, 0.12]].map(([i, a]) => [i, a])) {
    const cx = 13 + i * 2,
      cy = 9;
    k.fill(E(cx, cy, 3, 5, a), RAMPS.cardBack, 0.55 + i * 0.1, { rim: 0.1, seam: true });
  }
  const wrap = R(5, 11, 25, 27, 1);
  k.fill(wrap, RAMPS.parchment, plus(lin(5, 11, 25, 27, 0.85, 0.45), bands(1, 0.1, 5, 0, 0.05)), { rim: 0.08, seam: true });
  k.fill(I(wrap, R(5, 17, 25, 20)), RAMPS.cardBack, 0.6, { rim: 0 });
  k.fill(E(15, 18.5, 3, 3), RAMPS.waxRed, sphere(14.5, 18, 3, 3, 0.55, 0.5), { rim: 0.06, seam: true });
  void seed;
  return k.picture();
}
/** A rolled deed: the scroll tied with a ribbon, its seal hung from it. */
export function deed({ seed }) {
  const k = canvas(32, 28);
  const roll = C(5, 18, 26, 8, 3.6);
  k.fill(roll, RAMPS.parchment, plus(cyl(5, 18, 26, 8, 3.6, 0.5, 0.5), rough(0, seed, 0.04, 6)), { rim: 0.06 });
  k.fill(E(26, 8, 2, 3.6, -0.44), RAMPS.parchment, rings(26, 8, 0.9, 0.5, 0.25), { rim: 0, seam: true });
  k.fill(I(roll, C(14, 9, 17, 17, 0.9)), RAMPS.silkRed, 0.6, { rim: 0 });
  k.fill(path([[16, 16], [15, 21], [17, 24]], 0.7), RAMPS.silkRed, 0.45, { rim: 0 });
  k.fill(E(18.4, 22.6, 2.8, 2.8), RAMPS.waxRed, sphere(18, 22, 2.8, 2.8, 0.55, 0.5), { rim: 0.06, seam: true });
  return k.picture();
}
/** A boat's parts: curved hull ribs stacked, an oar laid across them. */
export function boatParts({ seed }) {
  const k = canvas(34, 30);
  for (const [i, oy] of [[0, 25], [1, 20], [2, 15]]) {
    const rib = I(X(E(16, oy + 6, 14, 10), E(16, oy + 8, 13, 9.4)), (x, y) => y <= oy + 5);
    k.fill(rib, RAMPS.oak, plus(lin(2, 0, 30, 0, 0.75 - i * 0.05, 0.35), bands(1, 0, 2.6, 0, 0.06)), { rim: 0.1, seam: true });
  }
  k.fill(C(7, 27, 27, 6, 0.9), RAMPS.pine, 0.8, { rim: 0, seam: true });
  k.fill(E(28, 4.6, 2.4, 4, 0.76), RAMPS.pine, lin(25, 1, 30, 8, 0.95, 0.45), { rim: 0.06, seam: true });
  k.fill(I(C(7, 27, 27, 6, 3), C(10, 21, 22, 21, 0.7)), RAMPS.rope, 0.55, { rim: 0 });
  void seed;
  return k.picture();
}

// ── stones of power, keepsakes ──────────────────────────────────────

/** A coal of the Deadlands: black stone split by glowing cracks. */
export function deadlandsEmber({ seed }) {
  const k = canvas(30, 26);
  const body = lump(15, 14, 10, 8, seed, 0.25);
  k.fill(body, RAMPS.charcoal, rough(sphere(14, 12, 10, 8, 0.45, 0.5), seed, 0.08, 6), { rim: 0.14 });
  const cracks = I(body, X(N(seed, 0.43, 5, 30, 26), N(seed, 0.55, 5, 30, 26)));
  k.fill(cracks, RAMPS.ember, sphere(15, 15, 9, 7, 0.75, 0.3), { rim: 0 });
  glints(k, cracks, RAMPS.ember, seed + 1, 3, 30, 26);
  return k.picture();
}
/** A crystal: one long prism with its point, or a cluster of them on a rock. */
export function crystal({ ramp, count = 1, seed, base = null }) {
  const k = canvas(30, 32);
  const r = rng(seed);
  const prisms = count === 1 ? [[15, 28, 0.25, 22, 3.6]] : [[15, 28, 0.05, 22, 3.6], [9, 28, -0.45, 15, 2.6], [21, 28, 0.5, 16, 2.8]];
  if (base) k.fill(lump(15, 28, 10, 3.4, seed, 0.25), RAMPS[base], sphere(14, 27, 10, 4, 0.5, 0.45), { rim: 0.1 });
  for (const [x, y, a, len, w] of prisms) {
    const dx = Math.sin(a),
      dy = -Math.cos(a);
    const px = -dy,
      py = dx;
    const tip = [x + dx * len, y + dy * len];
    const sh = [x + dx * (len - w * 1.4), y + dy * (len - w * 1.4)];
    const left = P([[x - px * w, y - py * w], [sh[0] - px * w, sh[1] - py * w], tip, [x, y]]);
    const right = P([[x, y], tip, [sh[0] + px * w, sh[1] + py * w], [x + px * w, y + py * w]]);
    k.fill(U(left, right), RAMPS[ramp], 0.5, { rim: 0, seam: true });
    k.fill(left, RAMPS[ramp], 0.92 - r() * 0.1, { rim: 0 });
    k.fill(right, RAMPS[ramp], 0.42, { rim: 0 });
    k.fill(C(x - px * w * 0.4, y - py * w * 0.4, sh[0] - px * w * 0.4, sh[1] - py * w * 0.4, 0.4), RAMPS[ramp], 1, { rim: 0 });
  }
  return k.picture({ outline: RAMPS[ramp][0] });
}
/** A portal stone: smooth, oval, a swirl of violet light in it. */
export function portalStone({ seed }) {
  const k = canvas(28, 24);
  const body = E(14, 12, 10, 8);
  k.fill(body, RAMPS.darkRock, sphere(13, 11, 10, 8, 0.5, 0.55), { rim: 0.06 });
  for (let i = 0; i < 26; i++) {
    const a = i * 0.55,
      r = 0.3 + i * 0.24;
    k.dot(Math.round(14 + Math.cos(a) * r * 1.2), Math.round(12 + Math.sin(a) * r * 0.9), RAMPS.portal, 0.55 + (i / 26) * 0.45);
  }
  k.dot(14, 12, RAMPS.portal, 1);
  void seed;
  return k.picture();
}
/** A radiant stone: a white-gold gem in a ring of light. */
export function radiantStone({ seed }) {
  const k = canvas(30, 30);
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2;
    const l = i % 2 ? 9 : 13;
    k.fill(C(15 + Math.cos(a) * 6, 15 + Math.sin(a) * 6, 15 + Math.cos(a) * l, 15 + Math.sin(a) * l, 0.6), RAMPS.varla, 0.75, { rim: 0 });
  }
  const gem = P([[15, 7], [22, 12], [20, 21], [10, 21], [8, 12]]);
  k.fill(gem, RAMPS.varla, sphere(14, 13, 8, 8, 0.55, 0.5), { rim: 0 });
  k.fill(P([[15, 7], [22, 12], [15, 14], [8, 12]]), RAMPS.varla, 1, { rim: 0 });
  k.fill(P([[15, 14], [20, 21], [10, 21]]), RAMPS.varla, 0.5, { rim: 0 });
  void seed;
  return k.picture({ outline: RAMPS.varla[0] });
}
/** A locket on its chain, closed, a stone set in its lid. */
export function locket({ seed }) {
  const k = canvas(28, 30);
  for (let i = 0; i < 14; i++) {
    const a = Math.PI * (0.05 + (i / 13) * 0.9);
    k.dot(Math.round(14 + Math.cos(a) * 9), Math.round(13 - Math.sin(a) * 10), RAMPS.silver, i % 2 ? 0.95 : 0.55);
  }
  k.fill(E(14, 20, 6.4, 7), RAMPS.silver, sphere(13, 18.6, 6.4, 7, 0.5, 0.55), { rim: 0.06 });
  k.fill(X(E(14, 20, 5, 5.6), E(14, 20, 4.2, 4.8)), RAMPS.silver, 0.25, { rim: 0 });
  k.fill(E(14, 20, 1.8, 2), RAMPS.ruby, sphere(13.5, 19.5, 1.8, 2, 0.55, 0.5), { rim: 0, seam: true });
  k.fill(E(14, 12.8, 1.4, 1.2), RAMPS.silver, 0.7, { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A burial urn: its belly, its lid with a knob, a band of pattern round it. */
export function urn({ seed }) {
  const k = canvas(26, 32);
  const body = U(E(13, 19, 8, 9), R(9, 26, 17, 30, 1));
  k.fill(body, RAMPS.ceramic, sphere(11, 17, 9.4, 10, 0.5, 0.5), { rim: 0.08 });
  k.fill(I(body, R(4, 16, 22, 19)), RAMPS.ink, plus(0.6, bands(1, 0, 2, 0, 0.6)), { rim: 0 });
  k.fill(U(I(E(13, 10.6, 6, 3.4), (x, y) => y <= 11), R(7, 10.6, 19, 12)), RAMPS.ceramic, sphere(12, 10, 6, 4, 0.55, 0.45), { rim: 0.08, seam: true });
  k.fill(E(13, 6.4, 1.8, 1.6), RAMPS.ceramic, 0.8, { rim: 0.06, seam: true });
  void seed;
  return k.picture();
}
