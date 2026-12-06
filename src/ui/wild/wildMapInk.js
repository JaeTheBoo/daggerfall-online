// @ts-check
// A TIERED GROUND ON A MAP, AND ITS MARKS: THE FOG over Cyrodiil's tiers, denser and redder at each tier toward the Heart
// so the tiers read apart with no line between them, inside THE RED LINE on the ground's edge. Over them: MY REMAINS
// (net/wild/wildRemains.js), THE CROWS over a vault of the deep a body lies in, THE PADLOCK beside a hall or a vault my
// hour's lock still shuts (the held map and the sea's chart, ui/etherChartWindow.js), and the GREATER GIANTS. The fog is
// built once a mask on a canvas of its own; a frame draws it as one image. Pure canvas 2D over the view's own transform.
import { maskWorld, ringOfCell } from '../../systems/wild/wildMask.js';
import { WILD_RINGS } from '../../systems/wild/wildZone.js';
import { zoneMapInk, inkRes } from './wildZoneMap.js';

/** The line's inks: a dark halo, the warning's red, and its bright edge. */
export const WILD_LINE = Object.freeze({ halo: 'rgba(28,6,4,0.55)', red: '#b3261a', bright: 'rgba(235,72,52,0.95)' });
const paper = (view, x, y) => [(x - view.ox) * view.scale, (y - view.oy) * view.scale];

/** Canvas pixels a map pixel in the fog's own canvas (half as many a cell on a province's coarser grid, inkRes). */
export const FOG_RES = 6;
/** How far inside the edge the fog thickens to its body, in cells. */
export const FOG_FEATHER_PX = 2.5;
/** The fog's tones: ash at the Borderlands, dried blood at the Heart. */
export const FOG_ASH = Object.freeze([46, 40, 38]);
export const FOG_BLOOD = Object.freeze([92, 18, 14]);

/** A small, stable hash noise on an integer lattice, 0..1. */
function lattice(x, y, seed) {
  let h = (x * 374761393 + y * 668265263 + seed * 2147483647) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
}
const smoothstep = (t) => t * t * (3 - 2 * t);
/** Value noise at (x, y), bilinear over the lattice with a smoothstep. */
function valueNoise(x, y, seed) {
  const xi = Math.floor(x),
    yi = Math.floor(y),
    fx = smoothstep(x - xi),
    fy = smoothstep(y - yi);
  const a = lattice(xi, yi, seed),
    b = lattice(xi + 1, yi, seed),
    c = lattice(xi, yi + 1, seed),
    d = lattice(xi + 1, yi + 1, seed);
  return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy;
}
/** Three octaves of value noise, 0..1: the fog's drift. */
export function fogNoise(x, y) {
  return (
    valueNoise(x, y, 7) * 0.55 + valueNoise(x * 2.03, y * 2.03, 13) * 0.3 + valueNoise(x * 4.11, y * 4.11, 29) * 0.15
  );
}

/**
 * THE FOG's pixels for a tiered mask: `{ data, w, h, x0, y0, res }`, RGBA over the ground's box (`x0`, `y0` its corner on
 * the world), `res` canvas pixels a cell. Its alpha is feathered in from the ground's edge, times the drift. Each tier
 * stands a step denser and redder than the one outside it, the step eased over a cell so it reads as a band, not a line.
 * Pure (no canvas).
 */
export function fogPixels(mask, res = inkRes(mask, FOG_RES)) {
  if (!mask?.box) return null;
  const { x0, y0, x1, y1 } = mask.box;
  const mw = x1 - x0 + 1,
    mh = y1 - y0 + 1;
  // each inside cell's chessboard distance to the nearest outside one, out to the feather, and its tier
  const reach = Math.ceil(FOG_FEATHER_PX) + 1;
  const depth = new Float32Array(mw * mh);
  const tier = new Float32Array(mw * mh);
  const isIn = (x, y) => x >= 0 && y >= 0 && x < mask.width && y < mask.height && mask.inside[y * mask.width + x] === 1;
  for (let y = 0; y < mh; y++) {
    for (let x = 0; x < mw; x++) {
      const gx = x0 + x,
        gy = y0 + y;
      if (!isIn(gx, gy)) continue;
      let d = reach;
      for (let r = 1; r <= reach && d === reach; r++) {
        for (let k = -r; k <= r && d === reach; k++) {
          if (!isIn(gx + k, gy - r) || !isIn(gx + k, gy + r) || !isIn(gx - r, gy + k) || !isIn(gx + r, gy + k)) d = r;
        }
      }
      depth[y * mw + x] = d;
      tier[y * mw + x] = ringOfCell(mask, gx, gy);
    }
  }
  const w = mw * res,
    h = mh * res;
  const data = new Uint8ClampedArray(w * h * 4);
  for (let py = 0; py < h; py++) {
    const my = py / res;
    const iy = Math.min(mh - 1, Math.floor(my));
    for (let px = 0; px < w; px++) {
      const mx = px / res;
      const ix = Math.min(mw - 1, Math.floor(mx));
      // bilinear across the cells, so the feather and the tiers' steps are slopes and not stairs
      const fx = mx - ix - 0.5,
        fy = my - iy - 0.5;
      const sx = fx < 0 ? -1 : 1,
        sy = fy < 0 ? -1 : 1;
      const ax = Math.abs(fx),
        ay = Math.abs(fy);
      const blend = (/** @type {Float32Array} */ grid) => {
        const at = (x, y) => (x >= 0 && y >= 0 && x < mw && y < mh ? grid[y * mw + x] : 0);
        return (
          at(ix, iy) * (1 - ax) * (1 - ay) +
          at(ix + sx, iy) * ax * (1 - ay) +
          at(ix, iy + sy) * (1 - ax) * ay +
          at(ix + sx, iy + sy) * ax * ay
        );
      };
      const edge = Math.max(0, Math.min(1, (blend(depth) - 0.35) / FOG_FEATHER_PX));
      if (edge <= 0) continue;
      const n = fogNoise((x0 + mx) * 0.55, (y0 + my) * 0.55);
      const heart = Math.max(0, Math.min(1, (blend(tier) - 1) / (WILD_RINGS - 1)));
      const a = edge * (0.42 + 0.38 * n) * (0.45 + 0.55 * heart);
      const t = Math.max(0, Math.min(1, 0.15 + heart * 0.7 + (n - 0.5) * 0.4));
      const o = (py * w + px) * 4;
      data[o] = FOG_ASH[0] + (FOG_BLOOD[0] - FOG_ASH[0]) * t;
      data[o + 1] = FOG_ASH[1] + (FOG_BLOOD[1] - FOG_ASH[1]) * t;
      data[o + 2] = FOG_ASH[2] + (FOG_BLOOD[2] - FOG_ASH[2]) * t;
      data[o + 3] = Math.round(255 * Math.min(0.78, a));
    }
  }
  const [wx, wy] = maskWorld(mask, x0, y0);
  return { data, w, h, x0: wx, y0: wy, res };
}

const _fogCache = new WeakMap();
/**
 * The fog as a canvas, laid on the world, and the ground's drawn edge it is cut by (the tiers' map's own, zoneMapInk):
 * built once a mask. Null without a document or a ground.
 */
export function wildInk(mask, doc = globalThis.document) {
  if (!mask?.box || !doc?.createElement) return null;
  const had = _fogCache.get(mask);
  if (had) return had;
  const px = fogPixels(mask);
  let canvas = null;
  if (px) {
    canvas = doc.createElement('canvas');
    canvas.width = px.w;
    canvas.height = px.h;
    const c = canvas.getContext('2d');
    if (c && typeof ImageData === 'function') c.putImageData(new ImageData(px.data, px.w, px.h), 0, 0);
  }
  const cell = mask.cell ?? 1;
  const ink = {
    canvas,
    x0: px?.x0 ?? 0,
    y0: px?.y0 ?? 0,
    w: ((px?.w ?? 0) / (px?.res ?? FOG_RES)) * cell,
    h: ((px?.h ?? 0) / (px?.res ?? FOG_RES)) * cell,
    chains: zoneMapInk(mask, doc)?.edge ?? [],
  };
  _fogCache.set(mask, ink);
  return ink;
}

/**
 * THE TIERED GROUND ON THE SHEET: the fog, cut by the ground's edge, then the red line on that edge, in paper pixels
 * (the sheet's dpr transform already set). `far` leaves the bright dashes off at the sheet's farthest zoom, where a thin
 * red line reads alone; `fog` is the fog's alpha (a breath on the tiers' map, so its washes read). Nothing is drawn when
 * the ground is off the paper.
 */
export function paintWildZone(ctx, view, ink, { paperW, paperH, far = false, fog = 1 }) {
  if (!ink || !view) return;
  const [ax, ay] = paper(view, ink.x0, ink.y0);
  const bw = ink.w * view.scale,
    bh = ink.h * view.scale;
  if (ax > paperW || ay > paperH || ax + bw < 0 || ay + bh < 0) return;
  const path = () => {
    ctx.beginPath();
    for (const c of ink.chains) {
      for (let i = 0; i < c.length; i++) {
        const [x, y] = paper(view, c[i].x, c[i].y);
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
    }
  };
  ctx.save();
  if (ink.canvas && fog > 0) {
    ctx.save();
    ctx.imageSmoothingEnabled = true;
    try {
      ctx.imageSmoothingQuality = 'high';
    } catch {
      /* an older canvas */
    }
    ctx.globalAlpha = fog;
    path();
    ctx.clip('evenodd');
    ctx.drawImage(ink.canvas, ax, ay, bw, bh);
    ctx.restore();
  }
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  path();
  ctx.setLineDash([]);
  ctx.strokeStyle = 'rgba(28,6,4,0.22)';
  ctx.lineWidth = Math.max(7, Math.min(13, view.scale * 1.7));
  ctx.stroke();
  ctx.strokeStyle = WILD_LINE.halo;
  ctx.lineWidth = Math.max(3.5, Math.min(7, view.scale * 0.9));
  ctx.stroke();
  ctx.strokeStyle = WILD_LINE.red;
  ctx.lineWidth = Math.max(1.6, Math.min(3, view.scale * 0.38));
  ctx.stroke();
  if (!far) {
    ctx.setLineDash([Math.max(4, view.scale * 0.9), Math.max(3, view.scale * 0.6)]);
    ctx.strokeStyle = WILD_LINE.bright;
    ctx.lineWidth = Math.max(0.8, Math.min(1.4, view.scale * 0.16));
    ctx.stroke();
    ctx.setLineDash([]);
  }
  ctx.restore();
}

/** MY REMAINS on the overlay: a pulsing ring and its words at map point (x, y), and the minutes they have left. */
export function paintWildRemains(ctx, view, marks, { pulse = 0, label = 'Your remains' } = {}) {
  if (!marks?.length || !view) return;
  ctx.save();
  ctx.font = "600 11px 'Cormorant', Georgia, serif";
  ctx.textAlign = 'center';
  ctx.textBaseline = 'top';
  for (const m of marks) {
    const [x, y] = paper(view, m.x, m.y);
    const r = 7 + 2.5 * (0.5 + 0.5 * Math.sin(pulse * Math.PI * 2));
    ctx.lineWidth = 3;
    ctx.strokeStyle = WILD_LINE.halo;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.stroke();
    ctx.lineWidth = 1.6;
    ctx.strokeStyle = WILD_LINE.bright;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.stroke();
    // a small cross at its heart - where the body lay
    ctx.lineWidth = 2;
    ctx.strokeStyle = WILD_LINE.red;
    ctx.beginPath();
    ctx.moveTo(x - 3, y - 3);
    ctx.lineTo(x + 3, y + 3);
    ctx.moveTo(x + 3, y - 3);
    ctx.lineTo(x - 3, y + 3);
    ctx.stroke();
    const text = m.minutes != null ? `${label} (${m.minutes} min)` : label;
    ctx.lineWidth = 3;
    ctx.strokeStyle = 'rgba(244,234,210,0.85)';
    ctx.strokeText(text, x, y + r + 3);
    ctx.fillStyle = '#6b1d10';
    ctx.fillText(text, x, y + r + 3);
  }
  ctx.restore();
}

// THE CROWS (the owner: "use the first ones we had thats enough"): three small black birds circling a hall a body lies
// in, each three dark pixels - a body and two wings that beat up and down - on its own place round the circle.
/** A hall's flock: `halls` `[{ x, y, key }]` (the ones a body lies in), circling over each hall's mark. */
export function paintWildCrows(ctx, view, halls, { t = 0, paperW = Infinity, paperH = Infinity } = {}) {
  if (!halls?.length || !view) return;
  const px = Math.max(1, Math.min(3, Math.round(view.scale * 0.32)));
  const rr = 13 * px * 0.9 + 6;
  ctx.save();
  ctx.fillStyle = '#0c0c10';
  for (const h of halls) {
    const [cx, cy] = paper(view, h.x + 0.5, h.y + 0.5);
    if (cx < -rr * 2 || cy < -rr * 2 || cx > paperW + rr * 2 || cy > paperH + rr * 2) continue;
    for (let i = 0; i < 3; i++) {
      const a = t * 1.3 + i * 2.1;
      const bx = Math.round(cx + Math.cos(a) * rr),
        by = Math.round(cy + Math.sin(a) * rr * 0.6 - 4);
      const flap = Math.floor(t * 6 + i) % 2 === 0;
      ctx.fillRect(bx, by, 2 * px, px); // the body
      ctx.fillRect(bx - 2 * px, by + (flap ? -px : px), 2 * px, px); // the wings, up then down
      ctx.fillRect(bx + 2 * px, by + (flap ? -px : px), 2 * px, px);
    }
  }
  ctx.restore();
}

// HALL-LOCK MARK (2026-10-08, the owner: "It should also show locked dungeons for you with a tiny lock symbol next to it"):
// a tiny padlock at the upper right of each hall whose hour's lock holds for ME - its shackle an arch, its body a dark
// block with a light keyhole, a parchment halo round both so it reads over any ink. Paper pixels, the glyphs' own size.
export function paintWildLocks(ctx, view, halls, { paperW = Infinity, paperH = Infinity } = {}) {
  if (!halls?.length || !view) return;
  ctx.save();
  for (const h of halls) {
    const [cx, cy] = paper(view, h.x + 0.5, h.y + 0.5);
    const x = Math.round(cx + 6),
      y = Math.round(cy - 7); // the body's top-left; the glyph's reach is 5
    if (x < -12 || y < -12 || x > paperW + 12 || y > paperH + 12) continue;
    // the halo
    ctx.fillStyle = 'rgba(238,222,190,0.92)';
    ctx.fillRect(x - 1, y - 4, 8, 10);
    // the shackle
    ctx.strokeStyle = '#2a1a10';
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    ctx.moveTo(x + 1.2, y + 0.5);
    ctx.lineTo(x + 1.2, y - 1);
    ctx.arc(x + 3, y - 1, 1.8, Math.PI, 0);
    ctx.lineTo(x + 4.8, y + 0.5);
    ctx.stroke();
    // the body and its keyhole
    ctx.fillStyle = '#7a1f14';
    ctx.fillRect(x, y, 6, 5);
    ctx.fillStyle = '#2a1a10';
    ctx.fillRect(x, y + 4, 6, 1);
    ctx.fillStyle = '#f1dfb8';
    ctx.fillRect(x + 2.5, y + 1.3, 1, 2);
  }
  ctx.restore();
}

// THE GREATER GIANTS on the maps (the held map, Cyrodiil's tiers): each giant a pixel SKULL where it walks - an outlined
// bone dome lit from the upper left, shaded down its right side, deep sockets with an ember in each, the nasal hollow and
// a row of teeth - with a soft drop shadow under it and no halo. A giant that stands in my own world now has its embers
// burning bright and breathing; a fallen one is crossed out where it lies. Paper pixels, whole ones (crisp at any zoom):
// one per sprite pixel on the world map, two once the map is close.
const SKULL = [
  '...OOOOO...',
  '.OOWWWBBOO.',
  'OWWWBBBBBSO',
  'OWWBBBBBBSO',
  'OBEEEBEEESO',
  'OBEREBERESO',
  '.OBBBEBBSO.',
  '..OSBBBSO..',
  '..OBOBOBO..',
  '...OOOOO...',
];
const SKULL_INK = { O: '#1b120b', W: '#fbf4e2', B: '#e3d6b6', S: '#a8946c', E: '#120c08' };
const SKULL_DEAD_INK = { O: '#2a2420', W: '#cfc8b8', B: '#aaa293', S: '#7c7466', E: '#1a1612' };
/** The cross over a fallen giant's skull - two crisp diagonals corner to corner, a deep red with a one-pixel
 *  dark rim, thin enough that the skull reads through it. */
function paintSkullCross(ctx, x0, y0, cols, rows, px) {
  const n = Math.max(cols, rows),
    ox = x0 - Math.round(((n - cols) * px) / 2),
    oy = y0 - Math.round(((n - rows) * px) / 2);
  const cells = (pass) => {
    for (let k = 0; k < n; k++) for (const c of [k, n - 1 - k]) pass(ox + c * px, oy + k * px);
  };
  ctx.fillStyle = 'rgba(27,8,5,0.9)';
  cells((x, y) => ctx.fillRect(x - 1, y - 1, px + 2, px + 2));
  ctx.fillStyle = '#c8301f';
  cells((x, y) => ctx.fillRect(x, y, px, px));
}
/** The giants `[{ g, x, y, here?, dead? }]` as skulls on the paper. */
export function paintWildGiants(ctx, view, giants, { paperW = Infinity, paperH = Infinity, t = 0 } = {}) {
  if (!giants?.length || !view) return;
  const px = view.scale >= 4 ? 2 : 1;
  const cols = SKULL[0].length,
    rows = SKULL.length,
    w = cols * px,
    h = rows * px;
  ctx.save();
  for (const gi of giants) {
    const [cx, cy] = paper(view, gi.x, gi.y);
    if (cx < -w * 2 || cy < -h * 2 || cx > paperW + w * 2 || cy > paperH + h * 2) continue;
    const x0 = Math.round(cx - w / 2),
      y0 = Math.round(cy - h / 2);
    // the drop shadow: the skull's own shape, a pixel down and right, faint
    ctx.fillStyle = 'rgba(20,12,6,0.28)';
    for (let r = 0; r < rows; r++)
      for (let c = 0; c < cols; c++)
        if (SKULL[r][c] !== '.') ctx.fillRect(x0 + (c + 1) * px, y0 + (r + 1) * px, px, px);
    const glow = gi.here ? 0.75 + 0.25 * Math.sin(t * 5 + gi.g) : 0;
    const ink = gi.dead ? SKULL_DEAD_INK : SKULL_INK;
    for (let r = 0; r < rows; r++) {
      const row = SKULL[r];
      for (let c = 0; c < row.length; c++) {
        const k = row[c];
        if (k === '.') continue;
        ctx.fillStyle =
          k === 'R'
            ? gi.dead
              ? '#1a1612'
              : gi.here
                ? `rgba(255,${Math.round(90 + 90 * glow)},40,1)`
                : '#b0281a'
            : ink[k];
        ctx.fillRect(x0 + c * px, y0 + r * px, px, px);
      }
    }
    if (gi.dead) paintSkullCross(ctx, x0, y0, cols, rows, px); // fallen: crossed out where it lies
  }
  ctx.restore();
}
