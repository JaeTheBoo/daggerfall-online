// @ts-check
// THE PROP FORGE'S BURIAL FAMILIES: headstones, ledgers, box tombs, obelisks, sarcophagi, mausoleums, ankhs, shrine
// fronts, crypts, the little temples and the graves - each stacked along its measured outline or built of its measured
// parts (propTable.js), so each stone stands as its classic stood, dressed in its pictures.
import { loft, assemble, face } from './propParts.js';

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
    // A stone house: its walls set back between corner pilasters, a plaque on its front and back, its cornice as
    // measured, and a cross of two gables over it, as Daggerfall's are roofed (a level's span cannot hold a ridge that
    // runs both ways). Its pilasters, cornice and roof in the classic's trim, its walls in its walls' picture.
    const { rings, wear } = measure.outline;
    const eaves = rings.length - 2,
      trim = looks[wear[eaves][0]] ?? looks[0];
    // Its looks most-worn first: its trim, its walls where they differ from it, its plaque, the plaque's rim.
    const wall = looks.length > 3 ? looks[1] : trim,
      plaque = looks[Math.max(0, looks.length - 2)];
    const [floor, top] = [rings[0][0], rings[1][0]];
    const [x0, x1, z0, z1] = rings[0].slice(1, 5);
    const pilaster = Math.min(x1 - x0, z1 - z0) * 0.09,
      back = Math.min(x1 - x0, z1 - z0) * 0.045;
    add.box(wall, [x0 + back, x1 - back], [floor, top], [z0 + back, z1 - back]);
    for (const x of [x0, x1 - pilaster])
      for (const z of [z0, z1 - pilaster]) add.box(trim, [x, x + pilaster], [floor, top], [z, z + pilaster]);
    const [low, high] = [floor + (top - floor) * 0.3, floor + (top - floor) * 0.85],
      [left, right] = [fit.cx - (x1 - x0) * 0.11, fit.cx + (x1 - x0) * 0.11];
    const middle = [fit.cx, low, fit.cz];
    for (const [z, from, to] of [
      [z1 - back + 0.004, left, right],
      [z0 + back - 0.004, right, left],
    ])
      face(
        add,
        plaque,
        [
          [from, low, z],
          [to, low, z],
          [to, high, z],
          [from, high, z],
        ],
        middle,
      );
    loft(add, looks, { rings: rings.slice(1, eaves + 1), wear: wear.slice(1, eaves) });
    const [y, ex0, ex1, ez0, ez1] = rings[eaves],
      inset = 0.02;
    for (const ridge of ['x', 'z'])
      add.gable(trim, [ex0 + inset, ex1 - inset], [y, fit.y1], [ez0 + inset, ez1 - inset], ridge, trim);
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
