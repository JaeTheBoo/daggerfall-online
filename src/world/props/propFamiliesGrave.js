// @ts-check
// THE PROP FORGE'S BURIAL FAMILIES: headstones, ledgers, box tombs, obelisks, sarcophagi, mausoleums, ankhs, shrine
// fronts, the little temples and the graves - each built in its piece's box (`fit`) out of the parts (propParts.js),
// dressed in its pictures. A headstone's crown is its id's own seed's, so a yard's stones differ and every client stands
// the same yard.
import { clampTo, lengthwise, loft, assemble } from './propParts.js';

/** Steps under a piece: `count` slabs, each `rise` high, each stepping in `inset`. Answers the top of the last. */
function steps(add, look, fit, count, rise, inset) {
  for (let k = 0; k < count; k++)
    add.box(
      look,
      [fit.x0 + inset * k, fit.x1 - inset * k],
      [fit.y0 + rise * k, fit.y0 + rise * (k + 1)],
      [fit.z0 + inset * k, fit.z1 - inset * k],
    );
  return fit.y0 + rise * count;
}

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
    loft(add, looks, measure.outline);
  },
  shrineFront(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  temple(add, fit, looks, measure) {
    const door = measure.doors?.[0];
    const { add: a, fit: long } = door ? { add, fit } : lengthwise(add, fit);
    const stone = looks[0],
      roof = looks[1] ?? stone,
      inset = Math.min(long.L, long.D) * 0.03;
    let floor = steps(a, stone, long, 2, Math.min(0.2, long.H * 0.04), inset);
    // A temple with a door: its cella's front the door's plane, its eaves over the door's head, and where the door's
    // sill stands above the steps, a podium to it and a flight up before the door.
    const heights = door ? [door.a[1], door.b[1], door.c[1]] : [];
    const sill = door ? Math.min(...heights) : floor,
      head = door ? Math.max(...heights) : floor;
    const porch = door ? door.a[2] : long.z0 + long.D * 0.72;
    let front = long.z1;
    if (sill > floor + 0.05) {
      const flights = Math.ceil((sill - floor) / 0.2),
        tread = Math.min(0.3, (long.z1 - porch) / (flights + 2));
      front = long.z1 - flights * tread;
      a.box(stone, [long.x0 + inset * 2, long.x1 - inset * 2], [floor, sill], [long.z0 + inset * 2, front]);
      const span = [
        Math.max(long.x0 + inset * 2, long.cx - long.L * 0.25),
        Math.min(long.x1 - inset * 2, long.cx + long.L * 0.25),
      ];
      for (let k = 0; k < flights; k++)
        a.box(
          stone,
          span,
          [floor, sill - ((sill - floor) * k) / flights],
          [front + tread * k, k === flights - 1 ? long.z1 : front + tread * (k + 1)],
        );
      floor = sill;
    }
    const eaves = clampTo(Math.max(long.y0 + long.H * 0.66, head + 0.2), floor + 0.5, long.y1 - 0.4);
    a.box(stone, [long.x0 + long.L * 0.1, long.x1 - long.L * 0.1], [floor, eaves], [long.z0 + long.D * 0.08, porch]);
    for (let k = 0; k < 4; k++) {
      const x = long.x0 + long.L * 0.12 + (long.L * 0.76 * k) / 3;
      a.prism(roof, x, (porch + front) / 2, 0.22, 0.22, floor, eaves, 8);
    }
    a.box(
      stone,
      [long.x0 + long.L * 0.05, long.x1 - long.L * 0.05],
      [eaves, eaves + 0.25],
      [long.z0 + long.D * 0.05, long.z1 - long.D * 0.02],
    );
    a.gable(
      roof,
      [long.x0 + long.L * 0.03, long.x1 - long.L * 0.03],
      [eaves + 0.25, long.y1],
      [long.z0 + long.D * 0.03, long.z1],
      'x',
      stone,
    );
  },
  grave(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
};
