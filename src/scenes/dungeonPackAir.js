// @ts-check
// What a whole dungeon of a pack has round it: the music and the sky its maker gave it (its location's `pack`,
// src/world/dungeonPacks/packDraw.js). A dungeon with neither has Daggerfall's songs and Daggerfall's dark.
import { PanoramaSky } from '../render/panoramaSky.js';
import { packOfNumber } from '../world/dungeonPacks/openPacks.js';
import { fetchPackFile } from './dungeonPacksPage.js';

/** @typedef {import('../world/dungeonPacks/packDraw.js').LocationPack} LocationPack */

/** The URL of a file of the pack a location is of, or null. @param {?LocationPack | undefined} pack @param {?string | undefined} file */
const fileUrl = (pack, file) => (file ? (packOfNumber(pack?.number)?.url(file) ?? null) : null);

/**
 * The music of a pack's dungeon, which holds the music service while the player is in it, as the game's other scores do:
 * its own file, looped, or the Daggerfall song it names. Let go by a fade, and the director goes on with its own.
 * @param {{ music: any, place: () => any }} deps `place` the dungeon's location, null anywhere else
 */
export function createPackScore({ music, place }) {
  let held = false;
  const wanted = () => {
    const pack = /** @type {?LocationPack | undefined} */ (place()?.pack);
    const url = fileUrl(pack, pack?.music);
    if (!url) return pack?.song ?? null;
    const name = `pack:${url}`;
    return music.registerTrack(name, () => fetchPackFile(url)) ? name : (pack?.song ?? null);
  };
  return {
    /** One frame. Whether the pack holds the music. */
    frame() {
      const want = wanted();
      if (want) music.playSong(want);
      else if (held) music.fadeOut();
      held = want != null;
      return held;
    },
  };
}

/** @typedef {{ pass: ?PanoramaSky, url: ?string }} HeldSky */
/** @type {WeakMap<object, HeldSky>} per renderer: its pass, and the picture it shows or waits for */
const _skies = new WeakMap();

/** Fetches a picture for a pass, no larger than the graphics card takes. @param {HeldSky} sky @param {string} url */
async function fetchSky(sky, url) {
  const { pass } = sky;
  if (!pass) return;
  try {
    let image = await createImageBitmap(new Blob([/** @type {any} */ (await fetchPackFile(url))]));
    const most = pass.gl.getParameter(pass.gl.MAX_TEXTURE_SIZE);
    if (image.width > most) image = await createImageBitmap(image, { resizeWidth: most, resizeHeight: Math.round((image.height * most) / image.width) });
    if (sky.url === url) pass.hold(image);
    image.close();
  } catch (error) {
    console.warn(`[dungeon packs] the sky ${url} would not load:`, error);
  }
}

/** @param {any} gl */
function skyPass(gl) {
  try {
    return new PanoramaSky(gl);
  } catch (error) {
    console.warn('[dungeon packs] skies would not build:', error);
    return null;
  }
}

/**
 * Draws a pack dungeon's sky behind it: after its walls, before its flats. Nothing for a dungeon with none, or while its
 * picture is on the way.
 * @param {any} renderer @param {any} location the dungeon's @param {Float32Array} proj @param {Float32Array} view
 */
export function drawPackSky(renderer, location, proj, view) {
  const url = fileUrl(location?.pack, location?.pack?.sky);
  let sky = _skies.get(renderer);
  if (!url && !sky?.url) return;
  if (!sky) _skies.set(renderer, (sky = { pass: skyPass(renderer.gl), url: null }));
  if (sky.url !== url) {
    sky.url = url;
    sky.pass?.hold(null);
    if (url) void fetchSky(sky, url);
    renderer.markForeignPass();
  }
  if (sky.pass?.draw(proj, view)) renderer.markForeignPass();
}
