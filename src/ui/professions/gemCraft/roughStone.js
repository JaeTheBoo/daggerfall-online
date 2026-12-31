// @ts-check
// The surface of a rough stone, from the found picture: how light each of its pixels is, for a gem's colours to be laid
// on. The grinding and the chipping both draw it.
import { fetchSiteArt } from '../../../systems/siteArt.js';
import { decodePng } from '../../../systems/textureReplacement.js';

const ROUGH_STONE_URL = 'art/grinding/rough-stone.png';

/** The surface: its side, and each pixel's tone from 0 to 1. @typedef {{ side: number, tones: Float32Array }} RoughSurface */
/** @type {RoughSurface | null} */
let surface = null;
/** @type {Promise<void> | null} */
let load = null;

/** Reads the picture, once. A stone is drawn in flat colours until it lands, or where it never does. */
export function loadRoughStone() {
  load ??= (async () => {
    try {
      const picture = await decodePng(await fetchSiteArt(ROUGH_STONE_URL));
      const tones = Float32Array.from(
        { length: picture.width * picture.height },
        (_, index) => picture.data[index * 4],
      );
      const lightest = Math.max(1, ...tones);
      surface = { side: picture.width, tones: tones.map((tone) => tone / lightest) };
    } catch {
      load = null; // asked again at the next stone
    }
  })();
  return load;
}

/** The surface, or null before it lands. */
export const roughSurface = () => surface;
