// @ts-check
// The new items' materials painted: ores and stone, ingots, logs and boards, hides, shells and cloth. Each painter takes
// its spec's words and answers a picture (itemArtKit.js canvas.picture); the spec makes each item its own.
import { rng } from '../../world/superDungeon/sdPixelKit.js';
import {
  canvas,
  E,
  R,
  P,
  C,
  U,
  I,
  X,
  lump,
  N,
  sphere,
  cyl,
  lin,
  rough,
  rings,
  bands,
  plus,
  path,
} from './itemArtKit.js';
import { RAMPS } from './itemArtRamps.js';

/** @typedef {import('./itemArtKit.js').Canvas} Canvas */
/** @typedef {[number, number]} Pt */

/** `n` texels inside `shape`, picked by the seed: where glints and flecks go. */
function inside(shape, seed, n, w = 32, h = 32) {
  const r = rng(seed);
  const out = [];
  for (let i = 0; i < 400 && out.length < n; i++) {
    const x = Math.floor(r() * w),
      y = Math.floor(r() * h);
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
    ? P([
        [5, 22],
        [8, 13],
        [15, 9],
        [24, 10],
        [28, 18],
        [24, 24],
        [12, 25],
      ])
    : U(lump(15, 18, 10, 7, seed, 0.3, 0.85), lump(21, 14.5, 5.5, 4.5, seed + 7, 0.3));
  const lit = sphere(16, 15, 12, 9, 0.5, 0.5);
  if (glassy) {
    k.fill(body, RAMPS[rock], rough(lit, seed, 0.06, 4), { rim: 0.2 });
    const planes = [
      P([
        [8, 13],
        [15, 9],
        [17, 15],
        [10, 18],
      ]),
      P([
        [17, 15],
        [24, 10],
        [28, 18],
        [20, 20],
      ]),
    ];
    planes.forEach((p, i) => k.fill(I(body, p), RAMPS[rock], i ? 0.62 : 0.86, { rim: 0.1 }));
  } else k.fill(body, RAMPS[rock], rough(lit, seed, 0.14, 5));
  const veins = I(body, N(seed + 3, fleck, 5));
  k.fill(veins, RAMPS[vein], rough(sphere(16, 15, 12, 9, 0.6, 0.45), seed + 1, 0.14, 7), { rim: 0.12 });
  const r = rng(seed + 5);
  for (let i = 0; i < crystals; i++) {
    const x = 10 + i * 5 + r() * 2,
      top = 6 + r() * 3,
      base = 13 + r() * 2;
    const prism = P([
      [x - 1.6, base],
      [x - 1.4, top + 1.5],
      [x, top],
      [x + 1.4, top + 1.5],
      [x + 1.6, base],
    ]);
    k.fill(prism, RAMPS[vein], lin(x - 1.6, 0, x + 1.6, 0, 0.95, 0.4), { rim: 0.08, seam: true });
  }
  for (const [x, y] of inside(veins, seed + 9, glints)) k.dot(x, y, RAMPS[vein], 1);
  return k.picture();
}

/** Scrap of a fallen machine: a toothed wheel over a bent bar and a rivet plate. */
export function scrap({ metal, seed }) {
  const k = canvas(32, 32);
  k.fill(path([[5, 22], [14, 19], [19, 23], [27, 18]], 1.6), RAMPS[metal], 0.45, { rim: 0.2 });
  k.fill(R(17, 8, 26, 15, 1), RAMPS.iron, lin(17, 8, 26, 15, 0.8, 0.35));
  for (const [x, y] of [[19, 10], [24, 10], [19, 13], [24, 13]]) k.dot(x, y, RAMPS.iron, 1);
  const teeth = [];
  for (let i = 0; i < 16; i++) {
    const a = (i / 16) * Math.PI * 2,
      rr = i % 2 ? 6.4 : 5.1;
    teeth.push(/** @type {Pt} */ ([12 + Math.cos(a) * rr, 15 + Math.sin(a) * rr]));
  }
  const wheel = X(P(teeth), E(12, 15, 1.9, 1.9));
  k.fill(wheel, RAMPS[metal], rough(sphere(12, 15, 7, 7, 0.55, 0.45), seed, 0.08, 6), { seam: true });
  k.fill(X(E(12, 15, 3.6, 3.6), E(12, 15, 1.9, 1.9)), RAMPS[metal], 0.3, { rim: 0.1 });
  return k.picture();
}

/** A lump of rough stone off the face. */
export function stoneLump({ rock, seed }) {
  const k = canvas(32, 32);
  const body = U(lump(15, 18, 11, 7.5, seed, 0.34, 0.8), lump(10, 15, 5, 4, seed + 2, 0.3));
  k.fill(body, RAMPS[rock], rough(sphere(14, 15, 13, 10, 0.5, 0.55), seed, 0.16, 6), { rim: 0.18 });
  k.fill(I(body, X(N(seed + 1, 0.7, 7), N(seed + 2, 0.75, 7))), RAMPS[rock], 0.15, { rim: 0 });
  return k.picture();
}

/** A block in three faces, seen from the front, above and right: top, front, right. */
function block(k, o, w, h, d, ramp, { top = 0.85, front = 0.5, side = 0.26, seam = false } = {}) {
  const [x, y] = o,
    dx = d * 0.75,
    dy = d * 0.55;
  const F = P([
    [x, y],
    [x + w, y],
    [x + w, y + h],
    [x, y + h],
  ]);
  const T = P([
    [x, y],
    [x + dx, y - dy],
    [x + w + dx, y - dy],
    [x + w, y],
  ]);
  const S = P([
    [x + w, y],
    [x + w + dx, y - dy],
    [x + w + dx, y + h - dy],
    [x + w, y + h],
  ]);
  k.fill(T, ramp, top, { rim: 0.06, seam });
  k.fill(F, ramp, typeof front === 'number' ? lin(x, y, x, y + h, front + 0.08, front - 0.1) : front, {
    rim: 0.06,
    seam,
  });
  k.fill(S, ramp, side, { rim: 0.04, seam });
  return { F, T, S };
}

/** A dressed block, its faces worked with the chisel. */
export function cutStone({ rock, seed }) {
  const k = canvas(32, 32);
  const { F, T } = block(k, [5, 12], 16, 11, 9, RAMPS[rock]);
  k.fill(I(F, N(seed, 0.68, 8)), RAMPS[rock], 0.3, { rim: 0 });
  k.fill(I(T, N(seed + 1, 0.7, 8)), RAMPS[rock], 0.65, { rim: 0 });
  return k.picture();
}

/** A pail of mortar with the trowel stood in it. */
export function mortar({ seed }) {
  const k = canvas(32, 32);
  const pail = U(R(8, 13, 24, 25, 1), E(16, 25, 8, 2.2));
  k.fill(pail, RAMPS.wood, plus(cyl(8, 19, 24, 19, 0, 0.5, 0), bands(1, 0, 4, 0, 0.12)), { rim: 0.12 });
  k.fill(R(8, 16, 24, 17.4), RAMPS.iron, 0.55, { rim: 0 });
  k.fill(R(8, 22, 24, 23.4), RAMPS.iron, 0.45, { rim: 0 });
  k.fill(E(16, 13, 8, 2.6), RAMPS.mortar, rough(0.62, seed, 0.15, 8), { seam: true });
  k.fill(P([[17, 5], [25, 5], [21, 12.5]]), RAMPS.steel, lin(17, 5, 25, 12, 0.95, 0.4), { seam: true });
  k.fill(C(21, 5, 21.5, 1.5, 0.5), RAMPS.iron, 0.5, { rim: 0 });
  k.fill(C(21.5, 1.5, 26, 0.5, 1), RAMPS.wood, 0.6);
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
  lumps.forEach(([x, y, rx, ry], i) => {
    const s = lump(x, y, rx, ry, seed + i, 0.18, 0.9);
    k.fill(s, RAMPS.charcoal, plus(sphere(x, y - 1, rx, ry, 0.5, 0.55), bands(1, 0, 2.2, 0, 0.12)), {
      rim: 0.2,
      seam: true,
    });
  });
  for (const [x, y] of [
    [13, 13],
    [8, 18],
    [18, 19],
  ])
    k.dot(x, y, RAMPS.charcoal, 1);
  return k.picture();
}

/** Drops of resin bled onto a chip of bark. */
export function resin({ seed }) {
  const k = canvas(32, 32);
  const chip = P([
    [4, 20],
    [22, 12],
    [27, 16],
    [9, 25],
  ]);
  k.fill(chip, RAMPS.barkPine, rough(lin(4, 12, 27, 25, 0.75, 0.3), seed, 0.18, 8), { rim: 0.12 });
  const drops = [
    [12, 17, 3.4, 3.8],
    [19, 14, 2.6, 3],
    [16, 21, 2, 2.2],
  ];
  for (const [x, y, rx, ry] of drops) {
    k.fill(E(x, y, rx, ry), RAMPS.amber, sphere(x, y, rx, ry, 0.55, 0.5), {
      rim: 0.06,
      seam: true,
    });
    k.dot(Math.floor(x - rx / 2), Math.floor(y - ry / 2), RAMPS.amber, 1);
  }
  return k.picture();
}

// ── metal ────────────────────────────────────────────────────────────

/**
 * A cast bar on `k` at `o` (its front's bottom-left), `len` long: its top, its front and its end in three tones, the
 * edge between top and front lit, and the bar's own `mark` struck on its top.
 */
export function ingotOn(k, { metal, mark = null, len = 20, h = 7, d = 7, slope = 3, o = /** @type {Pt} */ ([4, 24]) }) {
  const ramp = RAMPS[metal];
  const [x, y] = o,
    dx = d * 0.8,
    dy = d * 0.6;
  const FBL = o,
    FBR = add(o, [len, 0]),
    FTR = add(o, [len - slope, -h]),
    FTL = add(o, [slope, -h]);
  const BTL = add(FTL, [dx, -dy]),
    BTR = add(FTR, [dx, -dy]),
    BBR = add(FBR, [dx, -dy]);
  const top = P([FTL, FTR, BTR, BTL]);
  k.fill(top, ramp, lin(x, y - h - dy, x + len, y - h, 0.92, 0.72), { rim: 0.04 });
  k.fill(P([FBL, FBR, FTR, FTL]), ramp, lin(x, y - h, x, y, 0.58, 0.32), { rim: 0.04 });
  k.fill(P([FBR, BBR, BTR, FTR]), ramp, 0.18, { rim: 0.02 });
  k.fill(C(FTL[0] + 0.5, FTL[1], FTR[0] - 0.5, FTR[1], 0.45), ramp, 1, { rim: 0 });
  const cx = (FTL[0] + BTR[0]) / 2,
    cy = (FTL[1] + BTR[1]) / 2;
  if (!mark) return;
  const dark = mark.ramp ? RAMPS[mark.ramp] : ramp;
  const t = mark.t ?? 0.15;
  const on = (s) => k.fill(I(top, s), dark, t, { rim: 0 });
  switch (mark.kind) {
    case 'stamp':
      on(X(R(cx - 3, cy - 1.4, cx + 3, cy + 1.4), R(cx - 2, cy - 0.5, cx + 2, cy + 0.5)));
      break;
    case 'groove':
      on(C(FTL[0] + 2, cy + 0.5, BTR[0] - 3, cy - 0.6, 0.5));
      break;
    case 'dots':
      for (const off of [-3, 0, 3]) on(E(cx + off, cy - off * 0.15, 0.8, 0.8));
      break;
    case 'moon':
      on(X(E(cx, cy, 2.2, 1.8), E(cx + 1, cy - 0.4, 1.9, 1.6)));
      break;
    case 'hammer':
      on(U(C(cx - 2.5, cy - 0.8, cx + 2.5, cy - 0.8, 0.6), C(cx, cy - 0.8, cx + 0.6, cy + 1.4, 0.5)));
      break;
    case 'rune':
      on(path([[cx - 3, cy + 1], [cx - 1.5, cy - 1.2], [cx, cy + 1], [cx + 1.5, cy - 1.2], [cx + 3, cy + 1]], 0.45));
      break;
    case 'star':
      on(U(C(cx - 2.4, cy, cx + 2.4, cy, 0.45), C(cx, cy - 1.6, cx, cy + 1.6, 0.45)));
      break;
    case 'cross':
      on(U(C(cx - 2, cy - 1.2, cx + 2, cy + 1.2, 0.45), C(cx - 2, cy + 1.2, cx + 2, cy - 1.2, 0.45)));
      break;
    case 'ring':
      on(X(E(cx, cy, 2, 1.5), E(cx, cy, 1, 0.6)));
      break;
    case 'rust':
      for (const [px, py] of inside(top, len, 5)) k.dot(px, py, RAMPS.rust, 0.6);
      for (const [px, py] of inside(P([FBL, FBR, FTR, FTL]), len + 1, 4)) k.dot(px, py, RAMPS.rust, 0.3);
      break;
    case 'chevron':
      on(path([[cx - 3, cy - 1], [cx, cy + 1], [cx + 3, cy - 1]], 0.45));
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
export function log({ bark, wood, pattern, seed, hw = 5, len = 19, tilt = 0.36, knot = false, ringGap = 1.4 }) {
  const k = canvas(36, 32);
  const x0 = 5,
    y0 = 21,
    x1 = x0 + len,
    y1 = y0 - len * tilt;
  const ang = Math.atan2(y1 - y0, x1 - x0);
  const body = C(x0, y0, x1, y1, hw);
  const px = -Math.sin(ang),
    py = Math.cos(ang);
  const B = RAMPS[bark];
  const lit = cyl(x0, y0, x1, y1, hw, 0.5, 0.5);
  if (pattern === 'fissure') k.fill(body, B, plus(rough(lit, seed, 0.1, 6), bands(px, py, 1.7, 0, 0.18)));
  else if (pattern === 'plates') k.fill(body, B, rough(lit, seed, 0.24, 9));
  else if (pattern === 'smooth') k.fill(body, B, rough(lit, seed, 0.06, 4));
  else k.fill(body, B, rough(lit, seed, 0.08, 5));
  if (pattern === 'lenticel') {
    const dash = I(body, (x, y) => Math.cos((((x - x0) * Math.cos(ang) + (y - y0) * Math.sin(ang)) / 2.6) * Math.PI * 2) > 0.8);
    k.fill(I(dash, N(seed + 4, 0.45, 8)), B, 0.12, { rim: 0 });
  }
  if (pattern === 'eyes') for (const [x, y] of inside(body, seed + 6, 7, 36, 32)) k.fill(E(x + 0.5, y + 0.5, 1.6, 0.6, ang), RAMPS.ink, 0.6, { rim: 0 });
  if (pattern === 'plates') k.fill(I(body, N(seed + 3, 0.68, 9)), B, 0.08, { rim: 0 });
  if (knot) {
    const kx = x0 + len * 0.4 - px * hw * 0.9,
      ky = y0 - len * tilt * 0.4 - py * hw * 0.9;
    k.fill(E(kx, ky, 1.8, 1.5), B, 0.35, { rim: 0.2, seam: true });
    k.dot(Math.floor(kx), Math.floor(ky), RAMPS[wood], 0.4);
  }
  k.fill(E(x1, y1, hw * 0.62, hw * 1.02, ang), B, 0.25, { rim: 0 });
  k.fill(E(x1, y1, hw * 0.48, hw * 0.84, ang), RAMPS[wood], plus(rings(x1, y1, ringGap, 0.62, 0.2, 0.6), lin(x1 - 2, y1 - 3, x1 + 2, y1 + 3, 0.12, -0.12)), { rim: 0.06 });
  k.dot(Math.floor(x1), Math.floor(y1), RAMPS[wood], 0.1);
  return k.picture();
}

/** A board on `k` lying flat: top face along its length, its front edge, its right end in rings. */
function boardOn(k, o, len, wid, th, wood, { seam = false, grain = 1.7, seed = 1, flecks = 0, figure = null } = {}) {
  const W = RAMPS[wood];
  const Lv = /** @type {Pt} */ ([len, -len * 0.1]),
    Dv = /** @type {Pt} */ ([wid * 0.4, -wid * 0.62]),
    Tv = /** @type {Pt} */ ([0, th]);
  const a = o,
    b = add(o, Lv),
    c = add(b, Dv),
    d = add(o, Dv);
  const top = P([a, b, c, d]);
  const n = Math.hypot(Lv[0], Lv[1]);
  const gx = -Lv[1] / n,
    gy = Lv[0] / n;
  const grainShade = plus(rough(lin(d[0], d[1], a[0], a[1], 0.86, 0.66), seed, 0.06, 6), bands(gx, gy, grain, 0, 0.11, seed));
  k.fill(top, W, grainShade, { rim: 0.05, seam });
  if (flecks) for (const [x, y] of inside(top, seed + 3, flecks, 36, 36)) k.dot(x, y, W, 0.98);
  if (figure) {
    const ribbon = bands(gx, gy, figure, 0, 1, seed);
    k.fill(I(top, (x, y) => ribbon(x, y) > 0.72), W, 0.42, { rim: 0 });
  }
  k.fill(P([a, b, add(b, Tv), add(a, Tv)]), W, lin(a[0], a[1], a[0], a[1] + th, 0.4, 0.25), { rim: 0, seam });
  const ex = (b[0] + c[0]) / 2,
    ey = (b[1] + c[1]) / 2 + th / 2;
  k.fill(P([b, c, add(c, Tv), add(b, Tv)]), W, rings(ex - 2, ey + 3, 1.3, 0.5, 0.16), { rim: 0, seam });
  return top;
}
/** Two sawn boards, the one laid square on the other. */
export function planks({ wood, seed, grain = 1.7, flecks = 0, knot = false, figure = null }) {
  const k = canvas(36, 36);
  boardOn(k, [3, 27], 21, 9, 3, wood, { seed, grain, flecks, figure });
  const top = boardOn(k, [5, 21.5], 21, 9, 3, wood, { seam: true, seed: seed + 1, grain, flecks, figure });
  if (knot) {
    k.fill(I(top, E(14, 17.5, 1.7, 1.1, -0.1)), RAMPS[wood], 0.12, { rim: 0 });
    k.dot(14, 17, RAMPS[wood], 0.45);
  }
  return k.picture();
}
/** A quarter cut from the heart of a log: two split faces round a heart of dark rings. */
export function heartwood({ seed }) {
  const k = canvas(32, 32);
  const cx = 9,
    cy = 22;
  const wedge = I(E(cx, cy, 17, 15), (x, y) => x >= cx && y <= cy);
  k.fill(wedge, RAMPS.heartwood, plus(rings(cx, cy, 2.2, 0.55, 0.22), lin(cx, cy - 15, cx + 17, cy, 0.15, -0.15)), {
    rim: 0.1,
  });
  k.fill(I(wedge, X(E(cx, cy, 17, 15), E(cx, cy, 15, 13))), RAMPS.barkMahogany, 0.4, { rim: 0 });
  k.fill(I(wedge, E(cx, cy, 5, 4.4)), RAMPS.heartwood, rings(cx, cy, 1.3, 0.3, 0.25), { rim: 0 });
  k.fill(P([[cx, cy], [cx + 17, cy], [cx + 19, cy + 3], [cx + 2, cy + 3]]), RAMPS.oak, rough(0.45, seed, 0.1), {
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
  const s = size,
    cx = 18,
    cy = 19;
  const legs = [
    [-1, -1],
    [1, -1],
    [-1, 1],
    [1, 1],
  ].map(([sx, sy]) => C(cx + sx * 4 * s, cy + sy * 5 * s, cx + sx * 10.5 * s, cy + sy * 8.5 * s, 2.1 * s));
  const head = U(E(cx, cy - 9.5 * s, 3.4 * s, 3.2 * s), ears ? U(E(cx - 2.8 * s, cy - 12 * s, 1.3 * s, 1.5 * s), E(cx + 2.8 * s, cy - 12 * s, 1.3 * s, 1.5 * s)) : () => false);
  const tails = {
    brush: C(cx, cy + 9 * s, cx + 1.5 * s, cy + 14.5 * s, 1.7 * s),
    thin: path([[cx, cy + 8 * s], [cx + 2 * s, cy + 12 * s], [cx + 5 * s, cy + 14 * s]], 0.6),
    stub: C(cx, cy + 8 * s, cx, cy + 10 * s, 1.1 * s),
  };
  const body = U(E(cx, cy, 6.2 * s, 8.6 * s), ...legs, head, tails[tail] ?? (() => false));
  const F = RAMPS[fur];
  k.fill(body, F, rough(sphere(cx, cy, 12 * s, 13 * s, 0.5, 0.3), seed, 0.2, 10), { rim: 0.14 });
  if (belly) k.fill(I(body, E(cx, cy + 1, 3.4 * s, 6 * s)), RAMPS[belly], rough(0.6, seed + 1, 0.15, 10), { rim: 0 });
  if (pattern === 'stripes') {
    const stripe = (x, y) =>
      Math.abs(x - cx) > 1.3 * s && Math.cos(((y + Math.sin(x * 0.8 + seed) * 1.3) / (3.2 * s)) * Math.PI * 2) > 0.5;
    k.fill(I(body, stripe), RAMPS.black, 0.45, { rim: 0 });
  }
  if (pattern === 'spine') k.fill(I(body, R(cx - 1.4 * s, cy - 12 * s, cx + 1.4 * s, cy + 9 * s)), F, rough(0.1, seed + 2, 0.1, 10), { rim: 0 });
  if (over) k.fill(I(body, N(seed + 5, over, 12, 36, 36)), F, 0.92, { rim: 0 });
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
  const fan = P([root, ...tips, [24, 26]]);
  const scallops = U(E(17.5, 6.5, 4.2, 2.8), E(27, 10.4, 3.6, 2.6, 0.6), E(31.6, 18, 2.3, 3.4), E(27, 25.6, 4, 2.4));
  const skin = X(fan, scallops);
  k.fill(skin, RAMPS.batSkin, rough(lin(6, 6, 30, 26, 0.75, 0.3), seed, 0.1, 6), { rim: 0.1 });
  for (const t of tips) k.fill(C(root[0], root[1], t[0], t[1], 0.55), RAMPS.batSkin, 0.05, { rim: 0 });
  k.fill(C(root[0], root[1], 9, 22, 1.4), RAMPS.batSkin, 0.15, { rim: 0 });
  return k.picture();
}
/** Silk in a hank: a long twisted loop, its turns lit across, a loose end trailing. */
export function skein({ ramp, seed, strand = true }) {
  const k = canvas(34, 32);
  const hank = U(E(16, 16, 11.5, 4.6, -0.45), E(5.6, 21, 2.6, 2.6), E(26.4, 11, 2.6, 2.6));
  k.fill(hank, RAMPS[ramp], plus(cyl(6, 21, 26, 11, 4.6, 0.5, 0.45), bands(1, 1.4, 1.9, 0, 0.16)), { rim: 0.1 });
  k.fill(E(5.6, 21, 1.1, 1.1), RAMPS[ramp], 0.1, { rim: 0 });
  k.fill(E(26.4, 11, 1.1, 1.1), RAMPS[ramp], 0.1, { rim: 0 });
  if (strand) k.fill(path([[27, 13], [29, 18], [26, 22], [29, 26]], 0.5), RAMPS[ramp], 0.85, { rim: 0 });
  for (const [x, y] of inside(hank, seed, 3)) k.dot(x, y, RAMPS[ramp], 1);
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
  segs.forEach(([x, y, r], i) =>
    k.fill(E(x, y, r, r * 0.86), RAMPS[ramp], plus(sphere(x - 0.6, y - 0.6, r, r, 0.55, 0.5), rough(0, seed + i, 0.05, 6)), {
      rim: 0.1,
      seam: true,
    }),
  );
  k.fill(path([[29.5, 13], [30.5, 17], [28.5, 20]], 1), RAMPS[ramp], 0.85, { seam: true });
  return k.picture();
}
/** A shell plate off a sea-creature's back: broad, its front edge jagged, a ridge down its middle, ribs to the sides. */
export function shellPlate({ ramp, seed }) {
  const k = canvas(34, 32);
  const teeth = [];
  for (let i = 0; i <= 8; i++) teeth.push(/** @type {Pt} */ ([4 + i * 3.25, i % 2 ? 24 : 21.5]));
  const shell = I(E(17, 19, 14, 13), P([[2, 4], [32, 4], ...teeth.reverse()]));
  const lit = plus(sphere(16, 15, 14, 11, 0.5, 0.55), rough(0, seed, 0.06, 6));
  k.fill(shell, RAMPS[ramp], plus(lit, (x, y) => 0.12 * Math.cos(Math.atan2(y - 26, x - 17) * 9)), { rim: 0.12 });
  k.fill(I(shell, C(17, 7, 17, 23, 1)), RAMPS[ramp], lin(17, 7, 17, 23, 1, 0.55), { rim: 0 });
  return k.picture();
}
/** A patch of fish skin: its scales laid in rows like tiles, each with its lower edge dark on the one beneath. */
export function scales({ ramp, seed }) {
  const k = canvas(34, 32);
  const patch = lump(17, 16, 12, 9, seed, 0.18);
  k.fill(patch, RAMPS[ramp], 0.2, { rim: 0 });
  for (let row = 0; row < 5; row++)
    for (let col = 0; col < 7; col++) {
      const x = 5 + col * 4.4 + (row % 2) * 2.2,
        y = 7.5 + row * 3.8;
      const scale = I(E(x, y, 3, 3.2), (px, py) => py >= y - 1.2);
      k.fill(scale, RAMPS[ramp], plus(lin(x, y + 3, x - 1, y - 1, 0.4, 1), lin(5, 7, 30, 26, 0.05, -0.2)), {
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
  const shape = U(E(15, 12, 11, 7.5), P([[4.4, 13], [25.6, 13], [15, 26]]));
  k.fill(shape, RAMPS[ramp], plus(sphere(14, 13, 12, 12, 0.5, 0.55), rough(0, seed, 0.05, 5)), { rim: 0.14 });
  for (const dx of [-3.2, 3.2]) k.fill(I(shape, C(15 + dx, 7, 15 + dx * 0.25, 23, 0.7)), RAMPS[ramp], 0.95, { rim: 0 });
  k.fill(I(shape, X(E(15, 12, 11, 7.5), E(15, 13, 9.6, 6.6))), RAMPS[ramp], 0.15, { rim: 0 });
  return k.picture();
}
/** A crab's claw, its two fingers apart. */
export function claw({ ramp, seed }) {
  const k = canvas(34, 32);
  const palm = E(13, 19, 8, 6, -0.4);
  const upper = X(E(22, 12, 9, 5, -0.6), E(23, 15, 7, 3.4, -0.5));
  const lower = X(E(23, 18, 8, 3.4, -0.25), E(23, 15.6, 7, 2.4, -0.3));
  k.fill(U(palm, C(4, 25, 9, 22, 2.4)), RAMPS[ramp], plus(sphere(12, 17, 9, 7, 0.5, 0.5), rough(0, seed, 0.07, 6)), {
    rim: 0.14,
  });
  k.fill(upper, RAMPS[ramp], sphere(21, 10, 9, 5, 0.55, 0.5), { rim: 0.12, seam: true });
  k.fill(lower, RAMPS[ramp], sphere(22, 17, 8, 3.4, 0.45, 0.45), { rim: 0.12, seam: true });
  for (const [x, y] of [[23, 14], [26, 13], [24, 17], [27, 17]]) k.dot(x, y, RAMPS.bone, 0.9);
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
    const mx = (quill[0] + x) / 2,
      my = (quill[1] + y) / 2;
    const ang = Math.atan2(y - quill[1], x - quill[0]);
    const len = Math.hypot(x - quill[0], y - quill[1]);
    const vane = E(mx, my, len / 2, 3.1, ang);
    const barred = (px, py) => Math.cos((((px - quill[0]) * Math.cos(ang) + (py - quill[1]) * Math.sin(ang)) / 3.2) * Math.PI * 2) > 0.45;
    k.fill(vane, RAMPS[ramp], rough(lin(quill[0], quill[1], x, y, 0.35, 0.8), seed + i, 0.08, 8), { rim: 0.12, seam: true });
    k.fill(I(vane, barred), RAMPS[bar], 0.55, { rim: 0 });
    k.fill(C(quill[0], quill[1], x, y, 0.45), RAMPS.featherPale, 0.95, { rim: 0 });
  });
  return k.picture();
}

// ── leather and cloth ───────────────────────────────────────────────

/** A hide cured and rolled, tied with a cord. */
export function leatherRoll({ ramp, seed }) {
  const k = canvas(34, 32);
  const roll = C(6, 22, 24, 11, 5);
  k.fill(roll, RAMPS[ramp], rough(cyl(6, 22, 24, 11, 5, 0.5, 0.5), seed, 0.08, 6));
  k.fill(E(24, 11, 3, 5, Math.atan2(-11, 18)), RAMPS[ramp], rings(24, 11, 1.3, 0.45, 0.25), { rim: 0.06, seam: true });
  k.fill(P([[4, 20], [10, 27], [16, 29], [8, 30]]), RAMPS[ramp], 0.35, { rim: 0.1, seam: true });
  for (const t of [0.3, 0.68]) {
    const x = 6 + 18 * t,
      y = 22 - 11 * t;
    k.fill(I(C(x - 3, y - 4.8, x + 3, y + 4.8, 0.7), roll), RAMPS.rope, 0.7, { rim: 0 });
  }
  return k.picture();
}
/** Leather boiled hard and folded square, stitched round its edge. */
export function leatherSlab({ ramp, seed }) {
  const k = canvas(34, 32);
  const back = P([[6, 10], [24, 6], [29, 20], [11, 25]]);
  const front = P([[4, 15], [21, 11], [25, 23], [8, 28]]);
  k.fill(back, RAMPS[ramp], rough(0.62, seed, 0.08, 6), { rim: 0.14 });
  k.fill(front, RAMPS[ramp], rough(lin(4, 11, 25, 28, 0.7, 0.35), seed + 1, 0.08, 6), { rim: 0.16, seam: true });
  const edge = X(front, P([[6, 15.6], [20.4, 12.4], [23.6, 22.4], [9, 26.6]]));
  for (const [x, y] of inside(edge, seed + 4, 9, 34, 32)) if ((x + y) % 2) k.dot(x, y, RAMPS.tan, 0.9);
  return k.picture();
}
/** A bolt of cloth: the roll and its loose end hung down off it. `stripe` a band of another ramp along the cloth. */
export function bolt({ ramp, seed, weave = 0, sheen = false, stripe = null }) {
  const k = canvas(34, 32);
  const tail = P([[7, 17], [24, 9], [27, 19], [6, 29]]);
  k.fill(tail, RAMPS[ramp], plus(lin(7, 9, 7, 29, 0.66, 0.42), bands(1, -0.35, 3.4, 0, 0.09)), { rim: 0.1 });
  k.fill(I(tail, C(6, 28, 27, 18, 0.6)), RAMPS[ramp], 0.2, { rim: 0 });
  const roll = C(8, 15, 25, 7, 5);
  const lit = cyl(8, 15, 25, 7, 5, 0.5, 0.5);
  const shade = sheen ? plus(lit, bands(-0.45, -1, 2.4, 0, 0.18)) : weave ? plus(rough(lit, seed, weave, 12), bands(1, 1, 1.1, 0, 0.06)) : lit;
  k.fill(roll, RAMPS[ramp], shade, { rim: 0.1, seam: true });
  if (stripe) {
    k.fill(I(roll, C(8, 15, 25, 7, 1.4)), RAMPS[stripe], cyl(8, 15, 25, 7, 5, 0.6, 0.4), { rim: 0 });
    k.fill(I(tail, C(13, 14, 15, 26, 1.3)), RAMPS[stripe], 0.55, { rim: 0 });
  }
  k.fill(E(25, 7, 2.6, 5, Math.atan2(-8, 17)), RAMPS[ramp], rings(25, 7, 1.1, 0.4, 0.2), { rim: 0.04, seam: true });
  k.fill(E(25, 7, 0.9, 1.6, Math.atan2(-8, 17)), RAMPS.wood, 0.3, { rim: 0 });
  return k.picture();
}

// ── stonework ───────────────────────────────────────────────────────

/** A column: plinth, fluted shaft, capital. */
export function column({ rock, seed }) {
  const k = canvas(24, 36);
  const S = RAMPS[rock];
  block(k, [5, 30], 11, 3, 4, S);
  k.fill(R(7, 8, 14, 30), S, plus(lin(7, 0, 14, 0, 0.82, 0.3), bands(1, 0, 1.75, 0, 0.18)), { rim: 0.06, seam: true });
  block(k, [5, 6], 11, 2.5, 4, S, { seam: true });
  k.fill(I(R(7, 9, 14, 30), N(seed, 0.75, 6, 24, 36)), S, 0.25, { rim: 0 });
  return k.picture();
}
/** A bench: a slab across two blocks. */
export function bench({ rock, seed }) {
  const k = canvas(36, 30);
  const S = RAMPS[rock];
  block(k, [6, 17], 4, 7, 5, S);
  block(k, [22, 17], 4, 7, 5, S);
  const { T } = block(k, [3, 13], 26, 3, 7, S, { seam: true });
  k.fill(I(T, N(seed, 0.72, 8, 36, 30)), S, 0.6, { rim: 0 });
  return k.picture();
}
/** A font: a basin of water on a pedestal. */
export function font({ rock, seed }) {
  const k = canvas(30, 34);
  const S = RAMPS[rock];
  block(k, [7, 28], 12, 3, 5, S);
  k.fill(R(11, 18, 17, 28), S, lin(11, 0, 17, 0, 0.7, 0.25), { seam: true });
  k.fill(I(E(15, 13, 11, 8), (x, y) => y >= 12), S, sphere(14, 10, 11, 8, 0.5, 0.5), { seam: true });
  k.fill(E(15, 12, 11, 3.6), S, 0.82, { rim: 0.06, seam: true });
  k.fill(E(15, 12.4, 8.6, 2.4), RAMPS.water, plus(lin(8, 11, 22, 14, 0.85, 0.3), bands(1, 0.3, 2.4, 0, 0.1, seed)), { rim: 0 });
  return k.picture();
}
/** A plinth: two blocks, the smaller on the larger. */
export function plinth({ rock, seed }) {
  const k = canvas(32, 32);
  const S = RAMPS[rock];
  block(k, [4, 21], 18, 5, 7, S);
  const { F } = block(k, [8, 12], 10, 8, 4, S, { seam: true });
  k.fill(I(F, R(10, 14, 16, 18)), S, 0.35, { rim: -0.12 });
  k.fill(I(F, N(seed, 0.74, 6)), S, 0.62, { rim: 0 });
  return k.picture();
}
