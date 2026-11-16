// @ts-check
// The parts a wall carries over its material: timber framing, corner stones, trims, windows, doors, pillars, arches,
// shelves and carved faces. Each draws on a Surface in the same layers the materials use (material, tone, height), so
// one light falls on wall and window alike. Sizes are in texels; a part is placed by the recipe that wants it.
import { fbm, speckle, stream, hash01, smooth, clamp01, wrap } from './procNoise.js';
import { box, ellipse, stroke, polygon } from './procSurface.js';
import { planks, blocks, plates, leaf } from './procMaterials.js';

/** @typedef {import('./procSurface.js').Surface} Surface */

/** A straight beam from (x0, y0) to (x1, y1), `w` texels wide: grain along it, edges bevelled, raised `lift`. */
export function beam(surf, x0, y0, x1, y1, w, opts) {
  const seed = opts.seed ?? 301;
  const len = Math.hypot(x1 - x0, y1 - y0);
  stroke(x0, y0, x1, y1, w, w, (x, y, relU, relV) => {
    const grainV = fbm(seed, Math.floor(relU * len * 0.25) + relV * 6, relV * 4 + 3, 64, 64, { cells: 8, octaves: 3 });
    const line = Math.abs(Math.sin((relV * w * 1.7 + grainV * 4) * 1.3)) > 0.92 ? -0.12 : 0;
    surf.put(x, y, {
      mat: opts.mat,
      tone: (opts.base ?? 0.45) + (grainV - 0.5) * 0.35 + line + speckle(seed, x, y) * 0.04,
      height: (opts.lift ?? 2) + (1 - relV * relV) * 1.2,
      alpha: 255,
    });
  });
}

/** A curved beam through the points (a brace bowed between a post and a rail). */
export function curvedBeam(surf, pts, w, opts) {
  for (let k = 0; k + 1 < pts.length; k++) beam(surf, pts[k][0], pts[k][1], pts[k + 1][0], pts[k + 1][1], w, { ...opts, seed: (opts.seed ?? 1) + k });
}

/** Points along a quarter arc from (x0, y0) to (x1, y1) bowing outward by `bow` (0 straight, 1 a full quarter circle). */
export function arcPoints(x0, y0, x1, y1, bow = 0.6, steps = 10) {
  const pts = [];
  const midPX = (x0 + x1) / 2,
    midPY = (y0 + y1) / 2;
  const normX = -(y1 - y0),
    normY = x1 - x0;
  const len = Math.hypot(normX, normY) || 1;
  const midX = midPX + (normX / len) * bow * len * 0.25,
    midY = midPY + (normY / len) * bow * len * 0.25;
  for (let i = 0; i <= steps; i++) {
    const frac = i / steps;
    pts.push([(1 - frac) * (1 - frac) * x0 + 2 * (1 - frac) * frac * midX + frac * frac * x1, (1 - frac) * (1 - frac) * y0 + 2 * (1 - frac) * frac * midY + frac * frac * y1]);
  }
  return pts;
}

/** Wooden pegs: a dark dot with a lit rim at each point. */
export function pegs(surf, pts, mat) {
  for (const [x, y] of pts)
    ellipse(x, y, 1.1, 1.1, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.2 + (relU + relV) * -0.08, bump: 0.6 }));
}

/**
 * A timber frame: `posts` at x positions, `rails` at y positions, `braces` as [x0, y0, x1, y1, bow] each, `w` the
 * timbers' width. A post at x 0 straddles the picture's edge, so walls set side by side share it.
 */
export function timberFrame(surf, opts) {
  const w = opts.w ?? 5;
  const base = { mat: opts.mat, seed: opts.seed ?? 311, base: opts.base ?? 0.42, lift: 2 };
  for (const y of opts.rails ?? []) beam(surf, -2, y, surf.w + 2, y, w, base);
  for (const b of opts.braces ?? []) curvedBeam(surf, arcPoints(b[0], b[1], b[2], b[3], b[4] ?? 0, 16), opts.braceW ?? w + 1, { ...base, seed: base.seed + 7 });
  for (const x of opts.posts ?? []) {
    beam(surf, x, -2, x, surf.h + 2, w, { ...base, seed: base.seed + x });
    if (x <= w / 2) beam(surf, x + surf.w, -2, x + surf.w, surf.h + 2, w, { ...base, seed: base.seed + x });
  }
  if (opts.pegs) {
    const pts = [];
    for (const x of opts.posts ?? []) for (const y of opts.rails ?? []) pts.push([x + w * 0.9, y + w * 0.9]);
    pegs(surf, pts, opts.mat);
  }
}

/**
 * Corner stones up one side (`side` 'left' or 'right'): alternating long and short dressed blocks, `w` texels wide at
 * the long ones, standing proud of the wall.
 */
export function quoins(surf, opts) {
  const seed = opts.seed ?? 321;
  const w = opts.w ?? 12,
    tall = opts.h ?? 10,
    gap = opts.gap ?? 1;
  const rows = Math.round(surf.h / tall);
  const rowHigh = surf.h / rows;
  for (let k = 0; k < rows; k++) {
    const long = k % 2 === 0;
    const quoinW = long ? w : Math.round(w * 0.6);
    const quoinX0 = opts.side === 'right' ? surf.w - quoinW : 0,
      quoinX1 = opts.side === 'right' ? surf.w : quoinW;
    const courseY0 = k * rowHigh,
      courseY1 = (k + 1) * rowHigh;
    const toneShift = (hash01(seed, k) - 0.5) * 0.12;
    box(quoinX0, courseY0, quoinX1, courseY1, (x, y) => {
      const e = Math.min(x - quoinX0 + 0.5, quoinX1 - x - 0.5, y - courseY0 + 0.5, courseY1 - y - 0.5);
      if (e < gap * 0.6) return surf.put(x, y, { mat: opts.mortar ?? opts.mat, tone: 0.2, height: 0 });
      const n = fbm(seed + k, x, y, surf.w, surf.h, { cells: 8, octaves: 3 });
      surf.put(x, y, {
        mat: opts.mat,
        tone: (opts.base ?? 0.58) + toneShift + (n - 0.5) * 0.3 + speckle(seed, x, y) * 0.05,
        height: 2.2 + smooth(0, 2, e) * 1.4 + (n - 0.5) * 0.6,
      });
    });
  }
}

/** A horizontal band from y0 to y1 (a cornice, a plinth, a string course): a moulding whose profile `profile(v)` is its height. */
export function band(surf, y0, y1, opts) {
  const seed = opts.seed ?? 331;
  box(0, y0, surf.w, y1, (x, y, relU, relV) => {
    const n = fbm(seed, x, y, surf.w, surf.h, { cells: 8, octaves: 2 });
    const pic = opts.profile ? opts.profile(relV) : Math.sin(relV * Math.PI);
    surf.put(x, y, { mat: opts.mat, tone: (opts.base ?? 0.55) + (n - 0.5) * 0.2 + speckle(seed, x, y) * 0.04 + (opts.toneOf ? opts.toneOf(relV) : 0), height: 2 + pic * (opts.relief ?? 2), alpha: 255 });
  });
}

/** A run of blocks across a band (a cornice of short bricks, a course of dressed stones), standing proud of the
 *  wall so it throws a soft shadow below it. */
export function blockBand(surf, y0, y1, opts) {
  blocks(surf, { ...opts, rows: 1, widths: opts.widths ?? [6, 10], relief: opts.relief ?? 1.4 }, { x0: 0, y0, x1: surf.w, y1 });
  surf.each((x, y, i) => (surf.height[i] += opts.lift ?? 2.5), 0, y0, surf.w, y1);
}

/**
 * A window in the box (x0, y0)-(x1, y1). `kind`: 'lattice' (leaded diamonds), 'grid' (square panes), 'cross' (four
 * panes), 'bars' (iron bars over the dark), 'slit' (a narrow arched opening), 'arch' (a round head), 'gothic' (a
 * pointed head) - an arched head combines with `panes`. `frame`, `glass`, `lead`, `sill` are materials; `shutters` a
 * material for a pair of open shutters beside it.
 */
export function windowAt(surf, x0, y0, x1, y1, opts) {
  const seed = opts.seed ?? 341;
  const frameW = opts.frameW ?? 2;
  const midX = (x0 + x1) / 2,
    openW = x1 - x0;
  const head = opts.head ?? (opts.kind === 'arch' || opts.kind === 'slit' ? 'round' : opts.kind === 'gothic' ? 'pointed' : 'flat');
  const rad = openW / 2;
  /** whether (x, y) is inside the opening's outline grown by `g` */
  const inside = (x, y, grainV) => {
    if (x < x0 - grainV || x >= x1 + grainV || y >= y1 + grainV) return false;
    if (head === 'flat') return y >= y0 - grainV;
    const top = y0 + rad;
    if (y >= top) return true;
    const dx = x + 0.5 - midX,
      dy = y + 0.5 - top;
    if (head === 'round') return dx * dx + dy * dy <= (rad + grainV) * (rad + grainV);
    // pointed: two arcs whose centres sit at the far jambs
    const nearest = Math.hypot(x + 0.5 - (x0 + openW * 0.15), dy),
      second = Math.hypot(x + 0.5 - (x1 - openW * 0.15), dy);
    return nearest <= openW * 0.85 + grainV && second <= openW * 0.85 + grainV && y + 0.5 >= y0 - grainV;
  };
  if (opts.shutters !== undefined) {
    const shutterW = opts.shutterW ?? Math.round(openW * 0.42);
    for (const [a, b] of [
      [x0 - frameW - shutterW, x0 - frameW],
      [x1 + frameW, x1 + frameW + shutterW],
    ])
      shutter(surf, a, y0 - frameW, b, y1 + frameW, { mat: opts.shutters, seed: seed + a, louvres: opts.louvres });
  }
  // the frame (or the stone surround) stands proud; the opening sits deep
  surf.each(
    (x, y) => {
      if (inside(x, y, 0) || !inside(x, y, frameW)) return;
      const n = fbm(seed, x, y, surf.w, surf.h, { cells: 8, octaves: 2 });
      surf.put(x, y, { mat: opts.frame, tone: (opts.frameTone ?? 0.5) + (n - 0.5) * 0.25 + speckle(seed, x, y) * 0.04, height: 2.6, alpha: 255 });
    },
    x0 - frameW - 1,
    y0 - frameW - 1 - (head === 'flat' ? 0 : rad),
    x1 + frameW + 1,
    y1 + frameW + 1,
  );
  const glassMat = opts.glass;
  surf.each(
    (x, y, i) => {
      if (!inside(x, y, 0)) return;
      const relU = (x + 0.5 - x0) / openW,
        relV = (y + 0.5 - y0) / (y1 - y0);
      let lead = false;
      const leadW = opts.leadW ?? 1.3;
      if (opts.kind === 'lattice') {
        const pic = opts.pitch ?? 5;
        lead = wrap(x + 0.5 - x0 + (y + 0.5 - y0), pic) < leadW || wrap(x + 0.5 - x0 - (y + 0.5 - y0), pic) < leadW;
      } else if (opts.kind === 'grid') {
        const pic = opts.pitch ?? 6;
        lead = wrap(x + 0.5 - x0 + 1, pic) < leadW || wrap(y + 0.5 - y0 + 1, pic) < leadW;
      } else if (opts.kind === 'cross' || opts.panes === 'cross') lead = Math.abs(x + 0.5 - midX) < 1 || Math.abs(y + 0.5 - (y0 + y1) / 2) < 1;
      else if (opts.kind === 'bars') lead = wrap(x + 0.5 - x0 + 1, opts.pitch ?? 4) < 1.4;
      if (opts.mullion && Math.abs(x + 0.5 - midX) < 1.2) lead = true;
      if (opts.transom && Math.abs(y + 0.5 - opts.transom) < 1.2) lead = true;
      if (lead) {
        surf.put(x, y, { mat: opts.lead ?? opts.frame, tone: opts.leadTone ?? 0.55, height: 1.6, alpha: 255 });
        return;
      }
      // the pane: dark, a little lighter toward the top, with a glint across it
      const glint = Math.abs(relU - relV * 0.6 - 0.2) < 0.06 ? 0.18 : 0;
      surf.put(x, y, { mat: glassMat, tone: (opts.glassTone ?? 0.3) + (1 - relV) * 0.12 + glint + speckle(seed + 2, x, y) * 0.04, height: -1, alpha: 255 });
      surf.flat[i] = opts.lit ? 1 : 0;
    },
    x0,
    y0 - (head === 'flat' ? 0 : rad),
    x1,
    y1,
  );
  if (opts.sill !== undefined) {
    box(x0 - frameW - 2, y1 + frameW, x1 + frameW + 2, y1 + frameW + 3, (x, y, relU, relV) =>
      surf.put(x, y, { mat: opts.sill, tone: 0.62 - relV * 0.3 + speckle(seed, x, y) * 0.04, height: 3.2 - relV, alpha: 255 }),
    );
  }
}

/** One shutter: vertical boards with a batten across top and bottom. */
export function shutter(surf, x0, y0, x1, y1, opts) {
  if (opts.louvres) {
    // a frame round slats that slope down and out, each lit along its top
    box(x0, y0, x1, y1, (x, y, relU, relV) => {
      const e = Math.min(relU * (x1 - x0), (1 - relU) * (x1 - x0), relV * (y1 - y0), (1 - relV) * (y1 - y0));
      if (e < 1.6) return surf.put(x, y, { mat: opts.mat, tone: 0.5 + (relU < 0.5 ? 0.06 : -0.06), height: 3 });
      const pos = (y - y0) / 3 - Math.floor((y - y0) / 3);
      surf.put(x, y, { mat: opts.mat, tone: 0.62 - pos * 0.4 + speckle(opts.seed ?? 1, x, y) * 0.04, height: 2 - pos });
    });
    return;
  }
  planks(surf, { mat: opts.mat, dir: 'v', count: Math.max(2, Math.round((x1 - x0) / 4)), seed: opts.seed, joints: false, base: 0.45, knots: 0 }, { x0, y0, x1, y1 });
  const battenH = 3;
  for (const rowY of [y0 + 3, y1 - 3 - battenH])
    box(x0, rowY, x1, rowY + battenH, (x, y, relU, relV) => surf.put(x, y, { mat: opts.mat, tone: 0.5 + speckle(opts.seed ?? 1, x, y) * 0.05, height: 2 + Math.sin(relV * Math.PI) }));
  box(x0, y0, x1, y1, (x, y) => {
    const i = surf.idx(x, y);
    if (i >= 0) surf.height[i] += 1.4;
  });
}

/** Iron strap hinges: a band across the door at y, ending in a spear point, studded. */
export function strap(surf, x0, x1, y, opts) {
  const tall = opts.h ?? 3;
  const dir = x1 > x0 ? 1 : -1;
  stroke(x0, y, x1, y, tall, tall, (x, rowY, relU, relV) => surf.put(x, rowY, { mat: opts.mat, tone: 0.42 + (1 - Math.abs(relV)) * 0.15, height: 3.2 + (1 - relV * relV), alpha: 255 }));
  polygon(
    [
      [x1, y - tall * 0.9],
      [x1 + dir * tall * 1.6, y],
      [x1, y + tall * 0.9],
    ],
    (x, rowY) => surf.put(x, rowY, { mat: opts.mat, tone: 0.45, height: 3.4, alpha: 255 }),
  );
  for (let x = x0 + dir * 3; dir > 0 ? x < x1 : x > x1; x += dir * 5)
    ellipse(x, y, 0.9, 0.9, (px, py) => surf.put(px, py, { mat: opts.mat, tone: 0.75, bump: 0.8 }));
}

/** A ring handle with its plate, centred at (cx, cy). */
export function ringHandle(surf, midX, midY, opts) {
  ellipse(midX, midY - 2, 2, 2, (x, y) => surf.put(x, y, { mat: opts.mat, tone: 0.35, height: 3.5 }));
  ellipse(midX, midY + 1.5, 3.6, 3.8, (x, y, relU, relV) => {
    const rad = Math.hypot(relU, relV);
    if (rad < 0.62) return;
    surf.put(x, y, { mat: opts.mat, tone: 0.45 - (relU + relV) * 0.18, height: 4.5 });
  });
}

/**
 * A door filling the box: `kind` 'plank' (boards and battens), 'zbrace', 'xbrace', 'strapped', 'grille' (a barred
 * window up top), 'clad' (riveted metal plates and diagonal straps), 'iron' (dark ribbed metal). `mat` the wood, `metal`
 * the ironwork.
 */
export function door(surf, x0, y0, x1, y1, opts) {
  const seed = opts.seed ?? 351;
  const w = x1 - x0,
    tall = y1 - y0;
  if (opts.kind === 'clad') {
    plates(surf, { mat: opts.metal, nx: 1, ny: 2, seed, base: 0.5 }, { x0, y0, x1, y1 });
    // a dark iron border, riveted, and two raised bars meeting in a chevron at the latch side
    box(x0, y0, x1, y1, (x, y, relU, relV) => {
      const e = Math.min(relU * w, (1 - relU) * w, relV * tall, (1 - relV) * tall);
      if (e < 5) surf.put(x, y, { mat: opts.frameMetal ?? opts.metal, tone: 0.22 + speckle(seed, x, y) * 0.05 + (e < 1 ? -0.1 : 0), height: 4 + Math.min(e, 2) * 0.4 });
    });
    const tip = [x1 - 7, y0 + tall / 2];
    for (const from of [
      [x0 + 9, y0 + 10],
      [x0 + 9, y1 - 10],
    ])
      stroke(from[0], from[1], tip[0], tip[1], 9, 9, (x, y, relU, relV) =>
        surf.put(x, y, { mat: opts.metal, tone: 0.55 + (1 - Math.abs(relV)) * 0.12 - Math.abs(relV) * 0.1 + speckle(seed + 4, x, y) * 0.05, height: 6 + (1 - relV * relV) * 1.5 }),
      );
    box(x0 + 5, y0 + 5, x0 + 12, y1 - 5, (x, y, relU) => surf.put(x, y, { mat: opts.metal, tone: 0.5 + Math.sin(relU * Math.PI) * 0.1, height: 5.5 }));
    for (let k = 0; k < 7; k++)
      for (const wrapPX of [x0 + 2, x1 - 3]) ellipse(wrapPX + 0.5, y0 + 5 + (k * (tall - 10)) / 6, 1.3, 1.3, (x, y, relU, relV) => surf.put(x, y, { mat: opts.metal, tone: 0.7 - (relU + relV) * 0.15, height: 7 }));
    for (const rowY of [y0 + 2, y1 - 3]) for (let k = 0; k < 4; k++) ellipse(x0 + 10 + (k * (w - 20)) / 3, rowY + 0.5, 1.3, 1.3, (x, y, relU, relV) => surf.put(x, y, { mat: opts.metal, tone: 0.7 - (relU + relV) * 0.15, height: 7 }));
    return;
  }
  if (opts.kind === 'iron') {
    plates(surf, { mat: opts.metal, nx: 1, ny: 1, seed, base: 0.3 }, { x0, y0, x1, y1 });
    for (let x = x0 + 4; x < x1 - 2; x += 5) box(x, y0 + 3, x + 2, y1 - 3, (px, py) => surf.put(px, py, { mat: opts.metal, tone: 0.42, bump: 1.4 }));
    return;
  }
  planks(surf, { mat: opts.mat, dir: 'v', count: opts.boards ?? 5, seed, joints: false, base: opts.base ?? 0.48, knots: 2, gapTone: 0.06, toneVar: 0.16, amp: 0.45, grain: 0.2 }, { x0, y0, x1, y1 });
  const battenH = Math.max(4, Math.round(tall * 0.06));
  const battens = opts.battens ?? [y0 + tall * 0.12, y1 - tall * 0.12 - battenH];
  for (const rowY of battens)
    box(x0 + 1, rowY, x1 - 1, rowY + battenH, (x, y, relU, relV) =>
      surf.put(x, y, { mat: opts.mat, tone: 0.42 + fbm(seed + 9, x * 3, y, surf.w, surf.h, { cells: 4, octaves: 2 }) * 0.2, height: 2.4 + Math.sin(relV * Math.PI) * 0.8 }),
    );
  if (opts.kind === 'zbrace') beam(surf, x0 + 4, battens[1] + 1, x1 - 4, battens[0] + battenH - 1, 5, { mat: opts.mat, seed: seed + 3, base: 0.44, lift: 2.2 });
  if (opts.kind === 'xbrace') {
    beam(surf, x0 + 4, battens[1] + 1, x1 - 4, battens[0] + battenH - 1, 5, { mat: opts.mat, seed: seed + 3, base: 0.44, lift: 2.2 });
    beam(surf, x0 + 4, battens[0] + battenH - 1, x1 - 4, battens[1] + 1, 5, { mat: opts.mat, seed: seed + 4, base: 0.44, lift: 2.4 });
  }
  if (opts.metal !== undefined && (opts.kind === 'strapped' || opts.straps)) {
    const side = opts.hinge === 'right' ? -1 : 1;
    const quoinX0 = side > 0 ? x0 + 1 : x1 - 1;
    for (const rowY of [y0 + tall * 0.15, y1 - tall * 0.15]) strap(surf, quoinX0, quoinX0 + side * w * 0.55, rowY, { mat: opts.metal });
  }
  if (opts.kind === 'grille') {
    const gx0 = x0 + w * 0.28,
      gx1 = x1 - w * 0.28,
      gy0 = y0 + tall * 0.2,
      gy1 = gy0 + tall * 0.16;
    windowAt(surf, gx0, gy0, gx1, gy1, { kind: 'bars', frame: opts.mat, glass: opts.dark ?? opts.metal, glassTone: 0.05, lead: opts.metal, pitch: 3, frameW: 2, seed });
  }
  if (opts.metal !== undefined && opts.handle !== false) ringHandle(surf, opts.hinge === 'right' ? x0 + w * 0.2 : x1 - w * 0.2, y0 + tall * 0.55, { mat: opts.metal });
  if (opts.studs && opts.metal !== undefined)
    for (const rowY of battens) for (let x = x0 + 3; x < x1 - 2; x += 5) ellipse(x + 0.5, rowY + battenH / 2, 0.9, 0.9, (px, py) => surf.put(px, py, { mat: opts.metal, tone: 0.7, bump: 1 }));
}

/** A column filling x0..x1: a shaft fluted with `flutes` grooves, a capital band at the top and a base at the foot. */
export function pillar(surf, x0, x1, opts) {
  const seed = opts.seed ?? 361;
  const w = x1 - x0;
  const cap = opts.cap ?? 6,
    foot = opts.foot ?? 6;
  box(x0, 0, x1, surf.h, (x, y, relU) => {
    const round = Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2));
    const flute = opts.flutes ? Math.cos(relU * Math.PI * 2 * opts.flutes) * 0.35 : 0;
    const n = fbm(seed, x, y, surf.w, surf.h, { cells: 6, octaves: 3 });
    const inCap = y < cap,
      inFoot = y >= surf.h - foot;
    surf.put(x, y, {
      mat: opts.mat,
      tone: (opts.base ?? 0.55) + (n - 0.5) * 0.25 + speckle(seed, x, y) * 0.04 - (inCap || inFoot ? 0.05 : 0),
      height: 2.5 + round * 2 + (inCap || inFoot ? 1.2 : flute),
      alpha: 255,
    });
  });
  if (opts.edgeShadow !== false) {
    box(x0 - 1, 0, x0, surf.h, (x, y) => surf.nudge(x, y, -0.12));
    box(x1, 0, x1 + 1, surf.h, (x, y) => surf.nudge(x, y, -0.18));
  }
  void w;
}

/**
 * An arched recess or opening: a round-headed hole (cx, its jambs x0..x1, its springing at y `spring`, its sill at
 * y1) drawn deep (`depth`), its dark `inner` toned `innerTone`, ringed by voussoirs of `ring` if given.
 */
export function arch(surf, x0, x1, spring, y1, opts) {
  const seed = opts.seed ?? 371;
  const midX = (x0 + x1) / 2,
    rad = (x1 - x0) / 2;
  const inArch = (x, y, grainV) => x >= x0 - grainV && x < x1 + grainV && y < y1 + grainV && (y >= spring || Math.hypot(x + 0.5 - midX, y + 0.5 - spring) <= rad + grainV);
  if (opts.ring !== undefined) {
    const ringW = opts.ringW ?? 4;
    surf.each((x, y) => {
      if (!inArch(x, y, ringW) || inArch(x, y, 0)) return;
      const a = Math.atan2(y + 0.5 - spring, x + 0.5 - midX);
      const k = y < spring ? Math.floor((a + Math.PI) / (Math.PI / (opts.stones ?? 9))) : 100 + Math.floor((y - spring) / 6);
      const joint = y < spring ? Math.abs(wrap((a + Math.PI) / (Math.PI / (opts.stones ?? 9)), 1) - 0.5) > 0.42 : wrap(y - spring, 6) < 0.8;
      surf.put(x, y, {
        mat: opts.ring,
        tone: joint ? 0.2 : 0.55 + (hash01(seed, k) - 0.5) * 0.2 + speckle(seed, x, y) * 0.05,
        height: joint ? 1.5 : 3,
        alpha: 255,
      });
    });
  }
  surf.each((x, y, i) => {
    if (!inArch(x, y, 0)) return;
    if (opts.fill) return opts.fill(x, y, i);
    const relV = (y - (spring - rad)) / (y1 - (spring - rad));
    surf.put(x, y, { mat: opts.inner, tone: (opts.innerTone ?? 0.15) + relV * (opts.fade ?? 0.12) + speckle(seed, x, y) * 0.03, height: -(opts.depth ?? 2), alpha: 255 });
  });
}

/** Shelves across the box, `rows` boards with goods on them: books, jars, bottles, sacks - each from `goods`. */
export function shelves(surf, x0, y0, x1, y1, opts) {
  const seed = opts.seed ?? 381;
  const rng = stream(seed);
  const rows = opts.rows ?? 4;
  const rowHigh = (y1 - y0) / rows;
  box(x0, y0, x1, y1, (x, y) => surf.put(x, y, { mat: opts.back, tone: 0.18 + speckle(seed, x, y) * 0.04, height: -2 }));
  for (const wrapPX of [x0, x1 - 3]) box(wrapPX, y0, wrapPX + 3, y1, (x, y, relU) => surf.put(x, y, { mat: opts.wood, tone: 0.45 + Math.sin(relU * Math.PI) * 0.1, height: 2 }));
  for (let k = 0; k < rows; k++) {
    const by = y0 + (k + 1) * rowHigh - 3;
    box(x0, by, x1, by + 3, (x, y, relU, relV) => surf.put(x, y, { mat: opts.wood, tone: 0.55 - relV * 0.25, height: 2 }));
    let x = x0 + 4;
    while (x < x1 - 6) {
      const kind = rng.pick(opts.goods ?? ['book']);
      const top = by - rowHigh + 5;
      if (kind === 'book') {
        const boardW = 2 + rng.int(3),
          battenH = Math.round(rowHigh * rng.range(0.55, 0.85));
        const mat = rng.pick(opts.spines);
        const lean = rng.next() < 0.12;
        box(x, by - battenH, x + boardW, by, (px, py, relU) => surf.put(lean ? px + Math.round((by - py) / 5) : px, py, { mat, tone: 0.45 + Math.sin(relU * Math.PI) * 0.15 - (py === by - battenH + 2 ? 0.2 : 0), height: 1 + Math.sin(relU * Math.PI) }));
        x += boardW + (rng.next() < 0.2 ? 2 : 0);
      } else if (kind === 'jar' || kind === 'bottle' || kind === 'pot') {
        const rad = kind === 'bottle' ? 1.6 : 2.6 + rng.next();
        const bodyH = kind === 'bottle' ? 7 : 6;
        const mat = rng.pick(opts.vessels ?? opts.spines);
        ellipse(x + rad, by - bodyH / 2, rad, bodyH / 2, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.45 - relU * 0.2 - relV * 0.1, height: 2 + (1 - relU * relU) }));
        if (kind === 'bottle') box(x + rad - 0.6, by - bodyH - 3, x + rad + 0.6, by - bodyH + 1, (px, py) => surf.put(px, py, { mat, tone: 0.5, height: 2 }));
        x += rad * 2 + 1.5;
      } else if (kind === 'sack') {
        const rad = 3 + rng.next() * 2;
        ellipse(x + rad, by - rad, rad, rad, (px, py, relU, relV) => surf.put(px, py, { mat: opts.cloth ?? opts.wood, tone: 0.5 - relU * 0.15 - relV * 0.15, height: 2 + (1 - relU * relU - relV * relV) * 2 }));
        x += rad * 2 + 1;
      } else x += 3;
      void top;
    }
  }
}

/**
 * A carved face on a plaque: brow, eye hollows, nose, mouth and a beard or mane, as a height field lit with the rest.
 * `kind` 'man', 'beast' (a lion's mane and muzzle) or 'demon' (horns). Fills the box.
 */
export function reliefFace(surf, x0, y0, x1, y1, opts) {
  const seed = opts.seed ?? 391;
  const w = x1 - x0,
    tall = y1 - y0,
    midX = (x0 + x1) / 2;
  const rng = stream(seed);
  const wide = rng.range(0.85, 1.1);
  box(x0, y0, x1, y1, (x, y, relU, relV) => {
    const px = (relU - 0.5) * 2 * wide,
      py = relV * 2 - 1;
    let hgt = 1.5;
    // the plaque's own bevelled frame
    const e = Math.min(relU, 1 - relU, relV, 1 - relV) * Math.min(w, tall);
    hgt += smooth(0, 3, e) * 0.8;
    const head = 1 - (px * px) / 0.55 - (py * py) / 0.85;
    if (head > 0) hgt += Math.sqrt(head) * 5;
    const brow = Math.exp(-((py + 0.32) ** 2) / 0.006) * (1 - Math.abs(px) * 1.4);
    hgt += Math.max(0, brow) * 2.2;
    for (const endX of [-0.28, 0.28]) {
      const dist = ((px - endX) ** 2) / 0.02 + ((py + 0.18) ** 2) / 0.012;
      if (dist < 1) hgt -= (1 - dist) * 3.2;
    }
    const nose = Math.exp(-(px * px) / 0.01) * smooth(-0.3, 0.1, py) * (1 - smooth(0.12, 0.2, py));
    hgt += nose * 3;
    const mouth = ((py - 0.38) ** 2) / 0.003 + (px * px) / 0.06;
    if (mouth < 1) hgt -= (1 - mouth) * (opts.kind === 'beast' ? 3.4 : 2);
    if (opts.kind !== 'beast' && py > 0.25 && head > -0.2) hgt += fbm(seed, x * 2, y, surf.w, surf.h, { cells: 8, octaves: 2 }) * 2.4 * smooth(0.25, 0.5, py);
    if (opts.kind === 'beast') {
      const mane = Math.abs(Math.hypot(px, py * 0.9) - 0.82);
      if (mane < 0.22) hgt += (0.22 - mane) * 12 + Math.sin(Math.atan2(py, px) * 14) * 0.8;
    }
    if (opts.kind === 'demon') for (const towardX of [-0.45, 0.45]) if (Math.abs(px - towardX - py * 0.2 * Math.sign(towardX)) < 0.12 && py < -0.55) hgt += 3;
    const n = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 8, octaves: 3 });
    surf.put(x, y, { mat: opts.mat, tone: (opts.base ?? 0.55) + (n - 0.5) * 0.25 + speckle(seed, x, y) * 0.04, height: hgt * 0.9, alpha: 255 });
  });
  void midX;
}

/** A band of carved runes across the box: glyphs cut as hollows in a raised strip. */
export function runes(surf, x0, y0, x1, y1, opts) {
  const rng = stream(opts.seed ?? 401);
  box(x0, y0, x1, y1, (x, y, relU, relV) => surf.put(x, y, { mat: opts.mat, tone: 0.45 + speckle(7, x, y) * 0.04, height: 2.5 + Math.sin(relV * Math.PI) * 0.6 }));
  const gridH = y1 - y0 - 4;
  for (let x = x0 + 2; x < x1 - 4; x += 5 + rng.int(2)) {
    const strokes = 2 + rng.int(3);
    for (let k = 0; k < strokes; k++) {
      const latA = x + rng.int(4),
        latAY = y0 + 2 + rng.int(gridH),
        latB = x + rng.int(4),
        by = y0 + 2 + rng.int(gridH);
      stroke(latA, latAY, latB, by, 1, 1, (px, py) => surf.put(px, py, { mat: opts.mat, tone: 0.18, height: 1 }));
    }
  }
}

/** A border round the whole picture `w` texels wide (a panel's frame, a slab's chamfer). */
export function frame(surf, w, opts) {
  surf.each((x, y) => {
    const e = Math.min(x, surf.w - 1 - x, y, surf.h - 1 - y);
    if (e >= w) return;
    surf.put(x, y, { mat: opts.mat, tone: (opts.base ?? 0.45) + speckle(opts.seed ?? 3, x, y) * 0.04 + (x < y ? 0.06 : -0.06), height: (opts.lift ?? 2.5) + (w - e) * 0.3 });
  });
}

/** Climbing leaves for a wall's flank: a bush rising from the foot at x across `spread` texels. */
export function bushAt(surf, x, spread, top, opts) {
  const rng = stream(opts.seed ?? 411);
  const n = Math.round(spread * (surf.h - top) * 0.06);
  for (let k = 0; k < n; k++) {
    const rowY = top + Math.pow(rng.next(), 0.7) * (surf.h - top);
    const wrapPX = x + (rng.next() - 0.5) * spread * clamp01(0.4 + (rowY - top) / (surf.h - top));
    leaf(surf, wrapPX, rowY, rng.range(1.6, 3), opts.mat, rng);
  }
}
