// @ts-check
// A bow's quiver on an Eye Of The Beholder sprite's back, mine and every walker's, by the Morrowind body's law
// (systems/weaponSheathing.js): it hangs with the bow, stays while the bow is drawn, and holds arrows while its wearer
// has them (mine the rig's `hasAmmo`, a walker's pose `am`). Daggerfall draws no quiver. With the forge's art on it is
// the forge's render of one (tools/sprite-forge/items/quiver.py). With it off, or while that render will not load, the
// tube is painted here and its arrows are the Arrow's own picture (TEXTURE.207) stood upright. It hangs by the
// holster's law (eotbHolster.js hangSpriteHolster) with its own spec.

import { EOTB_FIGURE } from '../../render/auraRing.js';
import { uprightWeaponPicture, HOLSTER_RETRY_MS } from './eotbHolster.js';
import { itemIconColor32 } from '../../ui/item/itemIconColor32.js';
import { QUIVER_PICTURES } from '../../systems/studioArt/forgeOwnPictures.js';
import { fetchForgeRender } from '../../systems/studioArt/forgeRender.js';
import { forgeArtOn } from '../../systems/studioArt/studioArt.js';
import { decodePng } from '../../systems/textureReplacement.js';
import { dfLook } from '../../world/dfLook.js';

/** The bows: SHORT_BOW_TEMPLATE and LONG_BOW_TEMPLATE (literals, as ui/hud/hud.js BOW_TEMPLATES are). */
export const QUIVER_BOWS = Object.freeze([129, 130]);
/** The Arrow (net/recipeLaw.js ARROWS_TEMPLATE): the picture the painted quiver's arrows are. */
export const QUIVER_ARROW_TEMPLATE = 131;
/** Does this weapon carry a quiver? A bow - the Thunderlock's shot is no arrow. */
export const quiverRidesWith = (item) => QUIVER_BOWS.includes(item?.templateIndex);

/** The quiver's hang (hangSpriteHolster's spec): steeper than the bow, its mouth higher over the shoulder, nearer the
 *  body so the bow lies over it from behind, and `side` toward the body's right - an archer draws over that shoulder. */
export const BACK_QUIVER = Object.freeze({ tilt: 18 * Math.PI / 180, back: 0.12, clear: 0.01, over: 0.3, nudge: 0.03, side: 0.08 });
/** The forge's two quivers (tools/sprite-forge/items/quiver.py), with three arrows standing in it and empty: their
 *  paths under the studio (systems/studioArt/forgeOwnPictures.js). The tube is 28 texels tall in both, the arrows'
 *  fletching ten more. */
export { QUIVER_PICTURES };

/** The painted tube in the sprites' texels (EOTB_FIGURE.mpp): its width, its height, and how far the fletching stands
 *  over it. */
export const QUIVER_TUBE = Object.freeze({ w: 5, h: 28, rise: 8 });
/** The painted leather: the tube, the rim at its mouth, and the strap band and the base. */
export const QUIVER_LEATHER = Object.freeze({ body: [104, 66, 36], rim: [150, 108, 64], band: [62, 40, 24] });
/** The tube's columns lit as a cylinder, left to right. */
const SHADE = [0.6, 0.85, 1, 0.8, 0.55];
/** The arrows: their columns in the tube and how much higher each stands. */
const ARROW_COLS = [1, 2, 3], ARROW_LIFTS = [0, 2, 1];

/**
 * The painted quiver: the tube, and with `full` three of `arrow` (an upright arrow - uprightWeaponPicture's, its
 * fletching on top) standing out of its mouth. The answer as uprightWeaponPicture's: color32 RGBA, row 0 the bottom,
 * `mirror` the columns reversed, `w` and `h` its quad in metres on a figure the sets' size. Pure.
 */
export function paintedQuiver(arrow, full = true) {
  const tube = QUIVER_TUBE, arrows = full && arrow?.width > 0 && arrow?.height > 0 ? arrow : null;
  const width = tube.w, height = tube.h + (arrows ? tube.rise + Math.max(...ARROW_LIFTS) : 0);
  const out = new Uint8Array(width * height * 4), mirror = new Uint8Array(width * height * 4);
  const put = (x, y, red, green, blue) => {
    if (x < 0 || y < 0 || x >= width || y >= height) return;
    for (const [buf, column] of /** @type {[Uint8Array, number][]} */ ([[out, x], [mirror, width - 1 - x]])) {
      const at = (y * width + column) * 4;
      buf[at] = red; buf[at + 1] = green; buf[at + 2] = blue; buf[at + 3] = 255;
    }
  };
  if (arrows) {
    for (let i = 0; i < ARROW_COLS.length; i++) {
      const top = tube.h + tube.rise + ARROW_LIFTS[i], x0 = ARROW_COLS[i] - Math.floor(arrows.width / 2);
      for (let row = 0; row < arrows.height; row++) {
        const y = top - arrows.height + row;
        if (y < tube.h) continue;   // inside the tube
        for (let col = 0; col < arrows.width; col++) {
          const from = (row * arrows.width + col) * 4;
          if (arrows.colors[from + 3] > 127) put(x0 + col, y, arrows.colors[from], arrows.colors[from + 1], arrows.colors[from + 2]);
        }
      }
    }
  }
  const leather = QUIVER_LEATHER, band = Math.round(tube.h * 0.62);
  for (let y = 0; y < tube.h; y++) {
    const colour = y >= tube.h - 2 ? leather.rim : y === 0 || y === band ? leather.band : leather.body;
    for (let x = 0; x < width; x++) put(x, y, Math.round(colour[0] * SHADE[x]), Math.round(colour[1] * SHADE[x]), Math.round(colour[2] * SHADE[x]));
  }
  return { width, height, colors: out, mirror, w: width * EOTB_FIGURE.mpp, h: height * EOTB_FIGURE.mpp };
}

/**
 * A forge picture (rows top first, RGBA) as the renderer takes it: color32 rows (row 0 the bottom), its `mirror` the
 * columns reversed, `w` and `h` its quad in metres on a figure the sets' size (EOTB_FIGURE.mpp a texel). Pure.
 * @param {{ width: number, height: number, data: ArrayLike<number> }} picture
 */
export function quiverPicture(picture) {
  const W = picture.width, H = picture.height;
  const colors = new Uint8Array(W * H * 4), mirror = new Uint8Array(W * H * 4);
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const from = ((H - 1 - y) * W + x) * 4;
      colors.set(Array.from({ length: 4 }, (_, i) => picture.data[from + i]), (y * W + x) * 4);
      mirror.set(Array.from({ length: 4 }, (_, i) => picture.data[from + i]), (y * W + (W - 1 - x)) * 4);
    }
  return { width: W, height: H, colors, mirror, w: W * EOTB_FIGURE.mpp, h: H * EOTB_FIGURE.mpp };
}

/** The renderer's archive a quiver is uploaded under (record 0 as drawn, 1 mirrored): the forge's, or the painted one's
 *  apart, so a forge picture that lands late never meets a key the painted one holds. */
export const quiverArtArchive = (full, painted = false) => `eotb-quiver:${painted ? 'painted-' : ''}${full ? 'arrows' : 'empty'}`;

/** The default arrow door: the Arrow's own picture, stood upright - or null (none, not in a browser). */
export async function loadQuiverArrow() {
  return uprightWeaponPicture(/** @type {any} */ (await itemIconColor32({ templateIndex: QUIVER_ARROW_TEMPLATE, group: 'Weapons' })));
}

/**
 * The default door: the forge's two quivers off the studio, snapped to the player's palette with no grain as every
 * forge render is, each made the renderer's. The fetch and the decode are handed in, so a test serves them from the
 * tree. @param {{ fetchBytes?: (path: string) => Promise<Uint8Array>, decode?: (bytes: Uint8Array) => Promise<any> }} [io]
 */
export async function loadQuiverArt({ fetchBytes = fetchForgeRender, decode = decodePng } = {}) {
  const load = async (/** @type {string} */ path) => quiverPicture(dfLook(await decode(await fetchBytes(path)), 0, 0));
  const [arrows, empty] = await Promise.all([load(QUIVER_PICTURES.arrows), load(QUIVER_PICTURES.empty)]);
  return { arrows, empty };
}

/** Each face of a quiver's picture up under its archive, as drawn and mirrored. */
function uploadQuiver(renderer, a) {
  renderer.uploadTexture(a.archive, 0, { width: a.pic.width, height: a.pic.height, colors: a.pic.colors });
  renderer.uploadTexture(a.archive, 1, { width: a.pic.width, height: a.pic.height, colors: a.pic.mirror });
}

/**
 * One layer's painted quivers: `ensure(full)` answers `{ archive, w, h, pic }` - with arrows once the arrow's picture
 * is up, the empty tube until then (and while it is asked again after a failure, HOLSTER_RETRY_MS). Two pictures for
 * the session, each uploaded once and again if the renderer let it go.
 * @param {() => any} getRenderer @param {() => Promise<any>} [loadArrow] @param {() => number} [clock]
 */
export function createPaintedQuiverArt(getRenderer, loadArrow = loadQuiverArrow, clock = () => Date.now()) {
  /** @type {any} */ let arrow = null;   // null unasked | Promise in flight | an upright picture | { failedAt }
  /** @type {any[]} */ const made = [null, null];   // [empty, arrows]
  const ask = () => {
    const asked = Promise.resolve().then(() => loadArrow()).then(
      (pic) => { if (arrow === asked) arrow = pic ?? { failedAt: clock() }; },
      () => { if (arrow === asked) arrow = { failedAt: clock() }; });
    arrow = asked;
  };
  return {
    ensure(full) {
      const renderer = getRenderer();
      if (!renderer) return null;
      if (full && !made[1]) {
        if (!arrow || (arrow.failedAt != null && clock() - arrow.failedAt >= HOLSTER_RETRY_MS)) ask();
        if (arrow instanceof Promise || arrow.failedAt != null) full = false;   // the empty tube meanwhile
      }
      const i = full ? 1 : 0;
      let a = made[i];
      if (!a) {
        const pic = paintedQuiver(arrow, full);
        uploadQuiver(renderer, (a = made[i] = { archive: quiverArtArchive(full, true), w: pic.w, h: pic.h, pic }));
      } else if (renderer.textures?.has && !renderer.textures.has(`${a.archive}_0`)) uploadQuiver(renderer, a);
      return a;
    },
  };
}

/**
 * One layer's two quivers: `ensure(full)` answers `{ archive, w, h, pic }` - with arrows or empty. With the forge's art
 * on (`forge`, read as the layer is made), the forge's once up, nothing while they first come, and once they would not
 * load the painted quiver (its arrow from `loadArrow`) while they are asked again after HOLSTER_RETRY_MS. Off, the
 * painted quiver alone. Each picture is uploaded once, and again if the renderer let it go.
 * @param {() => any} getRenderer @param {() => Promise<any>} [loadArt] @param {() => number} [clock]
 * @param {{ forge?: boolean, loadArrow?: () => Promise<any> }} [how] */
export function createQuiverArt(getRenderer, loadArt = loadQuiverArt, clock = () => Date.now(), { forge = forgeArtOn(), loadArrow = loadQuiverArrow } = {}) {
  const painted = createPaintedQuiverArt(getRenderer, loadArrow, clock);
  if (!forge) return painted;
  /** @type {any} */ let art = null;   // null unasked | Promise in flight | { arrows, empty } | { failedAt }
  let failed = false;   // the forge's would not load once: the painted quiver stands in until they do
  /** @type {any[]} */ const made = [null, null];   // [empty, arrows]
  const ask = () => {
    const p = Promise.resolve().then(() => loadArt()).then(
      (pics) => { if (art === p) art = pics?.arrows && pics?.empty ? pics : { failedAt: clock() }; },
      () => { if (art === p) art = { failedAt: clock() }; });
    art = p;
  };
  return {
    ensure(full) {
      const renderer = getRenderer();
      if (!renderer) return null;
      if (art?.failedAt != null) failed = true;
      if (!art || (art.failedAt != null && clock() - art.failedAt >= HOLSTER_RETRY_MS)) ask();
      if (art instanceof Promise || art.failedAt != null) return failed ? painted.ensure(full) : null;   // nothing to stand in at first
      const i = full ? 1 : 0;
      let a = made[i];
      if (!a) {
        const pic = full ? art.arrows : art.empty;
        uploadQuiver(renderer, (a = made[i] = { archive: quiverArtArchive(full), w: pic.w, h: pic.h, pic }));
      } else if (renderer.textures?.has && !renderer.textures.has(`${a.archive}_0`)) uploadQuiver(renderer, a);
      return a;
    },
  };
}
