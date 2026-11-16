// @ts-check
// The flats' painters: billboards cut out by their alpha, standing on the picture's bottom row and filling its box.
// Here are the solid primitives they are built from (domes, cylinders, lathe shapes, limbs) and the growing things:
// trees, conifers, palms, dead trees, bushes, grass, flowers, fungi, cacti, rocks, stumps and logs. Props and lights
// are in props.js. A painter is given its box and a seed and lays material, tone and height; light comes after.
import { fbm, speckle, stream, hash01, smooth, clamp01 } from './procNoise.js';
import { ellipse, stroke, polygon, box } from './procSurface.js';

/** @typedef {import('./procSurface.js').Surface} Surface */

/** A dome: an ellipse whose height rises to its middle; `ragged` frays its rim; `tone(u, v)` adds to the tone. */
export function dome(surf, midX, midY, radX, radY, mat, opts = {}) {
  const seed = opts.seed ?? 501;
  ellipse(midX, midY, radX, radY, (x, y, relU, relV) => {
    const dist = relU * relU + relV * relV;
    if (opts.ragged && dist > 1 - opts.ragged && hash01(seed, x, y) < 0.55) return;
    const n = opts.noise === false ? 0.5 : fbm(seed, x, y, surf.w, surf.h, { cells: opts.cells ?? 6, octaves: 3 });
    surf.put(x, y, {
      mat,
      tone: (opts.base ?? 0.5) + (n - 0.5) * (opts.amp ?? 0.3) + speckle(seed, x, y) * (opts.fine ?? 0.05) + (opts.tone ? opts.tone(relU, relV) : 0),
      height: (opts.lift ?? 0) + Math.sqrt(Math.max(0, 1 - dist)) * (opts.relief ?? Math.min(radX, radY)),
      alpha: 255,
    });
  });
}

/** A limb: a tapered stroke lit as a cylinder, bark streaked along it. */
export function limb(surf, x0, y0, x1, y1, width0, width1, mat, opts = {}) {
  const seed = opts.seed ?? 511;
  stroke(x0, y0, x1, y1, width0, width1, (x, y, relU, relV) => {
    const streak = fbm(seed, x * 3, y * 0.35, surf.w, surf.h, { cells: 8, octaves: 2 }) * 0.7 + (Math.abs(relV) > 0.55 ? 0 : hash01(seed, x, 0) * 0.3);
    surf.put(x, y, {
      mat,
      tone: (opts.base ?? 0.45) + (streak - 0.5) * (opts.amp ?? 0.35) + speckle(seed, x, y) * 0.04,
      height: (opts.lift ?? 0) + Math.sqrt(Math.max(0, 1 - relV * relV)) * Math.max(1, (width0 + (width1 - width0) * relU) * 0.6),
      alpha: 255,
    });
  });
}

/** A body of revolution standing on (cx, bottom): `profile(t)` its half-width at t (0 the foot, 1 the top) over `h`. */
export function lathe(surf, midX, bottom, tall, profile, mat, opts = {}) {
  const seed = opts.seed ?? 521;
  let wide = 0;
  for (let k = 0; k <= 20; k++) wide = Math.max(wide, profile(k / 20));
  surf.each(
    (x, y) => {
      const frac = (bottom - y - 0.5) / tall;
      if (frac < 0 || frac > 1) return;
      const rad = profile(frac);
      if (rad <= 0) return;
      const relU = (x + 0.5 - midX) / rad;
      if (Math.abs(relU) > 1) return;
      const n = opts.noise === false ? 0.5 : fbm(seed, x, y, surf.w, surf.h, { cells: 6, octaves: 2 });
      surf.put(x, y, {
        mat: opts.matAt ? opts.matAt(frac, relU) : mat,
        tone: (opts.base ?? 0.5) + (n - 0.5) * (opts.amp ?? 0.2) + speckle(seed, x, y) * 0.04 + (opts.tone ? opts.tone(frac, relU) : 0),
        height: (opts.lift ?? 0) + Math.sqrt(Math.max(0, 1 - relU * relU)) * rad,
        alpha: 255,
      });
    },
    Math.max(0, midX - wide - 1),
    Math.max(0, bottom - tall - 1),
    Math.min(surf.w, midX + wide + 1),
    Math.min(surf.h, bottom),
  );
}

/** A box seen from a little above: its front face, a lit top and a shaded right side, `depth` texels deep. */
export function boxShape(surf, x0, y0, x1, y1, depth, mats, opts = {}) {
  const seed = opts.seed ?? 531;
  const dist = depth;
  // front
  box(x0, y0 + dist, x1 - dist, y1, (x, y) => surf.put(x, y, { mat: mats.front, tone: (opts.base ?? 0.45) + (opts.front ? opts.front(x, y) : 0) + speckle(seed, x, y) * 0.04, height: 2, alpha: 255, flat: 1 }));
  // top
  polygon(
    [
      [x0, y0 + dist],
      [x0 + dist, y0],
      [x1, y0],
      [x1 - dist, y0 + dist],
    ],
    (x, y) => surf.put(x, y, { mat: mats.top ?? mats.front, tone: (opts.base ?? 0.45) + 0.2 + (opts.top ? opts.top(x, y) : 0) + speckle(seed + 1, x, y) * 0.04, height: 2, alpha: 255, flat: 1 }),
  );
  // side
  polygon(
    [
      [x1 - dist, y0 + dist],
      [x1, y0],
      [x1, y1 - dist],
      [x1 - dist, y1],
    ],
    (x, y) => surf.put(x, y, { mat: mats.side ?? mats.front, tone: (opts.base ?? 0.45) - 0.18 + (opts.side ? opts.side(x, y) : 0) + speckle(seed + 2, x, y) * 0.04, height: 2, alpha: 255, flat: 1 }),
  );
}

/** Snow on every opaque texel whose upper neighbour is open, `depth` deep - a sprite's snowcap. */
export function snowCap(surf, mat, opts = {}) {
  const sub = surf.ss;
  const lay = [];
  for (let gridY = 0; gridY < surf.gh; gridY++)
    for (let gridX = 0; gridX < surf.gw; gridX++) {
      const i = gridY * surf.gw + gridX;
      if (!surf.alpha[i]) continue;
      const up = surf.grid(gridX, gridY - 1);
      if (up >= 0 && surf.alpha[up]) continue;
      const x = (gridX + 0.5) / sub - 0.5,
        y = (gridY + 0.5) / sub - 0.5;
      if (hash01(opts.seed ?? 3, x, y) > (opts.cover ?? 0.85)) continue;
      const dist = (1 + Math.round(hash01(opts.seed ?? 3, x, y, 2) * (opts.depth ?? 2))) * sub;
      for (let k = 0; k < dist; k++) lay.push(gridX, gridY + k, k / sub);
    }
  for (let k = 0; k < lay.length; k += 3) {
    const i = surf.grid(lay[k], lay[k + 1]);
    if (i < 0 || !surf.alpha[i]) continue;
    surf.mat[i] = mat;
    surf.tone[i] = 0.82 - lay[k + 2] * 0.12;
    surf.height[i] += 0.5;
  }
}

// ---- trees --------------------------------------------------------------------------------------------------------

/** A branching limb system from (x, y) heading `a` (radians, 0 up): `depth` levels, each limb `len` long and `w` wide. */
function branches(surf, rng, x, y, a, len, w, depth, mat, ends, opts) {
  const x1 = x + Math.sin(a) * len,
    y1 = y - Math.cos(a) * len;
  limb(surf, x, y, x1, y1, w, Math.max(1, w * 0.7), mat, { seed: opts.seed, base: opts.barkBase ?? 0.42 });
  if (depth <= 0 || len < 2.5) {
    ends.push([x1, y1]);
    return;
  }
  const kids = depth > 1 ? 2 + (rng.next() < 0.35 ? 1 : 0) : 2;
  for (let k = 0; k < kids; k++) {
    const spread = (opts.spread ?? 0.55) * (k - (kids - 1) / 2) + rng.range(-0.25, 0.25);
    branches(surf, rng, x1, y1, a + spread, len * rng.range(0.62, 0.8), Math.max(1, w * 0.68), depth - 1, mat, ends, opts);
  }
}

/**
 * A broadleaf tree filling its box: a trunk with a root flare, limbs, and a crown of leaf clusters. `crown` the crown's
 * share of the height, `lean` the trunk's sway, `leaf` and `bark` materials, `clusters` the crown's density, `twist`
 * a gnarled trunk, `tiers` stacked flat crowns (the pine-like and acacia shapes).
 */
export function broadleaf(surf, opts) {
  const rng = stream(opts.seed ?? 541);
  const fullW = surf.w,
    fullH = surf.h;
  const midX = fullW / 2 + (opts.offset ?? 0) * fullW;
  const crownH = fullH * (opts.crown ?? 0.62);
  const trunkTop = fullH - fullH * (opts.trunk ?? 0.5);
  const tileW = Math.max(2, fullW * (opts.girth ?? 0.11));
  const lean = (opts.lean ?? rng.range(-0.12, 0.12)) * fullW;
  // trunk, in a few bent segments, with a root flare
  const segs = 5;
  let px = midX,
    py = fullH - 1;
  for (let k = 1; k <= segs; k++) {
    const frac = k / segs;
    const normX = midX + lean * frac + (opts.twist ? Math.sin(frac * 5 + rng.next()) * fullW * 0.05 : rng.range(-0.6, 0.6));
    const normY = fullH - 1 - (fullH - 1 - trunkTop) * frac;
    limb(surf, px, py, normX, normY, tileW * (1.15 - frac * 0.45), tileW * (1.05 - frac * 0.45), opts.bark, { seed: (opts.seed ?? 1) + k, base: opts.barkBase ?? 0.4 });
    px = normX;
    py = normY;
  }
  for (const side of [-1, 1]) limb(surf, midX, fullH - 1 - tileW * 0.4, midX + side * tileW * 1.3, fullH - 1, tileW * 0.7, 1.5, opts.bark, { seed: (opts.seed ?? 1) + 40 + side, base: 0.35 });
  const ends = [];
  const top = { x: px, y: py };
  const limbs = opts.limbs ?? 4;
  for (let k = 0; k < limbs; k++) {
    const a = ((k + 0.5) / limbs - 0.5) * 2 * (opts.reach ?? 1.0) + rng.range(-0.15, 0.15);
    branches(surf, rng, top.x, top.y + rng.range(0, tileW), a, (crownH / 3.2) * rng.range(0.8, 1.1), tileW * 0.6, opts.depth ?? 2, opts.bark, ends, { seed: opts.seed, spread: 0.5 });
  }
  if (opts.bare) return;
  const radX = (fullW / 2) * (opts.width ?? 0.95),
    radY = (crownH / 2) * (opts.height ?? 0.92);
  const ccx = fullW / 2 + lean * 0.6,
    ccy = 1 + radY;
  const size = (opts.leafSize ?? 1) * Math.max(1, fullW / 36);
  const clumps = [];
  const n = Math.round((radX * radY * (opts.clusters ?? 1)) / (10 * size * size));
  for (let k = 0; k < n; k++) {
    const a = rng.next() * Math.PI * 2,
      rad = Math.sqrt(rng.next());
    let y = ccy + Math.sin(a) * rad * radY;
    if (opts.tiers) y = Math.round((y - ccy) / (radY / opts.tiers)) * (radY / opts.tiers) + ccy + rng.range(-1.5, 1.5);
    clumps.push([ccx + Math.cos(a) * rad * radX, y, rng.range(2.2, 4) * size]);
  }
  for (const [x, y] of ends) if (y < ccy + radY) clumps.push([x, y, rng.range(2, 3.4) * size]);
  if (opts.mass !== false) crownMass(surf, ccx, ccy, radX * 0.86, radY * 0.86, opts);
  foliage(surf, clumps, { ...opts, ccx, ccy, rx: radX, ry: radY });
}

/**
 * A crown's shadowed body: an ellipse whose rim is pushed in and out by noise, laid dark behind the leaf clumps so
 * the crown reads as one mass with no holes through it, its lower right the darkest.
 */
export function crownMass(surf, midX, midY, radX, radY, opts) {
  const seed = (opts.seed ?? 547) + 31;
  surf.each(
    (x, y) => {
      const relU = (x + 0.5 - midX) / radX,
        relV = (y + 0.5 - midY) / radY;
      const a = Math.atan2(relV, relU);
      const rim = 1 + (fbm(seed, Math.cos(a) * 8 + 8, Math.sin(a) * 8 + 8, 16, 16, { cells: 4, octaves: 2 }) - 0.5) * 0.5;
      const dist = Math.hypot(relU, relV) / rim;
      if (dist > 1) return;
      const jitter = (hash01(seed, x, y) - 0.5) * (opts.dither ?? 0.42);
      surf.put(x, y, { mat: opts.leaf, tone: (opts.leafBase ?? 0.42) - 0.16 - (relU + relV) * 0.08 + jitter, height: 2, alpha: 255, flat: 1 });
    },
    midX - radX * 1.3,
    midY - radY * 1.3,
    midX + radX * 1.3,
    midY + radY * 1.3,
  );
}

/**
 * Leaf clumps in a fine dither: each clump lit as a rough ball from the top left, every texel jittered hard, its rim
 * frayed, with `hilite` and `shade` leaves (other materials) picked out here and there - the painterly speckle of a
 * classic crown. `clumps` are [x, y, r]; `ccx, ccy, rx, ry` the crown's ellipse for its overall light.
 */
export function foliage(surf, clumps, opts) {
  const seed = opts.seed ?? 547;
  const [lightX, lightY] = [-0.62, -0.78];
  clumps.sort((pic, place) => pic[1] - place[1]);
  for (const [midX, midY, rad] of clumps) {
    const gridX = (midX - (opts.ccx ?? midX)) / (opts.rx ?? 1),
      gridY = (midY - (opts.ccy ?? midY)) / (opts.ry ?? 1);
    const crownLit = -gridX * 0.12 - gridY * 0.16;
    surf.each(
      (x, y) => {
        const dx = (x + 0.5 - midX) / rad,
          dy = (y + 0.5 - midY) / rad;
        const wob = (fbm(seed, x, y, surf.w, surf.h, { cells: 10, octaves: 2 }) - 0.5) * 0.7;
        const dist = Math.hypot(dx, dy) + wob * 0.5;
        if (dist > 1) return;
        const tall = hash01(seed, x, y);
        if (dist > 0.62 && tall < (dist - 0.62) / 0.38) return;
        const normZ = Math.sqrt(Math.max(0, 1 - dist * dist));
        const lit = -(dx * lightX + dy * lightY) * 0.28 + normZ * 0.08;
        const jitter = (hash01(seed + 1, x, y) - 0.5) * (opts.dither ?? 0.42);
        let mat = opts.leaf,
          tone = (opts.leafBase ?? 0.42) + lit + crownLit + jitter;
        const pick = hash01(seed + 2, x, y);
        if (opts.hilite !== undefined && lit + crownLit > 0.05 && pick < (opts.hiliteShare ?? 0.12)) {
          mat = opts.hilite;
          tone = 0.45 + jitter * 0.6 + lit;
        } else if (opts.shade !== undefined && lit + crownLit < -0.08 && pick < (opts.shadeShare ?? 0.1)) {
          mat = opts.shade;
          tone = 0.3 + jitter * 0.6;
        }
        surf.put(x, y, { mat, tone, height: 3, alpha: 255, flat: 1 });
      },
      midX - rad - 1,
      midY - rad - 1,
      midX + rad + 1,
      midY + rad + 1,
    );
  }
}

/** A conifer: a thin trunk and drooping tiers of needle strokes, narrowing to the tip. */
export function conifer(surf, opts) {
  const rng = stream(opts.seed ?? 551);
  const fullW = surf.w,
    fullH = surf.h;
  const midX = fullW / 2;
  const foot = fullH * (opts.foot ?? 0.1);
  limb(surf, midX, fullH - 1, midX, 2, Math.max(2, fullW * 0.08), 1, opts.bark, { seed: opts.seed, base: 0.35 });
  const tiers = opts.tiers ?? Math.max(5, Math.round(fullH / 9));
  const span = fullH - foot - 2;
  for (let k = tiers - 1; k >= 0; k--) {
    const frac = k / (tiers - 1); // 0 the top tier, 1 the lowest
    const tipY = 2 + span * (k / tiers) + span / tiers;
    const half = (fullW / 2) * (0.18 + 0.82 * Math.pow(frac, opts.shape ?? 0.85)) * (opts.width ?? 0.96);
    const n = Math.round(half * (opts.density ?? 4.5));
    for (let j = 0; j < n; j++) {
      const side = j % 2 ? 1 : -1;
      const reach = half * rng.range(0.35, 1);
      const startX = midX + side * rng.range(0, 1.5),
        startY = tipY - (span / tiers) * rng.range(0.6, 1.1);
      const endX = midX + side * reach,
        endY = tipY + rng.range(-1, 2) - (1 - reach / half) * 2;
      const light = side < 0 ? 0.1 : -0.1;
      stroke(startX, startY, endX, endY, 2.4, 1, (x, y, relU, relV) => {
        const pick = hash01((opts.seed ?? 3) + 5, x, y);
        const hi = opts.hilite !== undefined && pick < 0.07 && side < 0;
        surf.put(x, y, {
          mat: hi ? opts.hilite : opts.needle,
          tone: (hi ? 0.5 : 0.4) + light + relU * 0.12 - Math.abs(relV) * 0.1 + speckle(opts.seed ?? 3, x, y) * 0.2 - frac * 0.06,
          height: 3 + (1 - Math.abs(relV)) * 1.2,
          alpha: 255,
          flat: 1,
        });
      });
    }
  }
}

/** A palm: a curved, ringed trunk and a crown of arching fronds. */
export function palm(surf, opts) {
  const rng = stream(opts.seed ?? 561);
  const fullW = surf.w,
    fullH = surf.h;
  const bend = (opts.bend ?? rng.range(-0.2, 0.2)) * fullW;
  const crownY = fullH * (opts.crownAt ?? 0.22);
  let px = fullW / 2,
    py = fullH - 1;
  const tileW = Math.max(2.5, fullW * 0.1);
  const segs = 8;
  for (let k = 1; k <= segs; k++) {
    const frac = k / segs;
    const normX = fullW / 2 + bend * frac * frac,
      normY = fullH - 1 - (fullH - 1 - crownY) * frac;
    limb(surf, px, py, normX, normY, tileW * (1 - frac * 0.3), tileW * (1 - frac * 0.3), opts.bark, { seed: (opts.seed ?? 1) + k, base: 0.5 });
    // a ring at each segment's top
    stroke(normX - tileW * 0.6, normY, normX + tileW * 0.6, normY, 1, 1, (x, y) => surf.put(x, y, { mat: opts.bark, tone: 0.25, bump: 0.5 }));
    px = normX;
    py = normY;
  }
  const fronds = opts.fronds ?? 10;
  for (let k = 0; k < fronds; k++) {
    const side = k % 2 ? 1 : -1;
    const spread = 0.55 + ((k >> 1) / Math.max(1, fronds / 2)) * 0.6;
    const reach = (fullW / 2) * rng.range(0.8, 1) * Math.min(1, spread);
    const rise = fullH * rng.range(0.04, 0.12),
      droop = fullH * rng.range(0.1, 0.22) * spread;
    let x = px,
      y = py;
    const steps = 12;
    for (let j = 1; j <= steps; j++) {
      const frac = j / steps;
      const normX = px + side * reach * frac,
        normY = py - rise * Math.sin(Math.PI * frac * 0.7) + droop * frac * frac;
      stroke(x, y, normX, normY, 2, 1.5, (wrapX, wrapY) => surf.put(wrapX, wrapY, { mat: opts.leaf, tone: 0.32, height: 5, alpha: 255 }));
      const leafLen = 5 * (1 - frac * 0.6);
      for (const dist of [-1, 1]) {
        const lightX = normX + dist * 1.2,
          lightY = normY + leafLen;
        stroke(normX, normY, lightX + side * 1.5, lightY, 1.4, 1, (wrapX, wrapY, relU) =>
          surf.put(wrapX, wrapY, { mat: opts.leaf, tone: 0.42 + (dist < 0 ? 0.1 : -0.04) - relU * 0.08 + speckle(k + j, wrapX, wrapY) * 0.08, height: 4, alpha: 255 }),
        );
      }
      x = normX;
      y = normY;
    }
  }
  dome(surf, px, py, tileW * 0.9, tileW * 0.7, opts.bark, { base: 0.35, relief: 2, lift: 4 });
}

/** A rock spire: a tall, faceted, tapering stone, broad at its foot. */
export function spire(surf, opts) {
  const rng = stream(opts.seed ?? 641);
  const fullW = surf.w,
    fullH = surf.h;
  const peaks = opts.peaks ?? 1 + rng.int(2);
  for (let k = 0; k < peaks; k++) {
    const midX = fullW / 2 + (k - (peaks - 1) / 2) * fullW * 0.3 + rng.range(-2, 2);
    const top = fullH * rng.range(0, 0.25) * (k ? 1.6 : 1),
      half = (fullW / 2) * rng.range(0.55, 0.85) / Math.max(1, peaks * 0.75);
    const lean = rng.range(-0.25, 0.25) * half;
    const pts = [
      [midX - half, fullH],
      [midX - half * 0.6, fullH * 0.6],
      [midX - half * 0.25 + lean, top + fullH * 0.08],
      [midX + lean, top],
      [midX + half * 0.3 + lean, top + fullH * 0.12],
      [midX + half * 0.7, fullH * 0.55],
      [midX + half, fullH],
    ];
    const seed = (opts.seed ?? 0) + k * 17;
    polygon(pts, (x, y, relU) => {
      const facet = Math.floor(fbm(seed, x, y, surf.w, surf.h, { cells: 3, octaves: 2 }) * 5);
      const n = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 8, octaves: 3 });
      surf.put(x, y, {
        mat: opts.mat,
        tone: (opts.base ?? 0.45) + (n - 0.5) * 0.35 + (facet % 2 ? 0.06 : -0.04) + speckle(seed, x, y) * 0.06,
        height: Math.sin(relU * Math.PI) * half * 0.8 + facet * 1.6,
        alpha: 255,
      });
    });
  }
  if (opts.moss !== undefined) snowCap(surf, opts.moss, { depth: 1, cover: 0.5, seed: opts.seed });
}

/** A bush: leaf clumps heaped in a mound from the ground, dithered as a crown is; `stems` shows its stems below. */
export function bush(surf, opts) {
  const rng = stream(opts.seed ?? 571);
  const fullW = surf.w,
    fullH = surf.h;
  const foot = opts.stems ? fullH * 0.25 : 0;
  if (opts.stems) for (let k = 0; k < 4; k++) limb(surf, fullW / 2 + rng.range(-2, 2), fullH - 1, fullW / 2 + rng.range(-fullW * 0.3, fullW * 0.3), fullH * 0.45, 2, 1, opts.bark ?? opts.leaf, { seed: k });
  const clumps = [];
  const size = Math.max(1, Math.min(fullW, fullH) / 22);
  const n = Math.round((fullW * (fullH - foot)) / (14 * size * size)) + 3;
  for (let k = 0; k < n; k++) {
    const relV = Math.pow(rng.next(), 0.8);
    const half = (fullW / 2 - 2) * Math.sqrt(Math.max(0.05, 1 - relV * relV * 0.85));
    clumps.push([fullW / 2 + rng.range(-1, 1) * half, fullH - 1 - foot - relV * (fullH - foot) * 0.8 + 2, rng.range(2.4, 4.2) * size]);
  }
  foliage(surf, clumps, { ...opts, ccx: fullW / 2, ccy: fullH * 0.5, rx: fullW / 2, ry: fullH / 2 });
  if (opts.flowers !== undefined)
    for (let k = 0; k < (opts.count ?? 8); k++) {
      const [x, y] = clumps[rng.int(clumps.length)];
      ellipse(x + rng.range(-2, 2), y + rng.range(-3, 1), 1.1, 1.1, (px, py) => surf.put(px, py, { mat: opts.flowers, tone: rng.range(0.5, 0.75), height: 4, alpha: 255, flat: 1 }));
    }
}

/** A grass tuft or reeds: thin blades sprung from the foot, arching outward. */
export function tuft(surf, opts) {
  const rng = stream(opts.seed ?? 581);
  const fullW = surf.w,
    fullH = surf.h;
  const n = opts.blades ?? Math.round(fullW * 0.9) + 4;
  for (let k = 0; k < n; k++) {
    const latB = fullW / 2 + rng.range(-fullW * 0.25, fullW * 0.25);
    const lean = rng.range(-1, 1) * (opts.spread ?? 0.5);
    const len = fullH * rng.range(0.45, 1);
    let x = latB,
      y = fullH - 1;
    const steps = 6;
    for (let j = 1; j <= steps; j++) {
      const frac = j / steps;
      const normX = latB + lean * fullW * 0.5 * frac * frac,
        normY = fullH - 1 - len * frac * (1 - lean * lean * 0.3 * frac);
      stroke(x, y, normX, normY, (opts.width ?? 1.6) * (1 - frac * 0.5), 1, (px, py) =>
        surf.put(px, py, { mat: opts.mat, tone: 0.35 + frac * 0.25 + (lean < 0 ? 0.08 : -0.05) + speckle(k, px, py) * 0.08, height: 2 + frac, alpha: 255 }),
      );
      x = normX;
      y = normY;
    }
    if (opts.heads !== undefined && rng.next() < 0.5) ellipse(x, y, 1, 2, (px, py) => surf.put(px, py, { mat: opts.heads, tone: rng.range(0.4, 0.7), bump: 1, alpha: 255 }));
  }
}

/** A flowering plant: stems with leaves and blooms of `petal`. `tall` gives a spike of bells; else round heads. */
export function flower(surf, opts) {
  const rng = stream(opts.seed ?? 591);
  const fullW = surf.w,
    fullH = surf.h;
  const stems = opts.stems ?? Math.max(1, Math.round(fullW / 8));
  for (let k = 0; k < stems; k++) {
    const latB = fullW / 2 + rng.range(-fullW * 0.2, fullW * 0.2);
    const tipX = latB + rng.range(-fullW * 0.2, fullW * 0.2),
      tipY = fullH * rng.range(0.05, 0.35);
    limb(surf, latB, fullH - 1, tipX, tipY, 1.4, 1, opts.leaf, { seed: k, base: 0.35 });
    for (let j = 0; j < 2; j++) {
      const lightY = fullH - 1 - (fullH - tipY) * rng.range(0.15, 0.5);
      ellipse(latB + (tipX - latB) * 0.3 + (j ? 2 : -2), lightY, 2.2, 1.1, (px, py, relU) => surf.put(px, py, { mat: opts.leaf, tone: 0.45 - relU * 0.1, height: 2, alpha: 255 }));
    }
    if (opts.tall) {
      for (let j = 0; j < 5; j++) dome(surf, tipX + (j % 2 ? 1 : -1), tipY + j * 2.2, 1.4, 1.2, opts.petal, { base: 0.55 - j * 0.04, relief: 1.2, noise: false });
    } else {
      const rad = Math.max(1.5, fullW * (opts.bloom ?? 0.12));
      for (let a = 0; a < 6; a++) dome(surf, tipX + Math.cos(a) * rad * 0.7, tipY + Math.sin(a) * rad * 0.6, rad * 0.55, rad * 0.5, opts.petal, { base: 0.55, relief: 1.2, noise: false });
      dome(surf, tipX, tipY, rad * 0.4, rad * 0.4, opts.heart ?? opts.petal, { base: 0.3, relief: 1.5, noise: false });
    }
  }
}

/** A toadstool or a cluster of them: a stem and a domed cap. */
export function mushroom(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const capH = fullH * 0.42;
  lathe(surf, fullW / 2, fullH, fullH - capH * 0.6, (frac) => fullW * 0.16 * (1.1 - frac * 0.3), opts.stem, { base: 0.6, tone: (frac, relU) => -relU * 0.1 });
  ellipse(fullW / 2, capH * 0.75, fullW / 2 - 0.5, capH * 0.7, (x, y, relU, relV) => {
    if (relV > 0.45) return;
    surf.put(x, y, { mat: opts.cap, tone: 0.5 - relV * 0.15 + speckle(3, x, y) * 0.05 + (opts.spots && hash01(9, x >> 1, y >> 1) > 0.85 ? 0.35 : 0), height: 4 + Math.sqrt(Math.max(0, 1 - relU * relU - relV * relV)) * 4, alpha: 255 });
  });
}

/** A cactus: a ribbed column with arms, spines picked out. */
export function cactus(surf, opts) {
  const rng = stream(opts.seed ?? 601);
  const fullW = surf.w,
    fullH = surf.h;
  const cellW = Math.max(3, fullW * (opts.girth ?? 0.24));
  const rib = (midX, top, bottom, w) =>
    box(midX - w / 2, top, midX + w / 2, bottom, (x, y, relU) => {
      const round = Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2));
      const ribs = Math.cos(relU * Math.PI * 2 * Math.max(2, Math.round(w / 3))) * 0.3;
      surf.put(x, y, { mat: opts.mat, tone: 0.45 + ribs * 0.4 - relU * 0.15 + (hash01(5, x, y) > 0.93 ? 0.35 : 0), height: 2 + round * w * 0.5 + ribs, alpha: 255 });
    });
  ellipse(fullW / 2, fullH * 0.08 + cellW / 2, cellW / 2, cellW / 2, (x, y, relU, relV) => surf.put(x, y, { mat: opts.mat, tone: 0.5 - relU * 0.15 - relV * 0.1, height: 2 + (1 - relU * relU) * 3, alpha: 255 }));
  rib(fullW / 2, fullH * 0.08 + cellW / 2, fullH, cellW);
  const arms = opts.arms ?? 2;
  for (let k = 0; k < arms; k++) {
    const side = k % 2 ? 1 : -1;
    const latAY = fullH * rng.range(0.35, 0.6),
      latA = fullW / 2 + side * (cellW / 2 + fullW * 0.18);
    const armW = cellW * 0.7;
    box(Math.min(fullW / 2, latA), latAY - armW / 2, Math.max(fullW / 2, latA), latAY + armW / 2, (x, y, relU, relV) => surf.put(x, y, { mat: opts.mat, tone: 0.42 - relV * 0.15, height: 2 + Math.sin(relV * Math.PI) * armW * 0.4, alpha: 255 }));
    const top = latAY - fullH * rng.range(0.15, 0.3);
    rib(latA, top, latAY + armW / 2, armW);
    ellipse(latA, top, armW / 2, armW / 2, (x, y, relU, relV) => surf.put(x, y, { mat: opts.mat, tone: 0.5 - relU * 0.15 - relV * 0.1, height: 2 + (1 - relU * relU) * 2, alpha: 255 }));
  }
}

/**
 * A rock or a heap of them: overlapping lumps, each faceted by a cell field and lit hard. `lumps` how many, `tall` a
 * spire's height share, `moss` a material sprinkled on the tops.
 */
export function boulder(surf, opts) {
  const rng = stream(opts.seed ?? 611);
  const fullW = surf.w,
    fullH = surf.h;
  const lumps = opts.lumps ?? 3;
  const parts = [];
  // a pile: a bottom course of stones across the width, the rest stacked on them
  const base = Math.max(1, Math.min(lumps, Math.round(lumps * 0.6)));
  for (let k = 0; k < lumps; k++) {
    const onTop = k >= base;
    const share = fullW / base;
    const radX = onTop ? share * rng.range(0.4, 0.6) : share * rng.range(0.5, 0.7);
    const radY = Math.min(fullH * (onTop ? 0.4 : 0.55), radX * rng.range(0.7, 1));
    const midX = onTop ? fullW / 2 + rng.range(-0.5, 0.5) * (fullW - radX * 2) * 0.6 : share * (k + 0.5) + rng.range(-0.15, 0.15) * share;
    const midY = onTop ? fullH - radY * 1.6 - rng.range(0, 0.15) * fullH : fullH - radY * rng.range(0.8, 0.95);
    parts.push([Math.max(radX, Math.min(fullW - radX, midX)), Math.max(radY, midY), radX, radY]);
  }
  // one height field over all the lumps (the highest wins); where two lumps nearly meet the crease is dark, and each
  // lump is lit as its own round stone
  const seed = opts.seed ?? 0;
  surf.each((x, y, i) => {
    let best = 0,
      second = 0,
      lit = 0,
      edge = 1;
    for (const [midX, midY, radX, radY] of parts) {
      const relU = (x + 0.5 - midX) / radX,
        relV = (y + 0.5 - midY) / radY;
      const dist = relU * relU + relV * relV;
      if (dist >= 1) continue;
      const hgt = Math.sqrt(1 - dist) * Math.min(radX, radY);
      if (hgt > best) {
        second = best;
        best = hgt;
        edge = dist;
        lit = -(relU * -0.62 + relV * -0.78) * 0.3 + Math.sqrt(1 - dist) * 0.15;
      } else if (hgt > second) second = hgt;
    }
    if (best <= 0) return;
    const n = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 8, octaves: 3 });
    const crease = second > 0 && best - second < 1.6 ? 0.3 : 0;
    surf.mat[i] = opts.mat;
    surf.tone[i] = (opts.base ?? 0.45) + lit + (n - 0.5) * 0.25 + speckle(seed, x, y) * 0.08 - crease - Math.max(0, edge - 0.8) * 0.5;
    surf.height[i] = best;
    surf.flat[i] = 1;
    surf.alpha[i] = 255;
  });
  if (opts.moss !== undefined)
    surf.each((x, y, i) => {
      if (!surf.alpha[i] || y > fullH * 0.7) return;
      const up = surf.idx(x, y - 1);
      const top = up < 0 || !surf.alpha[up] || hash01(opts.seed ?? 1, x, y) > 0.8;
      if (top && fbm(opts.seed ?? 4, x, y, surf.w, surf.h, { cells: 4, octaves: 2 }) > 0.5) {
        surf.mat[i] = opts.moss;
        surf.tone[i] = 0.4 + hash01(2, x, y) * 0.25;
      }
    });
  if (opts.ground !== undefined) box(0, fullH - 2, fullW, fullH, (x, y) => (hash01(7, x, y) > 0.4 ? surf.put(x, y, { mat: opts.ground, tone: 0.4 + hash01(8, x, y) * 0.2, height: 0.5, alpha: 255 }) : null));
}

/** A stump: a short, rooted trunk with its cut top showing rings - or, `broken`, a jagged and hollow top. */
export function stump(surf, opts) {
  const rng = stream(opts.seed ?? 615);
  const fullW = surf.w,
    fullH = surf.h;
  const rad = fullW * 0.3;
  const top = opts.broken ? fullH * 0.12 : fullH * 0.35;
  const jag = (x) => (opts.broken ? top + Math.abs(Math.sin(x * 0.9 + 1.3)) * fullH * 0.25 + fbm(opts.seed ?? 3, x, 0, surf.w, 8, { cells: 6, octaves: 2 }) * fullH * 0.15 : top);
  surf.each((x, y) => {
    if (y < top) return;
    const frac = (fullH - y) / (fullH - top);
    const half = rad * (1.2 - frac * 0.3) + (frac < 0.18 ? (0.18 - frac) * fullW * 1.1 : 0);
    if (Math.abs(x + 0.5 - fullW / 2) > half || y < jag(x)) return;
    const relU = (x + 0.5 - fullW / 2) / half;
    const n = fbm(opts.seed ?? 5, x * 2, y * 0.6, surf.w, surf.h, { cells: 6, octaves: 3 });
    surf.put(x, y, { mat: opts.bark, tone: 0.42 + (n - 0.5) * 0.45 - relU * 0.15 + speckle(9, x, y) * 0.06, height: Math.sqrt(Math.max(0, 1 - relU * relU)) * half, alpha: 255 });
  });
  for (const side of [-1, 1]) limb(surf, fullW / 2 + side * rad * 0.6, fullH - 4, fullW / 2 + side * fullW * 0.48, fullH - 1, 5, 1.5, opts.bark, { seed: side + 9 });
  if (opts.broken) {
    ellipse(fullW / 2, jag(fullW / 2) + 4, rad * 0.5, 3, (x, y) => surf.put(x, y, { mat: opts.bark, tone: 0.08, height: -2 }));
    for (let k = 0; k < 2; k++) limb(surf, fullW / 2 + (k ? rad : -rad) * 0.7, fullH * 0.4, fullW / 2 + (k ? 1 : -1) * fullW * 0.45, fullH * rng.range(0.1, 0.3), 3, 1, opts.bark, { seed: k + 3 });
    return;
  }
  ellipse(fullW / 2, top, rad * 0.95, rad * 0.35, (x, y, relU, relV) => {
    const cornerR = Math.hypot(relU, relV);
    surf.put(x, y, { mat: opts.wood ?? opts.bark, tone: 0.55 + (Math.sin(cornerR * 14) > 0.6 ? -0.15 : 0.05) - cornerR * 0.1, height: 6, alpha: 255, flat: 1 });
  });
}

/** Fallen logs: one or two horizontal trunks with their cut ends toward the viewer and broken twigs. */
export function logs(surf, opts) {
  const rng = stream(opts.seed ?? 621);
  const fullW = surf.w,
    fullH = surf.h;
  const count = opts.count ?? 2;
  for (let k = 0; k < count; k++) {
    const rad = fullH * rng.range(0.18, 0.26);
    const y = fullH - rad - k * rad * 1.1,
      x0 = fullW * rng.range(0.05, 0.2),
      x1 = fullW * rng.range(0.75, 0.95);
    stroke(x0, y + (k ? -2 : 2), x1, y, rad * 2, rad * 2, (x, rowY, relU, relV) =>
      surf.put(x, rowY, { mat: opts.bark, tone: 0.42 - relV * 0.15 + fbm(k + 3, x, rowY * 3, surf.w, surf.h, { cells: 6, octaves: 2 }) * 0.25, height: 3 + Math.sqrt(Math.max(0, 1 - relV * relV)) * rad, alpha: 255 }),
    );
    ellipse(x1, y, rad * 0.55, rad, (x, rowY, relU, relV) => {
      const cornerR = Math.hypot(relU, relV);
      surf.put(x, rowY, { mat: opts.wood ?? opts.bark, tone: 0.6 + (Math.sin(cornerR * 10) > 0.5 ? -0.12 : 0) - cornerR * 0.15, height: 3 + rad, alpha: 255, flat: 1 });
    });
    for (let j = 0; j < 3; j++) {
      const latB = x0 + (x1 - x0) * rng.range(0.15, 0.85);
      limb(surf, latB, y - rad * 0.6, latB + rng.range(-8, 8), y - rad - rng.range(4, fullH * 0.35), 2, 1, opts.bark, { seed: j + k * 5 });
    }
  }
}

/** Hanging roots or vines: strands falling from the top edge, wavering. */
export function strands(surf, opts) {
  const rng = stream(opts.seed ?? 631);
  const n = opts.count ?? Math.max(2, Math.round(surf.w / 5));
  for (let k = 0; k < n; k++) {
    let x = (k + 0.5) * (surf.w / n) + rng.range(-1, 1),
      y = 0;
    const len = surf.h * rng.range(0.5, 1);
    while (y < len) {
      const normX = x + rng.range(-1, 1),
        normY = y + rng.range(1.5, 3);
      limb(surf, x, y, normX, normY, 1.6, 1.2, opts.mat, { seed: k, base: 0.4 });
      if (opts.leaf !== undefined && rng.next() < 0.3) dome(surf, normX + rng.range(-2, 2), normY, 1.6, 1.2, opts.leaf, { base: 0.45, noise: false, relief: 1 });
      x = normX;
      y = normY;
    }
  }
}

/** A ground patch: a low, wide mound of `mat` with things on it (`dots` of another material). */
export function mound(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  ellipse(fullW / 2, fullH, fullW / 2, fullH * 0.9, (x, y, relU, relV) => {
    if (y >= fullH) return;
    const n = fbm(opts.seed ?? 7, x, y, surf.w, surf.h, { cells: 6, octaves: 3 });
    if (Math.hypot(relU, relV) > 0.85 && n < 0.5) return;
    surf.put(x, y, { mat: opts.mat, tone: 0.45 + (n - 0.5) * 0.4, height: (1 - relU * relU) * 3, alpha: 255 });
  });
  if (opts.dots !== undefined) {
    const rng = stream(opts.seed ?? 8);
    for (let k = 0; k < (opts.count ?? 6); k++) {
      const x = fullW * rng.range(0.15, 0.85),
        y = fullH * rng.range(0.4, 0.9);
      dome(surf, x, y, rng.range(1.5, 3.5), rng.range(1.2, 2.5), opts.dots, { base: rng.range(0.35, 0.6), relief: 2, noise: false });
    }
  }
}

export { clamp01, smooth };
