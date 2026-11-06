// The held map's forged pictures (tools/sprite-forge/fpheld.py): our own
// hands holding the sheet, rendered by the first-person forge at the painting's size and in its places, so the paper
// and the thumbs stand where ui/heldMap.js measured them. The whole picture paints the sheet under the ink; the hands'
// layer is the hands alone, cut where the paper lies nearer the eye, so it lies over the ink with no colour key. The
// painting stands in until both have landed, and for good if either will not load.
import { APP_ROOT } from '../systems/appRoot.js';

const at = (name) => new URL(`art/${name}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href;
/** The whole picture: the sheet and the hands. */
export const HELD_MAP_FORGE_URL = at('held-map-forge.png');
/** The hands alone, over the ink. */
export const HELD_MAP_HANDS_URL = at('held-map-forge-hands.png');

/**
 * Load both forged pictures and call `wear(picture, hands)` once both have landed - never if either fails, so the
 * painting stays. Gives back the two loaders.
 * @param {(picture: any, hands: any) => void} wear
 * @param {() => any} [make] a new image loader (an <img>)
 */
export function loadForgedHeldMap(wear, make = () => globalThis.document?.createElement?.('img')) {
  const urls = [HELD_MAP_FORGE_URL, HELD_MAP_HANDS_URL];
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
