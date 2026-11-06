// The held map's forged pictures (tools/sprite-forge/fpheld.py): our own hands holding the sheet, rendered by the
// first-person forge on the painting's grid, so the paper and the thumbs stand where ui/heldMap.js measured them. The
// sheet alone paints the stage under the ink; the hands, a strip of frames of their hold's loop, are drawn over the
// ink a frame at a time, so a thumb lifts and taps and the fingers shift their grip. The painting stands in until both
// have landed, and for good if either will not load.
import { APP_ROOT } from '../systems/appRoot.js';

const at = (name) => new URL(`art/${name}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href;
/** The sheet alone, at the painting's size. */
export const HELD_MAP_SHEET_URL = at('held-map-forge-sheet.png');
/** The hands' frames side by side, each on the painting's grid. */
export const HELD_MAP_HANDS_URL = at('held-map-forge-hands.png');
/** The painting's texels are this many of its pixels: a frame is drawn this many times its size. */
export const HELD_GRID = 6;
/** A hands' frame's width on the grid: the painting's width over the grid. */
export const HAND_FRAME_W = 274;
/** The hold's frames a second (fpheld.py HOLD_FPS). */
export const HOLD_FPS = 8;

/**
 * Load both forged pictures and call `wear(sheet, hands)` once both have landed - never if either fails, so the
 * painting stays. Gives back the two loaders.
 * @param {(sheet: any, hands: any) => void} wear
 * @param {() => any} [make] a new image loader (an <img>)
 */
export function loadForgedHeldMap(wear, make = () => globalThis.document?.createElement?.('img')) {
  const urls = [HELD_MAP_SHEET_URL, HELD_MAP_HANDS_URL];
  const pics = urls.map(() => make());
  if (pics.some((p) => !p)) return pics;
  let landed = 0, failed = false;
  pics.forEach((p, i) => {
    p.alt = '';
    p.onload = () => { if (++landed === pics.length && !failed) wear(pics[0], pics[1]); };   // before the source
    p.onerror = () => { failed = true; };
    p.src = urls[i];
  });
  return pics;
}

/** The hands' hold on the hands' canvas: a frame of the strip at a time, its texels kept hard. */
export class ForgedHands {
  /**
   * @param {any} strip the hands' frames side by side (an image)
   * @param {any} canvas the hands' canvas
   * @param {number} w the painting's width
   * @param {number} h and its height
   */
  constructor(strip, canvas, w, h) {
    this.strip = strip;
    this.canvas = canvas;
    this.w = w;
    this.h = h;
    this.frames = Math.max(1, Math.floor((strip.naturalWidth || strip.width || 0) / HAND_FRAME_W));
    this.frame = -1;
    this.t = 0;
    canvas.width = w;
    canvas.height = h;
    this.draw(0);
  }

  /** Draw frame `k` over a clear canvas. False where there is no 2D context to draw with. */
  draw(k, ctx = this.canvas.getContext?.('2d'), clear = true) {
    if (!ctx) return false;
    const fh = this.strip.naturalHeight || this.strip.height || 0;
    if (clear) ctx.clearRect(0, 0, this.w, this.h);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(this.strip, k * HAND_FRAME_W, 0, HAND_FRAME_W, fh, 0, 0, HAND_FRAME_W * HELD_GRID, fh * HELD_GRID);
    this.frame = k;
    return true;
  }

  /** The hold moves on by `dt` seconds; the frame is drawn again only when it changes. Gives back the frame. */
  tick(dt) {
    this.t += dt;
    const k = Math.floor(this.t * HOLD_FPS) % this.frames;
    if (k !== this.frame) this.draw(k);
    return k;
  }

  /**
   * Each zone's thumb over every frame at once (`box`, heldMap.js thumbBox), so the ink keeps clear of a thumb wherever
   * the hold takes it. Null where there is no canvas to read them from.
   * @param {Array<{x0: number, x1: number, y0: number, y1: number}>} zones
   * @param {(data: any, zw: number, zh: number, x0: number, y0: number, sw: number, sh: number) => any} box
   * @param {() => any} [make] a new canvas
   */
  boxes(zones, box, make = () => globalThis.document?.createElement?.('canvas')) {
    const off = make();
    const ctx = off?.getContext?.('2d', { willReadFrequently: true });
    if (!ctx) return null;
    off.width = this.w;
    off.height = this.h;
    const shown = this.frame;
    for (let k = 0; k < this.frames; k++) this.draw(k, ctx, false);
    this.frame = shown;
    return zones.map((z) => {
      const x0 = Math.floor(z.x0 * this.w), y0 = Math.floor(z.y0 * this.h);
      const zw = Math.ceil((z.x1 - z.x0) * this.w), zh = Math.ceil((z.y1 - z.y0) * this.h);
      return box(ctx.getImageData(x0, y0, zw, zh).data, zw, zh, x0, y0, this.w, this.h);
    });
  }
}
