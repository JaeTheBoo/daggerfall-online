// @ts-check
// The parts procThings.js paints its records with, beyond the shared materials and features: roofing tabs and sod,
// woven patterns, and the small pictures a thing carries - a sign's wares, a banner's beast, an organ's pipes. Each
// lays material, tone and height on a Surface as the other painters do, in texel units; the light comes later.
import { fbm, speckle, stream, hash01, smooth, wrap } from '../procNoise.js';
import { box, ellipse, stroke, polygon } from '../procSurface.js';
import { planks, plates, rubble } from '../procMaterials.js';
import { beam, strap, ringHandle, arch } from '../procFeatures.js';

/** @typedef {import('../procSurface.js').Surface} Surface */

/**
 * Roofing tabs - wooden shingles or slates - in `rows` rows of `perRow`, each row offset half a tab. A tab's foot is
 * rounded by `round`; past it, and in the slit between two tabs, the shadowed head of the row below shows in `gapMat`.
 * A tab is lit at its head and falls into shadow toward its foot (`fall`).
 */
export function tabs(surf, opts) {
  const seed = opts.seed ?? 501;
  const rows = opts.rows ?? 4,
    per = opts.perRow ?? 6;
  const rowH = surf.h / rows,
    tabW = surf.w / per;
  surf.each((x, y, i) => {
    const k = Math.floor((y + 0.5) / rowH);
    const along = wrap(x + 0.5 + (k % 2) * tabW * 0.5, surf.w);
    const col = Math.floor(along / tabW);
    const relU = along / tabW - col,
      relV = (y + 0.5) / rowH - k;
    const arc = Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2));
    const foot = 1 - (opts.round ?? 0.35) * (1 - arc);
    const side = Math.min(relU, 1 - relU) * tabW;
    const lift = opts.lift ?? 0;
    if (relV > foot || side < (opts.gap ?? 0.6)) {
      surf.mat[i] = opts.gapMat ?? opts.mat;
      surf.tone[i] = 0.3 + (relV > foot ? (relV - foot) * 0.5 : 0) + speckle(seed, x, y) * 0.1;
      surf.height[i] = lift;
      return;
    }
    const id = wrap(k, rows) * 64 + col;
    const n = fbm(seed + id, x, y, surf.w, surf.h, { cells: 8, octaves: 3 });
    surf.mat[i] = opts.mat;
    surf.tone[i] = (opts.base ?? 0.55) + (hash01(seed, id) - 0.5) * 2 * (opts.toneVar ?? 0.08) + (n - 0.5) * (opts.amp ?? 0.25) - smooth(0.3, 1, relV / foot) * (opts.fall ?? 0.4) + arc * 0.1;
    surf.height[i] = lift + 0.5 + arc * (opts.curve ?? 1) + (1 - relV) * 0.4;
  });
}

/**
 * Sod: tufts of leaves over a ground, `across` by `down` clumps on a staggered grid, each a fan of `blades` tapering
 * blades `len` texels long, rising from its foot, light at the tips. The clumps wrap at the edges, so a roof tiles.
 */
export function tufts(surf, opts) {
  const rng = stream(opts.seed ?? 511);
  const across = opts.across ?? 6,
    down = opts.down ?? 7;
  const cellW = surf.w / across,
    cellH = surf.h / down;
  for (let row = 0; row < down; row++)
    for (let col = 0; col < across; col++) {
      const footX = (col + 0.25 + rng.next() * 0.5 + (row % 2) * 0.5) * cellW;
      const footY = (row + 0.7 + rng.next() * 0.3) * cellH;
      const blades = opts.blades ?? 5;
      for (let k = 0; k < blades; k++) {
        const lean = (k / Math.max(1, blades - 1) - 0.5) * (opts.fan ?? 1.6) + (rng.next() - 0.5) * 0.3;
        const len = (opts.len ?? 7) * (0.7 + rng.next() * 0.5);
        const tipX = footX + Math.sin(lean) * len,
          tipY = footY - Math.cos(lean) * len;
        stroke(footX, footY, tipX, tipY, opts.width ?? 2.4, 0.8, (x, y, along, side) =>
          surf.put(x, y, { mat: opts.mat, tone: 0.3 + along * 0.45 - Math.abs(side) * 0.12 + speckle(opts.seed ?? 511, x, y) * 0.05, height: 1 + along * 1.6 }),
        );
      }
    }
}

/**
 * Small courses of brick in a render: `rows` courses over the box of bricks `widths` long, their joints in `mortar`
 * (lighter or darker, as its shades say), and `bands` - [y0, y1, lift, mat] strips of plain render streaked along
 * the wall, `lift` lighter than the rest, in `mat` or `bandMat`.
 */
export function courses(surf, opts) {
  const seed = opts.seed ?? 521;
  const rowH = opts.rowH ?? 5;
  const [minW, maxW] = opts.widths ?? [8, 12];
  const rows = Math.round(surf.h / rowH);
  const joints = [];
  for (let k = 0; k < rows; k++) {
    const rng = stream(seed + k * 31);
    const row = [];
    for (let at = (k % 2) * maxW * 0.5; at < surf.w; at += minW + rng.next() * (maxW - minW)) row.push(at);
    joints.push(row);
  }
  surf.each((x, y, i) => {
    const band = (opts.bands ?? []).find(([y0, y1]) => y + 0.5 >= y0 && y + 0.5 < y1);
    if (band) {
      const streak = fbm(seed + 3, x * 0.15, y, surf.w, surf.h, { cells: 2, octaves: 3, aspect: 12 });
      surf.mat[i] = band[3] ?? opts.bandMat ?? opts.mat;
      surf.tone[i] = 0.5 + (streak - 0.5) * 0.7 + speckle(seed, x, y) * 0.06 + (band[2] ?? 0);
      surf.height[i] = 0.4;
      return;
    }
    const k = Math.min(rows - 1, Math.floor((y + 0.5) / rowH));
    const inY = y + 0.5 - k * rowH;
    const row = joints[k];
    let toJoint = Infinity;
    for (const at of row) toJoint = Math.min(toJoint, Math.abs(wrap(x + 0.5 - at + surf.w / 2, surf.w) - surf.w / 2));
    if (inY < 1 || toJoint < 0.6) {
      surf.mat[i] = opts.mortar ?? opts.mat;
      surf.tone[i] = 0.5 + speckle(seed + 1, x, y) * 0.1;
      surf.height[i] = 0;
      return;
    }
    const id = k * 64 + row.findIndex((at, j) => wrap(x + 0.5 - at, surf.w) < wrap((row[j + 1] ?? row[0] + surf.w) - at, surf.w));
    surf.mat[i] = opts.mat;
    surf.tone[i] = 0.5 + (hash01(seed, id) - 0.5) * 0.3 + (fbm(seed + 2, x, y, surf.w, surf.h, { cells: 8, octaves: 2 }) - 0.5) * 0.4 + speckle(seed, x, y) * 0.08;
    surf.height[i] = 0.6 + smooth(0, 1.5, Math.min(inY - 1, rowH - inY, toJoint)) * 0.4;
  });
}

/**
 * A woven field of diamonds: one at each of `centres` (y), reaching `halfW` and `halfH` texels from its middle (past
 * the picture's sides, so the next one along meets it), filled in `fill` and edged in `edge` from `inner` of its
 * reach out - a kilim hung on a wall. Leaves the ground as painted.
 */
export function diamonds(surf, opts) {
  const seed = opts.seed ?? 531;
  surf.each((x, y, i) => {
    for (const midY of opts.centres) {
      const reach = Math.abs(x + 0.5 - surf.w / 2) / opts.halfW + Math.abs(y + 0.5 - midY) / opts.halfH;
      if (reach > 1) continue;
      const thread = weave(seed, x, y) * 1.6;
      surf.mat[i] = reach > (opts.inner ?? 0.9) ? opts.edge : opts.fill;
      surf.tone[i] = 0.5 + thread + (fbm(seed + 1, x, y, surf.w, surf.h, { cells: 6, octaves: 2 }) - 0.5) * 0.4;
      surf.height[i] = 0.5 + thread;
    }
  });
}

/** A place's weave on a cloth: the threads' over-and-under, a little noise. */
export const weave = (seed, x, y) => ((Math.floor(x) + Math.floor(y)) & 1) * 0.05 + (hash01(seed, x, y) - 0.5) * 0.08;

/**
 * A door filling the picture, by its parts - each place and size a share of the picture's width (x) or height (y):
 * `boards` upright boards of `mats.wood`; `rails` cross boards [y, depth in texels]; `stiles` an upright board that
 * wide down each side; a `brace` ('z', 'x', 'xlow' between the lower two rails); iron `straps` (hinges from the left)
 * at heights; a `grille` [x0, y0, x1, y1] of bars over the dark, `arch` rounding its head; an iron `lattice`
 * [columns, rows] over the whole; an inset `panel` [x0, y0, x1, y1]; a lock `plate` [x, y] in `mats.trim`; a ring
 * `handle` or a `latch` at a height.
 */
export function doorLeaf(surf, mats, opts) {
  const seed = opts.seed ?? 541;
  const w = surf.w,
    tall = surf.h;
  const at = (y) => y * tall;
  planks(surf, { mat: mats.wood, dir: 'v', count: opts.boards ?? 5, seed, joints: false, base: 0.5, knots: 2, gapTone: 0.05, toneVar: 0.16, amp: 0.45, grain: 0.2 });
  if (opts.panel) {
    const [px0, py0, px1, py1] = opts.panel;
    const panelW = (px1 - px0) * w,
      panelH = (py1 - py0) * tall;
    box(px0 * w, at(py0), px1 * w, at(py1), (x, y, relU, relV) => {
      const e = Math.min(relU * panelW, (1 - relU) * panelW, relV * panelH, (1 - relV) * panelH);
      const rim = e < 2.5;
      const tone = rim ? 0.5 + (relU < relV ? 0.15 : -0.15) : 0.5 + (fbm(seed + 7, x, y, w, tall, { cells: 4, octaves: 3 }) - 0.5) * 0.5;
      surf.put(x, y, { mat: rim ? mats.wood : (mats.panel ?? mats.wood), tone, height: rim ? 1.5 - e * 0.3 : -0.4 });
    });
  }
  const grainOf = (x, y) => 0.5 + (fbm(seed + 9, x, y, w, tall, { cells: 4, octaves: 2 }) - 0.5) * 0.5 + speckle(seed, x, y) * 0.05;
  const rails = opts.rails ?? [];
  for (const [y, depth] of rails)
    box(0, at(y), w, at(y) + depth, (x, py, relU, relV) =>
      surf.put(x, py, { mat: mats.wood, tone: grainOf(x * 0.3, py) + (relV < 0.3 ? 0.12 : relV > 0.75 ? -0.15 : 0), height: 2.4 + Math.sin(relV * Math.PI) * 0.8 }),
    );
  const side = opts.stiles ?? 0;
  if (side)
    for (const x0 of [0, w - side])
      box(x0, 0, x0 + side, tall, (x, y, relU) => surf.put(x, y, { mat: mats.wood, tone: grainOf(x, y * 0.3) + (relU < 0.3 ? 0.1 : relU > 0.7 ? -0.12 : 0), height: 2.6 + Math.sin(relU * Math.PI) * 0.8 }));
  if (opts.brace && rails.length >= 2) {
    const [top, foot] = opts.brace === 'xlow' ? rails.slice(-2) : [rails[0], rails[rails.length - 1]];
    const y0 = at(top[0]) + top[1],
      y1 = at(foot[0]);
    const braceBeam = (fromX, fromY, toX, toY) => beam(surf, fromX, fromY, toX, toY, opts.braceW ?? 6, { mat: mats.wood, seed: seed + 3, base: 0.5, lift: 2.2 });
    braceBeam(side + 3, y1 - 2, w - side - 3, y0 + 2);
    if (opts.brace !== 'z') braceBeam(side + 3, y0 + 2, w - side - 3, y1 - 2);
  }
  if (opts.grille) grille(surf, mats, opts, seed);
  if (opts.lattice) {
    const [cols, rows] = opts.lattice;
    const cellW = w / cols,
      cellH = tall / rows;
    surf.each((x, y, i) => {
      const onCol = Math.abs(wrap(x + 0.5 - cellW / 2, cellW) - cellW / 2) < 1.1;
      const onRow = Math.abs(wrap(y + 0.5 - cellH / 2, cellH) - cellH / 2) < 1.1;
      if (!onCol && !onRow) return;
      surf.mat[i] = mats.metal;
      surf.tone[i] = 0.55 + (onCol && onRow ? 0.15 : 0) + speckle(seed + 5, x, y) * 0.08;
      surf.height[i] = 3.5;
    });
  }
  for (const y of opts.straps ?? []) strap(surf, 1, w * (opts.strapLen ?? 0.6), at(y), { mat: mats.metal, h: opts.strapH ?? 3 });
  if (opts.plate) {
    const [midX, midY] = opts.plate;
    box(midX * w - 4, at(midY) - 3, midX * w + 4, at(midY) + 3, (x, y, relU, relV) =>
      surf.put(x, y, { mat: mats.trim ?? mats.metal, tone: 0.6 - relV * 0.3 + (Math.abs(relU - 0.5) < 0.12 && Math.abs(relV - 0.5) < 0.3 ? -0.4 : 0), height: 3 }),
    );
  }
  if (opts.latch) stroke(w * 0.62, at(opts.latch), w * 0.86, at(opts.latch), 2, 2, (x, y, relU, relV) => surf.put(x, y, { mat: mats.metal, tone: 0.55 - relV * 0.2, height: 3.5 }));
  if (opts.handle) ringHandle(surf, w * 0.8, at(opts.handle), { mat: mats.metal });
}

/** A door's barred window: `opts.grille` [x0, y0, x1, y1] as shares, its head round with `opts.arch`, bars every
 *  `opts.pitch` texels over `mats.dark`, in a wooden surround. */
function grille(surf, mats, opts, seed) {
  const [gx0, gy0, gx1, gy1] = opts.grille;
  const x0 = gx0 * surf.w,
    x1 = gx1 * surf.w,
    y0 = gy0 * surf.h,
    y1 = gy1 * surf.h;
  const rad = (x1 - x0) / 2;
  const head = opts.arch ? y0 + rad : y0;
  const inside = (x, y, grow) => {
    if (x < x0 - grow || x >= x1 + grow || y >= y1 + grow || y < y0 - grow) return false;
    return y >= head || Math.hypot(x + 0.5 - (x0 + x1) / 2, y + 0.5 - head) <= rad + grow;
  };
  surf.each((x, y, i) => {
    if (!inside(x, y, 2)) return;
    if (!inside(x, y, 0)) return surf.put(x, y, { mat: mats.wood, tone: 0.35 + speckle(seed, x, y) * 0.1, height: 2.6 });
    const bar = wrap(x + 0.5 - x0 - 1, opts.pitch ?? 4) < 1.5;
    surf.mat[i] = bar ? mats.metal : (mats.dark ?? mats.black);
    surf.tone[i] = bar ? 0.6 - ((y - y0) / (y1 - y0)) * 0.3 : 0.2 + speckle(seed, x, y) * 0.05;
    surf.height[i] = bar ? 1.5 : -1.5;
  });
}

/**
 * A copper-clad door: sheets of `mats.copper` in a riveted `mats.dark` border, a wooden stile down the hinge side and
 * two wooden braces meeting in a chevron at the latch side (`mats.wood`).
 */
export function cladDoor(surf, mats, opts) {
  const seed = opts.seed ?? 551;
  const w = surf.w,
    tall = surf.h;
  plates(surf, { mat: mats.copper, nx: 1, ny: 2, seed, base: 0.55 });
  const border = opts.border ?? 4;
  surf.each((x, y, i) => {
    const e = Math.min(x + 0.5, w - x - 0.5, y + 0.5, tall - y - 0.5);
    if (e >= border) return;
    surf.mat[i] = mats.dark;
    surf.tone[i] = 0.35 + speckle(seed, x, y) * 0.1 + (e < 1 ? -0.2 : 0);
    surf.height[i] = 3 + e * 0.2;
  });
  const beamW = opts.beamW ?? 9;
  const woodTone = (x, y, across) => 0.5 + (1 - Math.abs(across)) * 0.2 + (fbm(seed + 4, x, y, w, tall, { cells: 6, octaves: 3 }) - 0.5) * 0.4;
  // the frame: a stile down each side and a rail across the head and the foot
  for (const [x0, y0, x1, y1] of [
    [border, border, border + beamW, tall - border],
    [w - border - beamW * 0.7, border, w - border, tall - border],
    [border, border, w - border, border + beamW * 0.7],
    [border, tall - border - beamW * 0.7, w - border, tall - border],
  ])
    box(x0, y0, x1, y1, (x, y, relU, relV) => surf.put(x, y, { mat: mats.wood, tone: woodTone(x, y, (x1 - x0 < y1 - y0 ? relU : relV) * 2 - 1), height: 5 + Math.sin((x1 - x0 < y1 - y0 ? relU : relV) * Math.PI) }));
  const tip = [w - border - 4, tall / 2];
  for (const fromY of [border + beamW / 2, tall - border - beamW / 2])
    stroke(border + beamW / 2, fromY, tip[0], tip[1], beamW, beamW, (x, y, relU, relV) => surf.put(x, y, { mat: mats.wood, tone: woodTone(x, y, relV), height: 6 + (1 - relV * relV) * 1.5 }));
  for (const midY of [border + beamW / 2, tall / 2, tall - border - beamW / 2])
    ellipse(border + beamW / 2, midY, 1.6, 1.6, (x, y, relU, relV) => surf.put(x, y, { mat: mats.dark, tone: 0.6 - (relU + relV) * 0.2, height: 8 }));
}

/**
 * An iron door: `mats.metal` ribs upright every `pitch` texels over `mats.dark`, or a riveted frame round `panels`
 * [columns, rows] sunk in the dark; a `bar` across at a share of its height, a ring `handle`.
 */
export function ironDoor(surf, mats, opts) {
  const seed = opts.seed ?? 561;
  const w = surf.w,
    tall = surf.h;
  const pitch = opts.pitch ?? 5;
  surf.each((x, y, i) => {
    let metal = false,
      tone = 0.4;
    if (opts.panels) {
      const [cols, rows] = opts.panels;
      const cellW = w / cols,
        cellH = tall / rows;
      const inX = wrap(x + 0.5, cellW),
        inY = wrap(y + 0.5, cellH);
      const e = Math.min(inX, cellW - inX, inY, cellH - inY);
      metal = e < (opts.rim ?? 5);
      tone = metal ? 0.5 + (e < 1 ? -0.25 : inX < inY ? 0.1 : -0.05) : 0.45 + (fbm(seed, x, y, w, tall, { cells: 4, octaves: 3 }) - 0.5) * 0.5;
      if (metal && e > 1.5 && e < 3 && wrap(inX + inY, 7) < 1.2) tone = 0.9;
    } else {
      const rib = wrap(x + 0.5, pitch);
      metal = rib < 1.4;
      tone = metal ? 0.6 : 0.35 + (rib / pitch) * 0.3;
    }
    surf.mat[i] = metal ? mats.metal : mats.dark;
    surf.tone[i] = tone + speckle(seed + 1, x, y) * 0.06;
    surf.height[i] = metal ? 1.5 : 0;
  });
  if (opts.bar) box(0, tall * opts.bar - 2, w, tall * opts.bar + 2, (x, y, relU, relV) => surf.put(x, y, { mat: mats.metal, tone: 0.7 - relV * 0.4, height: 3 }));
  if (opts.handle) ringHandle(surf, w * 0.8, tall * opts.handle, { mat: mats.metal });
}

/**
 * A plain face of wood, one board with no joints: grain lines running `dir` ('v' down, 'h' across), bent by a slow
 * warp (`warp` texels) and arched in a cathedral figure (`arch`), `pitch` texels apart, in the box.
 */
export function figure(surf, opts, b = {}) {
  const seed = opts.seed ?? 571;
  const vertical = opts.dir !== 'h';
  const x0 = b.x0 ?? 0,
    y0 = b.y0 ?? 0,
    x1 = b.x1 ?? surf.w,
    y1 = b.y1 ?? surf.h;
  const span = vertical ? x1 - x0 : y1 - y0,
    run = vertical ? y1 - y0 : x1 - x0;
  surf.each(
    (x, y, i) => {
      const across = vertical ? x - x0 : y - y0,
        along = vertical ? y - y0 : x - x0;
      const warp = (fbm(seed, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * (opts.warp ?? 6);
      const bow = (opts.arch ?? 0) * Math.abs(Math.sin((along / run) * Math.PI * (opts.arches ?? 1))) * (across - span / 2) * 0.3;
      const line = wrap(across + warp + bow, opts.pitch ?? 3) / (opts.pitch ?? 3);
      const streak = fbm(seed + 1, vertical ? x : x * 0.15, vertical ? y * 0.15 : y, surf.w, surf.h, { cells: 6, octaves: 3 });
      surf.mat[i] = opts.mat;
      surf.tone[i] = 0.5 + (streak - 0.5) * (opts.amp ?? 0.5) - (line < 0.3 ? (opts.depth ?? 0.25) : 0) + speckle(seed, x, y) * 0.05;
      surf.height[i] = (streak - 0.5) * 0.4 - (line < 0.3 ? 0.2 : 0);
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/**
 * Joinery: a frame `frame` texels wide round `cols` by `rows` sunk panels (each a face of wood, or `boards` upright
 * boards), with a ring or a knob (`handles`: 'rings', 'knobs', 'pairs' - two rings a drawer) on each, iron corner
 * `brackets` - a cupboard's doors, a chest of drawers, a crate's side. `mats.wood`, `mats.metal`.
 */
export function joinery(surf, mats, opts) {
  const seed = opts.seed ?? 581;
  const w = surf.w,
    tall = surf.h;
  const edge = opts.frame ?? 3;
  const cols = opts.cols ?? 1,
    rows = opts.rows ?? 1;
  figure(surf, { mat: mats.wood, seed, dir: opts.dir ?? 'v', pitch: 3, warp: 4 });
  const cellW = (w - edge * 2) / cols,
    cellH = (tall - edge * 2) / rows;
  surf.each((x, y, i) => {
    const inX = x + 0.5 - edge,
      inY = y + 0.5 - edge;
    const col = Math.floor(inX / cellW),
      row = Math.floor(inY / cellH);
    const out = inX < 0 || inY < 0 || col >= cols || row >= rows;
    const rim = out ? 0 : Math.min(inX - col * cellW, (col + 1) * cellW - inX, inY - row * cellH, (row + 1) * cellH - inY);
    if (out || rim < (opts.gap ?? 1)) {
      const lit = Math.min(x + 0.5, y + 0.5) < Math.min(w - x - 0.5, tall - y - 0.5) ? 0.12 : -0.12;
      surf.tone[i] += out ? lit : -0.3;
      surf.height[i] = out ? 2 : 1.2;
      return;
    }
    surf.height[i] = 0.4 + smooth(1, 3, rim) * 0.3;
    if (rim < 2) surf.tone[i] -= 0.15;
  });
  if (opts.boards)
    for (let col = 0; col < cols; col++)
      for (let row = 0; row < rows; row++)
        planks(
          surf,
          { mat: mats.wood, dir: 'v', count: opts.boards, seed: seed + col * 7 + row, joints: false, base: 0.5, gapTone: 0.1, knots: 0, amp: 0.4 },
          { x0: edge + col * cellW + 1.5, y0: edge + row * cellH + 1.5, x1: edge + (col + 1) * cellW - 1.5, y1: edge + (row + 1) * cellH - 1.5 },
        );
  for (let col = 0; col < cols; col++)
    for (let row = 0; row < rows; row++) {
      const midY = edge + (row + 0.5) * cellH;
      const sides = opts.handles === 'pairs' ? [0.22, 0.78] : opts.handles ? [cols > 1 ? (col === 0 ? 0.85 : 0.15) : 0.5] : [];
      for (const share of sides) {
        const midX = edge + (col + share) * cellW;
        if (opts.handles === 'knobs') ellipse(midX, midY, 1.6, 1.6, (x, y, relU, relV) => surf.put(x, y, { mat: mats.metal, tone: 0.7 - (relU + relV) * 0.25, height: 3 }));
        else ringHandle(surf, midX, midY - 1, { mat: mats.metal });
      }
    }
  if (opts.brackets) {
    const arm = opts.brackets;
    for (const [cornerX, cornerY] of [
      [0, 0],
      [w, 0],
      [0, tall],
      [w, tall],
    ])
      surf.each((x, y, i) => {
        const dx = Math.abs(x + 0.5 - cornerX),
          dy = Math.abs(y + 0.5 - cornerY);
        if (!((dx < arm && dy < 3.5) || (dy < arm && dx < 3.5))) return;
        surf.mat[i] = mats.metal;
        surf.tone[i] = 0.5 + speckle(seed, x, y) * 0.1 + (Math.abs(dx - 2) < 0.8 && Math.abs(dy - 2) < 0.8 ? 0.3 : 0);
        surf.height[i] = 3;
      });
  }
}

/**
 * A made bed seen from above: a blanket of `mats.cloth` in soft folds running down it, and a pillow of `mats.pillow`
 * across its head, `pillow` texels deep (a share of the height); its foot hangs in folds.
 */
export function bedding(surf, mats, opts) {
  const seed = opts.seed ?? 591;
  const head = (opts.pillow ?? 0) * surf.h;
  surf.each((x, y, i) => {
    const fold = fbm(seed, x, y * 0.08, surf.w, surf.h, { cells: 8, octaves: 3 });
    const soft = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 3, octaves: 3 });
    if (y + 0.5 < head) {
      const relV = (y + 0.5) / head;
      surf.mat[i] = mats.pillow;
      surf.tone[i] = 0.6 + (soft - 0.5) * 0.4 - smooth(0.6, 1, relV) * 0.4;
      surf.height[i] = 2 + Math.sin(relV * Math.PI) * 1.5;
      return;
    }
    surf.mat[i] = mats.cloth;
    surf.tone[i] = 0.5 + (fold - 0.5) * 0.9 + (soft - 0.5) * 0.3 + speckle(seed, x, y) * 0.04 - (y + 0.5 - head < 2 ? 0.3 : 0);
    surf.height[i] = (fold - 0.5) * 2;
  });
}

/**
 * A round shield of boards, `mats.wood` laid on the slant, two cross straps and a boss of `mats.metal` at its middle;
 * outside its rim, `mats.dark`.
 */
export function roundShield(surf, mats, opts) {
  const seed = opts.seed ?? 601;
  const midX = surf.w / 2,
    midY = surf.h / 2;
  const rad = Math.min(midX, midY) - 0.5;
  surf.each((x, y, i) => {
    const dx = (x + 0.5 - midX) / rad,
      dy = (y + 0.5 - midY) / rad;
    const dist = Math.hypot(dx, dy);
    if (dist > 1) {
      surf.mat[i] = mats.dark;
      surf.tone[i] = 0.3 + speckle(seed, x, y) * 0.05;
      surf.height[i] = -1;
      return;
    }
    const slant = (dx + dy) * rad;
    const board = wrap(slant, 7);
    const strap = Math.min(Math.abs(dx - dy), Math.abs(dx + dy * 0.2 - 0.5)) * rad;
    surf.mat[i] = mats.wood;
    surf.tone[i] = 0.5 + (fbm(seed, x, y, surf.w, surf.h, { cells: 6, octaves: 3 }) - 0.5) * 0.5 - (board < 1 ? 0.35 : 0) - (dist > 0.9 ? 0.2 : 0) + (strap < 3 ? 0.15 : 0);
    surf.height[i] = 1 + (strap < 3 ? 1.5 : 0) + (1 - dist) * 0.8;
  });
  ellipse(midX, midY, 3.5, 3.5, (x, y, relU, relV) => surf.put(x, y, { mat: mats.metal, tone: 0.6 - (relU + relV) * 0.25, height: 5 }));
}

/**
 * Upright iron bars `pitch` texels apart, `bar` thick, with cross bars at `rails` (shares of the height), standing
 * over the dark behind them (`mats.dark`).
 */
export function ironBars(surf, mats, opts) {
  const seed = opts.seed ?? 611;
  const pitch = opts.pitch ?? 8;
  surf.each((x, y, i) => {
    const inBar = wrap(x + 0.5 - pitch / 2, pitch);
    const onBar = Math.abs(inBar - pitch / 2) < (opts.bar ?? 1.5);
    const onRail = (opts.rails ?? []).some((share) => Math.abs(y + 0.5 - share * surf.h) < 1.5);
    if (!onBar && !onRail) {
      surf.mat[i] = mats.dark;
      surf.tone[i] = 0.3 + speckle(seed, x, y) * 0.05;
      surf.height[i] = -2;
      return;
    }
    const across = onBar ? (inBar - pitch / 2) / (opts.bar ?? 1.5) : 0;
    surf.mat[i] = mats.metal;
    surf.tone[i] = 0.55 - across * 0.3 + (onRail ? 0.1 : 0) + (fbm(seed, x, y, surf.w, surf.h, { cells: 6, octaves: 2 }) - 0.5) * 0.4;
    surf.height[i] = 2 + (1 - across * across);
  });
}


/**
 * Timberwork: boards of `mats.wood` (`boards` 'v' upright, 'h' across, 'd' on the slant, `count` of them) with dark
 * timbers of `mats.beam` over them - `posts` [x, width], `rails` [y, depth], `braces` [x0, y0, x1, y1, width] and
 * `slants` [[top x, foot x], ...] past which the timber fills to the picture's side - places as shares of the
 * picture. Iron `straps` cross at heights, iron `brackets` hold the corners, and a `window` [x0, y0, x1, y1] of four
 * panes of `mats.glass` sits in a frame of `mats.metal`. Answers whether it glazed a window.
 */
export function timberWork(surf, mats, opts) {
  const seed = opts.seed ?? 621;
  const w = surf.w,
    tall = surf.h;
  const boards = opts.boards ?? 'v';
  const count = opts.count ?? Math.max(2, Math.round((boards === 'h' ? tall : w) / 12));
  if (boards === 'd') {
    surf.each((x, y, i) => {
      const slant = x + 0.5 + (y + 0.5) * 0.8;
      const pitch = (w * 1.8) / count;
      const inBoard = wrap(slant, pitch);
      const streak = fbm(seed, x - y * 0.8, y, w, tall, { cells: 8, octaves: 3 });
      surf.mat[i] = mats.wood;
      surf.tone[i] = 0.6 + (streak - 0.5) * 0.4 - (inBoard < 1 ? 0.3 : 0) + speckle(seed, x, y) * 0.05;
      surf.height[i] = inBoard < 1 ? -0.4 : 0.3;
    });
  } else planks(surf, { mat: mats.wood, dir: boards, count, seed, joints: false, base: 0.62, gapTone: 0.3, knots: 1, amp: 0.4, grain: 0.15 });
  // a timber's grain runs along it: streaks and dark lines `across` it (texels from its edge), its edge in shadow
  const beamTone = (x, y, across, edge) => {
    const streak = fbm(seed + 3, x, y, w, tall, { cells: 6, octaves: 3 });
    return 0.3 + (streak - 0.5) * 0.3 - (wrap(across + streak * 3, 2.6) < 0.7 ? 0.12 : 0) - (edge < 1 ? 0.2 : 0);
  };
  for (const [share, width] of opts.posts ?? []) box(share * w - width / 2, 0, share * w + width / 2, tall, (x, y, relU) => surf.put(x, y, { mat: mats.beam, tone: beamTone(x, y, x, Math.min(relU, 1 - relU) * width), height: 1.4 }));
  for (const [share, depth] of opts.rails ?? []) box(0, share * tall - depth / 2, w, share * tall + depth / 2, (x, y, relU, relV) => surf.put(x, y, { mat: mats.beam, tone: beamTone(x, y, y, Math.min(relV, 1 - relV) * depth), height: 1.5 }));
  for (const [x0, y0, x1, y1, width] of opts.braces ?? []) beam(surf, x0 * w, y0 * tall, x1 * w, y1 * tall, width, { mat: mats.beam, seed: seed + 5, base: 0.25, lift: 1 });
  for (const [k, [top, foot]] of (opts.slants ?? []).entries())
    surf.each((x, y, i) => {
      const edge = (top + (foot - top) * ((y + 0.5) / tall)) * w;
      const out = k === 0 ? x + 0.5 < edge : x + 0.5 > edge;
      if (!out) return;
      surf.mat[i] = mats.beam;
      surf.tone[i] = beamTone(x, y, Math.abs(x + 0.5 - edge), Math.abs(x + 0.5 - edge));
      surf.height[i] = 1.2;
    });
  for (const y of opts.straps ?? []) strap(surf, 0, w - 3, y * tall, { mat: mats.metal, h: 2.5 });
  if (opts.brackets)
    for (const [cornerX, cornerY] of [
      [0, 0],
      [w, 0],
      [0, tall],
      [w, tall],
    ])
      stroke(cornerX, cornerY, cornerX + (cornerX ? -opts.brackets : opts.brackets), cornerY + (cornerY ? -opts.brackets : opts.brackets), 3, 2, (x, y) => surf.put(x, y, { mat: mats.metal, tone: 0.6, height: 4 }));
  if (!opts.window) return false;
  const [wx0, wy0, wx1, wy1] = opts.window;
  const x0 = wx0 * w,
    x1 = wx1 * w,
    y0 = wy0 * tall,
    y1 = wy1 * tall;
  box(x0 - 2, y0 - 2, x1 + 2, y1 + 2, (x, y) => {
    const inside = x >= x0 && x < x1 && y >= y0 && y < y1;
    const lead = Math.abs(x + 0.5 - (x0 + x1) / 2) < 1 || Math.abs(y + 0.5 - (y0 + y1) / 2) < 1;
    if (!inside || lead) return surf.put(x, y, { mat: mats.metal, tone: inside ? 0.6 : 0.4, height: 2 });
    surf.put(x, y, { mat: mats.glass, tone: 0.5 + ((y1 - y) / (y1 - y0)) * 0.3, height: -1 });
  });
  return true;
}

/** A log's end: growth rings about its heart `pitch` texels apart, a crack or two running out from it. */
export function endGrain(surf, mats, opts) {
  const seed = opts.seed ?? 651;
  const midX = surf.w / 2,
    midY = surf.h / 2;
  surf.each((x, y, i) => {
    const dx = x + 0.5 - midX,
      dy = y + 0.5 - midY;
    const wobble = (fbm(seed, x, y, surf.w, surf.h, { cells: 3, octaves: 3 }) - 0.5) * 4;
    const dist = Math.hypot(dx, dy) + wobble;
    const ring = wrap(dist, opts.pitch ?? 3.2) / (opts.pitch ?? 3.2);
    const crack = Math.abs(Math.sin(Math.atan2(dy, dx) * 2 + seed)) < 0.04 && dist > 4;
    surf.mat[i] = mats.wood;
    surf.tone[i] = 0.55 - (ring < 0.3 ? 0.3 : 0) - (crack ? 0.4 : 0) + speckle(seed, x, y) * 0.06;
    surf.height[i] = (ring < 0.3 ? -0.3 : 0) - (crack ? 1 : 0);
  });
}

/** A spoked wheel on the dark (`mats.back`): a rim and a hub of `mats.wood`, `spokes` spokes, its axle of `mats.metal`. */
export function wheel(surf, mats, opts) {
  const seed = opts.seed ?? 661;
  const midX = surf.w / 2,
    midY = surf.h / 2;
  const rad = Math.min(midX, midY) - 0.5;
  const sector = (Math.PI * 2) / (opts.spokes ?? 8);
  surf.each((x, y, i) => {
    const dx = x + 0.5 - midX,
      dy = y + 0.5 - midY;
    const dist = Math.hypot(dx, dy) / rad;
    const offSpoke = Math.abs(wrap(Math.atan2(dy, dx) / sector + 0.5, 1) - 0.5) * sector * dist * rad;
    const rim = dist > 0.8 && dist <= 1;
    const hub = dist < 0.22;
    if (!rim && !hub && !(offSpoke < 1.2 && dist < 0.85)) {
      surf.mat[i] = mats.back;
      surf.tone[i] = 0.3 + speckle(seed, x, y) * 0.05;
      surf.height[i] = -2;
      return;
    }
    surf.mat[i] = hub && dist < 0.1 ? (mats.metal ?? mats.wood) : mats.wood;
    surf.tone[i] = 0.5 + (fbm(seed, x, y, surf.w, surf.h, { cells: 6, octaves: 2 }) - 0.5) * 0.4 + (rim ? Math.sin((dist - 0.8) * 5 * Math.PI) * 0.2 : 0);
    surf.height[i] = 2;
  });
}

/** Slats on the slant over the dark (`mats.back`): boards of `mats.wood` `pitch` texels apart and `width` wide, rising
 *  `rise` texels a texel across, between upright `posts` [x share, width]. */
export function slats(surf, mats, opts) {
  const seed = opts.seed ?? 671;
  const width = opts.width ?? 6;
  surf.each((x, y, i) => {
    const along = wrap(y + 0.5 + (x + 0.5) * (opts.rise ?? 0.6), opts.pitch ?? 10);
    const on = along < width;
    surf.mat[i] = on ? mats.wood : mats.back;
    const grainOf = fbm(seed, x - y, y, surf.w, surf.h, { cells: 6, octaves: 3 });
    surf.tone[i] = on ? 0.5 + (grainOf - 0.5) * 0.4 + (along < 1 ? 0.15 : along > width - 1.2 ? -0.2 : 0) : 0.3;
    surf.height[i] = on ? 2 : -1;
  });
  for (const [share, postW] of opts.posts ?? [])
    box(share * surf.w - postW / 2, 0, share * surf.w + postW / 2, surf.h, (x, y, relU) => surf.put(x, y, { mat: mats.wood, tone: 0.55 + Math.sin(relU * Math.PI) * 0.15, height: 3 }));
}

/**
 * A hearth: a surround of `mats.stone` coursed round an arched firebox under a mantel slab, its arch's stones lit
 * along their inner edge, the firebox (`mats.back`) glowing round the fire of `mats.fire` that fills its lower half -
 * flames that change with each `frame`, the stone round them the same in each.
 */
export function hearth(surf, mats, opts) {
  const seed = opts.seed ?? 681;
  const w = surf.w,
    tall = surf.h;
  const x0 = w * 0.12,
    x1 = w * 0.88,
    spring = tall * 0.55,
    mantel = tall * 0.14;
  const rad = (x1 - x0) / 2;
  const middle = w / 2;
  // the firebox's head is an arch a little flattened, under a mantel slab across the top
  const head = (x, y, grow) => Math.hypot((x + 0.5 - middle) / (rad + grow), (y + 0.5 - spring) / (rad * 0.75 + grow));
  const inside = (x, y) => x >= x0 && x < x1 && y < tall && (y >= spring || head(x, y, 0) <= 1);
  // the fire's light: brightest at its heart low in the middle, warming the back and the arch's inner edge
  const lit = (x, y) => Math.max(0, 1 - Math.hypot((x + 0.5 - middle) / (rad * 0.9), (y + 0.5 - tall * 0.95) / (tall * 0.7)));
  surf.each((x, y, i) => {
    if (inside(x, y)) {
      surf.mat[i] = mats.back;
      surf.tone[i] = 0.08 + lit(x, y) * 0.5 + speckle(seed, x, y) * 0.05;
      surf.height[i] = 1;
      // the fire lights it, not the day
      surf.flat[i] = 1;
      return;
    }
    if (y < mantel) {
      surf.mat[i] = mats.stone;
      surf.tone[i] = (y + 0.5 < 1.2 ? 0.75 : 0.5) + speckle(seed + 1, x, y) * 0.06 - (y + 0.5 > mantel - 1 ? 0.25 : 0);
      surf.height[i] = 2;
      return;
    }
    const reach = rad + (opts.ringW ?? 5);
    const ring = y < spring ? head(x, y, reach - rad) <= 1 : Math.abs(x + 0.5 - middle) < reach;
    if (ring) {
      // the arch's stones, jointed toward its middle, their inner edges lit by the fire
      const turn = Math.atan2(y + 0.5 - spring, x + 0.5 - middle);
      const stone = Math.floor((turn / Math.PI) * 9 + (y >= spring ? Math.floor((y + 0.5) / 6) : 0));
      const edge = y < spring ? (head(x, y, 0) - 1) / ((reach - rad) / rad) : (Math.abs(x + 0.5 - middle) - rad) / (reach - rad);
      const jointed = wrap((turn / Math.PI) * 9, 1) < 0.12 || edge > 0.9;
      surf.mat[i] = edge < 0.3 ? (mats.brick ?? mats.stone) : mats.stone;
      surf.tone[i] = (jointed ? 0.2 : 0.55) + (hash01(seed + 3, stone, 0) - 0.5) * 0.2 + speckle(seed, x, y) * 0.06;
      surf.height[i] = jointed ? 0.5 : 2;
      return;
    }
    const course = Math.floor((y + 0.5) / 5);
    const joint = wrap(y + 0.5, 5) < 0.8 || wrap(x + 0.5 + course * 4, 9) < 0.8;
    surf.mat[i] = mats.stone;
    surf.tone[i] = (joint ? 0.2 : 0.55) + (hash01(seed, course, Math.floor((x + course * 4) / 9)) - 0.5) * 0.3 + speckle(seed, x, y) * 0.06;
    surf.height[i] = joint ? 0 : 1.5;
  });
  const frame = opts.frame ?? 0;
  // the flames: tongues licking up from the logs over the firebox's lower half, hottest at their roots
  surf.each((x, y, i) => {
    if (!inside(x, y) || y + 0.5 < tall * 0.4 || Math.abs(x + 0.5 - middle) > rad * 0.7) return;
    const lick = fbm(seed + 17 + frame * 31, x, y * 0.5, w, tall, { cells: 6, octaves: 3 });
    const reach = ((y + 0.5 - tall * 0.4) / (tall * 0.55)) * 1.2 + (lick - 0.5) * 1.1 - (Math.abs(x + 0.5 - middle) / (rad * 0.7)) * 1.2;
    if (reach < 0.15) return;
    surf.mat[i] = mats.fire;
    surf.tone[i] = Math.min(1, reach) * 0.8 + hash01(seed + frame, x, y) * 0.2;
    surf.flat[i] = 1;
  });
}

/**
 * Foliage: clumps of `mats.leaf` lit at their tops, `mats.light` catching the sun in flecks (`light` their share),
 * `mats.shade` in the gaps between clumps, streaked along `streak` ('h' or 'v') where given; with `trunks`, the dark
 * of `mats.bark` limbs rising from the foot at those shares across.
 */
export function foliage(surf, mats, opts) {
  const seed = opts.seed ?? 691;
  const across = opts.streak === 'h' ? 0.12 : 1,
    down = opts.streak === 'v' ? 0.12 : 1;
  surf.each((x, y, i) => {
    const clump = fbm(seed, x * across, y * down, surf.w, surf.h, { cells: opts.cells ?? 6, octaves: 4 });
    const fine = hash01(seed + 1, Math.floor(x), Math.floor(y));
    const gap = clump < (opts.gaps ?? 0.3);
    surf.mat[i] = gap && mats.shade !== undefined ? mats.shade : fine < (opts.light ?? 0) && clump > 0.55 ? (mats.light ?? mats.leaf) : mats.leaf;
    surf.tone[i] = clump + (fine - 0.5) * 0.3;
    surf.height[i] = clump * 3;
  });
  for (const share of opts.trunks ?? []) {
    const rng = stream(seed + share * 100);
    let x = share * surf.w,
      y = surf.h;
    let wide = 4;
    while (y > surf.h * 0.55 && wide > 0.8) {
      const nextX = x + rng.range(-2.5, 2.5),
        nextY = y - rng.range(2, 4);
      stroke(x, y, nextX, nextY, wide, wide * 0.85, (px, py, relU, relV) => surf.put(px, py, { mat: mats.bark, tone: 0.4 + (1 - Math.abs(relV)) * 0.3, height: 1 }));
      if (rng.next() < 0.3) stroke(nextX, nextY, nextX + rng.range(-6, 6), nextY - rng.range(3, 6), wide * 0.5, 0.6, (px, py) => surf.put(px, py, { mat: mats.bark, tone: 0.35, height: 1 }));
      x = nextX;
      y = nextY;
      wide *= 0.88;
    }
  }
}

/** A barrel's side: upright staves of `mats.wood` bellied out from the middle, iron `hoops` of `mats.metal` round it at
 *  the shares of its height given, the dark (`mats.back`) past its ends. */
export function barrelSide(surf, mats, opts) {
  const seed = opts.seed ?? 701;
  const w = surf.w,
    tall = surf.h;
  surf.each((x, y, i) => {
    const relV = (y + 0.5) / tall;
    const belly = 1 - Math.pow(Math.abs(relV - 0.5) * 2, 2) * 0.15;
    const relU = (x + 0.5 - w / 2) / ((w / 2) * belly);
    if (Math.abs(relU) > 1) {
      surf.mat[i] = mats.back;
      surf.tone[i] = 0.3;
      surf.height[i] = -2;
      return;
    }
    const hoop = (opts.hoops ?? [0.2, 0.8]).some((share) => Math.abs(relV - share) < 0.05);
    const stave = Math.abs((((relU + 1) * (opts.staves ?? 6)) % 1) - 0.5) > 0.42;
    surf.mat[i] = hoop ? (mats.metal ?? mats.wood) : mats.wood;
    surf.tone[i] = 0.55 + Math.cos(relU * Math.PI * 0.5) * 0.25 - (stave && !hoop ? 0.2 : 0) - (hoop ? 0.15 : 0) + (fbm(seed, x, y * 0.3, w, tall, { cells: 4, octaves: 3 }) - 0.5) * 0.25;
    surf.height[i] = Math.cos(relU * Math.PI * 0.5) * 2 + (hoop ? 0.6 : 0);
  });
}

/**
 * A gravestone's face: a slab of `mats.stone` with a bevelled `border`, carved lines of letters in `mats.carve` across
 * its middle, an emblem (a round carved knot) above them with `emblem`, and moss of `mats.moss` at `moss` share.
 */
export function gravestone(surf, mats, opts) {
  const seed = opts.seed ?? 711;
  const rng = stream(seed);
  const w = surf.w,
    tall = surf.h;
  const border = opts.border ?? 4;
  surf.each((x, y, i) => {
    const edge = Math.min(x + 0.5, w - x - 0.5, y + 0.5, tall - y - 0.5);
    const cloud = fbm(seed, x, y, w, tall, { cells: 4, octaves: 4 });
    surf.mat[i] = mats.stone;
    surf.tone[i] = 0.5 + (cloud - 0.5) * 0.5 + speckle(seed, x, y) * 0.08 + (edge < border ? (x < y ? 0.15 : -0.15) : 0);
    surf.height[i] = edge < border ? 1 + edge * 0.2 : 0.5;
  });
  const top = opts.emblem ? tall * 0.42 : tall * 0.22;
  if (opts.emblem)
    for (let k = 0; k < 7; k++)
      ellipse(w / 2 + Math.cos(k) * 5, tall * 0.2 + Math.sin(k * 1.7) * 4, 2.6, 2.6, (x, y, relU, relV) => surf.put(x, y, { mat: mats.stone, tone: 0.7 - (relU + relV) * 0.2, height: 2 }));
  for (let y = top; y < tall - border - 5; y += opts.pitch ?? 7) {
    let x = border + 4 + rng.next() * 3;
    while (x < w - border - 6) {
      const glyph = 2 + rng.int(3);
      box(x, y, Math.min(x + glyph, w - border - 4), y + 3, (px, py) => surf.put(px, py, { mat: mats.carve ?? mats.stone, tone: 0.2, height: -0.6 }));
      x += glyph + 1;
    }
  }
  if (mats.moss !== undefined)
    surf.each((x, y, i) => {
      if (fbm(seed + 3, x, y, w, tall, { cells: 5, octaves: 3 }) > 1 - (opts.moss ?? 0.1)) surf.mat[i] = mats.moss;
    });
}

/**
 * Blood on stone: a `pool` lying over the foot (a share of the height, its edge ragged), `drips` running down from
 * the top, and `smears` across the face - all of `mats.blood`, its crusted edges `mats.crust`.
 */
export function gore(surf, mats, opts) {
  const seed = opts.seed ?? 721;
  const rng = stream(seed);
  const w = surf.w,
    tall = surf.h;
  const wet = (x, y, i, deep) => {
    surf.mat[i] = deep > 0.25 || mats.crust === undefined ? mats.blood : mats.crust;
    surf.tone[i] = 0.4 + deep * 0.4 + speckle(seed, x, y) * 0.1;
    surf.height[i] = 0.3;
  };
  if (opts.pool) {
    surf.each((x, y, i) => {
      const edge = tall * (1 - opts.pool) + (fbm(seed, x, 0, w, tall, { cells: 6, octaves: 3 }) - 0.5) * 6;
      if (y + 0.5 > edge) wet(x, y, i, Math.min(1, (y + 0.5 - edge) / 4));
    });
  }
  for (let k = 0; k < (opts.drips ?? 0); k++) {
    const x0 = rng.next() * w,
      len = tall * rng.range(0.3, 0.8);
    const wide = rng.range(1, 2.4);
    stroke(x0, 0, x0 + rng.range(-1, 1), len, wide, 0.8, (x, y, relU) => {
      const i = surf.idx(x, y);
      if (i >= 0) wet(x, y, i, 1 - relU * 0.6);
    });
  }
  for (let k = 0; k < (opts.smears ?? 0); k++) {
    const x0 = rng.next() * w,
      y0 = rng.next() * tall;
    const angle = rng.range(-1, 1);
    const len = rng.range(6, 16);
    stroke(x0, y0, x0 + Math.cos(angle) * len, y0 + Math.sin(angle) * len, rng.range(2, 4), 1, (x, y, relU) => {
      const i = surf.idx(x, y);
      if (i >= 0) wet(x, y, i, 0.6 - relU * 0.4 + hash01(seed, x, y) * 0.3);
    });
  }
}

/** Tracery on iron: ribs of `mats.metal` standing out in a diamond lattice `pitch` texels apart over the plate. */
export function tracery(surf, mats, opts) {
  const seed = opts.seed ?? 731;
  const pitch = opts.pitch ?? 16;
  surf.each((x, y, i) => {
    const up = wrap(x + y + 1, pitch),
      down = wrap(x - y + 1, pitch);
    const rib = Math.min(up, down) < 2;
    surf.mat[i] = mats.metal;
    surf.tone[i] = (rib ? 0.65 : 0.4) + (fbm(seed, x, y, surf.w, surf.h, { cells: 4, octaves: 3 }) - 0.5) * 0.3 + (rib && up < 1 ? 0.1 : 0);
    surf.height[i] = rib ? 1.5 : 0;
  });
}

/**
 * A dungeon's way out: a wall of rough round stones of `mats.stone` and a ring of it round an arched opening, the dark way through
 * (`mats.dark`) with a floor of `mats.floor` running into it at its foot, slime of `mats.moss` hanging from its crown,
 * and a skull of `mats.bone` on that floor at its left, its crown stained `mats.stain`.
 */
export function exitWay(surf, mats, opts) {
  const seed = opts.seed ?? 741;
  const rng = stream(seed);
  const w = surf.w,
    tall = surf.h;
  const x0 = w * 0.27,
    x1 = w * 0.75,
    midX = (x0 + x1) / 2,
    rad = (x1 - x0) / 2;
  const spring = tall * 0.3,
    floorAt = tall * 0.87;
  rubble(surf, { mat: mats.stone, mortar: mats.stone, seed, base: 0.42, cx: 6, cy: 9, gap: 1.4, dome: 0.6, toneVar: 0.15, mortarTone: 0.1, relief: 0.8, bevel: 1.5 });
  // the way through is dark but where its floor catches the light, nearer and lighter toward the foot
  arch(surf, x0, x1, spring, tall, {
    ring: mats.stone,
    ringW: 9,
    stones: 7,
    seed,
    fill: (x, y, i) => {
      const floor = y + 0.5 > floorAt + (hash01(seed, Math.floor(x / 3)) - 0.5) * 2;
      surf.mat[i] = floor ? mats.floor : mats.dark;
      surf.tone[i] = floor ? 0.3 + ((y + 0.5 - floorAt) / (tall - floorAt)) * 0.5 + speckle(seed, x, y) * 0.08 : 0.15 + speckle(seed, x, y) * 0.03;
      surf.height[i] = floor ? -1 : -3;
    },
  });
  // slime run down from the crown in thin strands, each ending in a drop
  for (let k = 0; k < 4; k++) {
    const strandX = midX - 5 + k * 3.5 + rng.range(-1, 1),
      top = spring - Math.sqrt(Math.max(0, rad * rad - (strandX - midX) ** 2)) + 1,
      len = rng.range(7, 15);
    stroke(strandX, top, strandX + rng.range(-0.8, 0.8), top + len, 1.4, 0.8, (x, y, relU) => surf.put(x, y, { mat: mats.moss, tone: 0.6 - relU * 0.3, height: -2 }));
    ellipse(strandX, top + len, 0.8, 1, (x, y) => surf.put(x, y, { mat: mats.moss, tone: 0.5, height: -2 }));
  }
  const crown = rad * 0.58;
  skull(surf, mats, x0 + crown + 1.5, floorAt - crown * 1.3, crown, seed);
}

/** A skull facing out, its crown at (midX, midY) `crown` texels round, lit from the top left; its jaw rests below the crown. */
function skull(surf, mats, midX, midY, crown, seed) {
  const bone = (x, y, tone, height) => surf.put(x, y, { mat: mats.bone, tone: tone + speckle(seed, x, y) * 0.06, height });
  ellipse(midX, midY + crown * 0.95, crown * 0.66, crown * 0.5, (x, y, relU, relV) => bone(x, y, 0.5 - relU * 0.25 - relV * 0.1, 1.5 + (1 - relU * relU) * 1.5));
  ellipse(midX, midY, crown, crown * 0.92, (x, y, relU, relV) => bone(x, y, 0.62 - relU * 0.25 - relV * 0.18, 2 + (1 - relU * relU - relV * relV) * 4));
  if (mats.stain !== undefined)
    ellipse(midX + crown * 0.3, midY - crown * 0.55, crown * 0.55, crown * 0.3, (x, y) => hash01(seed + 4, x, y) < 0.6 && surf.put(x, y, { mat: mats.stain, tone: 0.5 + speckle(seed, x, y) * 0.2 }));
  const hollow = (x, y) => surf.put(x, y, { mat: mats.dark, tone: 0.1, height: 0 });
  for (const side of [-1, 1]) ellipse(midX + side * crown * 0.4, midY + crown * 0.36, crown * 0.28, crown * 0.27, hollow);
  polygon(
    [
      [midX - crown * 0.13, midY + crown * 0.8],
      [midX + crown * 0.13, midY + crown * 0.8],
      [midX, midY + crown * 0.55],
    ],
    hollow,
  );
  // the teeth: a row along the jaw, a dark gap between each two
  for (let toothX = midX - crown * 0.5; toothX < midX + crown * 0.5; toothX += 2) box(toothX + 1.2, midY + crown * 0.98, toothX + 2, midY + crown * 1.3, hollow);
}
