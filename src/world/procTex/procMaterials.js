// @ts-check
// The tiling materials: stone courses, rubble, brick, plaster, boards, marble, tiles, rock, roofing and the ground.
// Each paints a box of a Surface (all of it by default) with its material, tone and height, from periodic noise over
// the whole surface, so a wall or a floor tiles with no seam. Overlays at the end weather what is painted: moss, ivy,
// snow and icicles, slime, grime and cracks. Light is laid later (procSurface.js light).
import { fbm, ridged, worley, speckle, stream, hash01, smooth, clamp01, wrap, seedOf } from './procNoise.js';
import { ellipse, stroke } from './procSurface.js';

/** @typedef {import('./procSurface.js').Surface} Surface */
/** @typedef {{ x0?: number, y0?: number, x1?: number, y1?: number }} Box */

const boxOf = (surf, b = {}) => ({ x0: b.x0 ?? 0, y0: b.y0 ?? 0, x1: b.x1 ?? surf.w, y1: b.y1 ?? surf.h });

/** A plain material with mottled tone and soft lumps: `amp` the tone's swing, `bump` the height's, `cells` the size. */
export function mottle(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 1;
  surf.each(
    (x, y, i) => {
      if (opts.mask && !opts.mask(x, y)) return;
      const n = fbm(seed, x, y, surf.w, surf.h, { cells: opts.cells ?? 3, octaves: opts.octaves ?? 5 });
      surf.mat[i] = opts.mat;
      surf.tone[i] = (opts.base ?? 0.5) + (n - 0.5) * 2 * (opts.amp ?? 0.18) + speckle(seed, x, y) * (opts.fine ?? 0.04);
      surf.height[i] = (opts.lift ?? 0) + (n - 0.5) * (opts.bump ?? 0.6);
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** One row's joints across a width `W`: positions in [0, W) where a block starts, from widths in [min, max]. */
function rowJoints(rng, fullW, min, max, offset) {
  const joints = [];
  let pic = offset;
  while (pic < offset + fullW - min * 0.6) {
    joints.push(wrap(pic, fullW));
    pic += min + rng.next() * (max - min);
  }
  return joints.sort((a, b) => a - b);
}

/**
 * A stone's face, the way a classic wall paints one: a cloudy interior (`amp`, patches about `patch` texels across),
 * the stone's own tone (`toneVar` about `base`), and a few single-texel specks (`specks`, the share of texels), light or
 * dark. Answers the tone; the stone's volume, which the light reads, is the caller's.
 */
function stoneFace(surf, opts, seed, id, x, y) {
  const patch = opts.patch ?? 6;
  const cells = Math.max(2, Math.round(surf.w / patch));
  const cloud = fbm(seed + id * 13, x, y, surf.w, surf.h, { cells, octaves: 3, gain: 0.55 });
  let tone = (opts.base ?? 0.52) + (hash01(seed, id, 1) - 0.5) * 2 * (opts.toneVar ?? 0.1) + (cloud - 0.5) * 2 * (opts.amp ?? 0.3);
  tone += speckle(seed + 1, x, y) * (opts.fine ?? 0.03);
  const hgt = hash01(seed + 2, x, y);
  if (hgt < (opts.specks ?? 0.012)) tone += hgt < (opts.specks ?? 0.012) / 2 ? 0.28 : -0.28;
  return tone;
}

/**
 * The light a classic painter bakes into an element's edges, lit from the top left: its top `top` texels bright, its
 * foot `foot` texels dark, its left side a little bright and its right a little dark - by distance in texels from
 * each edge (`dt`, `db`, `dl`, `dr`). `k` scales it.
 */
export function edgeLight(dt, db, toLeft, toRight, k = 1, top = 1.6, foot = 2.4) {
  return (
    k *
    (0.26 * (1 - smooth(0, top, dt)) - 0.3 * (1 - smooth(0, foot, db)) + 0.1 * (1 - smooth(0, top, toLeft)) - 0.14 * (1 - smooth(0, foot, toRight)))
  );
}

/**
 * Coursed blocks: `rows` courses over the box, block widths in `widths` [min, max], `gap` texels of mortar, edges
 * rounded over `bevel` texels with corners rounded by `round`. Each block is a pillow - `dome` how far its face bows,
 * so the light runs across it from its lit top left to its shaded foot - with a stone's face (stoneFace). `rough` jags
 * the joints, as a rubble course's are. Answers the blocks' ids at each texel for overlays.
 */
export function blocks(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const fullW = x1 - x0,
    fullH = y1 - y0;
  const seed = opts.seed ?? 11;
  const rows = opts.rows ?? 4;
  const rowH = fullH / rows;
  const [minW, maxW] = opts.widths ?? [fullW / 3, fullW / 2];
  const gap = opts.gap ?? 1,
    bevel = opts.bevel ?? 2,
    round = opts.round ?? 1.5;
  const rowsJ = [];
  for (let k = 0; k < rows; k++) {
    const rng = stream(seed + k * 977);
    const offset = opts.bond === 'random' ? rng.next() * maxW : (k % 2) * ((minW + maxW) / 4) + rng.next() * 2;
    rowsJ.push(rowJoints(rng, fullW, minW, maxW, offset));
  }
  const ids = new Int32Array(surf.w * surf.h).fill(-1);
  surf.each(
    (x, y, i) => {
      const lightX = x - x0 + 0.5,
        lightY = y - y0 + 0.5;
      const jag = opts.rough ? (fbm(seed + 5, x, y, surf.w, surf.h, { cells: 8, octaves: 2 }) - 0.5) * opts.rough * 2 : 0;
      const kRaw = Math.floor((lightY + jag) / rowH);
      const yIn = lightY + jag - kRaw * rowH;
      const k = wrap(kRaw, rows);
      const joints = rowsJ[k];
      let left = -Infinity,
        right = Infinity,
        blockK = 0;
      const jagX = lightX + jag * 0.7;
      for (let j = 0; j < joints.length; j++) {
        const a = joints[j],
          cell = j + 1 < joints.length ? joints[j + 1] : joints[0] + fullW;
        const wrapPX = jagX < a ? jagX + fullW : jagX;
        if (wrapPX >= a && wrapPX < cell) {
          left = wrapPX - a;
          right = cell - wrapPX;
          blockK = j;
          break;
        }
      }
      if (left === -Infinity) {
        const a = joints[joints.length - 1] - fullW;
        left = jagX - a;
        right = joints[0] - jagX;
        blockK = joints.length - 1;
      }
      const dx = Math.min(left, right),
        dy = Math.min(yIn, rowH - yIn);
      let e = Math.min(dx, dy);
      const cornerR = round + gap * 0.5;
      if (round > 0 && dx < cornerR && dy < cornerR) e = Math.min(e, cornerR - Math.hypot(cornerR - dx, cornerR - dy));
      const id = k * 64 + blockK;
      if (e < gap * 0.5) {
        surf.mat[i] = opts.mortar ?? opts.mat;
        surf.tone[i] = (opts.mortarTone ?? 0.32) + speckle(seed + 3, x, y) * 0.05 - (yIn < rowH / 2 ? 0.12 : 0);
        surf.height[i] = -0.5;
        ids[i] = -1;
        return;
      }
      ids[i] = id;
      const boardW = left + right;
      const relU = left / boardW,
        relV = yIn / rowH;
      const pillow = Math.pow(Math.sin(Math.PI * relU), 0.35) * Math.pow(Math.sin(Math.PI * relV), 0.35);
      const rim = smooth(gap * 0.5, gap * 0.5 + bevel, e);
      surf.mat[i] = opts.mats ? opts.mats[Math.floor(hash01(seed, id, 9) * opts.mats.length)] : opts.mat;
      surf.tone[i] = stoneFace(surf, opts, seed, id, x, y) + edgeLight(yIn - gap * 0.5, rowH - yIn - gap * 0.5, left - gap * 0.5, right - gap * 0.5, opts.edge ?? 1);
      surf.height[i] =
        rim * (opts.relief ?? 1.5) +
        pillow * (opts.dome ?? 0.3) * Math.min(boardW, rowH) * 0.5 +
        (fbm(seed + id * 5, x, y, surf.w, surf.h, { cells: 8, octaves: 2 }) - 0.5) * (opts.bump ?? 0.6);
    },
    x0,
    y0,
    x1,
    y1,
  );
  return ids;
}

/**
 * Rubble or cobbles: irregular stones from a cell field (`cx` by `cy` cells over the surface), `gap` texels of mortar.
 * Each stone is domed (`dome`, 0 flat to 1 a half ball) over its own breadth, so it is lit from highlight to shadow,
 * with a stone's face (stoneFace). `flat` lays flagstones: no dome, thin dark joints.
 */
export function rubble(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 21;
  const midX = opts.cx ?? 6,
    midY = opts.cy ?? 6,
    gap = opts.gap ?? 1.4;
  const ids = new Int32Array(surf.w * surf.h).fill(-1);
  surf.each(
    (x, y, i) => {
      const warpX = x + (fbm(seed + 1, x, y, surf.w, surf.h, { cells: 4, octaves: 2 }) - 0.5) * (opts.warp ?? 4);
      const warpY = y + (fbm(seed + 2, x, y, surf.w, surf.h, { cells: 4, octaves: 2 }) - 0.5) * (opts.warp ?? 4);
      const wrapX = wrap(warpX, surf.w),
        wrapY = wrap(warpY, surf.h);
      const cell = worley(seed, wrapX, wrapY, surf.w, surf.h, midX, midY, opts.jitter ?? 0.9);
      const e = (cell.d2 - cell.d1) * 0.5;
      if (e < gap * 0.5) {
        surf.mat[i] = opts.mortar ?? opts.mat;
        surf.tone[i] = (opts.mortarTone ?? 0.25) + speckle(seed, x, y) * 0.05;
        surf.height[i] = -0.5;
        return;
      }
      ids[i] = cell.id;
      const reach = cell.d1 + e;
      const relU = clamp01(cell.d1 / reach);
      const dome = opts.flat ? 0 : Math.sqrt(Math.max(0, 1 - relU * relU)) * reach * (opts.dome ?? 0.6);
      surf.mat[i] = opts.mats ? opts.mats[Math.floor(hash01(seed, cell.id, 5) * opts.mats.length)] : opts.mat;
      const normX = (wrapX + 0.5 - cell.px) / reach,
        normY = (wrapY + 0.5 - cell.py) / reach;
      const baked = opts.flat ? 0 : (-(normX * -0.55 + normY * -0.7) * 0.32 - Math.max(0, relU - 0.7) * 0.5) * (opts.edge ?? 1);
      surf.tone[i] = stoneFace(surf, { toneVar: 0.14, amp: 0.25, ...opts }, seed, cell.id, x, y) + baked;
      surf.height[i] = smooth(gap * 0.5, gap * 0.5 + (opts.bevel ?? 1.5), e) * (opts.relief ?? 1) + dome;
    },
    x0,
    y0,
    x1,
    y1,
  );
  return ids;
}

/**
 * Herringbone brick: courses `rh` texels high whose bricks (`bl` texels long) slant one way and then the other, so the
 * joints run in chevrons. Each brick takes its own tone and the baked edge light; `mortar` fills the joints.
 */
export function herringbone(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 33;
  const rowHigh = opts.rh ?? 6,
    brickLen = opts.bl ?? 8,
    slant = opts.slant ?? 1.2,
    gap = opts.gap ?? 0.9;
  surf.each(
    (x, y, i) => {
      const lightX = x - x0 + 0.5,
        lightY = y - y0 + 0.5;
      const k = Math.floor(lightY / rowHigh);
      const rowY = lightY - k * rowHigh;
      const dir = k % 2 ? 1 : -1;
      const relU = lightX + dir * rowY * slant + k * 3.7;
      const j = Math.floor(relU / brickLen);
      const alongBrick = relU - j * brickLen;
      const across = Math.min(alongBrick, brickLen - alongBrick) / Math.sqrt(1 + slant * slant);
      const e = Math.min(across, rowY, rowHigh - rowY);
      if (e < gap * 0.5) {
        surf.mat[i] = opts.mortar ?? opts.mat;
        surf.tone[i] = (opts.mortarTone ?? 0.3) + speckle(seed, x, y) * 0.05;
        surf.height[i] = -0.4;
        return;
      }
      const id = k * 97 + j;
      surf.mat[i] = opts.mat;
      surf.tone[i] = stoneFace(surf, { toneVar: 0.12, amp: 0.2, patch: 4, ...opts }, seed, id, x, y) + edgeLight(rowY - gap * 0.5, rowHigh - rowY - gap * 0.5, alongBrick - gap * 0.5, brickLen - alongBrick - gap * 0.5, opts.edge ?? 0.8);
      surf.height[i] = smooth(gap * 0.5, gap * 0.5 + 1.2, e) * (opts.relief ?? 1);
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Boards: `count` boards over the box, laid `dir` 'h' (rows) or 'v' (columns), butt joints every `run` texels or so. */
export function planks(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 31;
  const vertical = opts.dir === 'v';
  const span = vertical ? x1 - x0 : y1 - y0;
  const run = vertical ? y1 - y0 : x1 - x0;
  const count = opts.count ?? 4;
  const boardW = span / count;
  const gap = opts.gap ?? 1;
  const knots = [];
  const rng = stream(seed + 99);
  const nKnots = opts.knots ?? 2;
  for (let k = 0; k < nKnots; k++) knots.push([x0 + rng.next() * (x1 - x0), y0 + rng.next() * (y1 - y0), 1.2 + rng.next() * 1.8]);
  surf.each(
    (x, y, i) => {
      const a = vertical ? x - x0 + 0.5 : y - y0 + 0.5; // across the boards
      const along = vertical ? y - y0 + 0.5 : x - x0 + 0.5; // along a board
      const k = Math.min(count - 1, Math.floor(a / boardW));
      const inA = a - k * boardW;
      const rad = stream(seed + k * 31);
      const jointAt = opts.joints === false ? -1 : wrap(rad.next() * run + (k % 2) * run * 0.5, run);
      // `joints: 'few'` puts a butt joint in only every third board
      const few = opts.joints === 'few' && k % 3 !== 1;
      const toJoint = jointAt < 0 || few ? Infinity : Math.min(Math.abs(along - jointAt), run - Math.abs(along - jointAt));
      const seg = jointAt >= 0 && wrap(along - jointAt, run) < run / 2 ? 1 : 0;
      const id = k * 2 + seg;
      if (inA < gap || toJoint < 0.6) {
        surf.mat[i] = opts.gapMat ?? opts.mat;
        surf.tone[i] = opts.gapTone ?? 0.08;
        surf.height[i] = -0.4;
        return;
      }
      const across = (inA - gap) / (boardW - gap);
      // grain: streaks along the board, warped by a slow wave and bent around the knots
      let grainAt = vertical ? x : y;
      for (const [colK, rowK, knotR] of knots) {
        const dist = Math.hypot(x - colK, (y - rowK) * (vertical ? 0.35 : 1) * (vertical ? 1 : 2.8));
        if (dist < knotR * 4) grainAt += (knotR * 4 - dist) * 0.35 * Math.sign((vertical ? x - colK : y - rowK) || 1);
      }
      const warp = fbm(seed + 3, x, y, surf.w, surf.h, { cells: 2, octaves: 2 }) * 5;
      const lines = Math.abs(Math.sin((grainAt + warp + id * 1.7) * (opts.grainFreq ?? 1.9)));
      const streak = vertical
        ? fbm(seed + id, x, y * 0.2, surf.w, surf.h, { cells: 8, octaves: 3, aspect: 1 })
        : fbm(seed + id, x * 0.2, y, surf.w, surf.h, { cells: 1, octaves: 3, aspect: 8 });
      let tone =
        (opts.base ?? 0.5) +
        (hash01(seed, id, 4) - 0.5) * 2 * (opts.toneVar ?? 0.1) +
        (streak - 0.5) * (opts.amp ?? 0.35) -
        (lines > 0.93 ? (opts.grain ?? 0.16) : 0) +
        speckle(seed, x, y) * 0.03;
      for (const [colK, rowK, knotR] of knots) {
        const dist = Math.hypot(x - colK, (y - rowK) * (vertical ? 0.6 : 1.6));
        if (dist < knotR) tone -= 0.22 * (1 - dist / knotR);
        else if (dist < knotR + 1.2) tone -= 0.08;
      }
      surf.mat[i] = opts.mat;
      const toLeft = jointAt < 0 || few ? Infinity : wrap(along - jointAt, run),
        toRight = jointAt < 0 || few ? Infinity : wrap(jointAt - along, run);
      tone += vertical
        ? edgeLight(Infinity, Infinity, inA - gap, boardW - inA, opts.edge ?? 1) + edgeLight(toLeft - 0.6, toRight - 0.6, Infinity, Infinity, (opts.edge ?? 1) * 0.6)
        : edgeLight(inA - gap, boardW - inA, toLeft - 0.6, toRight - 0.6, opts.edge ?? 1);
      surf.tone[i] = tone;
      surf.height[i] = Math.sin(across * Math.PI) * (opts.crown ?? 0.7) + smooth(0, 1.2, Math.min(inA - gap, toJoint)) * 0.4;
      if (opts.nails && toJoint > 0.6 && (Math.abs(toJoint - 2.5) < 0.6 || (opts.nails === 'all' && Math.abs(along - run / 2) < 0.6))) {
        if (Math.abs(inA - boardW / 2) < 0.7) {
          surf.mat[i] = opts.nailMat ?? opts.mat;
          surf.tone[i] = 0.15;
          surf.height[i] += 0.8;
        }
      }
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/**
 * Plaster or render: mottled tone and soft lumps (`rough` makes a pebbly stucco), bright trowel smears where a
 * stretched ridge runs high (`streaks`), and hairline cracks (`cracks`, the share of the wall they may cross).
 */
export function plaster(surf, opts, b) {
  const seed = opts.seed ?? 41;
  mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.6, amp: opts.amp ?? 0.16, bump: opts.bump ?? 0.8, cells: 3, octaves: 6, fine: opts.fine ?? 0.06, mask: opts.mask }, b);
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  surf.each(
    (x, y, i) => {
      if (opts.mask && !opts.mask(x, y)) return;
      if (opts.rough) {
        const cell = worley(seed + 11, x, y, surf.w, surf.h, Math.round(surf.w / 5), Math.round(surf.h / 5), 1);
        surf.height[i] += (1 - clamp01(cell.d1 / 3.2)) * opts.rough;
        surf.tone[i] += (hash01(seed, cell.id) - 0.5) * 0.1;
      }
      if (opts.streaks) {
        // trowel smears: a ridge through warped space, only where a slow patch lets it show
        const warpX = wrap(x + (fbm(seed + 14, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * 30, surf.w);
        const warpY = wrap(y + (fbm(seed + 15, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * 30, surf.h);
        const relV = Math.pow(ridged(seed + 13, warpX, warpY, surf.w, surf.h, { cells: 3, octaves: 3 }), 8);
        const patch = smooth(0.45, 0.7, fbm(seed + 16, x, y, surf.w, surf.h, { cells: 2, octaves: 2 }));
        surf.tone[i] += relV * patch * opts.streaks;
        surf.height[i] += relV * patch * 0.8;
      }
      if (opts.cracks) {
        const area = fbm(seed + 9, x, y, surf.w, surf.h, { cells: 2, octaves: 2 });
        if (area < 1 - opts.cracks) return;
        const cell = ridged(seed + 7, x, y, surf.w, surf.h, { cells: 3, octaves: 4 });
        if (cell > 0.95) {
          surf.tone[i] -= 0.22;
          surf.height[i] -= 0.6;
        }
      }
    },
    x0,
    y0,
    x1,
    y1,
  );
  // trowel strokes: short smears, mostly lighter, a few darker, each at its own slant
  if (opts.strokes) {
    const rng = stream(seed + 21);
    const n = Math.round(((x1 - x0) * (y1 - y0) * opts.strokes) / 40);
    for (let k = 0; k < n; k++) {
      const midX = x0 + rng.next() * (x1 - x0),
        midY = y0 + rng.next() * (y1 - y0);
      const a = rng.range(-0.9, 0.9) + (rng.next() < 0.5 ? 0.6 : -0.6),
        len = rng.range(4, 12) * (opts.strokeSize ?? 1),
        w = rng.range(1.6, 3.6) * (opts.strokeSize ?? 1);
      const dist = rng.next() < 0.78 ? rng.range(0.12, 0.3) : -rng.range(0.08, 0.18);
      stroke(midX, midY, midX + Math.cos(a) * len, midY + Math.sin(a) * len, w, w * 0.4, (px, py, relU, relV) => {
        const i = surf.idx(px, py);
        if (i < 0 || surf.mat[i] !== opts.mat) return;
        surf.tone[i] += dist * (1 - Math.abs(relV)) * (1 - relU * 0.5);
        surf.height[i] += dist * 1.5 * (1 - Math.abs(relV));
      });
    }
  }
}

/** Marble: a cloudy ground, veins along a warped ridge (`veins` their strength, `dark` dark veins or pale). */
export function marble(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 51;
  surf.each(
    (x, y, i) => {
      const cloud = fbm(seed, x, y, surf.w, surf.h, { cells: 2, octaves: 5 });
      const warpX = x + (fbm(seed + 1, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * 18;
      const warpY = y + (fbm(seed + 2, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * 18;
      const relV = ridged(seed + 3, wrap(warpX, surf.w), wrap(warpY, surf.h), surf.w, surf.h, { cells: opts.cells ?? 2, octaves: 4 });
      const vein = Math.pow(relV, opts.sharp ?? 10);
      surf.mat[i] = opts.mat;
      surf.tone[i] =
        (opts.base ?? 0.55) + (cloud - 0.5) * (opts.amp ?? 0.4) + vein * (opts.veins ?? 0.35) * (opts.dark ? -1 : 1) + speckle(seed, x, y) * 0.025;
      surf.height[i] = (cloud - 0.5) * 0.25;
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Square tiles or slabs: `nx` by `ny` over the box with `gap` joints, each bevelled; `fill(s, x, y, i, k)` paints a tile's face. */
export function tiles(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const tileW = (x1 - x0) / (opts.nx ?? 2),
    tileH = (y1 - y0) / (opts.ny ?? 2);
  const gap = opts.gap ?? 1;
  surf.each(
    (x, y, i) => {
      const lightX = x - x0 + 0.5,
        lightY = y - y0 + 0.5;
      const colK = Math.floor(lightX / tileW),
        rowK = Math.floor(lightY / tileH);
      const inX = lightX - colK * tileW,
        inY = lightY - rowK * tileH;
      const e = Math.min(inX, tileW - inX, inY, tileH - inY);
      if (e < gap * 0.5 + 0.2) {
        surf.mat[i] = opts.groutMat ?? surf.mat[i];
        surf.tone[i] = opts.groutTone ?? 0.15;
        surf.height[i] = -0.4;
        return;
      }
      const k = rowK * 64 + colK;
      surf.height[i] += smooth(gap * 0.5, gap * 0.5 + (opts.bevel ?? 1.5), e) * (opts.relief ?? 1);
      if (opts.toneVar) surf.tone[i] += (hash01(opts.seed ?? 3, k) - 0.5) * 2 * opts.toneVar;
      if (opts.fill) opts.fill(x, y, i, k, inX / tileW, inY / tileH);
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Natural rock: a warped, ridged height lit hard, its tone following the height. */
export function rock(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 61;
  surf.each(
    (x, y, i) => {
      const warpX = wrap(x + (fbm(seed + 1, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * 14, surf.w);
      const warpY = wrap(y + (fbm(seed + 2, x, y, surf.w, surf.h, { cells: 2, octaves: 3 }) - 0.5) * 14, surf.h);
      const n = fbm(seed, warpX, warpY, surf.w, surf.h, { cells: opts.cells ?? 3, octaves: 5 });
      const rad = ridged(seed + 4, warpX, warpY, surf.w, surf.h, { cells: (opts.cells ?? 3) + 1, octaves: 4 });
      let hgt = n * 2.2 + Math.pow(rad, 3) * (opts.ridge ?? 1.2);
      surf.tone[i] = (opts.base ?? 0.45) + (n - 0.5) * (opts.amp ?? 0.45) + speckle(seed, x, y) * 0.06;
      if (opts.strata) {
        // layered rock: thin bright ledges along the bedding, each with a dark undercut below
        const strata = ridged(seed + 6, warpX, warpY, surf.w, surf.h, { cells: 2, octaves: 4, aspect: opts.strata });
        const ledge = Math.pow(strata, 10);
        hgt += Math.pow(strata, 4) * 2.4;
        surf.tone[i] += ledge * (opts.ledge ?? 0.5);
      }
      surf.mat[i] = opts.mat;
      surf.height[i] = hgt * (opts.relief ?? 1.6);
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/**
 * Overlapping shingles or slates: `rows` rows of `perRow` tiles, every other row offset half a tile. A tile's foot is
 * rounded by `round` (0 square, 1 a half circle); below that curve the next row's head shows, shadowed.
 */
export function shingles(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 71;
  const rows = opts.rows ?? 6,
    per = opts.perRow ?? 4;
  const rowHigh = (y1 - y0) / rows,
    tileW = (x1 - x0) / per;
  const round = opts.round === true ? 0.45 : (opts.round ?? 0);
  surf.each(
    (x, y, i) => {
      const lightX = x - x0 + 0.5,
        lightY = y - y0 + 0.5;
      const k = Math.floor(lightY / rowHigh);
      const wrapPX = wrap(lightX + (k % 2) * tileW * 0.5, x1 - x0);
      const colK = Math.floor(wrapPX / tileW);
      const relU = (wrapPX - colK * tileW) / tileW,
        relV = (lightY - k * rowHigh) / rowHigh;
      const foot = 1 - round * (1 - Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2)));
      const edge = Math.min(relU, 1 - relU) * tileW;
      surf.mat[i] = opts.mat;
      if (relV > foot || edge < (opts.gap ?? 0.5)) {
        // the head of the tile below, in this tile's shadow
        surf.tone[i] = 0.12 + speckle(seed, x, y) * 0.04;
        surf.height[i] = -0.5;
        return;
      }
      const id = k * 64 + colK;
      const n = fbm(seed + id, x, y, surf.w, surf.h, { cells: 6, octaves: 3 });
      surf.tone[i] =
        (opts.base ?? 0.5) +
        (hash01(seed, id) - 0.5) * 2 * (opts.toneVar ?? 0.1) +
        (n - 0.5) * (opts.amp ?? 0.25) -
        (1 - relV) * (opts.shadow ?? 0.28) +
        speckle(seed, x, y) * 0.05;
      surf.height[i] = relV * (opts.relief ?? 1.5) + Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2)) * (opts.curve ?? 0.8) + (n - 0.5) * 0.4;
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Clay barrel tiles: columns of half-round tiles, overlapping in rows. */
export function barrelTiles(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 73;
  const cols = opts.cols ?? 5,
    rows = opts.rows ?? 4;
  const cellW = (x1 - x0) / cols,
    rowHigh = (y1 - y0) / rows;
  surf.each(
    (x, y, i) => {
      const lightX = x - x0 + 0.5,
        lightY = y - y0 + 0.5;
      const colK = Math.floor(lightX / cellW),
        relU = (lightX - colK * cellW) / cellW;
      const k = Math.floor(lightY / rowHigh),
        relV = (lightY - k * rowHigh) / rowHigh;
      const id = k * 64 + colK;
      const roll = Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2));
      const n = fbm(seed + id, x, y, surf.w, surf.h, { cells: 6, octaves: 3 });
      surf.mat[i] = opts.mat;
      surf.tone[i] = (opts.base ?? 0.5) + (hash01(seed, id) - 0.5) * 0.2 + (n - 0.5) * 0.2 - (relV < 0.12 ? 0.25 : 0) + speckle(seed, x, y) * 0.04;
      surf.height[i] = roll * 2.2 + relV * 0.8 + (n - 0.5) * 0.4;
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Thatch: straw laid in long strands, streaked along `dir` ('h' across the roof, 'v' down it), in layered courses. */
export function thatch(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 81;
  const rows = opts.rows ?? 4;
  const rowHigh = (y1 - y0) / rows;
  const across = opts.dir !== 'v';
  surf.each(
    (x, y, i) => {
      const lightY = y - y0 + 0.5;
      const relV = (lightY % rowHigh) / rowHigh;
      const a = across ? y + Math.floor(lightY / rowHigh) * 3 : x + Math.floor(lightY / rowHigh) * 3;
      const strand = across
        ? fbm(seed, x, a, surf.w, surf.h, { cells: 1, octaves: 3, aspect: 32 }) * 0.6 + hash01(seed, wrap(a, surf.h)) * 0.4
        : fbm(seed, a, y, surf.w, surf.h, { cells: 32, octaves: 3, aspect: 1 }) * 0.6 + hash01(seed, wrap(a, surf.w)) * 0.4;
      surf.mat[i] = opts.mat;
      surf.tone[i] = (opts.base ?? 0.5) + (strand - 0.5) * 0.7 - (rows > 1 ? (1 - relV) * 0.12 : 0) + speckle(seed, x, y) * 0.05;
      surf.height[i] = (rows > 1 ? relV * 1.2 : 0) + strand * 1.2;
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Metal plates with rivets: an `nx` by `ny` grid of plates, each slightly raised, rivets along its edges. */
export function plates(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 91;
  const normX = opts.nx ?? 2,
    normY = opts.ny ?? 3;
  const plateW = (x1 - x0) / normX,
    plateH = (y1 - y0) / normY;
  surf.each(
    (x, y, i) => {
      const lightX = x - x0 + 0.5,
        lightY = y - y0 + 0.5;
      const colK = Math.floor(lightX / plateW),
        rowK = Math.floor(lightY / plateH);
      const inX = lightX - colK * plateW,
        inY = lightY - rowK * plateH;
      const e = Math.min(inX, plateW - inX, inY, plateH - inY);
      const id = rowK * 16 + colK;
      const n = fbm(seed + id, x, y, surf.w, surf.h, { cells: 5, octaves: 4 });
      surf.mat[i] = opts.mat;
      if (e < 0.9) {
        surf.tone[i] = 0.12;
        surf.height[i] = -0.3;
        return;
      }
      surf.tone[i] = (opts.base ?? 0.45) + (hash01(seed, id) - 0.5) * 0.16 + (n - 0.5) * 0.3 + speckle(seed, x, y) * 0.04;
      surf.height[i] = smooth(0.9, 2.5, e) * 1.2 + (n - 0.5) * 0.3;
      const rivetGap = opts.rivet ?? 5;
      const onEdge = Math.abs(e - 2.6) < 0.8;
      if (onEdge && (Math.abs(((inX + inY) % rivetGap) - rivetGap / 2) < 0.8 || (inX < 4 && inY < 4) || (plateW - inX < 4 && inY < 4))) {
        surf.tone[i] = 0.7;
        surf.height[i] += 1;
      }
    },
    x0,
    y0,
    x1,
    y1,
  );
}

// ---- the ground -----------------------------------------------------------------------------------------------------

/** Grass: a mottled sward with blades - short dark and light strokes - all over it. */
export function grass(surf, opts, b) {
  const seed = opts.seed ?? 101;
  mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.45, amp: 0.2, bump: 0.6, cells: 3, fine: 0.06, mask: opts.mask }, b);
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const rng = stream(seed + 5);
  const n = Math.round(((x1 - x0) * (y1 - y0) * (opts.density ?? 0.5)) / 4);
  for (let k = 0; k < n; k++) {
    const x = x0 + rng.next() * (x1 - x0),
      y = y0 + rng.next() * (y1 - y0);
    if (opts.mask && !opts.mask(x, y)) continue;
    const len = 1 + rng.next() * 2.5,
      lean = rng.range(-0.6, 0.6),
      dist = rng.next() < 0.5 ? -0.16 : 0.14;
    stroke(x, y, x + lean * len, y - len, 1, 0.8, (px, py, relU) => {
      const i = surf.idx(px, py);
      if (i < 0 || surf.mat[i] !== opts.mat) return;
      surf.tone[i] += dist * (1 - relU * 0.6);
      surf.height[i] += 0.3;
    });
  }
}

/** Dirt: a mottled earth with pebbles (`pebbles` a share of the texels) lit as little domes. */
export function dirt(surf, opts, b) {
  const seed = opts.seed ?? 111;
  mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.5, amp: 0.22, bump: 1, cells: 4, fine: 0.07, mask: opts.mask }, b);
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const rng = stream(seed + 7);
  const n = Math.round(((x1 - x0) * (y1 - y0) * (opts.pebbles ?? 0.02)) / 3);
  for (let k = 0; k < n; k++) {
    const midX = x0 + rng.next() * (x1 - x0),
      midY = y0 + rng.next() * (y1 - y0),
      rad = 0.8 + rng.next() * 1.4;
    const frac = rng.range(-0.1, 0.15);
    ellipse(midX, midY, rad * 1.2, rad, (x, y, relU, relV) => {
      const i = surf.idx(x, y);
      if (i < 0 || surf.mat[i] !== opts.mat || (opts.mask && !opts.mask(x, y))) return;
      surf.height[i] += (1 - relU * relU - relV * relV) * 1.8;
      surf.tone[i] += frac;
    });
  }
  if (opts.cracked) {
    surf.each(
      (x, y, i) => {
        if (surf.mat[i] !== opts.mat || (opts.mask && !opts.mask(x, y))) return;
        const cell = worley(seed + 3, x, y, surf.w, surf.h, opts.cracked, opts.cracked);
        if (cell.d2 - cell.d1 < 1.1) {
          surf.tone[i] -= 0.2;
          surf.height[i] -= 0.8;
        }
      },
      x0,
      y0,
      x1,
      y1,
    );
  }
}

/** Sand: fine grain and soft ripples running across. */
export function sand(surf, opts, b) {
  const seed = opts.seed ?? 121;
  mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.55, amp: 0.12, bump: 0.4, cells: 2, fine: 0.06, mask: opts.mask }, b);
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  surf.each(
    (x, y, i) => {
      if (surf.mat[i] !== opts.mat || (opts.mask && !opts.mask(x, y))) return;
      const warp = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 2, octaves: 2 }) * 10;
      const rip = Math.sin(((y + warp) / surf.h) * Math.PI * 2 * (opts.ripples ?? 6));
      surf.height[i] += rip * 0.5;
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Water: a deep mottle with bright crests where a stretched wave field runs high. */
export function water(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 131;
  surf.each(
    (x, y, i) => {
      if (opts.mask && !opts.mask(x, y)) return;
      const n = fbm(seed, x, y, surf.w, surf.h, { cells: 3, octaves: 5 });
      const wave = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 3, octaves: 4, aspect: 5 });
      surf.mat[i] = opts.mat;
      surf.tone[i] =
        (opts.base ?? 0.45) + (n - 0.5) * (opts.amp ?? 0.55) + (wave > 0.62 ? (wave - 0.62) * 1.2 : 0) - (wave < 0.32 ? 0.1 : 0) + speckle(seed, x, y) * (opts.fine ?? 0.08);
      surf.height[i] = 0;
      surf.flat[i] = 1;
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/** Snow: soft drifts, bluish in their hollows. */
export function snow(surf, opts, b) {
  const seed = opts.seed ?? 141;
  mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.72, amp: 0.1, bump: 1.4, cells: 2, fine: 0.035, mask: opts.mask }, b);
}

// ---- overlays -------------------------------------------------------------------------------------------------------

/** Moss in the hollows: a texel lower than `below` (a joint, a crevice) or under a patch of noise turns mossy. */
export function moss(surf, opts) {
  const seed = opts.seed ?? 151;
  surf.each((x, y, i) => {
    if (!surf.alpha[i]) return;
    const patch = fbm(seed, x, y, surf.w, surf.h, { cells: 3, octaves: 4 });
    const low = surf.height[i] < (opts.below ?? 0);
    const grow = (low && patch > 1 - (opts.joints ?? 0.6)) || patch > 1 - (opts.amount ?? 0.15) + (opts.bias ? (y / surf.h - 0.5) * -opts.bias : 0);
    if (!grow) return;
    surf.mat[i] = opts.mat;
    surf.tone[i] = 0.35 + (patch - 0.5) * 0.5 + speckle(seed, x, y) * 0.12;
    surf.height[i] += 0.3;
  });
}

/** Ivy climbing from (x, bottom): stems that wander up and leaf clusters along them. */
export function ivy(surf, opts) {
  const rng = stream(opts.seed ?? 161);
  const stems = opts.stems ?? 3;
  for (let k = 0; k < stems; k++) {
    let x = (opts.x ?? surf.w / 2) + rng.range(-(opts.spread ?? 6), opts.spread ?? 6),
      y = opts.y ?? surf.h - 1;
    const top = Math.max(opts.top ?? 0, surf.h - (opts.reach ?? surf.h * 0.6) * rng.range(0.65, 1));
    while (y > top) {
      const normX = x + rng.range(-1.2, 1.2),
        normY = y - rng.range(1, 2.5);
      stroke(x, y, normX, normY, 1, 1, (px, py) => surf.put(px, py, { mat: opts.stemMat ?? opts.mat, tone: 0.18, bump: 0.4, alpha: 255 }));
      const fan = opts.fan ?? 3;
      if (rng.next() < (opts.leaves ?? 0.7)) leaf(surf, normX + rng.range(-fan, fan), normY + rng.range(-2, 2), rng.range(1.4, 2.6) * (opts.leafSize ?? 1), opts.mat, rng);
      x = normX;
      y = normY;
    }
  }
}

/** One leaf, a little lit dome. */
export function leaf(surf, midX, midY, rad, mat, rng) {
  const frac = rng.range(0.38, 0.58);
  const a = rng.range(-Math.PI, Math.PI) * 0.45 + (rng.next() < 0.5 ? 0 : Math.PI);
  const cosA = Math.cos(a),
    sinA = Math.sin(a);
  const len = rad * 1.5,
    wid = rad * 0.95;
  ellipse(midX, midY, len, len, (x, y) => {
    const dx = x + 0.5 - midX,
      dy = y + 0.5 - midY;
    // u runs stalk (-1) to tip (+1), v across; the blade is widest a third of the way and comes to a point
    const relU = (dx * cosA + dy * sinA) / len,
      relV = (-dx * sinA + dy * cosA) / wid;
    const half = Math.pow(Math.max(0, 1 - relU * relU), 0.7) * (1 - Math.max(0, relU) * 0.35);
    if (Math.abs(relV) > half || relU < -0.95) return;
    const side = relV * Math.sign(sinA || 1);
    const vein = Math.abs(relV) < 0.1 * half + 0.06 ? -0.12 : 0;
    surf.put(x, y, { mat, tone: frac + (side < 0 ? 0.12 : -0.1) + vein - (Math.abs(relV) / (half || 1)) * 0.08, height: (1 - Math.abs(relV)) * 2 + 2, alpha: 255 });
  });
}

/** Snow lying on every ledge (a texel whose upper neighbour is a joint or open), `depth` texels deep, and on the top. */
export function snowLedges(surf, opts) {
  const seed = opts.seed ?? 171;
  const depth = opts.depth ?? 2;
  const sub = surf.ss;
  const lay = [];
  for (let gridY = 0; gridY < surf.gh; gridY++)
    for (let gridX = 0; gridX < surf.gw; gridX++) {
      const i = gridY * surf.gw + gridX;
      if (!surf.alpha[i] || surf.height[i] < 0) continue;
      const above = surf.grid(gridX, gridY - 1);
      const open = gridY === 0 ? opts.top !== false && !surf.tile : above < 0 || !surf.alpha[above] || surf.height[above] < -0.05;
      if (!open) continue;
      const x = (gridX + 0.5) / sub - 0.5,
        y = (gridY + 0.5) / sub - 0.5;
      const dist = (depth + Math.round(fbm(seed, x, y, surf.w, surf.h, { cells: 6, octaves: 2 }) * (opts.vary ?? 2))) * sub;
      for (let k = 0; k < dist; k++) lay.push(gridX, gridY + k, k / dist);
    }
  for (let k = 0; k < lay.length; k += 3) {
    const i = surf.grid(lay[k], lay[k + 1]);
    if (i < 0) continue;
    surf.mat[i] = opts.mat;
    surf.tone[i] = 0.75 - lay[k + 2] * 0.25 + speckle(seed, lay[k] / sub, lay[k + 1] / sub) * 0.04;
    surf.height[i] += 0.6;
  }
}

/** Icicles hanging from the row at `y` (or from every ledge with `ledges`), `count` of them up to `len` texels long. */
export function icicles(surf, opts) {
  const rng = stream(opts.seed ?? 181);
  const rows = opts.rows ?? [opts.y ?? 0];
  for (const radY of rows) {
    const n = opts.count ?? Math.round(surf.w / 6);
    for (let k = 0; k < n; k++) {
      const x = rng.next() * surf.w,
        len = 2 + rng.next() * (opts.len ?? 10),
        w = 1 + rng.next() * 1.6;
      stroke(x, radY, x + rng.range(-0.5, 0.5), radY + len, w * 2, 0.6, (px, py, relU, relV) =>
        surf.put(px, py, { mat: opts.mat, tone: 0.8 - Math.abs(relV) * 0.25 - relU * 0.15, bump: (1 - Math.abs(relV)) * 1.2, alpha: 255 }),
      );
    }
  }
}

/** Drips running down from the joints: slime or water streaks (`mat`), about `count` of them. */
export function drips(surf, opts) {
  const rng = stream(opts.seed ?? 191);
  const n = opts.count ?? 6;
  for (let k = 0; k < n; k++) {
    const x = Math.floor(rng.next() * surf.w);
    let y = Math.floor(rng.next() * surf.h);
    for (let frac = 0; frac < 30 && surf.heightAt(x, y) > -0.1; frac++) y++;
    const len = 2 + rng.int(opts.len ?? 6),
      w = rng.range(1.2, 2.2) * (opts.size ?? 1);
    const tone = rng.range(0.45, 0.65);
    ellipse(x + 0.5, y + 0.5, w * 1.2, w * 0.8, (px, py) => surf.put(px, py, { mat: opts.mat, tone, bump: 0.8 }));
    stroke(x + 0.5, y + 0.5, x + 0.5 + rng.range(-0.4, 0.4), y + 1 + len, w, w * 0.6, (px, py, relU) => surf.put(px, py, { mat: opts.mat, tone: tone - relU * 0.1, bump: 0.6 }));
    if (rng.next() < 0.5) ellipse(x + 0.5, y + len + 1.5, w * 0.7, w * 0.8, (px, py) => surf.put(px, py, { mat: opts.mat, tone: tone + 0.05, bump: 0.8 }));
  }
}

/** Grime: tone pulled down toward the bottom (`k` at the foot) and in blotches. */
export function grime(surf, opts = {}) {
  const seed = opts.seed ?? 201;
  surf.each((x, y, i) => {
    const blot = fbm(seed, x, y, surf.w, surf.h, { cells: 3, octaves: 4 });
    surf.tone[i] -= Math.pow(y / surf.h, 2) * (opts.k ?? 0.12) + Math.max(0, blot - 0.6) * (opts.blot ?? 0.4);
  });
}

/** Cracks: `count` wandering dark lines, each `len` steps. */
export function cracks(surf, opts = {}) {
  const rng = stream(opts.seed ?? 211);
  for (let k = 0; k < (opts.count ?? 2); k++) {
    let x = rng.next() * surf.w,
      y = rng.next() * surf.h,
      a = rng.next() * Math.PI * 2;
    for (let frac = 0; frac < (opts.len ?? 18); frac++) {
      const normX = x + Math.cos(a),
        normY = y + Math.sin(a);
      stroke(x, y, normX, normY, 0.9, 0.9, (px, py) => {
        const i = surf.idx(px, py);
        if (i >= 0 && surf.alpha[i]) {
          surf.tone[i] -= 0.22;
          surf.height[i] -= 0.7;
        }
      });
      a += rng.range(-0.7, 0.7);
      x = normX;
      y = normY;
    }
  }
}

/** A seed for a picture part: the recipe's seed and the part's name. */
export const partSeed = (seed, name) => seedOf(name, seed);
