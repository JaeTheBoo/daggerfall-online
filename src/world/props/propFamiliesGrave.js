// @ts-check
// THE PROP FORGE'S BURIAL FAMILIES: headstones, ledgers, box tombs, obelisks, sarcophagi, mausoleums, ankhs, shrine
// fronts, crypts, the little temples and the graves - each stacked along its measured outline or built of its measured
// parts (propTable.js), so each stone stands as its classic stood, dressed in its pictures.
import { loft, assemble } from './propParts.js';

/** Each family: (its builder, its box's frame, its pictures, its measure, its id) -> its parts, added to the builder. */
export const GRAVE_FAMILIES = {
  headstone(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  graveSlab(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  tomb(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  obelisk(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  sarcophagus(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  mausoleum(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  crypt(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  ankh(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  shrineFront(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  temple(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  grave(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
};
