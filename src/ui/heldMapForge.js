// The held map's forged pictures (tools/sprite-forge/fpheld.py): our own hands holding the sheet, rendered by the
// first-person forge on the painting's grid, so the paper and the thumbs stand where ui/heldMap.js measured them. The
// sheet alone paints the stage under the ink; the hands are drawn over the ink, still most of the time, now and then
// one of them stirring - a thumb shifting on the paper, the fingers re-gripping. The painting stands in until both
// have landed, and for good if either will not load, with the forge's art off, or over the player's own painting.
// The hands wear the gauntlets worn: a set's hold, snapped to the player's palette and dyed as the fists' gauntlets
// are, else the bare hold, never a mix.
import { APP_ROOT } from '../systems/appRoot.js';
import { forgeArtOn } from '../systems/studioArt/studioArt.js';
import { playerPictureUrl, HELD_MAP_PICTURE } from '../systems/replacements/playerPictures.js';
import { snapForgeFrame } from '../combat/forgeFrames.js';
import { frameToColor32 } from '../combat/fpsWeapon.js';
import { fistRecordLook } from '../combat/fistArmour.js';

const at = (name) => new URL(`art/${name}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href;
/** The sheet alone, at the painting's size. */
export const HELD_MAP_SHEET_URL = at('held-map-forge-sheet.png');
/** The hands' frames side by side, each on the painting's grid. */
export const HELD_MAP_HANDS_URL = at('held-map-forge-hands.png');
/** The hold in an armour set's gauntlets (tools/sprite-forge/fpheld.py `--sets`; fistArmour.js armourSetOf's names). */
export const heldMapHandsUrl = (set = null) => (set ? at(`held-map-forge-hands-${set}.png`) : HELD_MAP_HANDS_URL);
/** The painting's texels are this many of its pixels: a frame is drawn this many times its size. */
export const HELD_GRID = 6;
/** A hands' frame's width on the grid: the painting's width over the grid. */
export const HAND_FRAME_W = 274;
/** The hold's frames a second (fpheld.py HOLD_FPS). */
export const HOLD_FPS = 8;
/** The strip's clips, [first frame, frames]: the left hand's stir, then the right's (fpheld.py HOLD_CLIPS). Frame 0 is
 *  the hands at rest. */
export const HOLD_CLIPS = Object.freeze([Object.freeze([1, 8]), Object.freeze([9, 8])]);
/** How long the hands rest between stirs, seconds: a while, never the same twice. */
export const HOLD_REST = Object.freeze([6, 14]);

/**
 * Whether the held map wears the forge's pictures: only with the forge's art on, and never over the player's own
 * painting of the held map (the Replacements pane). Read as the window is built.
 * @param {{ on?: () => boolean, own?: () => boolean }} [doors]
 */
export const heldMapForgeOn = ({ on = forgeArtOn, own = () => !!playerPictureUrl(HELD_MAP_PICTURE) } = {}) => on() && !own();

/** What the hands holding the map wear, told once a frame by the weapon rig, which holds the player and the palette:
 *  the gauntlets (fistArmour.js fistArmourOf) and the player's palette. One player, one pair of hands. */
let worn = { armour: null, palette: null };
/** @param {{ armour?: any, palette?: any }} [hands] */
export function tellHeldMapHands({ armour = null, palette = null } = {}) {
  worn = { armour, palette };
}
/** The hands' look as the loader takes it: the gauntlets' set and dye (fistRecordLook) and the palette to dye in;
 *  nothing to wear without either. @param {{ armour?: any, palette?: any }} [hands] */
export function heldMapHandsLook({ armour, palette } = worn) {
  const look = armour && palette ? fistRecordLook(armour, 0) : null;   // a punch's record: the gauntlets'
  return look ? { look, palette } : {};
}

/** A set's hold, its texels snapped to the player's palette and dyed by the gauntlets (`dye`, null none), as the fists'
 *  gauntlets are: RGBA, clear where the hold is. @param {{ width: number, height: number, data: any }} pic */
export function dyedPixels(pic, palette, dye) {
  const { colors } = frameToColor32(snapForgeFrame(/** @type {any} */ (pic), palette), palette, dye);
  return new Uint8ClampedArray(colors.buffer);
}

/** A set's hold drawn dyed on a canvas of its own (an <img> in, a <canvas> out), or null with no 2D context to read it
 *  or a picture it may not read. @param {any} strip @param {any} palette @param {number | null} dye
 *  @param {() => any} [make] a new canvas */
export function dyedStrip(strip, palette, dye, make = () => globalThis.document?.createElement?.('canvas')) {
  const width = strip.naturalWidth || strip.width || 0, height = strip.naturalHeight || strip.height || 0;
  const canvas = width && height ? make() : null;
  const ctx = canvas?.getContext?.('2d', { willReadFrequently: true });
  if (!ctx) return null;
  canvas.width = width;
  canvas.height = height;
  try {
    ctx.drawImage(strip, 0, 0);
    const pixels = ctx.getImageData(0, 0, width, height);
    pixels.data.set(dyedPixels({ width, height, data: pixels.data }, palette, dye));
    ctx.putImageData(pixels, 0, 0);
  } catch {
    return null;
  }
  return canvas;
}

/**
 * Load both forged pictures and call `wear(sheet, hands)` once both have landed - never if either fails, so the
 * painting stays. In gauntlets (`look`, heldMapHandsLook's) the hands are the set's hold, dyed (`paint`); where it will
 * not load or cannot be dyed, the bare hold. Gives back the two loaders.
 * @param {(sheet: any, hands: any) => void} wear
 * @param {() => any} [make] a new image loader (an <img>)
 * @param {{ look?: any, palette?: any, paint?: (strip: any, palette: any, dye: number | null) => any }} [hands]
 */
export function loadForgedHeldMap(wear, make = () => globalThis.document?.createElement?.('img'), { look = null, palette = null, paint = dyedStrip } = {}) {
  const pics = [make(), make()];
  if (pics.some((picture) => !picture)) return pics;
  const [sheet, hands] = pics;
  let set = look?.set && palette ? look.set : null;
  let landed = 0, failed = false, strip = null;
  const done = () => { if (++landed === pics.length && !failed) wear(sheet, strip); };
  const bare = () => { set = null; hands.src = HELD_MAP_HANDS_URL; };   // the set's will not do: the bare hold, whole
  sheet.alt = hands.alt = '';
  sheet.onload = done;   // each handler before its source
  sheet.onerror = () => { failed = true; };
  hands.onload = () => {
    strip = set ? paint(hands, palette, look.dye ?? null) : hands;
    if (strip) done();
    else bare();
  };
  hands.onerror = () => { if (set) bare(); else failed = true; };
  sheet.src = HELD_MAP_SHEET_URL;
  hands.src = heldMapHandsUrl(set);
  return pics;
}

/** The hands' hold on the hands' canvas: a frame of the strip at a time, its texels kept hard. */
export class ForgedHands {
  /**
   * @param {any} strip the hands' frames side by side (an image)
   * @param {any} canvas the hands' canvas
   * @param {number} w the painting's width
   * @param {number} h and its height
   * @param {() => number} [rng] 0 to 1: which hand stirs, and how long the hands rest first
   */
  constructor(strip, canvas, w, height, rng = Math.random) {
    this.strip = strip;
    this.canvas = canvas;
    this.w = w;
    this.h = height;
    this.rng = rng;
    this.frames = Math.max(1, Math.floor((strip.naturalWidth || strip.width || 0) / HAND_FRAME_W));
    this.frame = -1;
    this.t = 0;
    this.clip = null;
    this.next = this._rest();
    canvas.width = w;
    canvas.height = height;
    this.draw(0);
  }

  /** When the next stir comes, from now. */
  _rest() {
    return this.t + HOLD_REST[0] + this.rng() * (HOLD_REST[1] - HOLD_REST[0]);
  }

  /** Draw frame `k` over a clear canvas. False where there is no 2D context to draw with. */
  draw(k, ctx = this.canvas.getContext?.('2d'), clear = true) {
    if (!ctx) return false;
    const frameHeight = this.strip.naturalHeight || this.strip.height || 0;
    if (clear) ctx.clearRect(0, 0, this.w, this.h);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(this.strip, k * HAND_FRAME_W, 0, HAND_FRAME_W, frameHeight, 0, 0, HAND_FRAME_W * HELD_GRID, frameHeight * HELD_GRID);
    this.frame = k;
    return true;
  }

  /** The hold moves on by `dt` seconds: at rest until its time, then one hand's clip once, then at rest again. The
   *  frame is drawn again only when it changes. Gives back the frame. */
  tick(dt) {
    this.t += dt;
    if (!this.clip && this.t >= this.next) {
      const have = HOLD_CLIPS.filter(([first, n]) => first + n <= this.frames);
      if (have.length) this.clip = { at: this.t, frames: have[Math.min(have.length - 1, Math.floor(this.rng() * have.length))] };
      else this.next = Infinity;
    }
    let k = 0;
    if (this.clip) {
      const i = Math.floor((this.t - this.clip.at) * HOLD_FPS);
      if (i < this.clip.frames[1]) k = this.clip.frames[0] + i;
      else { this.clip = null; this.next = this._rest(); }
    }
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
      const zoneWidth = Math.ceil((z.x1 - z.x0) * this.w), zoneHeight = Math.ceil((z.y1 - z.y0) * this.h);
      return box(ctx.getImageData(x0, y0, zoneWidth, zoneHeight).data, zoneWidth, zoneHeight, x0, y0, this.w, this.h);
    });
  }
}
