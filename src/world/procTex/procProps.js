// @ts-check
// The props' painters: the clutter, furnishing, treasure and light flats of towns, houses and dungeons. Each fills its
// box standing on the bottom row, built from the solid primitives in procSprites.js and lit with the rest; a light's
// flame takes its frame (`frame` of `frames`) so a torch flickers as the classic one does.
import { fbm, hash01, speckle, stream } from './procNoise.js';
import { box, ellipse, stroke, polygon } from './procSurface.js';
import { lathe, dome, limb } from './procSprites.js';

/** @typedef {import('./procSurface.js').Surface} Surface */

/** A barrel: bellied staves with dark seams, iron hoops near each end and its lid's rim showing. */
export function barrel(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const top = fullH * 0.12;
  const hoops = [0.1, 0.3, 0.7, 0.9];
  lathe(surf, fullW / 2, fullH, fullH - top, (frac) => (fullW / 2 - 0.5) * (0.84 + 0.16 * Math.sin(frac * Math.PI)), opts.wood, {
    seed: opts.seed,
    amp: 0.3,
    matAt: (frac) => (hoops.some((at) => Math.abs(frac - at) < 0.045) ? opts.hoop : opts.wood),
    tone: (frac, relU) => {
      const stave = (relU * 3.4 + 10) % 1;
      return (Math.abs(stave - 0.5) > 0.42 ? -0.28 : (0.5 - Math.abs(stave - 0.5)) * 0.1) - relU * 0.18 + (relU > -0.55 && relU < -0.3 ? 0.12 : 0);
    },
  });
  ellipse(fullW / 2, top + 1, fullW / 2 - 1, top + 1, (x, y, relU, relV) => {
    const rim = Math.hypot(relU, relV);
    surf.put(x, y, { mat: rim > 0.78 ? opts.hoop : opts.wood, tone: rim > 0.78 ? 0.6 - relV * 0.2 : 0.45 + (Math.floor((x + 0.5) / 2.5) % 2 ? 0.06 : -0.06), height: fullH, alpha: 255, flat: 1 });
  });
}

/** A chest seen a little from above: a box with a lid band, iron corners and a lock plate. */
export function chest(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const depth = Math.max(2, Math.round(fullW * 0.14));
  const lidH = fullH * 0.42;
  const bodyTop = lidH;
  // the body: front face and its shaded side
  box(0, bodyTop, fullW - depth, fullH, (x, y, relU, relV) => {
    const grain = fbm(opts.seed ?? 3, x * 2, y * 0.4, surf.w, surf.h, { cells: 4, octaves: 2 });
    surf.put(x, y, { mat: opts.wood, tone: 0.44 + (grain - 0.5) * 0.25 + speckle(opts.seed ?? 3, x, y) * 0.04 - relV * 0.1, height: 2, alpha: 255, flat: 1 });
  });
  polygon(
    [
      [fullW - depth, bodyTop],
      [fullW, bodyTop - depth * 0.6],
      [fullW, fullH - depth * 0.6],
      [fullW - depth, fullH],
    ],
    (x, y) => surf.put(x, y, { mat: opts.wood, tone: 0.22 + speckle(5, x, y) * 0.04, height: 2, alpha: 255, flat: 1 }),
  );
  // the lid: a half barrel lying along the chest, lit along its crown
  box(0, 0, fullW, bodyTop, (x, y, relU, relV) => {
    const across = relV * 2 - 1;
    const curve = Math.sqrt(Math.max(0, 1 - across * across));
    if (y + 0.5 < bodyTop * (1 - curve) * 0.5 && relU > 0.04) return;
    const side = relU > 1 - depth / fullW;
    surf.put(x, y, { mat: opts.wood, tone: side ? 0.25 : 0.38 + curve * 0.28 - Math.max(0, across) * 0.15, height: 3, alpha: 255, flat: 1 });
  });
  box(0, bodyTop - 1, fullW - depth, bodyTop + 0.6, (x, y) => surf.put(x, y, { mat: opts.wood, tone: 0.12 }));
  for (const at of [0.1, 0.62]) box(fullW * at, 0, fullW * at + Math.max(1.5, fullW * 0.09), fullH, (x, y, relU) => surf.put(x, y, { mat: opts.metal, tone: 0.45 + (relU < 0.4 ? 0.18 : -0.05) }));
  box(fullW * 0.36, bodyTop - 2, fullW * 0.5, bodyTop + 3, (x, y, relU, relV) => surf.put(x, y, { mat: opts.trim ?? opts.metal, tone: 0.7 - relV * 0.3 }));
}

/** A sack: a heavy, slumped bag tied at its neck. */
export function sack(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const rng = stream(opts.seed ?? 7);
  const lean = rng.range(-0.12, 0.12) * fullW;
  ellipse(fullW / 2, fullH * 0.62, fullW / 2 - 0.5, fullH * 0.38, (x, y, relU, relV) => {
    if (y > fullH - 0.5) return;
    const fold = Math.sin(relU * 6 + relV * 3) * 0.05;
    surf.put(x, y, { mat: opts.cloth, tone: 0.48 - relU * 0.12 - relV * 0.12 + fold + speckle(opts.seed ?? 7, x, y) * 0.05, height: (1 - relU * relU - relV * relV) * 4, alpha: 255 });
  });
  ellipse(fullW / 2 + lean * 0.4, fullH * 0.28, fullW * 0.18, fullH * 0.16, (x, y, relU, relV) => surf.put(x, y, { mat: opts.cloth, tone: 0.5 - relU * 0.1 - relV * 0.1, height: 3, alpha: 255 }));
  box(fullW / 2 + lean * 0.4 - fullW * 0.16, fullH * 0.38, fullW / 2 + lean * 0.4 + fullW * 0.16, fullH * 0.42, (x, y) => surf.put(x, y, { mat: opts.cloth, tone: 0.2 }));
  ellipse(fullW / 2 + lean, fullH * 0.12, fullW * 0.12, fullH * 0.12, (x, y, relU, relV) => surf.put(x, y, { mat: opts.cloth, tone: 0.55 - relU * 0.15 - relV * 0.15, height: 3, alpha: 255 }));
}

/** A wicker basket: a woven, flaring bowl, with `fill` (another material) heaped in it when given. */
export function basket(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const rim = fullH * (opts.fill !== undefined ? 0.35 : 0.2);
  lathe(surf, fullW / 2, fullH, fullH - rim, (frac) => (fullW / 2 - 0.5) * (0.62 + 0.38 * frac), opts.weave, {
    seed: opts.seed,
    tone: (frac, relU) => ((Math.floor(frac * 9) + Math.floor((relU + 1) * 5)) % 2 ? 0.06 : -0.08) - relU * 0.12,
  });
  ellipse(fullW / 2, rim + 0.5, fullW / 2 - 0.5, Math.max(1.5, fullH * 0.12), (x, y, relU, relV) => {
    const ring = Math.hypot(relU, relV) > 0.78;
    surf.put(x, y, { mat: ring ? opts.weave : (opts.fill ?? opts.weave), tone: ring ? 0.6 : opts.fill !== undefined ? 0.45 + speckle(9, x, y) * 0.15 : 0.15, height: fullH, alpha: 255, flat: ring ? 1 : 0 });
  });
  if (opts.fill !== undefined) {
    const rng = stream(opts.seed ?? 3);
    for (let k = 0; k < 8; k++) dome(surf, fullW * rng.range(0.25, 0.75), rim - rng.range(0, fullH * 0.2), fullW * 0.12, fullW * 0.1, opts.fill, { base: 0.5, relief: 2, lift: fullH });
  }
}

/** A wooden bucket: a tapered tub of staves with two hoops and a rope or iron handle. */
export function bucket(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const top = fullH * 0.3;
  lathe(surf, fullW / 2, fullH, fullH - top, (frac) => (fullW / 2 - 1) * (0.78 + 0.22 * frac), opts.wood, {
    seed: opts.seed,
    matAt: (frac) => (Math.abs(frac - 0.2) < 0.05 || Math.abs(frac - 0.8) < 0.05 ? opts.hoop : opts.wood),
    tone: (frac, relU) => (Math.abs((relU * 3 + 10) % 1 - 0.5) > 0.43 ? -0.2 : 0) - relU * 0.1,
  });
  ellipse(fullW / 2, top + 1, fullW / 2 - 1, Math.max(1.5, fullH * 0.08), (x, y, relU, relV) => surf.put(x, y, { mat: opts.wood, tone: Math.hypot(relU, relV) > 0.75 ? 0.55 : 0.12, height: fullH, alpha: 255, flat: 1 }));
  for (let a = Math.PI * 1.05; a < Math.PI * 1.95; a += 0.04) {
    const x = fullW / 2 + Math.cos(a) * (fullW / 2 - 1.5),
      y = top + 1 + Math.sin(a) * top * 0.95;
    surf.put(x, y, { mat: opts.hoop, tone: 0.45, height: fullH, alpha: 255 });
  }
}

/**
 * A vessel turned on a wheel or blown: `shape` 'jar' (a squat jar, a wide mouth), 'bottle' (a long neck), 'flask' (a
 * round belly and a thin neck), 'pot' (a cauldron-like bowl) or 'goblet' (a cup on a stem). `mat` its body, `fill` what
 * shows through glass, `rim` the material of its lip.
 */
export function vessel(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const shapes = {
    jar: (frac) => (frac > 0.85 ? 0.62 : 0.78 + 0.22 * Math.sin(Math.min(1, frac / 0.85) * Math.PI)),
    bottle: (frac) => (frac < 0.55 ? 0.95 : frac < 0.65 ? 0.95 - (frac - 0.55) * 6 : 0.32),
    flask: (frac) => (frac < 0.62 ? Math.sqrt(Math.max(0, 1 - ((frac - 0.31) / 0.31) ** 2)) * 1 + 0.02 : frac < 0.95 ? 0.26 : 0.36),
    pot: (frac) => (frac > 0.9 ? 0.92 : 0.7 + 0.3 * Math.sin(Math.min(1, frac / 0.9) * Math.PI)),
    goblet: (frac) => (frac < 0.08 ? 0.7 : frac < 0.45 ? 0.14 : frac < 0.55 ? 0.45 : 0.7 + (frac - 0.55) * 0.5),
  };
  const shape = shapes[opts.shape ?? 'jar'];
  lathe(surf, fullW / 2, fullH, fullH - 0.5, (frac) => shape(frac) * (fullW / 2 - 0.5), opts.mat, {
    seed: opts.seed,
    amp: 0.1,
    matAt: (frac) => (opts.fill !== undefined && frac > 0.1 && frac < (opts.level ?? 0.5) ? opts.fill : opts.mat),
    tone: (frac, relU) => -relU * 0.2 + (relU < -0.3 && relU > -0.55 && frac > 0.2 && frac < 0.7 ? 0.25 : 0),
  });
  if (opts.rim !== undefined) box(fullW / 2 - shape(0.97) * (fullW / 2), 0, fullW / 2 + shape(0.97) * (fullW / 2), Math.max(1, fullH * 0.06), (x, y) => surf.put(x, y, { mat: opts.rim, tone: 0.55, height: 4, alpha: 255 }));
}

/**
 * A fire `w` wide and `tall` high whose foot sits at (midX, foot): a few tongues of differing height, each white-hot
 * low on its axis, orange about it and red at its rim, gaps between them and sparks above. Its frame of `frames`
 * moves every tongue, so a light flickers as the classic ones do.
 */
export function flame(surf, midX, foot, w, tall, opts) {
  const phase = ((opts.frame ?? 0) / Math.max(1, opts.frames ?? 1)) * Math.PI * 2;
  const rng = stream(opts.seed ?? 11);
  const count = Math.max(1, Math.min(5, Math.round(w / 3)));
  const tongues = [];
  for (let k = 0; k < count; k++) {
    const spot = count === 1 ? 0 : (k / (count - 1) - 0.5) * w * 0.55;
    const lift = (k === Math.floor(count / 2) ? 1 : rng.range(0.45, 0.85)) * (0.85 + 0.15 * Math.sin(phase + k * 1.9));
    tongues.push({ spot, reach: tall * lift, width: (w / count) * rng.range(1.1, 1.5), sway: rng.range(0.6, 1.4) * (k % 2 ? 1 : -1) });
  }
  surf.each(
    (x, y) => {
      let heat = 0;
      for (const tongue of tongues) {
        const rise = (foot - (y + 0.5)) / tongue.reach;
        if (rise < 0 || rise > 1) continue;
        const axis = midX + tongue.spot * (1 - rise * 0.5) + Math.sin(phase + rise * 4 + tongue.spot) * tongue.sway * rise * 1.4;
        const half = (tongue.width / 2) * Math.pow(1 - rise, 0.65);
        const across = Math.abs(x + 0.5 - axis) / Math.max(0.4, half);
        if (across > 1) continue;
        heat = Math.max(heat, (1 - across) * (1 - rise * 0.75) + (1 - rise) * 0.15);
      }
      if (heat <= 0) return;
      surf.put(x, y, { mat: opts.fire, tone: 0.08 + Math.pow(Math.min(1, heat), 1.6) * 0.92, height: 0, alpha: 255, flat: 1 });
    },
    midX - w,
    foot - tall,
    midX + w,
    foot,
  );
  for (let k = 0; k < (opts.sparks ?? 3); k++) {
    const sparkX = midX + rng.range(-w * 0.4, w * 0.4) + Math.sin(phase + k) * 1.5,
      sparkY = foot - tall * rng.range(0.95, 1.25) - ((opts.frame ?? 0) % 3);
    if (sparkY > 0) box(sparkX, sparkY, sparkX + 1, sparkY + 1, (x, y) => surf.put(x, y, { mat: opts.fire, tone: 0.45, alpha: 255, flat: 1 }));
  }
}

/** A candle: a wax column with a dark wick and its flame, on a holder dish when `dish` is given. */
export function candle(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const flameH = fullH * 0.36;
  const base = opts.dish !== undefined ? fullH * 0.12 : 0;
  if (opts.dish !== undefined) ellipse(fullW / 2, fullH - base * 0.6, fullW / 2 - 0.5, base * 0.8, (x, y, relU, relV) => surf.put(x, y, { mat: opts.dish, tone: 0.55 - relU * 0.2 - relV * 0.15, height: 2, alpha: 255 }));
  lathe(surf, fullW / 2, fullH - base, fullH - flameH - base, () => Math.max(1, fullW * 0.18), opts.wax, { tone: (frac, relU) => -relU * 0.2 + (frac > 0.9 ? 0.1 : 0) });
  flame(surf, fullW / 2, fullH - base - (fullH - flameH - base) + 1, Math.max(2, fullW * 0.5), flameH, opts);
}

/** A torch: a wrapped haft, its head blackened, a flame above it. `bracket` (a material) mounts it on a wall. */
export function torch(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const flameH = fullH * 0.42;
  limb(surf, fullW / 2, fullH - 1, fullW / 2, flameH, Math.max(2, fullW * 0.22), Math.max(2.5, fullW * 0.3), opts.wood, { base: 0.4 });
  box(fullW / 2 - fullW * 0.2, flameH, fullW / 2 + fullW * 0.2, flameH + fullH * 0.08, (x, y, relU) => surf.put(x, y, { mat: opts.wood, tone: 0.12 + relU * 0.05, height: 3, alpha: 255 }));
  if (opts.bracket !== undefined) box(fullW / 2 - fullW * 0.3, fullH * 0.62, fullW / 2 + fullW * 0.3, fullH * 0.68, (x, y) => surf.put(x, y, { mat: opts.bracket, tone: 0.4, height: 4, alpha: 255 }));
  flame(surf, fullW / 2, flameH + 1, Math.max(3, fullW * 0.9), flameH, opts);
}

/** A chain from (x, y0) to (x, y1): links alternating face-on and edge-on. */
export function chain(surf, x, y0, y1, mat) {
  for (let y = y0, k = 0; y < y1; y += 2.5, k++) {
    if (k % 2) box(x - 0.5, y, x + 0.5, y + 3, (px, py) => surf.put(px, py, { mat, tone: 0.5, height: 2, alpha: 255 }));
    else
      ellipse(x, y + 1.5, 1.4, 1.8, (px, py, relU, relV) => {
        if (Math.hypot(relU, relV) < 0.45) return;
        surf.put(px, py, { mat, tone: 0.55 - relU * 0.25, height: 2, alpha: 255 });
      });
  }
}

/** A lantern hung on a chain: a dark iron cage with a cap and a ring, its glass glowing. `chainTo` the chain's length. */
export function lantern(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const bodyH = Math.min(fullH, fullW * 1.7);
  const top = fullH - bodyH;
  if (top > 1) chain(surf, fullW / 2, 0, top + 1, opts.metal);
  polygon(
    [
      [fullW * 0.2, top + bodyH * 0.18],
      [fullW / 2, top],
      [fullW * 0.8, top + bodyH * 0.18],
    ],
    (x, y) => surf.put(x, y, { mat: opts.metal, tone: 0.45, height: 3, alpha: 255 }),
  );
  box(fullW * 0.14, top + bodyH * 0.18, fullW * 0.86, top + bodyH * 0.9, (x, y, relU, relV) => {
    const bar = relU < 0.14 || relU > 0.86 || Math.abs(relU - 0.5) < 0.06;
    surf.put(x, y, bar ? { mat: opts.metal, tone: 0.35 - (relU > 0.5 ? 0.1 : 0), height: 3, alpha: 255 } : { mat: opts.glow, tone: 0.95 - Math.abs(relU - 0.5) * 0.6 - Math.abs(relV - 0.55) * 0.5, height: 2, alpha: 255, flat: 1 });
  });
  box(fullW * 0.22, top + bodyH * 0.9, fullW * 0.78, top + bodyH, (x, y, relU) => surf.put(x, y, { mat: opts.metal, tone: 0.4 - relU * 0.1, height: 3, alpha: 255 }));
}

/** A brazier or firebowl: a metal bowl on short legs, a fire heaped in it. */
export function brazier(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const bowlY = fullH * 0.55;
  for (const lightX of [0.22, 0.5, 0.78]) stroke(fullW * lightX, bowlY, fullW * (0.5 + (lightX - 0.5) * 1.3), fullH - 1, 1.5, 1.5, (x, y) => surf.put(x, y, { mat: opts.metal, tone: 0.35, height: 2, alpha: 255 }));
  ellipse(fullW / 2, bowlY, fullW / 2 - 0.5, fullH * 0.14, (x, y, relU, relV) => {
    if (relV < -0.2) return;
    surf.put(x, y, { mat: opts.metal, tone: 0.55 - relU * 0.25 + (relV < 0.1 ? 0.15 : 0), height: 3, alpha: 255 });
  });
  flame(surf, fullW / 2, bowlY + 1, fullW * 0.75, bowlY, opts);
}

/** A campfire: crossed logs in a ring of stones, a fire rising from them. */
export function campfire(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const rng = stream(opts.seed ?? 5);
  for (let k = 0; k < 9; k++) {
    const a = (k / 9) * Math.PI * 2;
    dome(surf, fullW / 2 + Math.cos(a) * fullW * 0.4, fullH - 3 - (Math.sin(a) + 1) * fullH * 0.06, fullW * 0.07, fullH * 0.07, opts.stone, { base: 0.4, relief: 2 });
  }
  for (let k = 0; k < 3; k++) limb(surf, fullW * rng.range(0.25, 0.4), fullH - 3, fullW * rng.range(0.6, 0.75), fullH - fullH * 0.22, 3, 2, opts.wood, { seed: k });
  flame(surf, fullW / 2, fullH - 4, fullW * 0.55, fullH * 0.8, opts);
}

/** A stack of books, each a slab with a light page edge, in `covers` (materials). `open` lays one open on top. */
export function books(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const rng = stream(opts.seed ?? 13);
  let y = fullH;
  const n = opts.count ?? Math.max(1, Math.round(fullH / 6));
  for (let k = 0; k < n && y > 2; k++) {
    const battenH = Math.max(2, Math.min(y, rng.range(3, 6)));
    const inset = rng.range(0, fullW * 0.15);
    const cover = rng.pick(opts.covers);
    box(inset, y - battenH, fullW - rng.range(0, fullW * 0.12), y, (x, py, relU, relV) => {
      const pages = relU > 0.06 && relU < 0.94 && relV > 0.25 && relV < 0.75 && k % 2 === 0;
      surf.put(x, py, { mat: pages ? opts.pages : cover, tone: pages ? 0.7 - (Math.floor(py) % 2) * 0.1 : 0.5 - relV * 0.25, height: 2, alpha: 255, flat: 1 });
    });
    y -= battenH;
  }
}

/** A rolled scroll or a few of them: paper cylinders with dark ties. */
export function scroll(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const rng = stream(opts.seed ?? 17);
  const n = opts.count ?? 1;
  for (let k = 0; k < n; k++) {
    const rad = Math.min(fullH / (n + 0.6), fullW * 0.2) / 2;
    const y = fullH - rad - k * rad * 1.4,
      x0 = rng.range(0, fullW * 0.2),
      x1 = fullW - rng.range(0, fullW * 0.2);
    stroke(x0, y, x1, y - rng.range(-1, 1), rad * 2, rad * 2, (x, py, relU, relV) => surf.put(x, py, { mat: opts.paper, tone: 0.65 - Math.abs(relV) * 0.3 - (relV > 0 ? 0.1 : 0), height: 2, alpha: 255 }));
    for (const frac of [0.3, 0.7]) box(x0 + (x1 - x0) * frac, y - rad, x0 + (x1 - x0) * frac + 1.2, y + rad, (x, py) => surf.put(x, py, { mat: opts.tie ?? opts.paper, tone: 0.25, height: 3 }));
  }
}

/** A heap of coins: small bright discs piled in a mound, a few lying loose. */
export function coins(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  const rng = stream(opts.seed ?? 19);
  const n = Math.round(fullW * fullH * 0.3);
  for (let k = 0; k < n; k++) {
    const relU = rng.range(-1, 1);
    const heapH = (1 - relU * relU) * fullH * 0.9;
    const x = fullW / 2 + relU * (fullW / 2 - 1.5),
      y = fullH - 1 - rng.next() * heapH;
    ellipse(x, y, 1.6, 0.9, (px, py, a, b) => surf.put(px, py, { mat: opts.gold, tone: 0.55 + (a + b < -0.5 ? 0.35 : 0) - (b > 0.4 ? 0.2 : 0), height: fullH - y, alpha: 255, flat: 1 }));
  }
}

/** A skull: a domed cranium, dark sockets and nose, a jaw of teeth. */
export function skull(surf, opts) {
  const fullW = surf.w,
    fullH = surf.h;
  ellipse(fullW / 2, fullH * 0.42, fullW / 2 - 0.5, fullH * 0.42, (x, y, relU, relV) => {
    const n = speckle(opts.seed ?? 23, x, y) * 0.04;
    surf.put(x, y, { mat: opts.bone, tone: 0.62 - relU * 0.15 - relV * 0.15 + n, height: (1 - relU * relU - relV * relV) * 4, alpha: 255 });
  });
  box(fullW * 0.24, fullH * 0.62, fullW * 0.76, fullH, (x, y, relU, relV) => surf.put(x, y, { mat: opts.bone, tone: 0.5 - relV * 0.2 + ((Math.floor((x + 0.5) * 1.4) % 2) && relV > 0.3 ? -0.25 : 0), height: 2, alpha: 255 }));
  for (const endX of [-0.22, 0.22]) ellipse(fullW / 2 + endX * fullW, fullH * 0.48, fullW * 0.13, fullH * 0.12, (x, y) => surf.put(x, y, { mat: opts.bone, tone: 0.05, height: -2 }));
  polygon(
    [
      [fullW / 2 - fullW * 0.06, fullH * 0.66],
      [fullW / 2, fullH * 0.56],
      [fullW / 2 + fullW * 0.06, fullH * 0.66],
    ],
    (x, y) => surf.put(x, y, { mat: opts.bone, tone: 0.08, height: -1 }),
  );
}

void hash01;
