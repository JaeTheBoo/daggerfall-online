// @ts-check
// CYRODIIL'S TIERS ON THE MAPS, AND THEIR OWN MAP, over the held map's world sheet (ui/heldMap.js). On the world map the
// tiers are three thin dashed lines inside the province (wildMask.js wildRingChains). The tiers' map is the same sheet
// held to Cyrodiil: the rest of the world sunk under a wash, each tier washed in its own tone (sand at the Borderlands
// to plum at the Heart), the province's places named as the zoom comes in, and a legend panel beside it in the held map's
// plaque language (enhancedStyle.js .hmwild). Built once a mask, on a canvas of its own.
import { WILD_RINGS } from '../../systems/wild/wildZone.js';
import {
  wildRingChains,
  wildRingAnchors,
  wildEdgeChains,
  ringOfCell,
  maskWorld,
  maskWorldBox,
} from '../../systems/wild/wildMask.js';
import {
  cyrodiilTierName,
  cyrodiilTierPercent,
  cyrodiilFoeTimes,
  CYRODIIL_TRAVEL_FEES,
} from '../../systems/wild/cyrodiilTiers.js';
import { t } from '../../systems/textManager.js';

/** Canvas pixels a map pixel in the rings' own canvas. */
export const RING_RES = 6;
/** Each tier's inks, the Borderlands first: its fill (RGB), the fill's alpha on the tiers' map, its line and its tag. */
export const RING_INK = Object.freeze([
  // a graded ladder of old-map pigments - weathered gold, amber, rust, wine - kept soft so the paper reads through
  Object.freeze({ fill: [190, 164, 96], alpha: 0.3, line: 'rgba(104,80,36,0.9)', tag: '#7a5c24' }),
  Object.freeze({ fill: [206, 134, 64], alpha: 0.32, line: 'rgba(122,64,28,0.92)', tag: '#8a4a1e' }),
  Object.freeze({ fill: [170, 74, 54], alpha: 0.36, line: 'rgba(98,34,26,0.95)', tag: '#7a2a1e' }),
  Object.freeze({ fill: [96, 30, 52], alpha: 0.46, line: 'rgba(48,12,26,0.98)', tag: '#4a1426' }),
]);
export const RING_NUMERALS = Object.freeze(['I', 'II', 'III', 'IV']);
/** The wash over the rest of the world on the tiers' map. */
export const ZONE_WASH = 'rgba(18,13,10,0.4)';
/** The legend panel's width on the paper (the view's fit leaves it this much room on the right). */
export const ZONE_LEGEND_W = 300;

/** A stable hash for the paper's grain, 0..1. */
function grain(x, y) {
  let h = (x * 73856093) ^ (y * 19349663);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
}

/** Canvas pixels a CELL in a ground's ink - RING_RES a map pixel's for a mask of cell 1, half as many a cell for a
 *  province's coarser grid (Cyrodiil's four-pixel cells: three a cell, its canvas some 1,600 x 1,100). */
export const inkRes = (mask, res = RING_RES) => ((mask?.cell ?? 1) > 1 ? Math.max(1, Math.round(res / 2)) : res);

/**
 * THE RINGS' PIXELS for a tiered mask: `{ data, w, h, x0, y0 }` over its box (`x0`, `y0` its corner on the world),
 * `res` canvas pixels a cell - each cell its ring's fill at its ring's alpha, with a fine grain so the paper reads
 * through. Pure (no canvas).
 */
export function ringPixels(mask, res = inkRes(mask)) {
  if (!mask?.box) return null;
  const { x0, y0, x1, y1 } = mask.box;
  const mw = x1 - x0 + 1,
    mh = y1 - y0 + 1;
  const w = mw * res,
    h = mh * res;
  const data = new Uint8ClampedArray(w * h * 4);
  for (let my = 0; my < mh; my++) {
    for (let mx = 0; mx < mw; mx++) {
      const ring = ringOfCell(mask, x0 + mx, y0 + my);
      if (!ring) continue;
      const ink = RING_INK[ring - 1];
      for (let sy = 0; sy < res; sy++) {
        for (let sx = 0; sx < res; sx++) {
          const px = mx * res + sx,
            py = my * res + sy;
          const g = grain(px, py) - 0.5;
          const o = (py * w + px) * 4;
          data[o] = ink.fill[0] + g * 18;
          data[o + 1] = ink.fill[1] + g * 14;
          data[o + 2] = ink.fill[2] + g * 10;
          data[o + 3] = Math.round(255 * Math.max(0, Math.min(1, ink.alpha + g * 0.08)));
        }
      }
    }
  }
  const [wx, wy] = maskWorld(mask, x0, y0);
  return { data, w, h, x0: wx, y0: wy };
}

/** Chaikin's corner cutting on a closed chain of points, `n` times - a ring's line is a contour, not a pixel's edge. */
export function smoothChain(chain, n = 3) {
  let pts = chain.map((p) => ({ x: p.x, y: p.y }));
  if (pts.length > 1 && pts[0].x === pts.at(-1).x && pts[0].y === pts.at(-1).y) pts.pop();
  for (let k = 0; k < n && pts.length > 2; k++) {
    const out = [];
    for (let i = 0; i < pts.length; i++) {
      const a = pts[i],
        b = pts[(i + 1) % pts.length];
      out.push(
        { x: a.x * 0.75 + b.x * 0.25, y: a.y * 0.75 + b.y * 0.25 },
        { x: a.x * 0.25 + b.x * 0.75, y: a.y * 0.25 + b.y * 0.75 },
      );
    }
    pts = out;
  }
  if (pts.length) pts.push({ ...pts[0] });
  return pts;
}

/**
 * A ring's or the edge's contour as a pen would draw it, not a pixel's staircase - the chain resampled to a fine, even step, relaxed (each point drawn toward
 * its neighbours' middle, which rounds every stair), then corner-cut. Closed chains only; anything shorter is kept.
 */
export function smoothContour(chain, { step = 0.6, relax = 10, cuts = 1 } = {}) {
  let pts = chain.map((p) => ({ x: p.x, y: p.y }));
  if (pts.length > 1 && pts[0].x === pts.at(-1).x && pts[0].y === pts.at(-1).y) pts.pop();
  if (pts.length < 4) return smoothChain(chain, 3);
  const dense = [];
  for (let i = 0; i < pts.length; i++) {
    const a = pts[i],
      b = pts[(i + 1) % pts.length];
    const n = Math.max(1, Math.round(Math.hypot(b.x - a.x, b.y - a.y) / step));
    for (let k = 0; k < n; k++) dense.push({ x: a.x + ((b.x - a.x) * k) / n, y: a.y + ((b.y - a.y) * k) / n });
  }
  pts = dense;
  const N = pts.length;
  // Taubin's two steps a pass (a shrink by λ, a swell by μ): the staircase rounds away and the contour keeps its size - a
  // plain average pulls every convex run inward, off the ground's own edge
  const step2 = (k) => {
    const next = new Array(N);
    for (let i = 0; i < N; i++) {
      const a = pts[(i + N - 1) % N],
        b = pts[i],
        c = pts[(i + 1) % N];
      next[i] = { x: b.x + k * ((a.x + c.x) / 2 - b.x), y: b.y + k * ((a.y + c.y) / 2 - b.y) };
    }
    pts = next;
  };
  for (let pass = 0; pass < relax * 3; pass++) {
    step2(0.6);
    step2(-0.63);
  }
  const out = smoothChain([...pts, { ...pts[0] }], cuts);
  return out;
}

/** THE GROUND'S DRAWN EDGE - the tiers' map's outer tier and its wash: its pixel edge (a mask kept to the pixel) or its
 *  cells' edge, smoothed as a pen would draw it. A pixel edge is relaxed less, so it keeps to the province's own line. */
export const zoneLine = (mask) =>
  wildEdgeChains(mask).map((c) =>
    mask?.bits ? smoothContour(c, { step: 0.6, relax: 3 }) : smoothContour(c, { step: 0.6 * (mask?.cell ?? 1) }),
  );

const _cache = new WeakMap();
/** The rings as a canvas, each deeper ring's line, the ground's edge and the plaques' anchors - built once a mask. */
export function zoneMapInk(mask, doc = globalThis.document) {
  if (!mask?.box) return null;
  const had = _cache.get(mask);
  if (had) return had;
  const px = ringPixels(mask);
  let canvas = null;
  if (px && doc?.createElement) {
    canvas = doc.createElement('canvas');
    canvas.width = px.w;
    canvas.height = px.h;
    const c = canvas.getContext('2d');
    if (c && typeof ImageData === 'function') c.putImageData(new ImageData(px.data, px.w, px.h), 0, 0);
  }
  const lines = {};
  const step = 0.6 * (mask.cell ?? 1); // the contour's step at the grid's own scale
  for (let r = 2; r <= WILD_RINGS; r++) lines[r] = wildRingChains(mask, r).map((c) => smoothContour(c, { step }));
  const box = /** @type {{x0:number,y0:number,x1:number,y1:number}} */ (maskWorldBox(mask));
  const ink = {
    canvas,
    x0: box.x0,
    y0: box.y0,
    w: box.x1 - box.x0 + 1,
    h: box.y1 - box.y0 + 1,
    lines,
    edge: zoneLine(mask),
    anchors: wildRingAnchors(mask),
  };
  _cache.set(mask, ink);
  return ink;
}

const paper = (view, x, y) => [(x - view.ox) * view.scale, (y - view.oy) * view.scale];
function tracePath(ctx, view, chains) {
  for (const c of chains) {
    for (let i = 0; i < c.length; i++) {
      const [x, y] = paper(view, c[i].x, c[i].y);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.closePath();
  }
}

/** A tag or a plaque: a rounded box at paper (x, y), centred, with its lines. */
function plaque(ctx, x, y, lines, { fill = 'rgba(244,234,210,0.94)', edge = '#5e0c08', pad = 6, gap = 2 } = {}) {
  let w = 0,
    h = pad * 2 - gap;
  for (const l of lines) {
    ctx.font = l.font;
    w = Math.max(w, ctx.measureText(l.text).width);
    h += l.size + gap;
  }
  w += pad * 2;
  const bx = Math.round(x - w / 2),
    by = Math.round(y - h / 2),
    r = 3;
  ctx.beginPath();
  ctx.moveTo(bx + r, by);
  ctx.lineTo(bx + w - r, by);
  ctx.quadraticCurveTo(bx + w, by, bx + w, by + r);
  ctx.lineTo(bx + w, by + h - r);
  ctx.quadraticCurveTo(bx + w, by + h, bx + w - r, by + h);
  ctx.lineTo(bx + r, by + h);
  ctx.quadraticCurveTo(bx, by + h, bx, by + h - r);
  ctx.lineTo(bx, by + r);
  ctx.quadraticCurveTo(bx, by, bx + r, by);
  ctx.closePath();
  ctx.shadowColor = 'rgba(0,0,0,0.35)';
  ctx.shadowBlur = 4;
  ctx.shadowOffsetY = 1;
  ctx.fillStyle = fill;
  ctx.fill();
  ctx.shadowColor = 'transparent';
  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1.5;
  ctx.strokeStyle = edge;
  ctx.stroke();
  let ty = by + pad;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'top';
  for (const l of lines) {
    ctx.font = l.font;
    ctx.fillStyle = l.color;
    ctx.fillText(l.text, x, ty);
    ty += l.size + gap;
  }
  return { x: bx, y: by, w, h };
}

/**
 * THE RINGS ON THE WORLD MAP: each deeper ring's line, dashed, inside the red one; past the far band each ring's bonus
 * in a small tag. In paper pixels (the sheet's dpr transform already set). Nothing when the tiers are off the paper.
 */
export function paintWildRings(ctx, view, ink, { paperW, paperH, far = false }) {
  if (!ink || !view) return;
  const [ax, ay] = paper(view, ink.x0, ink.y0);
  if (ax > paperW || ay > paperH || ax + ink.w * view.scale < 0 || ay + ink.h * view.scale < 0) return;
  ctx.save();
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  for (let r = 2; r <= WILD_RINGS; r++) {
    ctx.beginPath();
    tracePath(ctx, view, ink.lines[r] ?? []);
    ctx.setLineDash([Math.max(2, view.scale * 0.5), Math.max(2, view.scale * 0.45)]);
    ctx.strokeStyle = RING_INK[r - 1].line;
    ctx.lineWidth = Math.max(0.8, Math.min(2, view.scale * 0.2));
    ctx.stroke();
  }
  ctx.setLineDash([]);
  // the rings' lines alone here - the tiers' map and its legend name each tier and its share
  ctx.restore();
}

/**
 * THE TIERS' MAP'S STATIC INK, in two parts round the world sheet's own (heldMap.js): `under` the marks - the tiers'
 * wash and their lines; `over` them - the wash over everything outside the tiers (its marks sunk with it), then the
 * province's places named. `places` are `{ x, y, name, kind }` in map pixels (inkMap.js markKind's kinds), the tiers'
 * own (the caller filters).
 */
export function paintZoneMapStatic(ctx, view, ink, { paperW, paperH, places = [], part = 'under', zoom = 1 }) {
  if (!ink || !view) return;
  ctx.save();
  if (part === 'under') {
    // the tiers are a WASH, not paint - a light watercolour tint per tier, laid with `multiply` so the sheet's own relief, roads and grain read straight through it, each tier a
    // touch deeper toward the heart with a soft shade inside its border. All of it is drawn ONCE a mask into a canvas of
    // its own (tierWash); a frame is one drawImage and the tiers' thin lines.
    const wash = tierWash(ink);
    if (wash) {
      ctx.globalCompositeOperation = 'multiply';
      ctx.imageSmoothingEnabled = true;
      try {
        ctx.imageSmoothingQuality = 'high';
      } catch {
        /* an older canvas */
      }
      const [ax, ay] = paper(view, ink.x0 - wash.pad, ink.y0 - wash.pad);
      ctx.drawImage(
        wash.canvas,
        ax,
        ay,
        (wash.canvas.width / wash.res) * view.scale,
        (wash.canvas.height / wash.res) * view.scale,
      );
      ctx.globalCompositeOperation = 'source-over';
    }
    // the tiers' borders: a soft dark rule with a parchment hairline beside it - an engraver's line, never a marker's
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';
    for (let r = 2; r <= WILD_RINGS; r++) {
      ctx.beginPath();
      tracePath(ctx, view, ink.lines[r] ?? []);
      ctx.strokeStyle = 'rgba(250,242,222,0.55)';
      ctx.lineWidth = Math.max(1.6, Math.min(3, view.scale * 0.22));
      ctx.stroke();
      ctx.strokeStyle = RING_INK[r - 1].line;
      ctx.lineWidth = Math.max(0.8, Math.min(1.5, view.scale * 0.1));
      ctx.setLineDash([Math.max(6, view.scale * 1.1), Math.max(3, view.scale * 0.45)]);
      ctx.stroke();
      ctx.setLineDash([]);
    }
    ctx.restore();
    return;
  }
  // the world sunk: the paper's rectangle with the tiers cut out of it
  ctx.beginPath();
  ctx.rect(0, 0, paperW, paperH);
  tracePath(ctx, view, ink.edge);
  ctx.fillStyle = ZONE_WASH;
  ctx.fill('evenodd');
  // the province's places, haloed, and never one over another
  ctx.textAlign = 'left';
  ctx.textBaseline = 'middle';
  // the plaques' room first (paintZoneMapPlaques stands them at the anchors), so no name runs under one
  const taken = []; // the names' boxes so far (the legend names each tier)
  const townish = (k) => k === 'city' || k === 'village' || k === 'hamlet';
  // the names come in with the zoom - the cities at the tiers' own fit, the towns from half again, every other place from twice it
  const shownAt = (k) => (k === 'city' ? 0 : townish(k) ? ZONE_NAMES_TOWNS : ZONE_NAMES_ALL);
  const vis = places.filter((p) => zoom >= shownAt(p.kind));
  const big = vis
    .filter((p) => p.kind === 'city')
    .concat(
      vis.filter((p) => p.kind !== 'city' && townish(p.kind)),
      vis.filter((p) => !townish(p.kind)),
    );
  for (const p of big) {
    const [x, y] = paper(view, p.x, p.y);
    if (x < 0 || y < 0 || x > paperW || y > paperH || !p.name) continue;
    const size = p.kind === 'city' ? 14 : townish(p.kind) ? 12 : 11;
    ctx.font = `${p.kind === 'dungeon' ? 'italic ' : ''}600 ${size}px 'Cormorant', Georgia, serif`;
    const w = ctx.measureText(p.name).width;
    const box = { x: x + 7, y: y - size / 2, w, h: size };
    if (
      taken.some(
        (t) => box.x < t.x + t.w + 4 && t.x < box.x + box.w + 4 && box.y < t.y + t.h + 2 && t.y < box.y + box.h + 2,
      )
    )
      continue;
    taken.push(box);
    ctx.lineJoin = 'round';
    ctx.lineWidth = 3.5;
    ctx.strokeStyle = 'rgba(244,234,210,0.88)';
    ctx.strokeText(p.name, box.x, y);
    ctx.fillStyle = p.kind === 'dungeon' ? '#4a1410' : '#2a1c12';
    ctx.fillText(p.name, box.x, y);
  }
  ctx.restore();
}

/** THE ZONE MAP'S PLAQUES (the overlay: they stand over every mark) - a numeral, a name and a bonus on each ring;
 *  the ring I stand in edged in gold. */
export function paintZoneMapPlaques(ctx, view, ink, { paperW, paperH, mine = 0 }) {
  if (!ink || !view) return;
  ctx.save();
  const pts = ink.anchors.map((a) => ({ a, p: paper(view, a.x, a.y) }));
  // the plaques' room: the nearest two anchors apart on the paper - a small sheet (a phone's) names each ring on one line,
  // a smaller one in a tag, so no plaque stands over another
  let gap = Infinity;
  for (let i = 0; i < pts.length; i++)
    for (let j = i + 1; j < pts.length; j++)
      gap = Math.min(gap, Math.abs(pts[i].p[1] - pts[j].p[1]) + Math.abs(pts[i].p[0] - pts[j].p[0]) * 0.25);
  const size = gap >= 46 ? 'full' : gap >= 22 ? 'line' : 'tag';
  for (const {
    a,
    p: [x, y],
  } of pts) {
    if (x < -80 || y < -40 || x > paperW + 80 || y > paperH + 40) continue;
    const i = a.ring - 1;
    const edge = a.ring === mine ? '#c08a3e' : RING_INK[i].tag;
    if (size === 'full') {
      plaque(
        ctx,
        x,
        y,
        [
          {
            text: `${RING_NUMERALS[i]} · ${cyrodiilTierName(a.ring).toUpperCase()}`,
            font: "700 11px 'Cormorant', Georgia, serif",
            size: 11,
            color: '#2a1c12',
          },
          {
            text: tierBonus(a.ring),
            font: "700 13px 'Cormorant', Georgia, serif",
            size: 13,
            color: RING_INK[i].tag,
          },
        ],
        { edge, pad: 6 },
      );
    } else {
      const text = size === 'line' ? `${RING_NUMERALS[i]} · ${tierBonus(a.ring)}` : `+${cyrodiilTierPercent(a.ring)}%`;
      plaque(
        ctx,
        x,
        y,
        [
          {
            text,
            font: `700 ${size === 'line' ? 11 : 10}px 'Cormorant', Georgia, serif`,
            size: size === 'line' ? 11 : 10,
            color: RING_INK[i].tag,
          },
        ],
        { edge, pad: size === 'line' ? 4 : 3, gap: 0 },
      );
    }
  }
  ctx.restore();
}

/** The zoom (the view's scale over the tiers' map's own fit) at which the towns' names come in, and every place's. */
export const ZONE_NAMES_TOWNS = 1.5;
export const ZONE_NAMES_ALL = 2.2;
/** Each tier's wash, a light pigment laid with `multiply` (white leaves the sheet as it is) - aged ochre, amber,
 *  madder, and a muted wine at the heart - and the deeper shade inside its border. */
export const TIER_WASH = Object.freeze([
  // four pigments apart from each other on the map and in the legend alike - sand, amber, madder rose and plum, each
  // deeper than the last
  Object.freeze({ fill: [250, 238, 200], shade: [214, 188, 122] }),
  Object.freeze({ fill: [250, 212, 156], shade: [214, 150, 84] }),
  Object.freeze({ fill: [242, 172, 156], shade: [196, 104, 92] }),
  Object.freeze({ fill: [204, 160, 214], shade: [140, 88, 150] }),
]);
const WASH_PX_MAX = 3_000_000;
/** The parchment the wash is laid on (ui/ink/inkMap.js PARCHMENT_RGB). */
const WASH_PAPER = Object.freeze([238, 222, 190]);
/** A tier's colour as the map shows it - `{ fill, edge }` CSS colours, the wash and its shade multiplied on
 *  the parchment. */
export function tierSwatch(r) {
  const t = TIER_WASH[Math.max(1, Math.min(WILD_RINGS, r | 0 || 1)) - 1];
  const mul = (c) => `rgb(${c.map((v, i) => Math.round((v * WASH_PAPER[i]) / 255)).join(',')})`;
  return { fill: mul(t.fill), edge: mul(t.shade) };
}
/** The tiers' wash, drawn once a mask (kept on the ink): `{ canvas, res, pad }`, or null without a document. */
export function tierWash(ink, doc = globalThis.document) {
  if (ink._wash !== undefined) return ink._wash;
  ink._wash = null;
  if (!doc?.createElement) return null;
  const pad = 2;
  let res = 12;
  while (res > 3 && (ink.w + pad * 2) * (ink.h + pad * 2) * res * res > WASH_PX_MAX) res -= 1;
  // a province's tiers (Cyrodiil's two thousand pixels across) held to the budget too - under a canvas pixel a map pixel
  if ((ink.w + pad * 2) * (ink.h + pad * 2) * res * res > WASH_PX_MAX)
    res = Math.sqrt(WASH_PX_MAX / ((ink.w + pad * 2) * (ink.h + pad * 2)));
  const canvas = doc.createElement('canvas');
  canvas.width = Math.ceil((ink.w + pad * 2) * res);
  canvas.height = Math.ceil((ink.h + pad * 2) * res);
  const c = canvas.getContext('2d');
  if (!c) return null;
  const v = { ox: ink.x0 - pad, oy: ink.y0 - pad, scale: res };
  const ring = (r) => (r === 1 ? ink.edge : (ink.lines[r] ?? []));
  for (let r = 1; r <= WILD_RINGS; r++) {
    const t = TIER_WASH[r - 1];
    c.beginPath();
    tracePath(c, v, ring(r));
    c.fillStyle = `rgb(${t.fill.join(',')})`;
    c.fill('evenodd');
  }
  // the shade inside each tier's border: its own contour stroked through a wide blur, clipped to the tier, once
  for (let r = 1; r <= WILD_RINGS; r++) {
    const t = TIER_WASH[r - 1];
    c.save();
    c.beginPath();
    tracePath(c, v, ring(r));
    c.clip('evenodd');
    c.beginPath();
    tracePath(c, v, ring(r));
    c.shadowColor = `rgba(${t.shade.join(',')},0.9)`;
    c.shadowBlur = res * 1.6;
    c.strokeStyle = `rgba(${t.shade.join(',')},0.55)`;
    c.lineWidth = res * 0.35;
    c.lineJoin = 'round';
    c.stroke();
    c.restore();
  }
  // a fine paper tooth through the whole wash (a pigment pools in the grain), off the same stable hash as the fog's
  const img = c.getImageData(0, 0, canvas.width, canvas.height),
    d = img.data;
  for (let y = 0; y < canvas.height; y++) {
    for (let x = 0; x < canvas.width; x++) {
      const i = (y * canvas.width + x) * 4;
      if (d[i + 3] === 0) continue;
      const g = (grain(x >> 1, y >> 1) - 0.5) * 10;
      d[i] = Math.max(0, Math.min(255, d[i] + g));
      d[i + 1] = Math.max(0, Math.min(255, d[i + 1] + g));
      d[i + 2] = Math.max(0, Math.min(255, d[i + 2] + g));
    }
  }
  c.putImageData(img, 0, 0);
  ink._wash = { canvas, res, pad };
  return ink._wash;
}

/** The view that holds the whole of the tiers on the paper, its box padded, centred in the room the legend leaves. */
export function zoneMapView(mask, { paperW, paperH, legendW = ZONE_LEGEND_W }) {
  if (!mask?.box) return null;
  const { x0, y0, x1, y1 } = /** @type {{x0:number,y0:number,x1:number,y1:number}} */ (maskWorldBox(mask)); // on the world
  const bw = x1 - x0 + 1,
    bh = y1 - y0 + 1,
    pad = 3 * (mask.cell ?? 1);
  const room = Math.max(paperW * 0.5, paperW - (paperW > 720 ? legendW : 0));
  const scale = Math.min(room / (bw + pad * 2), paperH / (bh + pad * 2));
  const cx = x0 + bw / 2,
    cy = y0 + bh / 2;
  return { ox: cx - room / (2 * scale), oy: cy - paperH / (2 * scale), scale };
}
/** The tiers' map's limits for the window's clamp (ui/ink/inkMap.js clampView): its box with a band of the world round it. */
export function zoneMapLimits(mask, { paperW, paperH, legendW = ZONE_LEGEND_W }) {
  if (!mask?.box) return null;
  const { x0, y0, x1, y1 } = /** @type {{x0:number,y0:number,x1:number,y1:number}} */ (maskWorldBox(mask)); // on the world
  const pad = 6 * (mask.cell ?? 1);
  const room = Math.max(paperW * 0.5, paperW - (paperW > 720 ? legendW : 0));
  return {
    mapW: (x1 - x0 + 1 + pad * 2) * (paperW / room),
    mapH: y1 - y0 + 1 + pad * 2,
    paperW,
    paperH,
    pan: { x0: x0 - pad, y0: y0 - pad, x1: x1 + 1 + pad, y1: y1 + 1 + pad },
  };
}

/** A tier's loot share as the plaques and the legend say it. */
const tierBonus = (/** @type {number} */ ring) =>
  t('cyrodiil.tier.bonus', '+{pct}% loot', { pct: cyrodiilTierPercent(ring) });

/** THE TIERS' MAP'S OWN WORDS, read when they are said (in the language of the moment). */
export const ZONE_MAP_TEXT = Object.freeze({
  hint: () => t('cyrodiil.map.hint', 'drag to pan · scroll to zoom · Esc for the world map'),
  door: () => t('cyrodiil.map.door', 'Open the map of the tiers of Cyrodiil'),
  kicker: () => t('cyrodiil.legend.kicker', 'Tiered lands'),
  title: () => t('cyrodiil.legend.title', 'Cyrodiil'),
  standIn: (/** @type {number} */ ring) =>
    t('cyrodiil.legend.standIn', 'You stand in {numeral} · {tier} - {bonus}', {
      numeral: RING_NUMERALS[ring - 1],
      tier: cyrodiilTierName(ring),
      bonus: tierBonus(ring),
    }),
  standOut: () => t('cyrodiil.legend.standOut', 'You stand outside the tiers'),
  depth: (/** @type {number} */ ring) =>
    ring === 1
      ? t('cyrodiil.legend.depth1', 'the outer quarter')
      : ring === 2
        ? t('cyrodiil.legend.depth2', 'the second quarter in')
        : ring === 3
          ? t('cyrodiil.legend.depth3', 'the third quarter in')
          : t('cyrodiil.legend.depth4', 'the heart'),
  begin: () => t('cyrodiil.legend.begin', 'Begin journey'),
  namesHide: () => t('cyrodiil.legend.namesHide', 'Hide place names'),
  namesShow: () => t('cyrodiil.legend.namesShow', 'Show place names'),
  worldMap: () => t('cyrodiil.legend.worldMap', 'World map'),
});
/** The tiers' laws, as the legend states them. */
export function zoneRules() {
  const fee = (/** @type {number} */ gold) => gold.toLocaleString('en-US');
  return [
    t(
      'cyrodiil.rule.foes',
      'Foes are {low} times as strong in the Borderlands and {high} times in the Heart. Their packs are four times as large. Loot is up to twice as rich.',
      { low: cyrodiilFoeTimes(1), high: cyrodiilFoeTimes(WILD_RINGS) },
    ),
    t('cyrodiil.rule.peace', 'No player can attack you here.'),
    t('cyrodiil.rule.halls', "Each day the map marks elite halls in every tier. Cyrodiil's other dungeons are sealed."),
    t('cyrodiil.rule.giants', 'Two Greater Giants roam every tier. The map shows each one.'),
    t(
      'cyrodiil.rule.travel',
      'A fast journey into a tier costs {low} to {high} gold. You can take one every ten minutes.',
      {
        low: fee(CYRODIIL_TRAVEL_FEES[0]),
        high: fee(CYRODIIL_TRAVEL_FEES[CYRODIIL_TRAVEL_FEES.length - 1]),
      },
    ),
  ];
}

/**
 * THE LEGEND PANEL - `doc`'s element, in the held map's plaque language (enhancedStyle.js .hmwild*): the tiers' name,
 * its four tiers (swatch, numeral, name, share; mine marked), where I stand, its laws, and the way back. `onBack` the
 * World map button's act. Pure DOM: the window mounts it and takes it away.
 */
export function buildZoneLegend(
  doc,
  { ring = 0, onBack = null, names = true, onNames = null, canBegin = false, onBegin = null } = {},
) {
  const el = (tag, cls, text) => {
    const node = doc.createElement(tag);
    if (cls) node.className = cls;
    if (text != null) node.textContent = text;
    return node;
  };
  const root = el('div', 'hmwild');
  root.addEventListener?.('pointerdown', (e) => e.stopPropagation?.());
  root.addEventListener?.('wheel', (e) => e.stopPropagation?.());
  const head = el('div', 'hmwild-head');
  head.append(el('div', 'hmwild-kicker', ZONE_MAP_TEXT.kicker()), el('div', 'hmwild-title', ZONE_MAP_TEXT.title()));
  root.append(head);
  root.append(
    el('div', `hmwild-where${ring ? ' in' : ''}`, ring ? ZONE_MAP_TEXT.standIn(ring) : ZONE_MAP_TEXT.standOut()),
  );
  const list = el('ol', 'hmwild-rings');
  for (let tier = 1; tier <= WILD_RINGS; tier++) {
    const item = el('li', `hmwild-ring${tier === ring ? ' mine' : ''}`);
    const swatch = el('span', 'hmwild-sw');
    // the swatch is the tier AS THE MAP SHOWS IT - its wash laid with multiply on the parchment, its border the shade
    const colours = tierSwatch(tier);
    swatch.style.background = colours.fill;
    swatch.style.borderColor = colours.edge;
    const name = el('span', 'hmwild-rname');
    name.append(el('b', null, RING_NUMERALS[tier - 1]), doc.createTextNode(` ${cyrodiilTierName(tier)}`));
    item.append(
      swatch,
      name,
      el('span', 'hmwild-bonus', tierBonus(tier)),
      el('span', 'hmwild-depth', ZONE_MAP_TEXT.depth(tier)),
    );
    list.append(item);
  }
  root.append(list);
  // the laws scroll in their own box; the buttons stand in a foot that is always in view - Begin journey first
  const rules = el('ul', `hmwild-rules${canBegin ? ' trip' : ''}`);
  for (const line of zoneRules()) rules.append(el('li', null, line));
  root.append(rules);
  const foot = el('div', 'hmwild-foot');
  root.append(foot);
  const button = (/** @type {string[]} */ classes, /** @type {string} */ text, /** @type {() => void} */ act) => {
    const node = el('button', ['act', 'hmwild-back', ...classes].join(' '), text);
    node.type = 'button';
    node.tabIndex = -1;
    node.onpointerdown = (e) => e.preventDefault?.();
    node.onclick = act;
    foot.append(node);
  };
  if (canBegin) button(['hmwild-go'], ZONE_MAP_TEXT.begin(), () => onBegin?.());
  button([], names ? ZONE_MAP_TEXT.namesHide() : ZONE_MAP_TEXT.namesShow(), () => onNames?.());
  button([], ZONE_MAP_TEXT.worldMap(), () => onBack?.());
  return root;
}
