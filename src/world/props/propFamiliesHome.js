// @ts-check
// THE PROP FORGE'S HOME FAMILIES: a room's furniture - beds, wardrobes, cupboards, dressers, cabinets, crates, tables,
// counters, chairs, benches, hearths and pedestals - each built in its piece's box (`fit`, front +z) out of the parts
// (propParts.js), dressed in its pictures [archive, record, width, height].
import { PROP_WOOD, clampTo, assemble } from './propParts.js';
import { CHAIR_SEAT_DEFAULT } from '../chairSeat.js';

/** A seat's top over the floor: the seat law's own height, so sitting reads a forged chair as before. */
export const PROP_SEAT_M = CHAIR_SEAT_DEFAULT;

/** Each family: (its builder, its box's frame, its pictures) -> its parts, added to the builder. */
export const HOME_FAMILIES = {
  bed(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  canopy(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  wardrobe(add, fit, [body, door = body]) {
    const plinth = 0.08,
      cornice = 0.07,
      lip = 0.03;
    add.box(
      body,
      [fit.x0 + lip, fit.x1 - lip],
      [fit.y0, fit.y0 + plinth],
      [fit.z0, fit.z1 - lip * 2],
      ['bottom', '-z'],
    );
    add.box(
      body,
      [fit.x0 + lip, fit.x1 - lip],
      [fit.y0 + plinth, fit.y1 - cornice],
      [fit.z0, fit.z1 - lip],
      ['bottom', '-z'],
    );
    add.box(body, [fit.x0, fit.x1], [fit.y1 - cornice, fit.y1], [fit.z0, fit.z1], ['-z']);
    const doors = fit.L > 2.4 ? 4 : 2,
      gap = 0.012,
      span = (fit.L - lip * 2 - gap * (doors + 1)) / doors;
    for (let k = 0; k < doors; k++) {
      const x = fit.x0 + lip + gap + k * (span + gap);
      add.box(
        door,
        [x, x + span],
        [fit.y0 + plinth + gap, fit.y1 - cornice - gap],
        [fit.z1 - lip, fit.z1 - lip * 0.4],
        ['-z', 'bottom'],
      );
      const knob = k % 2 === 0 ? x + span - 0.06 : x + 0.03;
      add.box(
        PROP_WOOD,
        [knob, knob + 0.03],
        [fit.y0 + fit.H * 0.48, fit.y0 + fit.H * 0.48 + 0.05],
        [fit.z1 - lip * 0.4, fit.z1],
        ['-z'],
      );
    }
  },
  cupboard(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  dresser(add, fit, [front, body = PROP_WOOD]) {
    const top = 0.04,
      lip = 0.015;
    add.box(body, [fit.x0 + lip, fit.x1 - lip], [fit.y0, fit.y1 - top], [fit.z0, fit.z1 - lip], ['-z', 'bottom']);
    add.box(body, [fit.x0, fit.x1], [fit.y1 - top, fit.y1], [fit.z0, fit.z1], ['-z']);
    const drawer = (fit.H - top - 0.06) / 3;
    for (let k = 0; k < 3; k++) {
      const y = fit.y0 + 0.04 + k * drawer;
      add.box(
        front,
        [fit.x0 + lip + 0.01, fit.x1 - lip - 0.01],
        [y + 0.008, y + drawer - 0.008],
        [fit.z1 - lip, fit.z1 - 0.004],
        ['-z', 'bottom'],
      );
      for (const x of [fit.x0 + fit.L * 0.28, fit.x1 - fit.L * 0.28 - 0.03])
        add.box(
          PROP_WOOD,
          [x, x + 0.03],
          [y + drawer / 2 - 0.012, y + drawer / 2 + 0.012],
          [fit.z1 - 0.004, fit.z1],
          ['-z'],
        );
    }
  },
  cabinet(add, fit, [body, door = body]) {
    const top = 0.035,
      lip = 0.02;
    add.box(body, [fit.x0 + lip, fit.x1 - lip], [fit.y0, fit.y1 - top], [fit.z0 + lip, fit.z1 - lip]);
    add.box(body, [fit.x0, fit.x1], [fit.y1 - top, fit.y1], [fit.z0, fit.z1]);
    const half = (fit.L - lip * 2) / 2;
    for (let k = 0; k < 2; k++) {
      const x = fit.x0 + lip + k * half;
      add.box(
        door,
        [x + 0.008, x + half - 0.008],
        [fit.y0 + 0.04, fit.y1 - top - 0.03],
        [fit.z1 - lip, fit.z1 - lip + 0.012],
        ['-z', 'bottom'],
      );
    }
  },
  crate(add, fit, [board, batten = board]) {
    const b = clampTo(Math.min(fit.L, fit.D, fit.H) * 0.07, 0.025, 0.06);
    add.box(
      board,
      [fit.x0 + b * 0.4, fit.x1 - b * 0.4],
      [fit.y0, fit.y1 - b * 0.4],
      [fit.z0 + b * 0.4, fit.z1 - b * 0.4],
    );
    for (const [y0, y1] of [
      [fit.y0, fit.y0 + b],
      [fit.y1 - b, fit.y1],
    ]) {
      for (const [z0, z1] of [
        [fit.z0, fit.z0 + b],
        [fit.z1 - b, fit.z1],
      ])
        add.box(batten, [fit.x0, fit.x1], [y0, y1], [z0, z1]);
      for (const [x0, x1] of [
        [fit.x0, fit.x0 + b],
        [fit.x1 - b, fit.x1],
      ])
        add.box(batten, [x0, x1], [y0, y1], [fit.z0 + b, fit.z1 - b]);
    }
    for (const x of [fit.x0, fit.x1 - b])
      for (const z of [fit.z0, fit.z1 - b]) add.box(batten, [x, x + b], [fit.y0 + b, fit.y1 - b], [z, z + b]);
  },
  table(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  counter(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  chair(add, fit, looks, measure) {
    // The classic's chair, its seat drawn to the seat law's height and the rest of it with it, so sitting reads it.
    const seat = fit.y0 + PROP_SEAT_M,
      was = measure.seat;
    const at = (y) =>
      y <= was
        ? fit.y0 + ((y - fit.y0) * (seat - fit.y0)) / (was - fit.y0)
        : seat + ((y - was) * (fit.y1 - seat)) / (fit.y1 - was);
    const parts = measure.parts.map((part) => ({ ...part, rings: part.rings.map(([y, ...rest]) => [at(y), ...rest]) }));
    assemble(add, looks, parts);
  },
  bench(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  hearth(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  pedestal(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
};
