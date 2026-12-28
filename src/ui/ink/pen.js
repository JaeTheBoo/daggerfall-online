// @ts-check
// The held map's pens: the ink and the parchment every colour on the sheet is mixed from, the zoom bands, a chain's
// stroke under one cull, the roads' pens and a place's glyph. Its imports are light, so the map's workers draw with
// the very pens the page does (mapInkWorker.js). inkMap.js hands these on to the sheets.
import { CLASSIC_ARGB, argbChannels } from '../town/townQuarters.js';

/** @typedef {{ x: number, y: number }} Point */
/** @typedef {{ ox: number, oy: number, scale: number }} View the map pixel at the paper's corner, paper pixels a map pixel */

/** The pen's brown and the paper's cream: every other colour here is one of them at some strength. */
export const INK_RGB = Object.freeze([58, 40, 22]);
/** The parchment's cream. */
export const PARCHMENT_RGB = Object.freeze([238, 222, 190]);
/**
 * `rgba(...)` from a channel triple and an alpha, the one place the string is built.
 * @param {ArrayLike<number>} rgb @param {number} a
 */
export const rgba = (rgb, a) => `rgba(${Math.round(rgb[0])}, ${Math.round(rgb[1])}, ${Math.round(rgb[2])}, ${a})`;
/**
 * Move `from` this far toward `to`, channel by channel.
 * @param {ArrayLike<number>} from @param {ArrayLike<number>} to @param {number} t
 * @returns {number[]}
 */
export const mixRgb = (from, to, t) => [0, 1, 2].map((i) => from[i] + (to[i] - from[i]) * t);

const SHOP_BLUE = argbChannels(CLASSIC_ARGB.shop);
/** The sheet's pens by what they draw. */
export const PEN = Object.freeze({
  line: rgba(INK_RGB, 0.92), // the pen
  soft: rgba(INK_RGB, 0.42), // borders, tracks, minor marks
  relief: rgba(INK_RGB, 0.26), // the high ground's carets
  wash: rgba(INK_RGB, 0.1), // the shore's shade
  name: 'rgba(46, 32, 18, 0.95)', // a place's name
  region: rgba(INK_RGB, 0.55), // a province's name
  select: 'rgba(168, 112, 24, 0.95)', // the chosen mark's ring
  player: 'rgba(120, 28, 20, 0.95)', // the player's own mark
  coords: 'rgba(120, 28, 20, 0.75)', // a bare-pixel destination's cross
  halo: rgba(PARCHMENT_RGB, 0.8), // the parchment, quieted under a glyph or a name
  vendor: rgba([SHOP_BLUE.r, SHOP_BLUE.g, SHOP_BLUE.b], 0.95), // a player's trader's house, in classic's shop blue
});

/**
 * A stroked glyph's line, paper pixels. The parchment is painted with cracks of nearly the pen's own hue, so each
 * glyph and name is drawn twice: a wide pass in `halo` that quiets the paper under it, then the ink.
 */
export const GLYPH_PEN = 1.5;
/**
 * How far the halo stands out past the ink it carries, paper pixels. A stroke centred on a path stands out half its
 * width, so whoever draws a halo adds twice this to the width of the ink.
 */
export const HALO_PEN = 1.6;

/** `scale` at which each band begins, in paper pixels per map pixel. */
export const ZOOM_BANDS = Object.freeze([
  Object.freeze({ name: 'far', min: 0 }),
  Object.freeze({ name: 'mid', min: 2.4 }),
  Object.freeze({ name: 'near', min: 5.5 }),
]);
/**
 * The band a scale is in: what the sheet inks at that zoom.
 * @param {number} scale
 */
export function zoomBand(scale) {
  let band = ZOOM_BANDS[0].name;
  for (const b of ZOOM_BANDS) if (scale >= b.min) band = b.name;
  return band;
}

/** How wide a track is at far, paper pixels: a hair, so the web of them reads and no dash of it does. */
export const FAR_TRACK_PEN = 0.6;
/** The order the roads and the tracks are laid in: the tracks over the roads. */
export const PATH_KINDS = Object.freeze(/** @type {const} */ (['roads', 'tracks']));
/**
 * A kind's pen at a band: the roads 1 at far and 1.5 in, the tracks a hair at far and dotted in.
 * @param {'roads' | 'tracks'} kind @param {string} band
 * @returns {{ width: number, style: string, dash: ?number[] }}
 */
export function pathPen(kind, band) {
  if (kind === 'roads') return { width: band === 'far' ? 1 : 1.5, style: PEN.line, dash: null };
  return band === 'far'
    ? { width: FAR_TRACK_PEN, style: PEN.soft, dash: null }
    : { width: 1, style: PEN.soft, dash: [2, 3] };
}
/**
 * The roads and the tracks onto the sheet through a pen (penOf's `stroke`), each under its filter (true hides). One
 * law for the Bay and the land past it.
 * @param {(chains: Point[][], width: number, style: string, dash?: ?number[]) => void} stroke
 * @param {{ roads?: Point[][], tracks?: Point[][] }} chains @param {string} band
 * @param {{ roads?: boolean, tracks?: boolean }} [filters]
 */
export function strokePaths(stroke, { roads = [], tracks = [] }, band, filters = {}) {
  for (const kind of PATH_KINDS) {
    if (filters[kind]) continue;
    const pen = pathPen(kind, band);
    stroke(kind === 'roads' ? roads : tracks, pen.width, pen.style, pen.dash);
  }
}
/**
 * An `rgba(...)` pen as its solid colour and its alpha. A translucent pass laid solid on a scratch canvas a step at a
 * time, then down whole at the alpha, reads as one stroke: its overlaps are never laid twice.
 * @param {string} style @returns {{ solid: string, alpha: number }}
 */
export function penSolid(style) {
  const m = /^rgba\(\s*([\d.]+),\s*([\d.]+),\s*([\d.]+),\s*([\d.]+)\s*\)$/.exec(style);
  return m ? { solid: `rgb(${m[1]}, ${m[2]}, ${m[3]})`, alpha: Number(m[4]) } : { solid: style, alpha: 1 };
}

/**
 * A map point in paper pixels.
 * @param {View} view @param {number} x @param {number} y @returns {[number, number]}
 */
export const toPaper = (view, x, y) => [(x - view.ox) * view.scale, (y - view.oy) * view.scale];

/** How far past the paper a chain is still drawn, map pixels: the canvas clips the rest. */
const STROKE_PAD = 8;
/** The points a chain has at least for its box to be kept: under it a point's own test is as cheap. */
const BOXED_CHAIN_POINTS = 16;
/** @typedef {{ x0: number, y0: number, x1: number, y1: number }} Box */
/** Each long chain's box, by the chain: a chain handed to a pen is never written again. @type {WeakMap<Point[], Box>} */
const _chainBoxes = new WeakMap();
/** @param {Point[]} chain @returns {Box} */
function chainBox(chain) {
  const kept = _chainBoxes.get(chain);
  if (kept) return kept;
  const box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (const { x, y } of chain) {
    if (x < box.x0) box.x0 = x;
    if (y < box.y0) box.y0 = y;
    if (x > box.x1) box.x1 = x;
    if (y > box.y1) box.y1 = y;
  }
  _chainBoxes.set(chain, box);
  return box;
}
/** Whether a box and the padded paper meet. @param {Box} box @param {Box} paper */
const boxesMeet = (box, paper) => box.x1 >= paper.x0 && box.x0 <= paper.x1 && box.y1 >= paper.y0 && box.y0 <= paper.y1;
/** Whether the segment a-b might cross the padded paper: their boxes meet. @param {Box} paper @param {Point} a @param {Point} b */
const segmentMeets = (paper, a, b) =>
  Math.max(a.x, b.x) >= paper.x0 &&
  Math.min(a.x, b.x) <= paper.x1 &&
  Math.max(a.y, b.y) >= paper.y0 &&
  Math.min(a.y, b.y) <= paper.y1;
/** Whether a point is on the padded paper. @param {Box} paper @param {Point} point */
const isOnPaper = (paper, point) =>
  point.x >= paper.x0 && point.y >= paper.y0 && point.x <= paper.x1 && point.y <= paper.y1;

/**
 * One chain into the canvas's open path, culled a segment at a time: a long straight run whose ends are both off the
 * paper still crosses it, and a chain leaving the view runs to the paper's edge instead of lifting the pen at its last
 * visible point. A chain whose whole box misses the paper is passed over unread.
 * @param {any} ctx @param {View} view @param {Box} paper @param {Point[]} chain
 */
function addChain(ctx, view, paper, chain) {
  if (chain.length >= BOXED_CHAIN_POINTS && !boxesMeet(chainBox(chain), paper)) return;
  let isPenDown = false;
  for (let i = 0; i < chain.length; i++) {
    const point = chain[i];
    const isDrawn =
      isOnPaper(paper, point) ||
      (i > 0 && segmentMeets(paper, chain[i - 1], point)) ||
      (i + 1 < chain.length && segmentMeets(paper, point, chain[i + 1]));
    if (!isDrawn) {
      isPenDown = false;
      continue;
    }
    const x = (point.x - view.ox) * view.scale,
      y = (point.y - view.oy) * view.scale;
    if (isPenDown) ctx.lineTo(x, y);
    else ctx.moveTo(x, y);
    isPenDown = true;
  }
}

/**
 * The visible test and the chain stroke every layer of the sheet shares: one pen, one cull.
 * @param {any} ctx @param {View} view @param {number} paperW @param {number} paperH
 */
export function penOf(ctx, view, paperW, paperH) {
  const right = view.ox + paperW / view.scale,
    bottom = view.oy + paperH / view.scale;
  const paper = {
    x0: view.ox - STROKE_PAD,
    y0: view.oy - STROKE_PAD,
    x1: right + STROKE_PAD,
    y1: bottom + STROKE_PAD,
  };
  return {
    /** Whether a map point is on the paper, `pad` map pixels round it. */
    visible: (/** @type {number} */ x, /** @type {number} */ y, pad = 2) =>
      x >= view.ox - pad && y >= view.oy - pad && x <= right + pad && y <= bottom + pad,
    /** Chains as one stroke. */
    stroke: (
      /** @type {Iterable<Point[]>} */ chains,
      /** @type {number} */ width,
      /** @type {string} */ style,
      /** @type {?number[]} */ dash = null,
    ) => {
      ctx.lineWidth = width;
      ctx.strokeStyle = style;
      ctx.setLineDash(dash ?? []);
      ctx.beginPath();
      for (const chain of chains) addChain(ctx, view, paper, chain);
      ctx.stroke();
      ctx.setLineDash([]);
    },
  };
}

/**
 * One glyph a kind, at paper (x, y). `halo` draws the same shape fattened in the parchment's light, so the ink pass
 * lands on quiet paper; the filled kinds are stroked too on that pass, or their halo would sit inside them. `ink` is the
 * kind's own where the sheet has a palette; the halo is always the paper's.
 * @param {any} ctx @param {string} kind @param {number} x @param {number} y @param {boolean} [halo] @param {string} [ink]
 */
export function paintGlyph(ctx, kind, x, y, halo = false, ink = PEN.line) {
  ctx.strokeStyle = halo ? PEN.halo : ink;
  ctx.fillStyle = halo ? PEN.halo : ink;
  ctx.lineWidth = halo ? GLYPH_PEN + 2 * HALO_PEN : GLYPH_PEN;
  const solid = () => {
    ctx.fill();
    if (halo) ctx.stroke();
  };
  ctx.beginPath();
  switch (kind) {
    case 'city':
      ctx.arc(x, y, 3.2, 0, Math.PI * 2);
      solid();
      ctx.beginPath();
      ctx.arc(x, y, 6, 0, Math.PI * 2);
      ctx.stroke();
      return;
    case 'hamlet':
      ctx.arc(x, y, 3, 0, Math.PI * 2);
      solid();
      return;
    case 'village':
      ctx.arc(x, y, 2.2, 0, Math.PI * 2);
      solid();
      return;
    case 'temple':
      ctx.moveTo(x, y - 5);
      ctx.lineTo(x, y + 4);
      ctx.moveTo(x - 3, y - 2);
      ctx.lineTo(x + 3, y - 2);
      ctx.stroke();
      return;
    case 'cult':
      ctx.moveTo(x, y - 4);
      ctx.lineTo(x + 4, y);
      ctx.lineTo(x, y + 4);
      ctx.lineTo(x - 4, y);
      ctx.closePath();
      ctx.stroke();
      return;
    case 'dungeon':
      ctx.moveTo(x, y - 4.5);
      ctx.lineTo(x + 4, y + 3);
      ctx.lineTo(x - 4, y + 3);
      ctx.closePath();
      ctx.stroke();
      return;
    case 'hall': {
      // an arched door in its frame, on the dungeon's own footprint: its leaf filled light, two planks and a ring
      const w = 3.4,
        top = y - 1.2,
        base = y + 4.2;
      const arch = () => {
        ctx.beginPath();
        ctx.moveTo(x - w, base);
        ctx.lineTo(x - w, top);
        ctx.arc(x, top, w, Math.PI, 0);
        ctx.lineTo(x + w, base);
        ctx.closePath();
      };
      arch();
      if (halo) {
        ctx.fill();
        ctx.stroke();
        return;
      }
      ctx.save();
      ctx.globalAlpha = 0.28;
      ctx.fill();
      ctx.restore();
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(x - w * 0.36, top - w * 0.55);
      ctx.lineTo(x - w * 0.36, base);
      ctx.moveTo(x + w * 0.36, top - w * 0.55);
      ctx.lineTo(x + w * 0.36, base);
      ctx.save();
      ctx.lineWidth = Math.max(0.8, GLYPH_PEN * 0.6);
      ctx.stroke();
      ctx.restore();
      ctx.beginPath();
      ctx.arc(x + w * 0.62, y + 1.6, 0.75, 0, Math.PI * 2);
      ctx.fill();
      ctx.beginPath();
      ctx.moveTo(x - w - 1.1, base + 0.2);
      ctx.lineTo(x + w + 1.1, base + 0.2);
      ctx.stroke(); // the sill
      return;
    }
    case 'graveyard':
      ctx.moveTo(x - 3, y - 3);
      ctx.lineTo(x + 3, y + 3);
      ctx.moveTo(x + 3, y - 3);
      ctx.lineTo(x - 3, y + 3);
      ctx.stroke();
      return;
    case 'coven':
      for (let i = 0; i < 5; i++) {
        const a = -Math.PI / 2 + (i * 4 * Math.PI) / 5;
        const px = x + Math.cos(a) * 4.5,
          py = y + Math.sin(a) * 4.5;
        if (i === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.closePath();
      ctx.stroke();
      return;
    case 'tavern':
      ctx.rect(x - 2.5, y - 2.5, 5, 5);
      solid();
      return;
    default: // home
      ctx.rect(x - 2.5, y - 2.5, 5, 5);
      ctx.stroke();
  }
}
