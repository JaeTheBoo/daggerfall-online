// @ts-check
// QUIVER (2026-10-30, Mac: "For the bow, lets add a quiver to the holster"): a bow's quiver on an Eye Of The Beholder
// sprite's back, mine and every walker's, by the Morrowind body's law (systems/weaponSheathing.js WS1): it hangs with
// the bow, stays while the bow is drawn, and holds arrows while its wearer has them (mine the rig's `hasAmmo`, a
// walker's pose `am`). Daggerfall draws no quiver: it is the forge's render of one of our own (tools/sprite-forge/items/
// quiver.py). It hangs by the holster's law (eotbHolster.js hangSpriteHolster) with its own spec.

import { EOTB_FIGURE } from '../../render/auraRing.js';
import { HOLSTER_RETRY_MS } from './eotbHolster.js';
import { QUIVER_PICTURES } from '../../systems/studioArt/forgeOwnPictures.js';
import { fetchForgeRender } from '../../systems/studioArt/forgeRender.js';
import { decodePng } from '../../systems/textureReplacement.js';
import { dfLook } from '../../world/dfLook.js';

/** The bows: SHORT_BOW_TEMPLATE and LONG_BOW_TEMPLATE (literals, as ui/hud/hud.js BOW_TEMPLATES are). */
export const QUIVER_BOWS = Object.freeze([129, 130]);
/** Does this weapon carry a quiver? A bow - the Thunderlock's shot is no arrow. */
export const quiverRidesWith = (item) => QUIVER_BOWS.includes(item?.templateIndex);

/** The quiver's hang (hangSpriteHolster's spec): steeper than the bow, its mouth higher over the shoulder, nearer the
 *  body so the bow lies over it from behind, and `side` toward the body's right - an archer draws over that shoulder. */
export const BACK_QUIVER = Object.freeze({ tilt: 18 * Math.PI / 180, back: 0.12, clear: 0.01, over: 0.3, nudge: 0.03, side: 0.08 });
/** The forge's two quivers (tools/sprite-forge/items/quiver.py), with three arrows standing in it and empty: their
 *  paths under the studio (systems/studioArt/forgeOwnPictures.js). The tube is 28 texels tall in both, the arrows'
 *  fletching ten more. */
export { QUIVER_PICTURES };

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

/** The renderer's archive a quiver is uploaded under (record 0 as drawn, 1 mirrored). */
export const quiverArtArchive = (full) => `eotb-quiver:${full ? 'arrows' : 'empty'}`;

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

/**
 * One layer's two quivers: `ensure(full)` answers `{ archive, w, h, pic }` - with arrows or empty - once the forge's
 * pictures are up, and null until then (and while they are asked again after a failure, HOLSTER_RETRY_MS). Two
 * pictures for the session, each uploaded once and again if the renderer let it go.
 * @param {() => any} getRenderer @param {() => Promise<any>} [loadArt] @param {() => number} [clock]
 */
export function createQuiverArt(getRenderer, loadArt = loadQuiverArt, clock = () => Date.now()) {
  /** @type {any} */ let art = null;   // null unasked | Promise in flight | { arrows, empty } | { failedAt }
  /** @type {any[]} */ const made = [null, null];   // [empty, arrows]
  const upload = (renderer, a) => {
    renderer.uploadTexture(a.archive, 0, { width: a.pic.width, height: a.pic.height, colors: a.pic.colors });
    renderer.uploadTexture(a.archive, 1, { width: a.pic.width, height: a.pic.height, colors: a.pic.mirror });
  };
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
      if (!art || (art.failedAt != null && clock() - art.failedAt >= HOLSTER_RETRY_MS)) ask();
      if (art instanceof Promise || art.failedAt != null) return null;   // nothing painted to stand in meanwhile
      const i = full ? 1 : 0;
      let a = made[i];
      if (!a) {
        const pic = full ? art.arrows : art.empty;
        upload(renderer, (a = made[i] = { archive: quiverArtArchive(full), w: pic.w, h: pic.h, pic }));
      } else if (renderer.textures?.has && !renderer.textures.has(`${a.archive}_0`)) upload(renderer, a);
      return a;
    },
  };
}
