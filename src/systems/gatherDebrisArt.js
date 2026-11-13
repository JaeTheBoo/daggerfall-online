// @ts-check
// THE GATHERING'S OWN DEBRIS: the small pictures the tools leave in the world as they work - the cut an axe opens in a
// trunk, the chips it throws, the logs and the leafy branches a felled tree breaks into and the dust it raises, the
// leaves a sickle scatters and the finds that lie under a patch for the Basket. Each is the sprite forge's render of a
// model of its own (tools/sprite-forge/items/gather.py), a record of an archive that exists only as this art, fetched
// the first time it is asked for. A billboard stretches its picture to GATHER_ART_SIZE's metres, so each render keeps
// the canvas whose aspect is its size's.
import { addVendorTextures } from './textureReplacement.js';
import { forgeStandIn } from './studioArt/forgeRender.js';

/** The archive the pictures stand in, past every archive Daggerfall and the port's other art use. */
export const GATHER_ART_ARCHIVE = 56800;
/** Each picture's record. */
export const GATHER_ART = Object.freeze({
  notch: 0,
  chip: 1,
  log: 2,
  leaves: 3,
  twig: 4,
  dust: 5,
  mushrooms: 6,
  eggs: 7,
  berries: 8,
  herbBits: 9,
});
/** How big each stands in the world, metres. */
export const GATHER_ART_SIZE = Object.freeze({
  notch: Object.freeze({ w: 0.26, h: 0.18 }),
  chip: Object.freeze({ w: 0.09, h: 0.06 }),
  log: Object.freeze({ w: 1.15, h: 0.42 }),
  leaves: Object.freeze({ w: 0.95, h: 0.7 }),
  twig: Object.freeze({ w: 0.7, h: 0.3 }),
  dust: Object.freeze({ w: 1.6, h: 1.1 }),
  mushrooms: Object.freeze({ w: 0.3, h: 0.22 }),
  eggs: Object.freeze({ w: 0.3, h: 0.18 }),
  berries: Object.freeze({ w: 0.3, h: 0.24 }),
  herbBits: Object.freeze({ w: 0.12, h: 0.08 }),
});
/** The finds the Basket's search may turn up, as pictures: one is drawn for each spot, by the patch. */
export const FIND_RECORDS = Object.freeze([GATHER_ART.mushrooms, GATHER_ART.eggs, GATHER_ART.berries]);

/** A record's render, its path under the studio. @param {number} record */
export const gatherArtPath = (record) => `forge/gather/${GATHER_ART_ARCHIVE}_${record}-0.png`;

let _registered = false;
/**
 * Register the pictures once, as the archive's stand-ins, each cut by its alpha as a flat is. Answers how many took.
 * `fetchBytes` is the test's seam: it serves the renders from the tree.
 * @param {(entries: any[]) => number} [addTextures] @param {(path: string) => Promise<Uint8Array>} [fetchBytes]
 */
export function registerGatherArt(addTextures = addVendorTextures, fetchBytes = undefined) {
  if (_registered || typeof addTextures !== 'function') return 0;
  _registered = true;
  return addTextures(
    Object.values(GATHER_ART).map((record) => forgeStandIn({ archive: GATHER_ART_ARCHIVE, record, path: gatherArtPath(record), cutout: true, fetchBytes })),
  );
}
/** Test seam: unregistered. */
export function _resetGatherArt() {
  _registered = false;
}

registerGatherArt();
