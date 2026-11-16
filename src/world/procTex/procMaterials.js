// @ts-check
// The tiling materials: stone courses, rubble, brick, plaster, boards, marble, tiles, rock, roofing and the ground.
// Each paints a box of a Surface (all of it by default) with its material, tone and height, from periodic noise over
// the whole surface, so a wall or a floor tiles with no seam. Overlays at the end weather what is painted: moss, ivy,
// snow and icicles, slime, grime and cracks. Light is laid later (procSurface.js light).
import { fbm, ridged, worley, speckle, stream, hash01, smooth, clamp01, wrap, seedOf } from './procNoise.js';
import { box, ellipse, stroke } from './procSurface.js';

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
      surf.tone[i] =
        (opts.base ?? 0.5) +
        (n - 0.5) * 2 * (opts.amp ?? 0.18) +
        speckle(seed, x, y) * (opts.fine ?? 0.04) +
        (hash01(seed + 9, x, y) - 0.5) * 2 * (opts.texel ?? 0);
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
 * Plaster or render: mottled tone and soft lumps (`rough` makes a pebbly stucco), soft lighter `patches`, small
 * slanted `pits` of a rough cast, bright trowel smears (`streaks`, `strokes`), and hairline cracks (`cracks`, the
 * share of the wall they may cross).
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
      if (opts.patches) {
        // soft lighter patches a few texels across, faintly raised, as a lime render dries unevenly
        const lift = smooth(0.54, 0.66, fbm(seed + 17, x, y, surf.w, surf.h, { cells: opts.patchCells ?? 5, octaves: 3 }));
        surf.tone[i] += lift * opts.patches;
        surf.height[i] += lift * 0.7;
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
  // pits: small slanted hollows of a rough cast, each dark on its upper side and lit on its lower, as the light
  // falls into it from the top left
  if (opts.pits) {
    const rng = stream(seed + 23);
    const n = Math.round(((x1 - x0) * (y1 - y0) * opts.pits) / 12);
    for (let k = 0; k < n; k++) {
      const midX = x0 + rng.next() * (x1 - x0),
        midY = y0 + rng.next() * (y1 - y0);
      const len = rng.range(1.4, 3) * (opts.pitSize ?? 1),
        wid = rng.range(0.7, 1.3) * (opts.pitSize ?? 1);
      const a = rng.range(0.5, 1.2) * (rng.next() < 0.7 ? 1 : -1);
      const cosA = Math.cos(a),
        sinA = Math.sin(a);
      ellipse(midX, midY, len + 1, len + 1, (px, py) => {
        const i = surf.idx(px, py);
        if (i < 0 || surf.mat[i] !== opts.mat) return;
        const offX = px + 0.5 - midX,
          offY = py + 0.5 - midY;
        const along = (offX * cosA + offY * sinA) / len,
          across = (-offX * sinA + offY * cosA) / wid;
        const dist = along * along + across * across;
        if (dist > 1) return;
        surf.height[i] -= (1 - dist) * 1.8;
        surf.tone[i] -= (1 - dist) * 0.1;
      });
    }
  }
  // trowel strokes: short smears, mostly lighter, a few darker, each at its own slant
  if (opts.strokes) {
    const rng = stream(seed + 21);
    const n = Math.round(((x1 - x0) * (y1 - y0) * opts.strokes) / 40);
    for (let k = 0; k < n; k++) {
      const midX = x0 + rng.next() * (x1 - x0),
        midY = y0 + rng.next() * (y1 - y0);
      const a = rng.range(-0.9, 0.9) + (rng.next() < 0.5 ? 0.6 : -0.6),
        len = rng.range(4, 9) * (opts.strokeSize ?? 1),
        w = rng.range(2, 3.4) * (opts.strokeSize ?? 1);
      const dist = rng.next() < 0.8 ? rng.range(0.14, 0.26) : -rng.range(0.08, 0.16);
      // a smear is flat across with a crisp rim, a little fuller at its start
      stroke(midX, midY, midX + Math.cos(a) * len, midY + Math.sin(a) * len, w, w * 0.7, (px, py, relU, relV) => {
        const i = surf.idx(px, py);
        if (i < 0 || surf.mat[i] !== opts.mat) return;
        const body = Math.abs(relV) < 0.8 ? 1 : 0.5;
        surf.tone[i] += dist * body * (1 - relU * 0.3);
        surf.height[i] += dist * 1.2 * body;
      });
    }
  }
}

/**
 * Trowelled plaster: a cloudy ground (`cloud` its swing, about `cells` patches across, `texel` its grain) under a
 * trowel's light smears - `count` per 1,000 texels, `len` and `wid` texels, most slanting one way or the other -
 * each a tapered stroke that stands a little proud (`ridge`), so the light leaves a shadow under it.
 */
export function trowel(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 191;
  const own = (x, y, i) => i >= 0 && (!opts.mask || opts.mask(x, y));
  surf.each(
    (x, y, i) => {
      if (!own(x, y, i)) return;
      const cloud = fbm(seed, x, y, surf.w, surf.h, { cells: opts.cells ?? 9, octaves: 4 });
      surf.mat[i] = opts.mat;
      surf.tone[i] = (opts.base ?? 0.5) + (cloud - 0.5) * (opts.cloud ?? 1.05) + (hash01(seed + 1, x, y) - 0.5) * (opts.texel ?? 0.12);
      surf.height[i] = (cloud - 0.5) * (opts.bump ?? 0.5);
    },
    x0,
    y0,
    x1,
    y1,
  );
  const rng = stream(seed + 2);
  const count = Math.round(((x1 - x0) * (y1 - y0) * (opts.count ?? 8)) / 1000);
  for (let k = 0; k < count; k++) {
    const startX = x0 + rng.next() * (x1 - x0),
      startY = y0 + rng.next() * (y1 - y0);
    const angle = (rng.next() < 0.5 ? -0.7 : 0.6) + rng.range(-0.5, 0.5);
    const len = rng.range(4, 12) * (opts.len ?? 1),
      wid = rng.range(1.2, 2.6) * (opts.wid ?? 2.2);
    const bend = rng.range(-0.5, 0.5),
      lift = rng.range(0.25, 0.45) * (opts.amp ?? 1);
    const midX = startX + (Math.cos(angle) * len) / 2,
      midY = startY + (Math.sin(angle) * len) / 2;
    const endX = midX + (Math.cos(angle + bend) * len) / 2,
      endY = midY + (Math.sin(angle + bend) * len) / 2;
    const paint = (px, py, relU, relV) => {
      const i = surf.idx(px, py);
      if (!own(px, py, i) || surf.mat[i] !== opts.mat) return;
      const core = 1 - Math.abs(relV);
      surf.tone[i] = Math.max(surf.tone[i], (opts.base ?? 0.5) + lift * (0.5 + 0.5 * core));
      surf.height[i] += core * (opts.ridge ?? 0.8);
    };
    stroke(startX, startY, midX, midY, wid * 0.4, wid, paint);
    stroke(midX, midY, endX, endY, wid, wid * 0.3, paint);
  }
}

/**
 * Grains of material `to` through material `from` - about `share` of its texels, in clusters about `size` texels
 * across with single grains between: granite's mixed stone, a stone's lichen. Keeps each texel's tone and height.
 */
export function fleck(surf, opts) {
  const seed = opts.seed ?? 201;
  const size = opts.size ?? 1.6;
  const across = Math.max(2, Math.round(surf.w / size)),
    down = Math.max(2, Math.round(surf.h / size));
  surf.each((x, y, i) => {
    if (surf.mat[i] !== opts.from) return;
    const cell = worley(seed, x + 0.5, y + 0.5, surf.w, surf.h, across, down);
    // a sum of two evens is no longer even: square-root its lower half so `share` holds
    const sum = 0.5 * hash01(seed + 1, cell.id) + 0.5 * hash01(seed + 2, x, y);
    const even = sum < 0.5 ? 2 * sum * sum : 1 - 2 * (1 - sum) * (1 - sum);
    if (even < opts.share) surf.mat[i] = opts.to;
  });
}

/**
 * Crag: rock read as a mesh of thin creases - light veins on a dark face (a cave's crumpled rock), or with
 * `crevices` dark cracks in a light one. The creases run about `cells` across and `rows` down, so more rows than
 * cells lays them along the strata; `warp` bends them, `sharp` thins them, `amp` sets their light, `cloud` the
 * face's slow swing.
 */
export function crag(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 211;
  const cells = opts.cells ?? 4,
    rows = opts.rows ?? 16;
  const sign = opts.crevices ? -1 : 1;
  surf.each(
    (x, y, i) => {
      if (opts.mask && !opts.mask(x, y)) return;
      // the creases wander off their rows by `warp` texels, so they break and cross as a rock's do
      const warp = opts.warp ?? 3;
      const warpX = x + (fbm(seed + 11, x, y, surf.w, surf.h, { cells: 6, octaves: 2 }) - 0.5) * 2 * warp;
      const warpY = y + (fbm(seed + 12, x, y, surf.w, surf.h, { cells: 6, octaves: 2 }) - 0.5) * 2 * warp;
      const coarse = ridged(seed, warpX, warpY, surf.w, surf.h, { cells, aspect: rows, octaves: opts.octaves ?? 3, gain: 0.55 });
      const fine = ridged(seed + 5, warpX, warpY, surf.w, surf.h, { cells: cells * 2, aspect: rows, octaves: 2 });
      const line = Math.pow(Math.max(coarse, fine * 0.92), opts.sharp ?? 8);
      const cloud = fbm(seed + 9, x, y, surf.w, surf.h, { cells: opts.cloudCells ?? 3, octaves: 3 });
      surf.mat[i] = opts.mat;
      surf.tone[i] = (opts.base ?? 0.4) + sign * line * (opts.amp ?? 0.5) + (cloud - 0.5) * (opts.cloud ?? 0.3) + (hash01(seed + 3, x, y) - 0.5) * (opts.texel ?? 0.08);
      surf.height[i] = sign * line * (opts.relief ?? 1) + (cloud - 0.5) * (opts.bump ?? 0.6);
    },
    x0,
    y0,
    x1,
    y1,
  );
}

/**
 * Straw: thatch's fine strands running down - about `strands` across and `rows` down, so each is long and thin -
 * laid in courses `course` texels deep, each course's head in the shadow of the one above (`seam`).
 */
export function straw(surf, opts, b) {
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const seed = opts.seed ?? 221;
  const course = opts.course ?? 0;
  surf.each(
    (x, y, i) => {
      if (opts.mask && !opts.mask(x, y)) return;
      const strand = fbm(seed, x, y, surf.w, surf.h, { cells: opts.strands ?? 24, aspect: opts.rows ?? 3, octaves: 3, gain: 0.6 });
      const slow = fbm(seed + 1, x, y, surf.w, surf.h, { cells: 3, octaves: 2 });
      const depth = course ? wrap(y, course) / course : 0.5;
      const seam = course ? Math.pow(1 - depth, 5) * (opts.seam ?? 0.35) : 0;
      surf.mat[i] = opts.mat;
      surf.tone[i] = (opts.base ?? 0.5) + (strand - 0.5) * (opts.amp ?? 0.8) + (slow - 0.5) * (opts.cloud ?? 0.2) - seam + (hash01(seed + 2, x, y) - 0.5) * (opts.texel ?? 0.06);
      surf.height[i] = (strand - 0.5) * (opts.bump ?? 0.8) - seam * 3;
    },
    x0,
    y0,
    x1,
    y1,
  );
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

/** Clay barrel tiles: columns of half-round tiles (`relief` their roundness), overlapping in rows, each tile's
 *  round foot (`lobe`, a share of a row) hanging over the row below, whose shadowed head may take `gapMat`. */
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
      let k = Math.floor(lightY / rowHigh),
        relV = (lightY - k * rowHigh) / rowHigh;
      const roll = Math.sqrt(Math.max(0, 1 - (2 * relU - 1) ** 2));
      // with `lobe`, each tile's round foot hangs over the head of the row below; between the feet, that row's
      // head lies in their shadow
      const foot = (opts.lobe ?? 0) * roll;
      const under = relV < foot;
      if (under) {
        k -= 1;
        relV += 1;
      }
      const id = wrap(k, rows) * 64 + colK;
      const shadow = !under && relV < (opts.lobe ? (opts.lobe ?? 0) + 0.1 : 0.12);
      const n = fbm(seed + id, x, y, surf.w, surf.h, { cells: 6, octaves: 3 });
      surf.mat[i] = shadow && opts.gapMat !== undefined ? opts.gapMat : opts.mat;
      surf.tone[i] = (opts.base ?? 0.5) + (hash01(seed, id) - 0.5) * 0.2 + (n - 0.5) * 0.2 - (shadow ? 0.25 : 0) + speckle(seed, x, y) * 0.04;
      surf.height[i] = roll * (opts.relief ?? 2.2) + relV * 0.8 + (n - 0.5) * 0.4;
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

/** Grass: a mottled sward with blades - short dark and light strokes - all over it (`noBase` lays only the blades). */
export function grass(surf, opts, b) {
  const seed = opts.seed ?? 101;
  if (!opts.noBase) mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.45, amp: 0.2, bump: 0.6, cells: 3, fine: 0.06, mask: opts.mask }, b);
  const { x0, y0, x1, y1 } = boxOf(surf, b);
  const rng = stream(seed + 5);
  const n = Math.round(((x1 - x0) * (y1 - y0) * (opts.density ?? 0.5)) / 4);
  // with `clumps` (per 1,000 texels) the blades stand in tufts about that many places, `spread` texels across
  const tufts = Array.from({ length: Math.round(((x1 - x0) * (y1 - y0) * (opts.clumps ?? 0)) / 1000) }, () => [
    x0 + rng.next() * (x1 - x0),
    y0 + rng.next() * (y1 - y0),
  ]);
  for (let k = 0; k < n; k++) {
    let x = x0 + rng.next() * (x1 - x0),
      y = y0 + rng.next() * (y1 - y0);
    if (tufts.length) {
      const [midX, midY] = tufts[k % tufts.length];
      const angle = rng.next() * Math.PI * 2,
        dist = Math.sqrt(rng.next()) * (opts.spread ?? 2.5);
      x = wrap(midX + Math.cos(angle) * dist, surf.w);
      y = wrap(midY + Math.sin(angle) * dist * 0.7, surf.h);
    }
    if (opts.mask && !opts.mask(x, y)) continue;
    const [leanLo, leanHi] = opts.lean ?? [-0.6, 0.6];
    const len = 1 + rng.next() * (opts.length ?? 2.5),
      lean = rng.range(leanLo, leanHi),
      dist = rng.next() < 0.5 ? -(opts.dark ?? 0.16) : (opts.light ?? 0.14);
    stroke(x, y, x + lean * len, y - len, 1, 0.8, (px, py, relU) => {
      const i = surf.idx(px, py);
      if (i < 0 || surf.mat[i] !== opts.mat) return;
      surf.tone[i] += dist * (1 - relU * 0.6);
      surf.height[i] += 0.3;
    });
  }
}

/** Dirt: a mottled earth with pebbles (`pebbles` a share of the texels) lit as little domes (`noBase`: pebbles only). */
export function dirt(surf, opts, b) {
  const seed = opts.seed ?? 111;
  if (!opts.noBase) mottle(surf, { seed, mat: opts.mat, base: opts.base ?? 0.5, amp: 0.22, bump: 1, cells: 4, fine: 0.07, mask: opts.mask }, b);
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
  // stones: lit pebbles standing proud of the earth, each with a shadow at its foot (`stones` per 1,000 texels)
  const stones = Math.round(((x1 - x0) * (y1 - y0) * (opts.stones ?? 0)) / 1000);
  for (let k = 0; k < stones; k++) {
    const midX = x0 + rng.next() * (x1 - x0),
      midY = y0 + rng.next() * (y1 - y0);
    const radX = 1.2 + rng.next() * 1.3,
      radY = radX * rng.range(0.55, 0.8),
      lift = rng.range(0.16, 0.3);
    ellipse(midX + 0.7, midY + 0.9, radX, radY, (x, y) => {
      const i = surf.idx(x, y);
      if (i < 0 || surf.mat[i] !== opts.mat || (opts.mask && !opts.mask(x, y))) return;
      if (((x - midX) / radX) ** 2 + ((y - midY) / radY) ** 2 > 1) surf.tone[i] -= 0.16;
    });
    ellipse(midX, midY, radX, radY, (x, y, relU, relV) => {
      const i = surf.idx(x, y);
      if (i < 0 || surf.mat[i] !== opts.mat || (opts.mask && !opts.mask(x, y))) return;
      const dome = Math.max(0, 1 - relU * relU - relV * relV);
      surf.height[i] += dome * 2;
      surf.tone[i] += lift * (0.6 + 0.4 * dome) - (relU + relV) * 0.05;
    });
  }
  // specks: single dark stones or holes (`specks` per 1,000 texels)
  const specks = Math.round(((x1 - x0) * (y1 - y0) * (opts.specks ?? 0)) / 1000);
  for (let k = 0; k < specks; k++) {
    const x = x0 + Math.floor(rng.next() * (x1 - x0)),
      y = y0 + Math.floor(rng.next() * (y1 - y0));
    const size = rng.next() < 0.3 ? 2 : 1;
    box(x, y, x + size, y + 1, (px, py) => {
      const i = surf.idx(px, py);
      if (i < 0 || surf.mat[i] !== opts.mat || (opts.mask && !opts.mask(px, py))) return;
      surf.tone[i] -= 0.38;
      surf.height[i] -= 0.4;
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

/** Snow fallen on a wall. On a ledge - where the face steps out going down, a stone's top, a sill - it lies `cap`
 * texels over it and `drift` up into the hollow above, on `share` of the ledges' run; on the top of a `rails` material
 * (a timber frame) it banks `bank` texels up the panel, deepest where `banked(x)` (0..1) says. Icicles (`ice` their
 * material) hang under a foot, `icicles` of them a texel of foot, up to `len` long; a drift `ground` deep lies at the
 * wall's foot; `cover` buries that share of the face but its hollows; `flakes` is the share of texels a flake sticks
 * to. The wall's top is a ledge; `step` is the rise a ledge makes. A low picture takes less of it all.
 */
export function snowfall(surf, opts) {
  const seed = opts.seed ?? 221;
  const sub = surf.ss,
    gridW = surf.gw,
    gridH = surf.gh;
  const step = opts.step ?? 0.8;
  const was = Float32Array.from(surf.height);
  const matWas = Uint8Array.from(surf.mat);
  const at = (gridX, gridY) => {
    const i = surf.grid(gridX, gridY);
    return i < 0 ? -Infinity : was[i];
  };
  // each snowed place's depth in its heap, 0 at the heap's crown and 1 at its foot; -1 bare; icicles apart
  const lay = new Float32Array(gridW * gridH).fill(-1);
  const ice = new Uint8Array(gridW * gridH);
  const mark = (gridX, gridY, depth) => {
    const i = surf.grid(gridX, gridY);
    if (i >= 0 && (lay[i] < 0 || depth < lay[i])) lay[i] = depth;
  };
  const heap = (gridX, gridY, cap, drift) => {
    const total = Math.max(1, cap + drift);
    for (let k = 1; k <= drift; k++) mark(gridX, gridY - k, (drift - k) / total);
    for (let k = 0; k < cap; k++) mark(gridX, gridY + k, (drift + k) / total);
  };
  const lump = (x, y, k, cells = Math.max(2, Math.round(surf.w / 6))) => fbm(seed + k, x, y, surf.w, surf.h, { cells, octaves: 2 });
  const rails = new Set(opts.rails ?? []);
  // a low picture (a fence, a course) takes a shallower drift and shorter icicles
  const short = Math.min(1, surf.h / 96);
  const feet = new Set();
  for (let gridY = 0; gridY < gridH; gridY++)
    for (let gridX = 0; gridX < gridW; gridX++) {
      const i = gridY * gridW + gridX;
      const x = (gridX + 0.5) / sub - 0.5,
        y = (gridY + 0.5) / sub - 0.5;
      // a ledge is the top of a rise: a place a texel higher than the one a texel above it, the place above not
      const rise = (gridY0) => at(gridX, gridY0) - at(gridX, gridY0 - sub);
      const ledge = gridY === 0 ? opts.top !== false : rise(gridY) > step && !(rise(gridY - 1) > step);
      // a rail is known by its material: its top where the place above is not rail, its foot where the one below is not
      const railAt = (gridY0) => rails.has(matWas[surf.grid(gridX, gridY0)]);
      if (gridY > 0 && railAt(gridY) && !railAt(gridY - 1)) {
        const deep = (opts.bank ?? 0) * (opts.banked ? opts.banked(x) : 1) * (0.7 + lump(x, y, 3) * 0.6);
        heap(gridX, gridY, Math.round(sub * 0.8), Math.round(deep * sub));
      } else if (ledge && (gridY === 0 || lump(x, y, 4, 8) < (opts.share ?? 1)))
        heap(gridX, gridY, Math.round((opts.cap ?? 1) * (0.4 + lump(x, y, 1) * 1.2) * sub), Math.round((opts.drift ?? 1) * (0.2 + lump(x, y, 2) * 1.6) * sub));
      if ((rise(gridY + sub) < -step && !(rise(gridY + sub + 1) < -step)) || (railAt(gridY) && !railAt(gridY + 1))) feet.add(`${Math.floor(x + 0.5)},${Math.floor(y + 0.5)}`);
      if (opts.cover && was[i] > (opts.hollow ?? -0.2) && fbm(seed + 3, x, y, surf.w, surf.h, { cells: 4, octaves: 3 }) > 1 - opts.cover) mark(gridX, gridY, 0.3 + hash01(seed + 4, x, y) * 0.4);
      if (opts.ground) {
        const deep = opts.ground * short * (0.5 + lump(x, 0, 5));
        if (surf.h - y < deep) mark(gridX, gridY, (y - (surf.h - deep)) / deep);
      }
      if (opts.flakes && hash01(seed + 6, Math.floor(x + 0.5), Math.floor(y + 0.5)) < opts.flakes) mark(gridX, gridY, 0.2);
    }
  // icicles: a tapering spike under a foot, some longer than others
  for (const key of feet) {
    const [texX, texY] = key.split(',').map(Number);
    if (hash01(seed + 7, texX, texY) >= (opts.icicles ?? 0)) continue;
    const len = (opts.len ?? 8) * short * (0.4 + 0.6 * hash01(seed + 8, texX, texY)),
      wid = 2 + hash01(seed + 9, texX, texY) * 2;
    stroke(texX + 0.5, texY + 0.5, texX + 0.5, texY + 0.5 + len, wid, 0.4, (px, py, relU) => {
      const i = surf.idx(px, py);
      if (i < 0) return;
      lay[i] = Math.min(lay[i] < 0 ? 1 : lay[i], 0.25 + relU * 0.6);
      ice[i] = 1;
    });
  }
  for (let i = 0; i < lay.length; i++) {
    if (lay[i] < 0 || !surf.alpha[i]) continue;
    surf.mat[i] = ice[i] && opts.ice !== undefined ? opts.ice : opts.mat;
    surf.tone[i] = 0.82 - lay[i] * 0.3 + (hash01(seed + 10, i) - 0.5) * 0.06;
    surf.height[i] = Math.max(surf.height[i], 0) + 0.6 + (1 - lay[i]) * 0.8;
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
