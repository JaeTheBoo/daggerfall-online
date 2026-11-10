// @ts-check
// The new items' goods painted: food and dishes, bottles and jars, bags and crates, tools, papers and books, and the
// stones that hold power. Each painter answers a picture (itemArtKit.js); its spec's words make each item its own.
import { rng } from '../../world/superDungeon/sdPixelKit.js';
import { canvas, ellipse, rect, polygon, stroke, union, intersect, cutOut, lump, noiseMask, sphere, cyl, lin, rough, rings, bands, plus, path } from './itemArtKit.js';
import { ITEM_RAMPS } from './itemArtRamps.js';

/** @typedef {[number, number]} Pt */

const flame = (k, x, y, height = 6, w = 2.4) => {
  k.fill(union(ellipse(x, y, w, w * 1.1), polygon([[x - w, y], [x, y - height], [x + w, y]])), ITEM_RAMPS.flame, lin(x, y + w, x, y - height, 0.45, 1), { rim: 0 });
  k.fill(ellipse(x, y + 0.4, w * 0.45, w * 0.6), ITEM_RAMPS.flame, 1, { rim: 0 });
};
const glints = (k, shape, ramp, seed, n, w = 32, height = 32) => {
  const random = rng(seed);
  for (let i = 0, got = 0; i < 300 && got < n; i++) {
    const x = Math.floor(random() * w),
      y = Math.floor(random() * height);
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
  const body = union(ellipse(11.5, 16, 7, 7), ellipse(16.5, 16, 7, 7));
  k.fill(body, ITEM_RAMPS[skin], sphere(13, 15, 10, 8.6, 0.5, 0.55), { rim: 0.08 });
  if (blush) k.fill(intersect(body, noiseMask(seed, 0.6, 4, 28, 28), (x) => x > 13), ITEM_RAMPS[blush], sphere(13, 15, 10, 8.6, 0.45, 0.5), { rim: 0 });
  k.fill(ellipse(14, 9.6, 2.4, 1.2), ITEM_RAMPS[skin], 0.1, { rim: 0 });
  k.fill(path([[14, 10], [14.6, 6], [16, 4.5]], 0.55), ITEM_RAMPS.wood, 0.4, { rim: 0 });
  if (leaf) k.fill(ellipse(18.4, 5.4, 3.4, 1.5, -0.4), ITEM_RAMPS.leaf, lin(16, 4, 21, 7, 0.85, 0.35), { rim: 0, seam: true });
  k.dot(10, 12, ITEM_RAMPS[skin], 1);
  return k.picture();
}
/** Oranges, one or a pair, dimpled skin and a leaf. */
export function orange({ pair = false, seed }) {
  const k = canvas(32, 28);
  const balls = pair ? [[10, 17, 6.4], [20, 15, 6.8]] : [[15, 15, 8]];
  balls.forEach(([x, y, radius], i) =>
    k.fill(ellipse(x, y, radius, radius * 0.95), ITEM_RAMPS.orange, rough(sphere(x, y, radius, radius, 0.5, 0.55), seed + i, 0.06, 14), { rim: 0.06, seam: true }),
  );
  const [leafX, leafY, leafRadius] = balls[balls.length - 1];
  k.fill(ellipse(leafX + 2.6, leafY - leafRadius + 0.4, 3.2, 1.4, -0.3), ITEM_RAMPS.leaf, lin(leafX, leafY - leafRadius, leafX + 6, leafY - leafRadius + 2, 0.85, 0.35), { rim: 0, seam: true });
  k.dot(Math.round(leafX), Math.round(leafY - leafRadius + 1), ITEM_RAMPS.leaf, 0.2);
  return k.picture();
}
/** A loaf: its crust domed and scored across, its floury base. */
export function bread({ seed }) {
  const k = canvas(32, 26);
  const loaf = union(ellipse(16, 14, 12, 7), rect(5, 14, 27, 19, 3));
  k.fill(loaf, ITEM_RAMPS.crust, rough(sphere(15, 12, 13, 8, 0.5, 0.5), seed, 0.06, 8), { rim: 0.08 });
  for (const x of [10, 15, 20]) k.fill(intersect(loaf, ellipse(x, 12, 1.2, 4, 0.5)), ITEM_RAMPS.crumb, lin(x - 1, 9, x + 1, 15, 0.9, 0.3), { rim: 0 });
  k.fill(intersect(loaf, rect(5, 18, 27, 19)), ITEM_RAMPS.crust, 0.15, { rim: 0 });
  return k.picture();
}
/**
 * A fish lying on its side, head to the left: body, tail, fins and eye. `cooked` gives it grill marks; `spots` dots it
 * along its back.
 */
export function fish({ skin, cooked = false, spots = null, belly = null, seed, len = 1 }) {
  const k = canvas(36, 24);
  const scale = len;
  const body = ellipse(15, 12, 11 * scale, 5);
  const tail = polygon([[24 * scale + 1, 12], [31 * scale, 6.5], [29 * scale, 12], [31 * scale, 17.5]]);
  const fins = union(polygon([[12, 7.5], [17, 4.5], [20, 8]]), polygon([[14, 16], [17, 19], [19, 16]]));
  k.fill(union(tail, fins), ITEM_RAMPS[skin], lin(0, 5, 0, 19, 0.6, 0.3), { rim: 0.06 });
  k.fill(body, ITEM_RAMPS[skin], sphere(13, 10, 12 * scale, 6, 0.5, 0.5), { rim: 0.06, seam: true });
  if (belly) k.fill(intersect(body, ellipse(14, 15, 9 * scale, 3)), ITEM_RAMPS[belly], 0.85, { rim: 0 });
  if (spots) glints(k, intersect(body, (x, y) => y < 12), ITEM_RAMPS[spots], seed, 7, 36, 24);
  if (cooked) for (const x of [10, 15, 20]) k.fill(intersect(body, stroke(x - 1.6, 16, x + 1.6, 8, 0.6)), ITEM_RAMPS.black, 0.4, { rim: 0 });
  k.fill(intersect(body, stroke(9, 7.4, 9.5, 16.6, 0.45)), ITEM_RAMPS[skin], 0.12, { rim: 0 });
  k.dot(6, 11, cooked ? ITEM_RAMPS.bone : ITEM_RAMPS.black, cooked ? 0.6 : 0.1);
  k.dot(6, 10, ITEM_RAMPS.diamond, 1);
  return k.picture();
}
/** A roast haunch on its bone. */
export function haunch({ seed }) {
  const k = canvas(32, 28);
  k.fill(union(stroke(18, 10, 26, 5, 1.6), ellipse(27, 4.4, 1.7, 1.7), ellipse(26.6, 6.6, 1.7, 1.7)), ITEM_RAMPS.bone, lin(18, 4, 27, 8, 1, 0.5), { rim: 0.1 });
  const meat = ellipse(12, 16, 9, 7, -0.5);
  k.fill(meat, ITEM_RAMPS.meatCooked, rough(sphere(11, 14, 9, 7, 0.5, 0.55), seed, 0.08, 8), { rim: 0.08, seam: true });
  k.fill(intersect(meat, ellipse(16, 18, 4, 3, -0.5)), ITEM_RAMPS.meatRaw, 0.55, { rim: 0 });
  glints(k, meat, ITEM_RAMPS.meatCooked, seed + 1, 3, 32, 28);
  return k.picture();
}
/** A traveller's rations: a cloth parcel tied with string, a hard biscuit on it. */
export function rations({ seed }) {
  const k = canvas(32, 26);
  const parcel = polygon([[4, 14], [20, 8], [28, 13], [12, 20]]);
  const side = polygon([[4, 14], [12, 20], [12, 24], [4, 18]]);
  const front = polygon([[12, 20], [28, 13], [28, 17], [12, 24]]);
  k.fill(parcel, ITEM_RAMPS.linen, rough(0.72, seed, 0.06, 8), { rim: 0.06 });
  k.fill(side, ITEM_RAMPS.linen, 0.35, { rim: 0.02 });
  k.fill(front, ITEM_RAMPS.linen, 0.5, { rim: 0.02 });
  k.fill(union(stroke(8, 11, 24, 18, 0.6), stroke(14, 21, 22, 10, 0.6)), ITEM_RAMPS.rope, 0.5, { rim: 0 });
  k.fill(ellipse(19, 7, 5, 3), ITEM_RAMPS.crust, plus(sphere(18, 6, 5, 3, 0.55, 0.4), rough(0, seed, 0.05, 8)), { rim: 0.06, seam: true });
  for (const [x, y] of [[17, 6], [20, 7], [19, 5]]) k.dot(x, y, ITEM_RAMPS.crust, 0.15);
  return k.picture();
}
/** A wooden bowl of stew, a spoon stood in it. */
export function stewBowl({ seed }) {
  const k = canvas(32, 28);
  k.fill(stroke(20, 13, 26, 3, 1), ITEM_RAMPS.wood, lin(20, 13, 26, 3, 0.4, 0.85), { rim: 0 });
  const bowl = intersect(ellipse(15, 15, 12, 9), (x, y) => y >= 14.5);
  k.fill(bowl, ITEM_RAMPS.wood, sphere(13, 13, 13, 10, 0.5, 0.5), { rim: 0.1 });
  k.fill(ellipse(15, 15, 12, 3.8), ITEM_RAMPS.wood, 0.85, { rim: 0, seam: true });
  const stew = ellipse(15, 15.3, 10.2, 2.8);
  k.fill(stew, ITEM_RAMPS.stew, rough(0.55, seed, 0.15, 10), { rim: 0 });
  /** @type {Array<[number, number, string]>} */
  const bits = [[11, 15, 'carrot'], [17, 14, 'meatCooked'], [14, 16, 'carrot'], [20, 16, 'meatCooked']];
  for (const [x, y, ramp] of bits) {
    k.dot(x, y, ITEM_RAMPS[ramp], 0.8);
    k.dot(x + 1, y, ITEM_RAMPS[ramp], 0.5);
  }
  k.fill(intersect(stew, stroke(19, 15, 21.5, 11, 1.1)), ITEM_RAMPS.wood, 0.5, { rim: 0 });
  return k.picture();
}
/** A pewter plate with a fish on it and greens beside. */
export function supper({ seed }) {
  const k = canvas(34, 26);
  k.fill(ellipse(17, 15, 14, 7), ITEM_RAMPS.pewter, lin(5, 9, 28, 21, 0.85, 0.35), { rim: 0.06 });
  k.fill(ellipse(17, 14.6, 11, 5.2), ITEM_RAMPS.pewter, 0.55, { rim: -0.08 });
  const body = ellipse(16, 14, 7.5, 3.2, -0.1);
  k.fill(union(body, polygon([[22, 13], [27, 10], [26, 14], [27, 17.5]])), ITEM_RAMPS.fishCooked, sphere(15, 13, 8, 4, 0.5, 0.5), { rim: 0.06, seam: true });
  for (const x of [13, 17]) k.fill(intersect(body, stroke(x - 1, 16.5, x + 1, 11.5, 0.5)), ITEM_RAMPS.black, 0.4, { rim: 0 });
  k.dot(10, 13, ITEM_RAMPS.black, 0.2);
  k.fill(union(ellipse(8, 17, 2.4, 1.4, 0.4), ellipse(10, 18.5, 2.4, 1.3, -0.3)), ITEM_RAMPS.leaf, 0.7, { rim: 0, seam: true });
  k.fill(ellipse(25, 17.5, 1.8, 1.3), ITEM_RAMPS.carrot, 0.7, { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A tart: its crust round, its fruit dark under a lattice. */
export function tart({ seed }) {
  const k = canvas(32, 24);
  k.fill(intersect(ellipse(16, 13, 13, 7), (x, y) => y >= 12), ITEM_RAMPS.crust, lin(0, 12, 0, 20, 0.6, 0.3), { rim: 0.06 });
  k.fill(ellipse(16, 12, 13, 5.6), ITEM_RAMPS.crust, 0.75, { rim: 0, seam: true });
  const fill = ellipse(16, 12, 10.6, 4.2);
  k.fill(fill, ITEM_RAMPS.berry, rough(0.5, seed, 0.12, 10), { rim: 0 });
  const lattice = union(...[-6, -2, 2, 6].map((offset) => stroke(16 + offset - 2.4, 8.4, 16 + offset + 2.4, 15.6, 0.6)), ...[-1.6, 1.6].map((offset) => stroke(5, 12 + offset, 27, 12 + offset, 0.55)));
  k.fill(intersect(fill, lattice), ITEM_RAMPS.crust, 0.88, { rim: 0 });
  return k.picture();
}
/** A feast on a platter: a roast bird, fruit and bread round it. */
export function feast({ seed }) {
  const k = canvas(36, 28);
  k.fill(ellipse(18, 18, 16, 7), ITEM_RAMPS.pewter, lin(4, 12, 32, 25, 0.8, 0.35), { rim: 0.06 });
  k.fill(ellipse(18, 17.5, 13, 5.2), ITEM_RAMPS.pewter, 0.55, { rim: -0.08 });
  k.fill(ellipse(8, 16, 3.4, 2.6), ITEM_RAMPS.crust, sphere(7, 15, 3.4, 2.6, 0.55, 0.5), { seam: true });
  k.fill(union(ellipse(27, 15.6, 2.4, 2.4), ellipse(30, 17.6, 2.2, 2.2)), ITEM_RAMPS.appleRed, sphere(27, 15, 4, 3, 0.55, 0.5), { seam: true });
  k.fill(union(stroke(23, 11, 26, 7, 1.1), stroke(14, 11, 11, 7.6, 1.1)), ITEM_RAMPS.meatCooked, 0.6, { rim: 0.1 });
  k.fill(union(ellipse(26.6, 6.6, 1.3, 1.3), ellipse(10.6, 7, 1.3, 1.3)), ITEM_RAMPS.bone, 0.9, { rim: 0 });
  const bird = ellipse(18.5, 13, 7.5, 5.2);
  k.fill(bird, ITEM_RAMPS.meatCooked, rough(sphere(17, 11, 8, 6, 0.5, 0.55), seed, 0.06, 8), { rim: 0.08, seam: true });
  glints(k, bird, ITEM_RAMPS.meatCooked, seed, 3, 36, 28);
  return k.picture();
}
/** Mushrooms: caps lit from above, pale stems, the gills dark under them. */
export function mushrooms({ seed }) {
  const k = canvas(30, 28);
  const caps = [
    [11, 12, 7, 4.4, 11, 21],
    [20, 16, 5, 3.2, 20, 23],
  ];
  for (const [centreX, centreY, radiusX, radiusY, stemX, stemY] of caps) {
    k.fill(rect(stemX - 1.8, centreY, stemX + 1.8, stemY, 1.2), ITEM_RAMPS.stem, lin(stemX - 2, 0, stemX + 2, 0, 0.9, 0.35), { rim: 0, seam: true });
    k.fill(intersect(ellipse(centreX, centreY + 0.6, radiusX, radiusY), (x, y) => y <= centreY + 1.2), ITEM_RAMPS.mushroom, sphere(centreX - 1, centreY - 1, radiusX, radiusY, 0.5, 0.55), { rim: 0.08, seam: true });
    k.fill(rect(centreX - radiusX + 0.6, centreY + 0.6, centreX + radiusX - 0.6, centreY + 1.6), ITEM_RAMPS.mushroom, 0.08, { rim: 0 });
  }
  glints(k, intersect(ellipse(11, 12, 7, 4.4), (x, y) => y < 10), ITEM_RAMPS.stem, seed, 3, 30, 28);
  return k.picture();
}

// ── sacks, jars and bottles ─────────────────────────────────────────

/** A sack, `open` with its grain heaped at the mouth or tied at the neck with ears of wheat in the knot. */
export function sack({ cloth, grain, open = true, seed }) {
  const k = canvas(30, 32);
  const body = union(ellipse(15, 21, 10, 9), rect(7, 12, 23, 22, 4));
  k.fill(body, ITEM_RAMPS[cloth], rough(sphere(13, 18, 12, 12, 0.5, 0.5), seed, 0.08, 12), { rim: 0.08 });
  k.fill(intersect(body, bands(1, 1, 1.2, 0, 1)), ITEM_RAMPS[cloth], 0.3, { rim: 0, over: noiseMask(seed, 0.4, 10) });
  if (open) {
    k.fill(ellipse(15, 12, 8, 3), ITEM_RAMPS[cloth], 0.25, { rim: 0, seam: true });
    k.fill(ellipse(15, 11, 6.6, 3.6), ITEM_RAMPS[grain], rough(sphere(14, 9, 7, 4, 0.55, 0.45), seed + 1, 0.15, 14), { rim: 0 });
  } else {
    k.fill(union(polygon([[11, 12], [15, 9], [19, 12]]), ellipse(15, 8, 3, 2)), ITEM_RAMPS[cloth], 0.55, { rim: 0.1, seam: true });
    k.fill(rect(11.5, 9.6, 18.5, 11), ITEM_RAMPS.rope, 0.6, { rim: 0 });
    for (const [x, y] of [[12, 3], [15, 2], [18, 3]]) {
      k.fill(stroke(15, 9, x, y + 2, 0.5), ITEM_RAMPS[grain], 0.35, { rim: 0 });
      k.fill(ellipse(x, y, 1, 2), ITEM_RAMPS[grain], 0.8, { rim: 0 });
    }
  }
  return k.picture();
}
/** A small box of ground spice, heaped, a stick of bark across it. */
export function spiceBox({ seed }) {
  const k = canvas(30, 24);
  k.fill(polygon([[4, 12], [22, 8], [27, 12], [9, 17]]), ITEM_RAMPS.wood, 0.3, { rim: 0 });
  k.fill(polygon([[4, 12], [9, 17], [9, 21], [4, 16]]), ITEM_RAMPS.wood, 0.4, { rim: 0.04 });
  k.fill(polygon([[9, 17], [27, 12], [27, 16], [9, 21]]), ITEM_RAMPS.wood, 0.6, { rim: 0.04 });
  k.fill(intersect(lump(15, 11, 9, 4, seed, 0.15), (x, y) => y < 14), ITEM_RAMPS.spice, rough(sphere(14, 9, 9, 4, 0.55, 0.45), seed, 0.12, 14), { rim: 0.04 });
  k.fill(stroke(6, 9, 20, 4, 1.1), ITEM_RAMPS.barkCherry, cyl(6, 9, 20, 4, 1.1, 0.5, 0.5), { rim: 0, seam: true });
  return k.picture();
}
/**
 * A bottle or a flask. `shape` round (a flask's belly), slim (a vial), bottle (a wine bottle's shoulder and neck);
 * `liquid` what it holds and how full.
 */
export function bottle({ glass, liquid = null, shape, full = 0.6, seal = 'cork', wisp = false, label = null, seed }) {
  const k = canvas(26, 34);
  const centreX = 13;
  const parts = {
    round: { body: ellipse(centreX, 22, 8, 8), neck: rect(centreX - 2, 8, centreX + 2, 15), lip: rect(centreX - 2.8, 7, centreX + 2.8, 8.6, 0.6), top: 8, bot: 30 },
    slim: { body: rect(centreX - 3.4, 10, centreX + 3.4, 30, 3), neck: rect(centreX - 1.6, 6, centreX + 1.6, 11), lip: rect(centreX - 2.4, 5, centreX + 2.4, 6.6, 0.6), top: 10, bot: 30 },
    bottle: { body: union(rect(centreX - 5, 16, centreX + 5, 31, 1.5), ellipse(centreX, 16, 5, 3.2)), neck: rect(centreX - 1.8, 5, centreX + 1.8, 14), lip: rect(centreX - 2.4, 4, centreX + 2.4, 6, 0.6), top: 13, bot: 31 },
  }[shape];
  const glassRamp = ITEM_RAMPS[glass];
  k.fill(union(parts.body, parts.neck), glassRamp, lin(centreX - 8, 0, centreX + 8, 0, 0.85, 0.3), { rim: 0.06 });
  if (liquid) {
    const level = parts.bot - (parts.bot - parts.top) * full;
    k.fill(intersect(parts.body, (x, y) => y >= level), ITEM_RAMPS[liquid], plus(lin(centreX - 8, 0, centreX + 8, 0, 0.75, 0.25), lin(0, level, 0, parts.bot, 0.15, -0.1)), { rim: 0.04 });
  }
  if (label) k.fill(intersect(parts.body, rect(centreX - 5, 20, centreX + 5, 26)), ITEM_RAMPS[label], lin(centreX - 5, 0, centreX + 5, 0, 0.9, 0.4), { rim: 0, seam: true });
  if (wisp) {
    k.fill(intersect(parts.body, path([[centreX - 3, 26], [centreX + 1, 22], [centreX - 1, 18], [centreX + 2, 14]], 1)), ITEM_RAMPS.essence, 0.95, { rim: 0 });
    glints(k, parts.body, ITEM_RAMPS.essence, seed, 3, 26, 34);
  }
  k.fill(intersect(parts.body, stroke(centreX - 4, 14, centreX - 4.6, 26, 0.5)), glassRamp, 1, { rim: 0 });
  const lipTop = shape === 'round' ? 7 : shape === 'slim' ? 5 : 4;
  if (seal === 'cork') k.fill(rect(centreX - 1.6, lipTop - 3, centreX + 1.6, lipTop + 0.4, 0.6), ITEM_RAMPS.cork, lin(centreX - 2, 0, centreX + 2, 0, 0.9, 0.3), { rim: 0 });
  else if (seal === 'wax') k.fill(rect(centreX - 2.6, lipTop - 2, centreX + 2.6, lipTop + 3, 1), ITEM_RAMPS.waxRed, lin(centreX - 2, 0, centreX + 2, 0, 0.9, 0.3), { rim: 0, seam: true });
  k.fill(parts.lip, glassRamp, 0.7, { rim: 0.1, seam: true });
  return k.picture();
}
/** A squat tin of smelling salts, its lid off and leaned on it, its crystals white. */
export function saltsTin({ seed }) {
  const k = canvas(30, 26);
  k.fill(union(rect(5, 13, 19, 21), ellipse(12, 21, 7, 2.4)), ITEM_RAMPS.pewter, lin(5, 0, 19, 0, 0.85, 0.3), { rim: 0.06 });
  k.fill(ellipse(12, 13, 7, 2.4), ITEM_RAMPS.pewter, 0.4, { rim: 0, seam: true });
  k.fill(intersect(lump(12, 12.4, 6, 2.6, seed, 0.2), (x, y) => y < 14.5), ITEM_RAMPS.silkWhite, rough(0.75, seed, 0.2, 14), { rim: 0 });
  k.fill(ellipse(23, 15, 3, 7.2, 0.25), ITEM_RAMPS.pewter, lin(20, 8, 26, 22, 0.9, 0.35), { rim: 0.1, seam: true });
  k.fill(ellipse(23, 15, 1.4, 4.6, 0.25), ITEM_RAMPS.pewter, 0.5, { rim: 0 });
  return k.picture();
}
/** A clay jar banked with embers, their glow at its mouth. */
export function emberJar({ seed }) {
  const k = canvas(26, 30);
  const jar = union(ellipse(13, 19, 8, 8.4), rect(8, 7, 18, 14, 1));
  k.fill(jar, ITEM_RAMPS.clay, sphere(11, 16, 10, 10, 0.45, 0.55), { rim: 0.08 });
  k.fill(intersect(jar, stroke(5, 18, 21, 18, 0.6)), ITEM_RAMPS.clay, 0.15, { rim: 0 });
  k.fill(ellipse(13, 7.4, 5.4, 1.8), ITEM_RAMPS.clay, 0.2, { rim: 0, seam: true });
  k.fill(ellipse(13, 7.2, 4.2, 1.3), ITEM_RAMPS.ember, rough(0.75, seed, 0.25, 10), { rim: 0 });
  k.fill(union(ellipse(11, 4.6, 1.2, 2), ellipse(15, 4, 1, 1.7)), ITEM_RAMPS.flame, lin(0, 6, 0, 2, 0.5, 1), { rim: 0 });
  return k.picture();
}
/** A brass oil can, its long spout and its handle. */
export function oilCan({ seed }) {
  const k = canvas(32, 28);
  k.fill(path([[7, 14], [3, 17], [5, 22], [8, 22]], 1), ITEM_RAMPS.brass, 0.5, { rim: 0 });
  k.fill(stroke(19, 12, 29, 3, 0.9), ITEM_RAMPS.brass, lin(19, 12, 29, 3, 0.6, 0.9), { rim: 0 });
  const can = union(ellipse(13, 22, 9, 3.4), rect(4, 13, 22, 22));
  k.fill(can, ITEM_RAMPS.brass, rough(lin(4, 0, 22, 0, 0.9, 0.3), seed, 0.04, 6), { rim: 0.06 });
  k.fill(ellipse(13, 13, 9, 3.4), ITEM_RAMPS.brass, 0.75, { rim: 0, seam: true });
  k.fill(ellipse(13, 12, 3, 1.2), ITEM_RAMPS.brass, 0.35, { rim: 0.1, seam: true });
  k.fill(intersect(can, stroke(4, 17, 22, 17, 0.5)), ITEM_RAMPS.brass, 0.2, { rim: 0 });
  return k.picture();
}

// ── bags, boxes, bundles ────────────────────────────────────────────

/** A leather satchel: its flap down over the front, a buckle, the strap looped over the top. */
export function satchel({ ramp, seed }) {
  const k = canvas(32, 30);
  k.fill(cutOut(ellipse(16, 11, 10, 8), ellipse(16, 11, 8.4, 6.6)), ITEM_RAMPS[ramp], 0.4, { rim: 0.1 });
  const bag = rect(5, 11, 27, 27, 3);
  k.fill(bag, ITEM_RAMPS[ramp], rough(lin(5, 11, 27, 27, 0.7, 0.3), seed, 0.06, 8), { rim: 0.1, seam: true });
  const flap = union(rect(5, 11, 27, 19, 2), ellipse(16, 19, 8, 3.4));
  k.fill(flap, ITEM_RAMPS[ramp], rough(lin(5, 11, 27, 22, 0.85, 0.45), seed + 1, 0.05, 8), { rim: 0.08, seam: true });
  k.fill(rect(14, 19, 18, 23, 0.5), ITEM_RAMPS.brass, lin(14, 19, 18, 23, 1, 0.4), { rim: 0, seam: true });
  k.dot(16, 21, ITEM_RAMPS.brass, 0.1);
  return k.picture();
}
/** A purse drawn shut at its neck, a coin before it. */
export function purse({ ramp, seed }) {
  const k = canvas(28, 28);
  k.fill(union(ellipse(13, 19, 8, 7), polygon([[9, 13], [13, 9], [17, 13]])), ITEM_RAMPS[ramp], rough(sphere(11, 16, 10, 10, 0.5, 0.5), seed, 0.06, 8), { rim: 0.08 });
  k.fill(union(ellipse(10.5, 7.4, 2.2, 2.6, -0.4), ellipse(15.5, 7.4, 2.2, 2.6, 0.4)), ITEM_RAMPS[ramp], 0.6, { rim: 0.1, seam: true });
  k.fill(rect(9, 11.4, 17, 12.8), ITEM_RAMPS.rope, 0.6, { rim: 0 });
  k.fill(path([[17, 12], [21, 14], [22, 17]], 0.5), ITEM_RAMPS.rope, 0.5, { rim: 0 });
  k.fill(ellipse(21, 23, 3.6, 2.6), ITEM_RAMPS.gold, sphere(20, 22, 3.6, 2.6, 0.55, 0.5), { rim: 0.06, seam: true });
  k.fill(ellipse(21, 23, 1.6, 1), ITEM_RAMPS.gold, 0.3, { rim: 0 });
  return k.picture();
}
/** A woven basket with its bowed handle. */
export function basket({ seed }) {
  const k = canvas(30, 30);
  k.fill(cutOut(ellipse(15, 15, 10, 11), ellipse(15, 15, 8.6, 9.6)), ITEM_RAMPS.wicker, 0.5, { rim: 0.1, over: (x, y) => y < 16 });
  const body = union(intersect(ellipse(15, 17, 11, 10), (x, y) => y >= 17), rect(4, 15, 26, 18));
  const weave = (x, y) => ((Math.floor(x / 2.4) + Math.floor(y / 2)) % 2 ? 0.12 : -0.12);
  k.fill(body, ITEM_RAMPS.wicker, plus(lin(4, 0, 26, 0, 0.7, 0.35), weave), { rim: 0.08, seam: true });
  k.fill(ellipse(15, 16, 11, 2.6), ITEM_RAMPS.wicker, 0.2, { rim: 0 });
  k.fill(rect(4, 15.6, 26, 17.2), ITEM_RAMPS.wicker, 0.85, { rim: 0 });
  void seed;
  return k.picture();
}
/** A crate of stores: its slats, a coil of rope and a pot of pitch on its lid. */
export function crate({ seed }) {
  const k = canvas(34, 32);
  const top = polygon([[4, 15], [20, 11], [29, 15], [13, 19]]);
  k.fill(top, ITEM_RAMPS.wood, plus(0.8, bands(1, 0.25, 4, 0, 0.1)), { rim: 0.04 });
  k.fill(polygon([[4, 15], [13, 19], [13, 30], [4, 26]]), ITEM_RAMPS.wood, plus(0.42, bands(0, 1, 3.6, 0, 0.12)), { rim: 0.04 });
  k.fill(polygon([[13, 19], [29, 15], [29, 26], [13, 30]]), ITEM_RAMPS.wood, plus(0.6, bands(0.25, 1, 3.6, 0, 0.12)), { rim: 0.04 });
  k.fill(union(stroke(14, 21, 28, 17.5, 0.5), stroke(14, 27, 28, 23.5, 0.5)), ITEM_RAMPS.iron, 0.4, { rim: 0 });
  k.fill(cutOut(ellipse(12, 13, 5, 2.6), ellipse(12, 13, 2, 1)), ITEM_RAMPS.rope, plus(0.6, bands(1, 1, 1.2, 0, 0.12)), { rim: 0.1, seam: true });
  k.fill(union(rect(18, 7, 24, 13), ellipse(21, 13, 3, 1)), ITEM_RAMPS.charcoal, lin(18, 0, 24, 0, 0.7, 0.2), { rim: 0.06, seam: true });
  k.fill(ellipse(21, 7, 3, 1), ITEM_RAMPS.oil, 0.6, { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A pack for the road: a rolled blanket strapped over a bag, a pot hung on it. */
export function campPack({ seed }) {
  const k = canvas(32, 32);
  k.fill(rect(6, 10, 24, 28, 3), ITEM_RAMPS.leather, rough(lin(6, 10, 24, 28, 0.7, 0.3), seed, 0.06, 8), { rim: 0.1 });
  k.fill(rect(8, 16, 22, 21, 1), ITEM_RAMPS.leather, 0.75, { rim: 0.08, seam: true });
  k.fill(stroke(5, 8, 25, 8, 3.4), ITEM_RAMPS.wool, cyl(5, 8, 25, 8, 3.4, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(ellipse(25, 8, 1.6, 3.4), ITEM_RAMPS.wool, rings(25, 8, 1, 0.4, 0.2), { rim: 0, seam: true });
  k.fill(union(rect(10, 4.4, 11.4, 11.6), rect(19, 4.4, 20.4, 11.6)), ITEM_RAMPS.darkLeather, 0.5, { rim: 0 });
  k.fill(union(intersect(ellipse(25, 24, 5, 4), (x, y) => y >= 22), rect(20, 21, 30, 22.6)), ITEM_RAMPS.iron, lin(20, 21, 30, 28, 0.85, 0.3), { rim: 0.06, seam: true });
  return k.picture();
}
/** A bedroll: a blanket rolled tight, two straps round it. */
export function bedroll({ seed }) {
  const k = canvas(32, 24);
  const roll = stroke(6, 15, 25, 9, 5.4);
  k.fill(roll, ITEM_RAMPS.wool, plus(rough(cyl(6, 15, 25, 9, 5.4, 0.5, 0.5), seed, 0.06, 10), bands(1, 0.3, 4, 0, 0.06)), { rim: 0.06 });
  k.fill(intersect(roll, stroke(4, 16.4, 27, 9.6, 1.1)), ITEM_RAMPS.silkRed, cyl(6, 15, 25, 9, 5.4, 0.5, 0.45), { rim: 0 });
  k.fill(ellipse(25, 9, 3, 5.4, -0.3), ITEM_RAMPS.wool, rings(25, 9, 1.4, 0.45, 0.25), { rim: 0, seam: true });
  for (const share of [0.25, 0.7]) {
    const x = 6 + 19 * share,
      y = 15 - 6 * share;
    k.fill(intersect(roll, stroke(x - 1.8, y - 5.6, x + 1.8, y + 5.6, 0.8)), ITEM_RAMPS.darkLeather, 0.5, { rim: 0 });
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
    k.fill(stroke(x, y, x1, y1, 2.4), ITEM_RAMPS.barkOak, rough(cyl(x, y, x1, y1, 2.4, 0.5, 0.5), seed + i, 0.1, 8), { rim: 0.06, seam: true });
    k.fill(intersect(stroke(x, y, x1, y1, 2.4), stroke(x - 0.6, y - 1.4, x1 - 0.6, y1 - 1.4, 1)), ITEM_RAMPS[wood], 0.75, { rim: 0 });
    k.fill(ellipse(x1, y1, 1.6, 2.4, -0.33), ITEM_RAMPS[wood], rings(x1, y1 + 1.6, 1, 0.55, 0.2), { rim: 0, seam: true });
  });
  k.fill(stroke(14, 25, 20, 9, 0.7), ITEM_RAMPS.rope, 0.55, { rim: 0 });
  return k.picture();
}
/** Raw wool, sheared and bundled in a fleece, tied once. */
export function fleece({ seed }) {
  const k = canvas(30, 26);
  const bundle = union(lump(15, 15, 11, 7, seed, 0.18), lump(10, 11, 6, 4, seed + 1, 0.2), lump(19, 10, 6, 4, seed + 2, 0.2));
  k.fill(bundle, ITEM_RAMPS.wool, rough(sphere(13, 12, 12, 9, 0.55, 0.45), seed, 0.18, 16), { rim: 0.08 });
  k.fill(intersect(bundle, noiseMask(seed + 3, 0.62, 14, 30, 26)), ITEM_RAMPS.wool, 0.95, { rim: 0 });
  k.fill(intersect(bundle, stroke(15, 6, 14, 22, 0.7)), ITEM_RAMPS.rope, 0.5, { rim: 0 });
  return k.picture();
}
/** Silk folded in a stack, its sheen across each fold. */
export function foldedSilk({ ramps: [a, b], seed }) {
  const k = canvas(30, 26);
  const fold = (y, ramp) => {
    k.fill(polygon([[4, y], [20, y - 4], [27, y], [11, y + 4]]), ITEM_RAMPS[ramp], plus(0.72, bands(-1, 1.2, 3, 0, 0.18)), { rim: 0.06, seam: true });
    k.fill(polygon([[4, y], [11, y + 4], [11, y + 7], [4, y + 3]]), ITEM_RAMPS[ramp], 0.38, { rim: 0, seam: true });
    k.fill(polygon([[11, y + 4], [27, y], [27, y + 3], [11, y + 7]]), ITEM_RAMPS[ramp], 0.55, { rim: 0, seam: true });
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
    const share = i / 10;
    pts.push([4 + share * 24, 22 - Math.sin(share * Math.PI * 0.9) * 13 + share * 4]);
  }
  const shape = union(...pts.slice(1).map((point, i) => stroke(pts[i][0], pts[i][1], point[0], point[1], 3.6 * (1 - (i / 10) * 0.85))));
  k.fill(shape, ITEM_RAMPS.ivory, plus(lin(0, 4, 0, 26, 0.85, 0.35), bands(1, 0, 3, 0, 0.05)), { rim: 0.1 });
  k.fill(intersect(shape, (x) => x < 7), ITEM_RAMPS.ivory, 0.15, { rim: 0 });
  void seed;
  return k.picture();
}
/** A lump of amber with a light held inside it. */
export function lightAmber({ seed }) {
  const k = canvas(28, 26);
  const body = lump(14, 14, 9, 7, seed, 0.25);
  k.fill(body, ITEM_RAMPS.amber, plus(sphere(13, 12, 9, 7, 0.4, 0.4), sphere(15, 15, 5, 4, 0, 0.5)), { rim: 0.08 });
  k.fill(ellipse(15, 15, 2, 1.6), ITEM_RAMPS.varla, 0.9, { rim: 0 });
  k.dot(15, 15, ITEM_RAMPS.varla, 1);
  k.dot(10, 10, ITEM_RAMPS.amber, 1);
  return k.picture();
}
/** A shard of dark glass with stars in it. */
export function starShard({ seed }) {
  const k = canvas(28, 30);
  const shard = polygon([[8, 26], [6, 14], [12, 4], [19, 9], [22, 20], [15, 27]]);
  k.fill(shard, ITEM_RAMPS.void, lin(6, 4, 22, 27, 0.75, 0.15), { rim: 0.12 });
  k.fill(intersect(shard, polygon([[12, 4], [19, 9], [14, 16], [8, 12]])), ITEM_RAMPS.void, 0.85, { rim: 0 });
  glints(k, shard, ITEM_RAMPS.star, seed, 6, 28, 30);
  return k.picture();
}

// ── tools ───────────────────────────────────────────────────────────

/** A skinning knife: its blade curved back to the point, its wooden grip, a brass bolster. */
export function knife({ seed }) {
  const k = canvas(32, 28);
  k.fill(stroke(4, 24, 12, 16, 2.2), ITEM_RAMPS.wood, cyl(4, 24, 12, 16, 2.2, 0.5, 0.5), { rim: 0.06 });
  k.fill(stroke(11.5, 16.5, 13.5, 14.5, 2.6), ITEM_RAMPS.brass, 0.7, { rim: 0.06, seam: true });
  const blade = polygon([[13, 13], [22, 5], [28, 3], [26, 8], [17, 17]]);
  k.fill(blade, ITEM_RAMPS.steel, lin(13, 5, 26, 17, 0.95, 0.35), { rim: 0.06, seam: true });
  k.fill(intersect(blade, stroke(15, 15, 27, 4, 0.6)), ITEM_RAMPS.steel, 1, { rim: 0 });
  void seed;
  return k.picture();
}
/** A fishing rod: its pole, its reel at the grip, the line run to a hook. */
export function rod({ seed }) {
  const k = canvas(32, 32);
  k.fill(stroke(4, 28, 27, 4, 0.9), ITEM_RAMPS.wood, lin(4, 28, 27, 4, 0.4, 0.85), { rim: 0 });
  k.fill(stroke(4, 28, 10, 22, 1.6), ITEM_RAMPS.darkLeather, 0.6, { rim: 0.06 });
  k.fill(ellipse(12, 23, 2.6, 2.6), ITEM_RAMPS.brass, sphere(11, 22, 2.6, 2.6, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(path([[27, 4], [28, 12], [27, 19], [25.5, 22]], 0.35), ITEM_RAMPS.silkWhite, 0.8, { rim: 0 });
  k.fill(path([[25.5, 22], [24, 25], [25.5, 26.5], [27, 25]], 0.45), ITEM_RAMPS.steel, 0.9, { rim: 0 });
  void seed;
  return k.picture();
}
/** An iron skillet and its long handle. */
export function skillet({ seed }) {
  const k = canvas(34, 24);
  k.fill(stroke(19, 12, 31, 5, 1.4), ITEM_RAMPS.iron, lin(19, 12, 31, 5, 0.45, 0.75), { rim: 0.08 });
  k.fill(ellipse(11, 14, 9, 6), ITEM_RAMPS.iron, lin(2, 8, 20, 20, 0.7, 0.25), { rim: 0.08, seam: true });
  k.fill(ellipse(11, 13.4, 7.2, 4.4), ITEM_RAMPS.iron, rough(0.28, seed, 0.06, 8), { rim: -0.1 });
  return k.picture();
}
/** A campfire: logs crossed on a ring of stones, flames up out of them. */
export function campfire({ seed }) {
  const k = canvas(32, 30);
  for (const [x, y] of [[5, 24], [10, 26], [16, 27], [22, 26], [27, 24], [8, 21], [24, 21]])
    k.fill(lump(x, y, 2.6, 2, seed + x, 0.2), ITEM_RAMPS.rock, sphere(x - 0.5, y - 0.5, 2.6, 2.2, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(stroke(7, 24, 25, 17, 1.8), ITEM_RAMPS.barkOak, cyl(7, 24, 25, 17, 1.8, 0.5, 0.45), { rim: 0.04, seam: true });
  k.fill(stroke(25, 24, 7, 17, 1.8), ITEM_RAMPS.barkPine, cyl(25, 24, 7, 17, 1.8, 0.5, 0.45), { rim: 0.04, seam: true });
  flame(k, 16, 17, 12, 4.4);
  flame(k, 12, 18, 7, 2.4);
  flame(k, 20, 18, 8, 2.4);
  return k.picture();
}
/** A smith's repair kit: a wooden box, a hammer across its lid, files beside. */
export function repairKit({ seed }) {
  const k = canvas(32, 28);
  k.fill(polygon([[4, 14], [20, 10], [28, 14], [12, 18]]), ITEM_RAMPS.oak, 0.78, { rim: 0.04 });
  k.fill(polygon([[4, 14], [12, 18], [12, 25], [4, 21]]), ITEM_RAMPS.oak, 0.4, { rim: 0.04 });
  k.fill(polygon([[12, 18], [28, 14], [28, 21], [12, 25]]), ITEM_RAMPS.oak, 0.58, { rim: 0.04 });
  k.fill(rect(18, 18.4, 22, 20.4, 0.4), ITEM_RAMPS.brass, 0.8, { rim: 0, seam: true });
  k.fill(stroke(8, 15, 21, 6, 0.9), ITEM_RAMPS.wood, 0.6, { rim: 0 });
  k.fill(polygon([[18.4, 3.4], [24, 5.6], [22.6, 9], [17, 6.8]]), ITEM_RAMPS.steel, lin(18, 3, 23, 9, 0.95, 0.35), { rim: 0.06, seam: true });
  k.fill(stroke(9, 11, 18, 13, 0.6), ITEM_RAMPS.iron, 0.7, { rim: 0 });
  void seed;
  return k.picture();
}
/** A wagon-mender's kit: a spoked wheel, a mallet leaned on it. */
export function wheelKit({ seed }) {
  const k = canvas(32, 32);
  const [centreX, centreY] = [13, 15];
  k.fill(cutOut(ellipse(centreX, centreY, 11, 11), ellipse(centreX, centreY, 8.6, 8.6)), ITEM_RAMPS.wood, plus(sphere(centreX, centreY, 11, 11, 0.5, 0.45), bands(1, 1, 3, 0, 0.06)), { rim: 0.1 });
  k.fill(cutOut(ellipse(centreX, centreY, 11, 11), ellipse(centreX, centreY, 10, 10)), ITEM_RAMPS.iron, 0.55, { rim: 0 });
  for (let i = 0; i < 6; i++) {
    const a = (i / 6) * Math.PI * 2 + 0.3;
    k.fill(stroke(centreX, centreY, centreX + Math.cos(a) * 9, centreY + Math.sin(a) * 9, 0.9), ITEM_RAMPS.wood, 0.6, { rim: 0.08 });
  }
  k.fill(ellipse(centreX, centreY, 2.6, 2.6), ITEM_RAMPS.iron, sphere(centreX - 0.5, centreY - 0.5, 2.6, 2.6, 0.5, 0.5), { rim: 0.06, seam: true });
  k.fill(stroke(18, 29, 26, 17, 0.9), ITEM_RAMPS.oak, 0.65, { rim: 0, seam: true });
  k.fill(polygon([[22, 13], [28, 10], [31, 16], [25, 19]]), ITEM_RAMPS.oak, lin(22, 10, 31, 19, 0.85, 0.35), { rim: 0.08, seam: true });
  void seed;
  return k.picture();
}
/** Hand wraps: two rolls of linen strip, each wound tight, and a loose end run out across the ground. */
export function wraps({ seed }) {
  const k = canvas(32, 26);
  k.fill(path([[14, 18], [20, 21], [27, 20], [30, 23]], 1.6), ITEM_RAMPS.linen, plus(0.62, bands(1, 0, 3, 0, 0.08)), { rim: 0.1 });
  for (const [x, y] of [[9, 16], [17, 11]]) {
    k.fill(stroke(x - 3, y + 2, x + 3, y - 2, 4.4), ITEM_RAMPS.linen, cyl(x - 3, y + 2, x + 3, y - 2, 4.4, 0.5, 0.5), { rim: 0.06, seam: true });
    k.fill(intersect(stroke(x - 3, y + 2, x + 3, y - 2, 4.4), stroke(x - 1, y + 0.6, x + 1, y - 0.6, 4.4)), ITEM_RAMPS.linen, cyl(x - 3, y + 2, x + 3, y - 2, 4.4, 0.4, 0.4), { rim: 0 });
    k.fill(ellipse(x + 3, y - 2, 2.4, 4.4, -0.6), ITEM_RAMPS.linen, rings(x + 3, y - 2, 1, 0.55, 0.3), { rim: 0, seam: true });
  }
  void seed;
  return k.picture();
}
/** A thick candle on a dish, lit. */
export function candle({ seed }) {
  const k = canvas(24, 32);
  k.fill(ellipse(12, 27, 9, 3), ITEM_RAMPS.brass, lin(3, 24, 21, 30, 0.85, 0.35), { rim: 0.06 });
  k.fill(union(rect(8, 13, 16, 27), ellipse(12, 27, 4, 1.4)), ITEM_RAMPS.candle, lin(8, 0, 16, 0, 0.9, 0.35), { rim: 0.06, seam: true });
  k.fill(ellipse(12, 13, 4, 1.4), ITEM_RAMPS.candle, 0.95, { rim: 0, seam: true });
  k.fill(stroke(9, 14, 9, 18, 0.6), ITEM_RAMPS.candle, 1, { rim: 0 });
  k.fill(stroke(12, 12, 12, 10, 0.4), ITEM_RAMPS.ink, 0.5, { rim: 0 });
  flame(k, 12, 8, 5, 1.6);
  void seed;
  return k.picture();
}

// ── papers and books ────────────────────────────────────────────────

/** A book: its cover, the page edges along the fore-edge, a sigil set in the cover. */
export function book({ cover, sigil = null, clasp = false, cards = false, seed }) {
  const k = canvas(30, 30);
  k.fill(polygon([[6, 9], [22, 5], [26, 20], [10, 25]]), ITEM_RAMPS.parchment, plus(0.75, bands(0, 1, 1, 0, 0.1)), { rim: 0 });
  const front = polygon([[4, 8], [20, 4], [24, 19], [8, 24]]);
  k.fill(front, ITEM_RAMPS[cover], rough(lin(4, 4, 24, 24, 0.75, 0.3), seed, 0.05, 6), { rim: 0.12 });
  k.fill(intersect(front, stroke(5.4, 8.4, 9.4, 23.4, 1)), ITEM_RAMPS[cover], 0.12, { rim: 0 });
  if (sigil === 'swirl') {
    for (let i = 0; i < 18; i++) {
      const a = i * 0.7,
        reach = 0.4 + i * 0.22;
      k.dot(Math.round(14.5 + Math.cos(a) * reach), Math.round(14 + Math.sin(a) * reach * 0.9), ITEM_RAMPS.portal, 0.85 + (i % 2) * 0.15);
    }
  } else if (sigil) k.fill(intersect(front, ellipse(14.5, 14, 3.4, 3.4)), ITEM_RAMPS[sigil], sphere(14, 13.4, 3.4, 3.4, 0.55, 0.5), { rim: 0, seam: true });
  if (clasp) k.fill(rect(21, 11, 26, 13.6, 0.6), ITEM_RAMPS.brass, 0.8, { rim: 0, seam: true });
  if (cards)
    for (const [x, y] of [[23, 6], [25, 9]]) k.fill(polygon([[x, y], [x + 4, y - 1], [x + 5, y + 3], [x + 1, y + 4]]), ITEM_RAMPS.parchment, 0.95, { rim: 0, seam: true });
  return k.picture();
}
/** A chart: parchment curled at both ends, a dotted way across it and an X at its end. */
export function chart({ seed }) {
  const k = canvas(34, 28);
  const sheet = polygon([[6, 8], [28, 5], [29, 21], [7, 24]]);
  k.fill(sheet, ITEM_RAMPS.parchment, rough(0.72, seed, 0.08, 6), { rim: 0.04 });
  k.fill(stroke(6, 8, 7, 24, 2), ITEM_RAMPS.parchment, cyl(6, 8, 7, 24, 2, 0.5, 0.5), { rim: 0.04, seam: true });
  k.fill(stroke(28, 5, 29, 21, 2), ITEM_RAMPS.parchment, cyl(28, 5, 29, 21, 2, 0.5, 0.5), { rim: 0.04, seam: true });
  k.fill(intersect(sheet, lump(14, 15, 5, 4, seed, 0.3)), ITEM_RAMPS.green, 0.45, { rim: 0 });
  for (const [x, y] of [[11, 18], [13, 17], [15, 15], [17, 13], [19, 12], [21, 12]]) k.dot(x, y, ITEM_RAMPS.ink, 0.2);
  k.fill(union(stroke(22, 9, 25, 12, 0.55), stroke(22, 12, 25, 9, 0.55)), ITEM_RAMPS.waxRed, 0.75, { rim: 0 });
  return k.picture();
}
/** A sheet of music: the five lines of its staff and the notes on them. */
export function musicSheet({ seed }) {
  const k = canvas(30, 32);
  const sheet = polygon([[5, 5], [24, 3], [26, 27], [7, 29]]);
  k.fill(sheet, ITEM_RAMPS.parchment, rough(lin(5, 3, 26, 29, 0.85, 0.6), seed, 0.05, 6), { rim: 0.06 });
  for (const y0 of [8, 18])
    for (let line = 0; line < 5; line++) k.fill(intersect(sheet, stroke(7, y0 + line * 1.6, 24, y0 + line * 1.6 - 1.4, 0.3)), ITEM_RAMPS.ink, 0.6, { rim: 0 });
  const random = rng(seed);
  for (const y0 of [8, 18])
    for (let n = 0; n < 4; n++) {
      const x = 9 + n * 4 + Math.floor(random() * 2),
        y = Math.round(y0 + 1 + random() * 4 - n * 0.35);
      k.dot(x, y, ITEM_RAMPS.ink, 0);
      k.dot(x + 1, y, ITEM_RAMPS.ink, 0);
      k.fill(stroke(x + 1.5, y, x + 1.5, y - 3.4, 0.3), ITEM_RAMPS.ink, 0, { rim: 0 });
    }
  return k.picture();
}
/** A playing card turned on its corner, its back's pattern. */
export function card({ seed }) {
  const k = canvas(26, 30);
  const cardShape = polygon([[6, 6], [18, 3], [22, 24], [10, 27]]);
  k.fill(cardShape, ITEM_RAMPS.parchment, 0.95, { rim: 0.04 });
  const back = polygon([[7.6, 7], [17, 4.6], [20.6, 23], [11, 25.4]]);
  k.fill(back, ITEM_RAMPS.cardBack, plus(0.45, (x, y) => ((Math.floor((x + y) / 2.4) + Math.floor((x - y + 40) / 2.4)) % 2 ? 0.12 : -0.12)), { rim: 0 });
  k.fill(intersect(back, ellipse(14, 15, 3, 4, 0.25)), ITEM_RAMPS.gold, sphere(13.6, 14.4, 3, 4, 0.55, 0.45), { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A pack of cards in its paper wrap, sealed, the top cards fanned out of it. */
export function cardPack({ seed }) {
  const k = canvas(30, 30);
  for (const [i, a] of [[0, -0.5], [1, -0.2], [2, 0.12]].map(([i, a]) => [i, a])) {
    const centreX = 13 + i * 2,
      centreY = 9;
    k.fill(ellipse(centreX, centreY, 3, 5, a), ITEM_RAMPS.cardBack, 0.55 + i * 0.1, { rim: 0.1, seam: true });
  }
  const wrap = rect(5, 11, 25, 27, 1);
  k.fill(wrap, ITEM_RAMPS.parchment, plus(lin(5, 11, 25, 27, 0.85, 0.45), bands(1, 0.1, 5, 0, 0.05)), { rim: 0.08, seam: true });
  k.fill(intersect(wrap, rect(5, 17, 25, 20)), ITEM_RAMPS.cardBack, 0.6, { rim: 0 });
  k.fill(ellipse(15, 18.5, 3, 3), ITEM_RAMPS.waxRed, sphere(14.5, 18, 3, 3, 0.55, 0.5), { rim: 0.06, seam: true });
  void seed;
  return k.picture();
}
/** A rolled deed: the scroll tied with a ribbon, its seal hung from it. */
export function deed({ seed }) {
  const k = canvas(32, 28);
  const roll = stroke(5, 18, 26, 8, 3.6);
  k.fill(roll, ITEM_RAMPS.parchment, plus(cyl(5, 18, 26, 8, 3.6, 0.5, 0.5), rough(0, seed, 0.04, 6)), { rim: 0.06 });
  k.fill(ellipse(26, 8, 2, 3.6, -0.44), ITEM_RAMPS.parchment, rings(26, 8, 0.9, 0.5, 0.25), { rim: 0, seam: true });
  k.fill(intersect(roll, stroke(14, 9, 17, 17, 0.9)), ITEM_RAMPS.silkRed, 0.6, { rim: 0 });
  k.fill(path([[16, 16], [15, 21], [17, 24]], 0.7), ITEM_RAMPS.silkRed, 0.45, { rim: 0 });
  k.fill(ellipse(18.4, 22.6, 2.8, 2.8), ITEM_RAMPS.waxRed, sphere(18, 22, 2.8, 2.8, 0.55, 0.5), { rim: 0.06, seam: true });
  return k.picture();
}
/** A boat's parts: curved hull ribs stacked, an oar laid across them. */
export function boatParts({ seed }) {
  const k = canvas(34, 30);
  for (const [i, baseY] of [[0, 25], [1, 20], [2, 15]]) {
    const rib = intersect(cutOut(ellipse(16, baseY + 6, 14, 10), ellipse(16, baseY + 8, 13, 9.4)), (x, y) => y <= baseY + 5);
    k.fill(rib, ITEM_RAMPS.oak, plus(lin(2, 0, 30, 0, 0.75 - i * 0.05, 0.35), bands(1, 0, 2.6, 0, 0.06)), { rim: 0.1, seam: true });
  }
  k.fill(stroke(7, 27, 27, 6, 0.9), ITEM_RAMPS.pine, 0.8, { rim: 0, seam: true });
  k.fill(ellipse(28, 4.6, 2.4, 4, 0.76), ITEM_RAMPS.pine, lin(25, 1, 30, 8, 0.95, 0.45), { rim: 0.06, seam: true });
  k.fill(intersect(stroke(7, 27, 27, 6, 3), stroke(10, 21, 22, 21, 0.7)), ITEM_RAMPS.rope, 0.55, { rim: 0 });
  void seed;
  return k.picture();
}

// ── stones of power, keepsakes ──────────────────────────────────────

/** A coal of the Deadlands: black stone split by glowing cracks. */
export function deadlandsEmber({ seed }) {
  const k = canvas(30, 26);
  const body = lump(15, 14, 10, 8, seed, 0.25);
  k.fill(body, ITEM_RAMPS.charcoal, rough(sphere(14, 12, 10, 8, 0.45, 0.5), seed, 0.08, 6), { rim: 0.14 });
  const cracks = intersect(body, cutOut(noiseMask(seed, 0.43, 5, 30, 26), noiseMask(seed, 0.55, 5, 30, 26)));
  k.fill(cracks, ITEM_RAMPS.ember, sphere(15, 15, 9, 7, 0.75, 0.3), { rim: 0 });
  glints(k, cracks, ITEM_RAMPS.ember, seed + 1, 3, 30, 26);
  return k.picture();
}
/** A crystal: one long prism with its point, or a cluster of them on a rock. */
export function crystal({ ramp, count = 1, seed, base = null }) {
  const k = canvas(30, 32);
  const random = rng(seed);
  const prisms = count === 1 ? [[15, 28, 0.25, 22, 3.6]] : [[15, 28, 0.05, 22, 3.6], [9, 28, -0.45, 15, 2.6], [21, 28, 0.5, 16, 2.8]];
  if (base) k.fill(lump(15, 28, 10, 3.4, seed, 0.25), ITEM_RAMPS[base], sphere(14, 27, 10, 4, 0.5, 0.45), { rim: 0.1 });
  for (const [x, y, a, len, w] of prisms) {
    const dx = Math.sin(a),
      dy = -Math.cos(a);
    const px = -dy,
      py = dx;
    const tip = [x + dx * len, y + dy * len];
    const shoulder = [x + dx * (len - w * 1.4), y + dy * (len - w * 1.4)];
    const left = polygon([[x - px * w, y - py * w], [shoulder[0] - px * w, shoulder[1] - py * w], tip, [x, y]]);
    const right = polygon([[x, y], tip, [shoulder[0] + px * w, shoulder[1] + py * w], [x + px * w, y + py * w]]);
    k.fill(union(left, right), ITEM_RAMPS[ramp], 0.5, { rim: 0, seam: true });
    k.fill(left, ITEM_RAMPS[ramp], 0.92 - random() * 0.1, { rim: 0 });
    k.fill(right, ITEM_RAMPS[ramp], 0.42, { rim: 0 });
    k.fill(stroke(x - px * w * 0.4, y - py * w * 0.4, shoulder[0] - px * w * 0.4, shoulder[1] - py * w * 0.4, 0.4), ITEM_RAMPS[ramp], 1, { rim: 0 });
  }
  return k.picture({ outline: ITEM_RAMPS[ramp][0] });
}
/** A portal stone: smooth, oval, a swirl of violet light in it. */
export function portalStone({ seed }) {
  const k = canvas(28, 24);
  const body = ellipse(14, 12, 10, 8);
  k.fill(body, ITEM_RAMPS.darkRock, sphere(13, 11, 10, 8, 0.5, 0.55), { rim: 0.06 });
  for (let i = 0; i < 26; i++) {
    const a = i * 0.55,
      reach = 0.3 + i * 0.24;
    k.dot(Math.round(14 + Math.cos(a) * reach * 1.2), Math.round(12 + Math.sin(a) * reach * 0.9), ITEM_RAMPS.portal, 0.55 + (i / 26) * 0.45);
  }
  k.dot(14, 12, ITEM_RAMPS.portal, 1);
  void seed;
  return k.picture();
}
/** A radiant stone: a white-gold gem in a ring of light. */
export function radiantStone({ seed }) {
  const k = canvas(30, 30);
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2;
    const length = i % 2 ? 9 : 13;
    k.fill(stroke(15 + Math.cos(a) * 6, 15 + Math.sin(a) * 6, 15 + Math.cos(a) * length, 15 + Math.sin(a) * length, 0.6), ITEM_RAMPS.varla, 0.75, { rim: 0 });
  }
  const gem = polygon([[15, 7], [22, 12], [20, 21], [10, 21], [8, 12]]);
  k.fill(gem, ITEM_RAMPS.varla, sphere(14, 13, 8, 8, 0.55, 0.5), { rim: 0 });
  k.fill(polygon([[15, 7], [22, 12], [15, 14], [8, 12]]), ITEM_RAMPS.varla, 1, { rim: 0 });
  k.fill(polygon([[15, 14], [20, 21], [10, 21]]), ITEM_RAMPS.varla, 0.5, { rim: 0 });
  void seed;
  return k.picture({ outline: ITEM_RAMPS.varla[0] });
}
/** A locket on its chain, closed, a stone set in its lid. */
export function locket({ seed }) {
  const k = canvas(28, 30);
  for (let i = 0; i < 14; i++) {
    const a = Math.PI * (0.05 + (i / 13) * 0.9);
    k.dot(Math.round(14 + Math.cos(a) * 9), Math.round(13 - Math.sin(a) * 10), ITEM_RAMPS.silver, i % 2 ? 0.95 : 0.55);
  }
  k.fill(ellipse(14, 20, 6.4, 7), ITEM_RAMPS.silver, sphere(13, 18.6, 6.4, 7, 0.5, 0.55), { rim: 0.06 });
  k.fill(cutOut(ellipse(14, 20, 5, 5.6), ellipse(14, 20, 4.2, 4.8)), ITEM_RAMPS.silver, 0.25, { rim: 0 });
  k.fill(ellipse(14, 20, 1.8, 2), ITEM_RAMPS.ruby, sphere(13.5, 19.5, 1.8, 2, 0.55, 0.5), { rim: 0, seam: true });
  k.fill(ellipse(14, 12.8, 1.4, 1.2), ITEM_RAMPS.silver, 0.7, { rim: 0, seam: true });
  void seed;
  return k.picture();
}
/** A burial urn: its belly, its lid with a knob, a band of pattern round it. */
export function urn({ seed }) {
  const k = canvas(26, 32);
  const body = union(ellipse(13, 19, 8, 9), rect(9, 26, 17, 30, 1));
  k.fill(body, ITEM_RAMPS.ceramic, sphere(11, 17, 9.4, 10, 0.5, 0.5), { rim: 0.08 });
  k.fill(intersect(body, rect(4, 16, 22, 19)), ITEM_RAMPS.ink, plus(0.6, bands(1, 0, 2, 0, 0.6)), { rim: 0 });
  k.fill(union(intersect(ellipse(13, 10.6, 6, 3.4), (x, y) => y <= 11), rect(7, 10.6, 19, 12)), ITEM_RAMPS.ceramic, sphere(12, 10, 6, 4, 0.55, 0.45), { rim: 0.08, seam: true });
  k.fill(ellipse(13, 6.4, 1.8, 1.6), ITEM_RAMPS.ceramic, 0.8, { rim: 0.06, seam: true });
  void seed;
  return k.picture();
}
