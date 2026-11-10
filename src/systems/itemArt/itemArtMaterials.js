// @ts-check
// The new items' materials painted: ores and stone, ingots, logs and boards, hides, shells and cloth. Each painter takes
// its spec's words and answers a picture (itemArtKit.js canvas.picture); the spec makes each item its own.
import { rng } from '../../world/superDungeon/sdPixelKit.js';
import {
  canvas,
  ellipse,
  rect,
  polygon,
  stroke,
  union,
  intersect,
  cutOut,
  lump,
  noiseMask,
  sphere,
  cyl,
  lin,
  rough,
  rings,
  bands,
  plus,
  path,
} from './itemArtKit.js';
import { ITEM_RAMPS } from './itemArtRamps.js';

/** @typedef {import('./itemArtKit.js').Canvas} Canvas */
/** @typedef {[number, number]} Pt */

/** `n` texels inside `shape`, picked by the seed: where glints and flecks go. */
function inside(shape, seed, n, w = 32, height = 32) {
  const random = rng(seed);
  const out = [];
  for (let i = 0; i < 400 && out.length < n; i++) {
    const x = Math.floor(random() * w),
      y = Math.floor(random() * height);
    if (shape(x + 0.5, y + 0.5)) out.push([x, y]);
  }
  return out;
}
const add = (a, b) => /** @type {Pt} */ ([a[0] + b[0], a[1] + b[1]]);

// ── ores and stone ───────────────────────────────────────────────────

/**
 * A lump of rock with its ore in it. `vein` the ore's ramp; `crystals` small prisms of it standing out of the top;
 * `glassy` a chunk broken in planes, as volcanic glass is.
 */
export function ore({ rock, vein, seed, fleck = 0.6, crystals = 0, glassy = false, glints = 4 }) {
  const k = canvas(32, 32);
  const body = glassy
    ? polygon([
        [5, 22],
        [8, 13],
        [15, 9],
        [24, 10],
        [28, 18],
        [24, 24],
        [12, 25],
      ])
    : union(lump(15, 18, 10, 7, seed, 0.3, 0.85), lump(21, 14.5, 5.5, 4.5, seed + 7, 0.3));
  const lit = sphere(16, 15, 12, 9, 0.5, 0.5);
  if (glassy) {
    k.fill(body, ITEM_RAMPS[rock], rough(lit, seed, 0.06, 4), { rim: 0.2 });
    const planes = [
      polygon([
        [8, 13],
        [15, 9],
        [17, 15],
        [10, 18],
      ]),
      polygon([
        [17, 15],
        [24, 10],
        [28, 18],
        [20, 20],
      ]),
    ];
    planes.forEach((plane, i) => k.fill(intersect(body, plane), ITEM_RAMPS[rock], i ? 0.62 : 0.86, { rim: 0.1 }));
  } else k.fill(body, ITEM_RAMPS[rock], rough(lit, seed, 0.14, 5));
  const veins = intersect(body, noiseMask(seed + 3, fleck, 5));
  k.fill(veins, ITEM_RAMPS[vein], rough(sphere(16, 15, 12, 9, 0.6, 0.45), seed + 1, 0.14, 7), { rim: 0.12 });
  const random = rng(seed + 5);
  for (let i = 0; i < crystals; i++) {
    const x = 10 + i * 5 + random() * 2,
      top = 6 + random() * 3,
      base = 13 + random() * 2;
    const prism = polygon([
      [x - 1.6, base],
      [x - 1.4, top + 1.5],
      [x, top],
      [x + 1.4, top + 1.5],
      [x + 1.6, base],
    ]);
    k.fill(prism, ITEM_RAMPS[vein], lin(x - 1.6, 0, x + 1.6, 0, 0.95, 0.4), { rim: 0.08, seam: true });
  }
  for (const [x, y] of inside(veins, seed + 9, glints)) k.dot(x, y, ITEM_RAMPS[vein], 1);
  return k.picture();
}

/** Scrap of a fallen machine: a toothed wheel over a bent bar and a rivet plate. */
export function scrap({ metal, seed }) {
  const k = canvas(32, 32);
  k.fill(path([[5, 22], [14, 19], [19, 23], [27, 18]], 1.6), ITEM_RAMPS[metal], 0.45, { rim: 0.2 });
  k.fill(rect(17, 8, 26, 15, 1), ITEM_RAMPS.iron, lin(17, 8, 26, 15, 0.8, 0.35));
  for (const [x, y] of [[19, 10], [24, 10], [19, 13], [24, 13]]) k.dot(x, y, ITEM_RAMPS.iron, 1);
  const teeth = [];
  for (let i = 0; i < 16; i++) {
    const a = (i / 16) * Math.PI * 2,
      reach = i % 2 ? 6.4 : 5.1;
    teeth.push(/** @type {Pt} */ ([12 + Math.cos(a) * reach, 15 + Math.sin(a) * reach]));
  }
  const wheel = cutOut(polygon(teeth), ellipse(12, 15, 1.9, 1.9));
  k.fill(wheel, ITEM_RAMPS[metal], rough(sphere(12, 15, 7, 7, 0.55, 0.45), seed, 0.08, 6), { seam: true });
  k.fill(cutOut(ellipse(12, 15, 3.6, 3.6), ellipse(12, 15, 1.9, 1.9)), ITEM_RAMPS[metal], 0.3, { rim: 0.1 });
  return k.picture();
}

/** A lump of rough stone off the face. */
export function stoneLump({ rock, seed }) {
  const k = canvas(32, 32);
  const body = union(lump(15, 18, 11, 7.5, seed, 0.34, 0.8), lump(10, 15, 5, 4, seed + 2, 0.3));
  k.fill(body, ITEM_RAMPS[rock], rough(sphere(14, 15, 13, 10, 0.5, 0.55), seed, 0.16, 6), { rim: 0.18 });
  k.fill(intersect(body, cutOut(noiseMask(seed + 1, 0.7, 7), noiseMask(seed + 2, 0.75, 7))), ITEM_RAMPS[rock], 0.15, { rim: 0 });
  return k.picture();
}

/** A block in three faces, seen from the front, above and right: top, front, right. */
function block(k, origin, w, height, depth, ramp, { top = 0.85, front = 0.5, side = 0.26, seam = false } = {}) {
  const [x, y] = origin,
    dx = depth * 0.75,
    dy = depth * 0.55;
  const frontFace = polygon([
    [x, y],
    [x + w, y],
    [x + w, y + height],
    [x, y + height],
  ]);
  const topFace = polygon([
    [x, y],
    [x + dx, y - dy],
    [x + w + dx, y - dy],
    [x + w, y],
  ]);
  const sideFace = polygon([
    [x + w, y],
    [x + w + dx, y - dy],
    [x + w + dx, y + height - dy],
    [x + w, y + height],
  ]);
  k.fill(topFace, ramp, top, { rim: 0.06, seam });
  k.fill(frontFace, ramp, typeof front === 'number' ? lin(x, y, x, y + height, front + 0.08, front - 0.1) : front, {
    rim: 0.06,
    seam,
  });
  k.fill(sideFace, ramp, side, { rim: 0.04, seam });
  return { F: frontFace, T: topFace, S: sideFace };
}

/** A dressed block, its faces worked with the chisel. */
export function cutStone({ rock, seed }) {
  const k = canvas(32, 32);
  const { F: frontFace, T: topFace } = block(k, [5, 12], 16, 11, 9, ITEM_RAMPS[rock]);
  k.fill(intersect(frontFace, noiseMask(seed, 0.68, 8)), ITEM_RAMPS[rock], 0.3, { rim: 0 });
  k.fill(intersect(topFace, noiseMask(seed + 1, 0.7, 8)), ITEM_RAMPS[rock], 0.65, { rim: 0 });
  return k.picture();
}

/** A pail of mortar with the trowel stood in it. */
export function mortar({ seed }) {
  const k = canvas(32, 32);
  const pail = union(rect(8, 13, 24, 25, 1), ellipse(16, 25, 8, 2.2));
  k.fill(pail, ITEM_RAMPS.wood, plus(cyl(8, 19, 24, 19, 0, 0.5, 0), bands(1, 0, 4, 0, 0.12)), { rim: 0.12 });
  k.fill(rect(8, 16, 24, 17.4), ITEM_RAMPS.iron, 0.55, { rim: 0 });
  k.fill(rect(8, 22, 24, 23.4), ITEM_RAMPS.iron, 0.45, { rim: 0 });
  k.fill(ellipse(16, 13, 8, 2.6), ITEM_RAMPS.mortar, rough(0.62, seed, 0.15, 8), { seam: true });
  k.fill(polygon([[17, 5], [25, 5], [21, 12.5]]), ITEM_RAMPS.steel, lin(17, 5, 25, 12, 0.95, 0.4), { seam: true });
  k.fill(stroke(21, 5, 21.5, 1.5, 0.5), ITEM_RAMPS.iron, 0.5, { rim: 0 });
  k.fill(stroke(21.5, 1.5, 26, 0.5, 1), ITEM_RAMPS.wood, 0.6);
  return k.picture();
}

/** Lumps of charcoal, cracked across their grain. */
export function charcoal({ seed }) {
  const k = canvas(32, 32);
  const lumps = [
    [10, 20, 6, 4],
    [20, 21, 6.5, 4],
    [15, 15, 6, 4.5],
  ];
  lumps.forEach(([x, y, radiusX, radiusY], i) => {
    const shape = lump(x, y, radiusX, radiusY, seed + i, 0.18, 0.9);
    k.fill(shape, ITEM_RAMPS.charcoal, plus(sphere(x, y - 1, radiusX, radiusY, 0.5, 0.55), bands(1, 0, 2.2, 0, 0.12)), {
      rim: 0.2,
      seam: true,
    });
  });
  for (const [x, y] of [
    [13, 13],
    [8, 18],
    [18, 19],
  ])
    k.dot(x, y, ITEM_RAMPS.charcoal, 1);
  return k.picture();
}

/** Drops of resin bled onto a chip of bark. */
export function resin({ seed }) {
  const k = canvas(32, 32);
  const chip = polygon([
    [4, 20],
    [22, 12],
    [27, 16],
    [9, 25],
  ]);
  k.fill(chip, ITEM_RAMPS.barkPine, rough(lin(4, 12, 27, 25, 0.75, 0.3), seed, 0.18, 8), { rim: 0.12 });
  const drops = [
    [12, 17, 3.4, 3.8],
    [19, 14, 2.6, 3],
    [16, 21, 2, 2.2],
  ];
  for (const [x, y, radiusX, radiusY] of drops) {
    k.fill(ellipse(x, y, radiusX, radiusY), ITEM_RAMPS.amber, sphere(x, y, radiusX, radiusY, 0.55, 0.5), {
      rim: 0.06,
      seam: true,
    });
    k.dot(Math.floor(x - radiusX / 2), Math.floor(y - radiusY / 2), ITEM_RAMPS.amber, 1);
  }
  return k.picture();
}

// ── metal ────────────────────────────────────────────────────────────

/**
 * A cast bar on `k` at `o` (its front's bottom-left), `len` long: its top, its front and its end in three tones, the
 * edge between top and front lit, and the bar's own `mark` struck on its top.
 */
export function ingotOn(k, { metal, mark = null, len = 20, h: height = 7, d: depth = 7, slope = 3, o: origin = /** @type {Pt} */ ([4, 24]) }) {
  const ramp = ITEM_RAMPS[metal];
  const [x, y] = origin,
    dx = depth * 0.8,
    dy = depth * 0.6;
  const FBL = origin,
    FBR = add(origin, [len, 0]),
    FTR = add(origin, [len - slope, -height]),
    FTL = add(origin, [slope, -height]);
  const BTL = add(FTL, [dx, -dy]),
    BTR = add(FTR, [dx, -dy]),
    BBR = add(FBR, [dx, -dy]);
  const top = polygon([FTL, FTR, BTR, BTL]);
  k.fill(top, ramp, lin(x, y - height - dy, x + len, y - height, 0.92, 0.72), { rim: 0.04 });
  k.fill(polygon([FBL, FBR, FTR, FTL]), ramp, lin(x, y - height, x, y, 0.58, 0.32), { rim: 0.04 });
  k.fill(polygon([FBR, BBR, BTR, FTR]), ramp, 0.18, { rim: 0.02 });
  k.fill(stroke(FTL[0] + 0.5, FTL[1], FTR[0] - 0.5, FTR[1], 0.45), ramp, 1, { rim: 0 });
  const centreX = (FTL[0] + BTR[0]) / 2,
    centreY = (FTL[1] + BTR[1]) / 2;
  if (!mark) return;
  const dark = mark.ramp ? ITEM_RAMPS[mark.ramp] : ramp;
  const shade = mark.t ?? 0.15;
  const on = (shape) => k.fill(intersect(top, shape), dark, shade, { rim: 0 });
  switch (mark.kind) {
    case 'stamp':
      on(cutOut(rect(centreX - 3, centreY - 1.4, centreX + 3, centreY + 1.4), rect(centreX - 2, centreY - 0.5, centreX + 2, centreY + 0.5)));
      break;
    case 'groove':
      on(stroke(FTL[0] + 2, centreY + 0.5, BTR[0] - 3, centreY - 0.6, 0.5));
      break;
    case 'dots':
      for (const off of [-3, 0, 3]) on(ellipse(centreX + off, centreY - off * 0.15, 0.8, 0.8));
      break;
    case 'moon':
      on(cutOut(ellipse(centreX, centreY, 2.2, 1.8), ellipse(centreX + 1, centreY - 0.4, 1.9, 1.6)));
      break;
    case 'hammer':
      on(union(stroke(centreX - 2.5, centreY - 0.8, centreX + 2.5, centreY - 0.8, 0.6), stroke(centreX, centreY - 0.8, centreX + 0.6, centreY + 1.4, 0.5)));
      break;
    case 'rune':
      on(path([[centreX - 3, centreY + 1], [centreX - 1.5, centreY - 1.2], [centreX, centreY + 1], [centreX + 1.5, centreY - 1.2], [centreX + 3, centreY + 1]], 0.45));
      break;
    case 'star':
      on(union(stroke(centreX - 2.4, centreY, centreX + 2.4, centreY, 0.45), stroke(centreX, centreY - 1.6, centreX, centreY + 1.6, 0.45)));
      break;
    case 'cross':
      on(union(stroke(centreX - 2, centreY - 1.2, centreX + 2, centreY + 1.2, 0.45), stroke(centreX - 2, centreY + 1.2, centreX + 2, centreY - 1.2, 0.45)));
      break;
    case 'ring':
      on(cutOut(ellipse(centreX, centreY, 2, 1.5), ellipse(centreX, centreY, 1, 0.6)));
      break;
    case 'rust':
      for (const [px, py] of inside(top, len, 5)) k.dot(px, py, ITEM_RAMPS.rust, 0.6);
      for (const [px, py] of inside(polygon([FBL, FBR, FTR, FTL]), len + 1, 4)) k.dot(px, py, ITEM_RAMPS.rust, 0.3);
      break;
    case 'chevron':
      on(path([[centreX - 3, centreY - 1], [centreX, centreY + 1], [centreX + 3, centreY - 1]], 0.45));
      break;
  }
}
export function ingot(spec) {
  const k = canvas(32, 32);
  ingotOn(k, spec);
  return k.picture();
}
/** Bars stacked: two side by side and one laid over them (`pyramid`), or one on another (`two`). */
export function barStack({ metal, mark = null, rows = 'pyramid' }) {
  const k = canvas(40, 40);
  const bar = { metal, len: 17, h: 5, d: 5, slope: 2.5 };
  if (rows === 'pyramid') {
    ingotOn(k, { ...bar, o: [8, 30] });
    ingotOn(k, { ...bar, o: [4, 33] });
    ingotOn(k, { ...bar, o: [6, 26.5], mark });
  } else {
    ingotOn(k, { ...bar, len: 19, o: [4, 32] });
    ingotOn(k, { ...bar, len: 19, o: [7, 25.5], mark });
  }
  return k.picture();
}

// ── wood ─────────────────────────────────────────────────────────────

/**
 * A log lying across the picture, its cut end to the right: `bark` its bark's ramp and `pattern` its bark's habit,
 * `wood` the cut end's, `hw` its girth, `knot` a branch stub.
 */
export function log({ bark, wood, pattern, seed, hw: halfWidth = 5, len = 19, tilt = 0.36, knot = false, ringGap = 1.4 }) {
  const k = canvas(36, 32);
  const x0 = 5,
    y0 = 21,
    x1 = x0 + len,
    y1 = y0 - len * tilt;
  const ang = Math.atan2(y1 - y0, x1 - x0);
  const body = stroke(x0, y0, x1, y1, halfWidth);
  const px = -Math.sin(ang),
    py = Math.cos(ang);
  const barkRamp = ITEM_RAMPS[bark];
  const lit = cyl(x0, y0, x1, y1, halfWidth, 0.5, 0.5);
  if (pattern === 'fissure') k.fill(body, barkRamp, plus(rough(lit, seed, 0.1, 6), bands(px, py, 1.7, 0, 0.18)));
  else if (pattern === 'plates') k.fill(body, barkRamp, rough(lit, seed, 0.24, 9));
  else if (pattern === 'smooth') k.fill(body, barkRamp, rough(lit, seed, 0.06, 4));
  else k.fill(body, barkRamp, rough(lit, seed, 0.08, 5));
  if (pattern === 'lenticel') {
    const dash = intersect(body, (x, y) => Math.cos((((x - x0) * Math.cos(ang) + (y - y0) * Math.sin(ang)) / 2.6) * Math.PI * 2) > 0.8);
    k.fill(intersect(dash, noiseMask(seed + 4, 0.45, 8)), barkRamp, 0.12, { rim: 0 });
  }
  if (pattern === 'eyes') for (const [x, y] of inside(body, seed + 6, 7, 36, 32)) k.fill(ellipse(x + 0.5, y + 0.5, 1.6, 0.6, ang), ITEM_RAMPS.ink, 0.6, { rim: 0 });
  if (pattern === 'plates') k.fill(intersect(body, noiseMask(seed + 3, 0.68, 9)), barkRamp, 0.08, { rim: 0 });
  if (knot) {
    const knotX = x0 + len * 0.4 - px * halfWidth * 0.9,
      knotY = y0 - len * tilt * 0.4 - py * halfWidth * 0.9;
    k.fill(ellipse(knotX, knotY, 1.8, 1.5), barkRamp, 0.35, { rim: 0.2, seam: true });
    k.dot(Math.floor(knotX), Math.floor(knotY), ITEM_RAMPS[wood], 0.4);
  }
  k.fill(ellipse(x1, y1, halfWidth * 0.62, halfWidth * 1.02, ang), barkRamp, 0.25, { rim: 0 });
  k.fill(ellipse(x1, y1, halfWidth * 0.48, halfWidth * 0.84, ang), ITEM_RAMPS[wood], plus(rings(x1, y1, ringGap, 0.62, 0.2, 0.6), lin(x1 - 2, y1 - 3, x1 + 2, y1 + 3, 0.12, -0.12)), { rim: 0.06 });
  k.dot(Math.floor(x1), Math.floor(y1), ITEM_RAMPS[wood], 0.1);
  return k.picture();
}

/** A board on `k` lying flat: top face along its length, its front edge, its right end in rings. */
function boardOn(k, origin, len, wid, thickness, wood, { seam = false, grain = 1.7, seed = 1, flecks = 0, figure = null } = {}) {
  const woodRamp = ITEM_RAMPS[wood];
  const lengthStep = /** @type {Pt} */ ([len, -len * 0.1]),
    depthStep = /** @type {Pt} */ ([wid * 0.4, -wid * 0.62]),
    thickStep = /** @type {Pt} */ ([0, thickness]);
  const a = origin,
    b = add(origin, lengthStep),
    farCorner = add(b, depthStep),
    nearCorner = add(origin, depthStep);
  const top = polygon([a, b, farCorner, nearCorner]);
  const n = Math.hypot(lengthStep[0], lengthStep[1]);
  const grainX = -lengthStep[1] / n,
    grainY = lengthStep[0] / n;
  const grainShade = plus(rough(lin(nearCorner[0], nearCorner[1], a[0], a[1], 0.86, 0.66), seed, 0.06, 6), bands(grainX, grainY, grain, 0, 0.11, seed));
  k.fill(top, woodRamp, grainShade, { rim: 0.05, seam });
  if (flecks) for (const [x, y] of inside(top, seed + 3, flecks, 36, 36)) k.dot(x, y, woodRamp, 0.98);
  if (figure) {
    const ribbon = bands(grainX, grainY, figure, 0, 1, seed);
    k.fill(intersect(top, (x, y) => ribbon(x, y) > 0.72), woodRamp, 0.42, { rim: 0 });
  }
  k.fill(polygon([a, b, add(b, thickStep), add(a, thickStep)]), woodRamp, lin(a[0], a[1], a[0], a[1] + thickness, 0.4, 0.25), { rim: 0, seam });
  const endX = (b[0] + farCorner[0]) / 2,
    endY = (b[1] + farCorner[1]) / 2 + thickness / 2;
  k.fill(polygon([b, farCorner, add(farCorner, thickStep), add(b, thickStep)]), woodRamp, rings(endX - 2, endY + 3, 1.3, 0.5, 0.16), { rim: 0, seam });
  return top;
}
/** Two sawn boards, the one laid square on the other. */
export function sawnBoards({ wood, seed, grain = 1.7, flecks = 0, knot = false, figure = null }) {
  const k = canvas(36, 36);
  boardOn(k, [3, 27], 21, 9, 3, wood, { seed, grain, flecks, figure });
  const top = boardOn(k, [5, 21.5], 21, 9, 3, wood, { seam: true, seed: seed + 1, grain, flecks, figure });
  if (knot) {
    k.fill(intersect(top, ellipse(14, 17.5, 1.7, 1.1, -0.1)), ITEM_RAMPS[wood], 0.12, { rim: 0 });
    k.dot(14, 17, ITEM_RAMPS[wood], 0.45);
  }
  return k.picture();
}
/** A quarter cut from the heart of a log: two split faces round a heart of dark rings. */
export function heartwood({ seed }) {
  const k = canvas(32, 32);
  const centreX = 9,
    centreY = 22;
  const wedge = intersect(ellipse(centreX, centreY, 17, 15), (x, y) => x >= centreX && y <= centreY);
  k.fill(wedge, ITEM_RAMPS.heartwood, plus(rings(centreX, centreY, 2.2, 0.55, 0.22), lin(centreX, centreY - 15, centreX + 17, centreY, 0.15, -0.15)), {
    rim: 0.1,
  });
  k.fill(intersect(wedge, cutOut(ellipse(centreX, centreY, 17, 15), ellipse(centreX, centreY, 15, 13))), ITEM_RAMPS.barkMahogany, 0.4, { rim: 0 });
  k.fill(intersect(wedge, ellipse(centreX, centreY, 5, 4.4)), ITEM_RAMPS.heartwood, rings(centreX, centreY, 1.3, 0.3, 0.25), { rim: 0 });
  k.fill(polygon([[centreX, centreY], [centreX + 17, centreY], [centreX + 19, centreY + 3], [centreX + 2, centreY + 3]]), ITEM_RAMPS.oak, rough(0.45, seed, 0.1), {
    seam: true,
  });
  return k.picture();
}

// ── hides ────────────────────────────────────────────────────────────

/**
 * A pelt stretched flat: body, four legs, a head with its ears and a tail. `fur` its ramp, `pattern` stripes, a spine,
 * a pale belly or none, `size` its scale against a wolf's.
 */
export function pelt({ fur, seed, pattern = null, size = 1, tail = 'brush', ears = true, belly = null, over = null }) {
  const k = canvas(36, 36);
  const scale = size,
    centreX = 18,
    centreY = 19;
  const legs = [
    [-1, -1],
    [1, -1],
    [-1, 1],
    [1, 1],
  ].map(([sideX, sideY]) => stroke(centreX + sideX * 4 * scale, centreY + sideY * 5 * scale, centreX + sideX * 10.5 * scale, centreY + sideY * 8.5 * scale, 2.1 * scale));
  const head = union(ellipse(centreX, centreY - 9.5 * scale, 3.4 * scale, 3.2 * scale), ears ? union(ellipse(centreX - 2.8 * scale, centreY - 12 * scale, 1.3 * scale, 1.5 * scale), ellipse(centreX + 2.8 * scale, centreY - 12 * scale, 1.3 * scale, 1.5 * scale)) : () => false);
  const tails = {
    brush: stroke(centreX, centreY + 9 * scale, centreX + 1.5 * scale, centreY + 14.5 * scale, 1.7 * scale),
    thin: path([[centreX, centreY + 8 * scale], [centreX + 2 * scale, centreY + 12 * scale], [centreX + 5 * scale, centreY + 14 * scale]], 0.6),
    stub: stroke(centreX, centreY + 8 * scale, centreX, centreY + 10 * scale, 1.1 * scale),
  };
  const body = union(ellipse(centreX, centreY, 6.2 * scale, 8.6 * scale), ...legs, head, tails[tail] ?? (() => false));
  const furRamp = ITEM_RAMPS[fur];
  k.fill(body, furRamp, rough(sphere(centreX, centreY, 12 * scale, 13 * scale, 0.5, 0.3), seed, 0.2, 10), { rim: 0.14 });
  if (belly) k.fill(intersect(body, ellipse(centreX, centreY + 1, 3.4 * scale, 6 * scale)), ITEM_RAMPS[belly], rough(0.6, seed + 1, 0.15, 10), { rim: 0 });
  if (pattern === 'stripes') {
    const stripe = (x, y) =>
      Math.abs(x - centreX) > 1.3 * scale && Math.cos(((y + Math.sin(x * 0.8 + seed) * 1.3) / (3.2 * scale)) * Math.PI * 2) > 0.5;
    k.fill(intersect(body, stripe), ITEM_RAMPS.black, 0.45, { rim: 0 });
  }
  if (pattern === 'spine') k.fill(intersect(body, rect(centreX - 1.4 * scale, centreY - 12 * scale, centreX + 1.4 * scale, centreY + 9 * scale)), furRamp, rough(0.1, seed + 2, 0.1, 10), { rim: 0 });
  if (over) k.fill(intersect(body, noiseMask(seed + 5, over, 12, 36, 36)), furRamp, 0.92, { rim: 0 });
  return k.picture();
}
/** A bat's wing skinned and spread: a fan of leather between its finger bones, scalloped between them. */
export function batWing({ seed }) {
  const k = canvas(36, 32);
  const root = /** @type {Pt} */ ([6, 24]);
  const tips = /** @type {Pt[]} */ ([
    [12, 4],
    [22, 6],
    [30, 13],
    [31, 22],
  ]);
  const fan = polygon([root, ...tips, [24, 26]]);
  const scallops = union(ellipse(17.5, 6.5, 4.2, 2.8), ellipse(27, 10.4, 3.6, 2.6, 0.6), ellipse(31.6, 18, 2.3, 3.4), ellipse(27, 25.6, 4, 2.4));
  const skin = cutOut(fan, scallops);
  k.fill(skin, ITEM_RAMPS.batSkin, rough(lin(6, 6, 30, 26, 0.75, 0.3), seed, 0.1, 6), { rim: 0.1 });
  for (const tip of tips) k.fill(stroke(root[0], root[1], tip[0], tip[1], 0.55), ITEM_RAMPS.batSkin, 0.05, { rim: 0 });
  k.fill(stroke(root[0], root[1], 9, 22, 1.4), ITEM_RAMPS.batSkin, 0.15, { rim: 0 });
  return k.picture();
}
/** Silk in a hank: a long twisted loop, its turns lit across, a loose end trailing. */
export function skein({ ramp, seed, strand = true }) {
  const k = canvas(34, 32);
  const hank = union(ellipse(16, 16, 11.5, 4.6, -0.45), ellipse(5.6, 21, 2.6, 2.6), ellipse(26.4, 11, 2.6, 2.6));
  k.fill(hank, ITEM_RAMPS[ramp], plus(cyl(6, 21, 26, 11, 4.6, 0.5, 0.45), bands(1, 1.4, 1.9, 0, 0.16)), { rim: 0.1 });
  k.fill(ellipse(5.6, 21, 1.1, 1.1), ITEM_RAMPS[ramp], 0.1, { rim: 0 });
  k.fill(ellipse(26.4, 11, 1.1, 1.1), ITEM_RAMPS[ramp], 0.1, { rim: 0 });
  if (strand) k.fill(path([[27, 13], [29, 18], [26, 22], [29, 26]], 0.5), ITEM_RAMPS[ramp], 0.85, { rim: 0 });
  for (const [x, y] of inside(hank, seed, 3)) k.dot(x, y, ITEM_RAMPS[ramp], 1);
  return k.picture();
}
/** A scorpion's tail-piece: its segments along a curve, each smaller than the last, and the sting at its end. */
export function tailPiece({ ramp, seed }) {
  const k = canvas(34, 34);
  const segs = [
    [8, 26, 4.4],
    [12, 19, 4],
    [17, 13.5, 3.6],
    [23, 10.5, 3.2],
    [28, 11.5, 2.8],
  ];
  segs.forEach(([x, y, radius], i) =>
    k.fill(ellipse(x, y, radius, radius * 0.86), ITEM_RAMPS[ramp], plus(sphere(x - 0.6, y - 0.6, radius, radius, 0.55, 0.5), rough(0, seed + i, 0.05, 6)), {
      rim: 0.1,
      seam: true,
    }),
  );
  k.fill(path([[29.5, 13], [30.5, 17], [28.5, 20]], 1), ITEM_RAMPS[ramp], 0.85, { seam: true });
  return k.picture();
}
/** A shell plate off a sea-creature's back: broad, its front edge jagged, a ridge down its middle, ribs to the sides. */
export function shellPlate({ ramp, seed }) {
  const k = canvas(34, 32);
  const teeth = [];
  for (let i = 0; i <= 8; i++) teeth.push(/** @type {Pt} */ ([4 + i * 3.25, i % 2 ? 24 : 21.5]));
  const shell = intersect(ellipse(17, 19, 14, 13), polygon([[2, 4], [32, 4], ...teeth.reverse()]));
  const lit = plus(sphere(16, 15, 14, 11, 0.5, 0.55), rough(0, seed, 0.06, 6));
  k.fill(shell, ITEM_RAMPS[ramp], plus(lit, (x, y) => 0.12 * Math.cos(Math.atan2(y - 26, x - 17) * 9)), { rim: 0.12 });
  k.fill(intersect(shell, stroke(17, 7, 17, 23, 1)), ITEM_RAMPS[ramp], lin(17, 7, 17, 23, 1, 0.55), { rim: 0 });
  return k.picture();
}
/** A patch of fish skin: its scales laid in rows like tiles, each with its lower edge dark on the one beneath. */
export function scales({ ramp, seed }) {
  const k = canvas(34, 32);
  const patch = lump(17, 16, 12, 9, seed, 0.18);
  k.fill(patch, ITEM_RAMPS[ramp], 0.2, { rim: 0 });
  for (let row = 0; row < 5; row++)
    for (let col = 0; col < 7; col++) {
      const x = 5 + col * 4.4 + (row % 2) * 2.2,
        y = 7.5 + row * 3.8;
      const scale = intersect(ellipse(x, y, 3, 3.2), (px, py) => py >= y - 1.2);
      k.fill(scale, ITEM_RAMPS[ramp], plus(lin(x, y + 3, x - 1, y - 1, 0.4, 1), lin(5, 7, 30, 26, 0.05, -0.2)), {
        rim: 0,
        seam: true,
        over: patch,
      });
    }
  return k.picture();
}
/** One great scale: broad, pointed below, two ridges down it and its rim dark. */
export function bigScale({ ramp, seed }) {
  const k = canvas(32, 32);
  const shape = union(ellipse(15, 12, 11, 7.5), polygon([[4.4, 13], [25.6, 13], [15, 26]]));
  k.fill(shape, ITEM_RAMPS[ramp], plus(sphere(14, 13, 12, 12, 0.5, 0.55), rough(0, seed, 0.05, 5)), { rim: 0.14 });
  for (const dx of [-3.2, 3.2]) k.fill(intersect(shape, stroke(15 + dx, 7, 15 + dx * 0.25, 23, 0.7)), ITEM_RAMPS[ramp], 0.95, { rim: 0 });
  k.fill(intersect(shape, cutOut(ellipse(15, 12, 11, 7.5), ellipse(15, 13, 9.6, 6.6))), ITEM_RAMPS[ramp], 0.15, { rim: 0 });
  return k.picture();
}
/** A crab's claw, its two fingers apart. */
export function claw({ ramp, seed }) {
  const k = canvas(34, 32);
  const palm = ellipse(13, 19, 8, 6, -0.4);
  const upper = cutOut(ellipse(22, 12, 9, 5, -0.6), ellipse(23, 15, 7, 3.4, -0.5));
  const lower = cutOut(ellipse(23, 18, 8, 3.4, -0.25), ellipse(23, 15.6, 7, 2.4, -0.3));
  k.fill(union(palm, stroke(4, 25, 9, 22, 2.4)), ITEM_RAMPS[ramp], plus(sphere(12, 17, 9, 7, 0.5, 0.5), rough(0, seed, 0.07, 6)), {
    rim: 0.14,
  });
  k.fill(upper, ITEM_RAMPS[ramp], sphere(21, 10, 9, 5, 0.55, 0.5), { rim: 0.12, seam: true });
  k.fill(lower, ITEM_RAMPS[ramp], sphere(22, 17, 8, 3.4, 0.45, 0.45), { rim: 0.12, seam: true });
  for (const [x, y] of [[23, 14], [26, 13], [24, 17], [27, 17]]) k.dot(x, y, ITEM_RAMPS.bone, 0.9);
  return k.picture();
}
/** Feathers fanned from their quills, barred across the vane. */
export function feathers({ ramp, bar, seed }) {
  const k = canvas(34, 34);
  const quill = /** @type {Pt} */ ([12, 29]);
  const ends = /** @type {Pt[]} */ ([
    [6, 5],
    [17, 4],
    [27, 9],
  ]);
  ends.forEach(([x, y], i) => {
    const midX = (quill[0] + x) / 2,
      midY = (quill[1] + y) / 2;
    const ang = Math.atan2(y - quill[1], x - quill[0]);
    const len = Math.hypot(x - quill[0], y - quill[1]);
    const vane = ellipse(midX, midY, len / 2, 3.1, ang);
    const barred = (px, py) => Math.cos((((px - quill[0]) * Math.cos(ang) + (py - quill[1]) * Math.sin(ang)) / 3.2) * Math.PI * 2) > 0.45;
    k.fill(vane, ITEM_RAMPS[ramp], rough(lin(quill[0], quill[1], x, y, 0.35, 0.8), seed + i, 0.08, 8), { rim: 0.12, seam: true });
    k.fill(intersect(vane, barred), ITEM_RAMPS[bar], 0.55, { rim: 0 });
    k.fill(stroke(quill[0], quill[1], x, y, 0.45), ITEM_RAMPS.featherPale, 0.95, { rim: 0 });
  });
  return k.picture();
}

// ── leather and cloth ───────────────────────────────────────────────

/** A hide cured and rolled, tied with a cord. */
export function leatherRoll({ ramp, seed }) {
  const k = canvas(34, 32);
  const roll = stroke(6, 22, 24, 11, 5);
  k.fill(roll, ITEM_RAMPS[ramp], rough(cyl(6, 22, 24, 11, 5, 0.5, 0.5), seed, 0.08, 6));
  k.fill(ellipse(24, 11, 3, 5, Math.atan2(-11, 18)), ITEM_RAMPS[ramp], rings(24, 11, 1.3, 0.45, 0.25), { rim: 0.06, seam: true });
  k.fill(polygon([[4, 20], [10, 27], [16, 29], [8, 30]]), ITEM_RAMPS[ramp], 0.35, { rim: 0.1, seam: true });
  for (const share of [0.3, 0.68]) {
    const x = 6 + 18 * share,
      y = 22 - 11 * share;
    k.fill(intersect(stroke(x - 3, y - 4.8, x + 3, y + 4.8, 0.7), roll), ITEM_RAMPS.rope, 0.7, { rim: 0 });
  }
  return k.picture();
}
/** Leather boiled hard and folded square, stitched round its edge. */
export function leatherSlab({ ramp, seed }) {
  const k = canvas(34, 32);
  const back = polygon([[6, 10], [24, 6], [29, 20], [11, 25]]);
  const front = polygon([[4, 15], [21, 11], [25, 23], [8, 28]]);
  k.fill(back, ITEM_RAMPS[ramp], rough(0.62, seed, 0.08, 6), { rim: 0.14 });
  k.fill(front, ITEM_RAMPS[ramp], rough(lin(4, 11, 25, 28, 0.7, 0.35), seed + 1, 0.08, 6), { rim: 0.16, seam: true });
  const edge = cutOut(front, polygon([[6, 15.6], [20.4, 12.4], [23.6, 22.4], [9, 26.6]]));
  for (const [x, y] of inside(edge, seed + 4, 9, 34, 32)) if ((x + y) % 2) k.dot(x, y, ITEM_RAMPS.tan, 0.9);
  return k.picture();
}
/** A bolt of cloth: the roll and its loose end hung down off it. `stripe` a band of another ramp along the cloth. */
export function bolt({ ramp, seed, weave = 0, sheen = false, stripe = null }) {
  const k = canvas(34, 32);
  const tail = polygon([[7, 17], [24, 9], [27, 19], [6, 29]]);
  k.fill(tail, ITEM_RAMPS[ramp], plus(lin(7, 9, 7, 29, 0.66, 0.42), bands(1, -0.35, 3.4, 0, 0.09)), { rim: 0.1 });
  k.fill(intersect(tail, stroke(6, 28, 27, 18, 0.6)), ITEM_RAMPS[ramp], 0.2, { rim: 0 });
  const roll = stroke(8, 15, 25, 7, 5);
  const lit = cyl(8, 15, 25, 7, 5, 0.5, 0.5);
  const shade = sheen ? plus(lit, bands(-0.45, -1, 2.4, 0, 0.18)) : weave ? plus(rough(lit, seed, weave, 12), bands(1, 1, 1.1, 0, 0.06)) : lit;
  k.fill(roll, ITEM_RAMPS[ramp], shade, { rim: 0.1, seam: true });
  if (stripe) {
    k.fill(intersect(roll, stroke(8, 15, 25, 7, 1.4)), ITEM_RAMPS[stripe], cyl(8, 15, 25, 7, 5, 0.6, 0.4), { rim: 0 });
    k.fill(intersect(tail, stroke(13, 14, 15, 26, 1.3)), ITEM_RAMPS[stripe], 0.55, { rim: 0 });
  }
  k.fill(ellipse(25, 7, 2.6, 5, Math.atan2(-8, 17)), ITEM_RAMPS[ramp], rings(25, 7, 1.1, 0.4, 0.2), { rim: 0.04, seam: true });
  k.fill(ellipse(25, 7, 0.9, 1.6, Math.atan2(-8, 17)), ITEM_RAMPS.wood, 0.3, { rim: 0 });
  return k.picture();
}

// ── stonework ───────────────────────────────────────────────────────

/** A column: plinth, fluted shaft, capital. */
export function stoneColumn({ rock, seed }) {
  const k = canvas(24, 36);
  const stone = ITEM_RAMPS[rock];
  block(k, [5, 30], 11, 3, 4, stone);
  k.fill(rect(7, 8, 14, 30), stone, plus(lin(7, 0, 14, 0, 0.82, 0.3), bands(1, 0, 1.75, 0, 0.18)), { rim: 0.06, seam: true });
  block(k, [5, 6], 11, 2.5, 4, stone, { seam: true });
  k.fill(intersect(rect(7, 9, 14, 30), noiseMask(seed, 0.75, 6, 24, 36)), stone, 0.25, { rim: 0 });
  return k.picture();
}
/** A bench: a slab across two blocks. */
export function bench({ rock, seed }) {
  const k = canvas(36, 30);
  const stone = ITEM_RAMPS[rock];
  block(k, [6, 17], 4, 7, 5, stone);
  block(k, [22, 17], 4, 7, 5, stone);
  const { T: topFace } = block(k, [3, 13], 26, 3, 7, stone, { seam: true });
  k.fill(intersect(topFace, noiseMask(seed, 0.72, 8, 36, 30)), stone, 0.6, { rim: 0 });
  return k.picture();
}
/** A font: a basin of water on a pedestal. */
export function font({ rock, seed }) {
  const k = canvas(30, 34);
  const stone = ITEM_RAMPS[rock];
  block(k, [7, 28], 12, 3, 5, stone);
  k.fill(rect(11, 18, 17, 28), stone, lin(11, 0, 17, 0, 0.7, 0.25), { seam: true });
  k.fill(intersect(ellipse(15, 13, 11, 8), (x, y) => y >= 12), stone, sphere(14, 10, 11, 8, 0.5, 0.5), { seam: true });
  k.fill(ellipse(15, 12, 11, 3.6), stone, 0.82, { rim: 0.06, seam: true });
  k.fill(ellipse(15, 12.4, 8.6, 2.4), ITEM_RAMPS.water, plus(lin(8, 11, 22, 14, 0.85, 0.3), bands(1, 0.3, 2.4, 0, 0.1, seed)), { rim: 0 });
  return k.picture();
}
/** A plinth: two blocks, the smaller on the larger. */
export function plinth({ rock, seed }) {
  const k = canvas(32, 32);
  const stone = ITEM_RAMPS[rock];
  block(k, [4, 21], 18, 5, 7, stone);
  const { F: frontFace } = block(k, [8, 12], 10, 8, 4, stone, { seam: true });
  k.fill(intersect(frontFace, rect(10, 14, 16, 18)), stone, 0.35, { rim: -0.12 });
  k.fill(intersect(frontFace, noiseMask(seed, 0.74, 6)), stone, 0.62, { rim: 0 });
  return k.picture();
}
