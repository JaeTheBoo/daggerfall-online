// @ts-check
// THE PROP FORGE'S HOME FAMILIES: a room's furniture - beds, wardrobes, cupboards, dressers, cabinets, crates, tables,
// counters, chairs, benches, hearths and pedestals - wardrobes, dressers, cabinets and crates built in their box (`fit`,
// front +z), the rest of their measured parts (propTable.js), dressed in their pictures [archive, record, width, height].
import { PROP_WOOD, clampTo, assemble, loft, face } from './propParts.js';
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
    // The classic's front and hood, opened: a firebox under the mantel, its fire on its back wall over a pair of logs.
    const [body] = measure.parts;
    const mantel = Math.max(...body.rings.filter((ring) => ring[4] >= fit.z1 - 0.01).map((ring) => ring[0]));
    const [fire, side, top] = body.wear[0].map((look) => looks[look]);
    const stone = [side, top, ...looks].find((look) => look !== fire) ?? fire;
    const deep = fit.z1 - Math.min(...body.rings.map((ring) => ring[3]));
    const front = deep >= 0.2 ? deep : 0.12,
      recess = clampTo(fit.D * 0.6, 0.25, 0.4);
    const [left, right] = [fit.cx - fit.L * 0.28, fit.cx + fit.L * 0.28],
      head = fit.y0 + (mantel - fit.y0) * 0.62,
      back = fit.z1 - recess;
    const frame = [fit.z1 - front, fit.z1];
    add.box(stone, [fit.x0, left], [fit.y0, mantel], frame);
    add.box(stone, [right, fit.x1], [fit.y0, mantel], frame);
    add.box(stone, [left, right], [head, mantel], frame);
    // Where the front is a wall's depth the firebox is cut into it; a thin front has its firebox built out behind.
    const wall = 0.06;
    if (front >= recess + wall) add.box(stone, [left, right], [fit.y0, head], [frame[0], back]);
    else {
      add.box(stone, [left - wall, right + wall], [fit.y0, head + wall], [back - wall, back]);
      add.box(stone, [left - wall, right + wall], [head, head + wall], [back, frame[0]]);
      for (const [from, to] of [
        [left - wall, left],
        [right, right + wall],
      ])
        add.box(stone, [from, to], [fit.y0, head], [back, frame[0]]);
    }
    add.box(top, [left, right], [fit.y0, fit.y0 + 0.04], [back, fit.z1], ['bottom', '-z']);
    face(
      add,
      fire,
      [
        [left, fit.y0 + 0.04, back + 0.003],
        [right, fit.y0 + 0.04, back + 0.003],
        [right, head, back + 0.003],
        [left, head, back + 0.003],
      ],
      [fit.cx, (fit.y0 + head) / 2, back - 1],
    );
    const log = Math.min(0.05, (head - fit.y0) * 0.12);
    for (const [z, rise] of [
      [back + recess * 0.35, 0],
      [back + recess * 0.6, log * 0.6],
    ])
      add.lying(PROP_WOOD, left + 0.06, right - 0.06, fit.y0 + 0.04 + log + rise, z, log, log, 6);
    // The hood over the mantel, as measured.
    for (const part of measure.parts) {
      const from = part.rings.findIndex((ring) => ring[0] >= mantel - 1e-3);
      // Its stone where the classic hood wore the front's fire picture.
      const own = (look) => (looks[look] === fire ? looks.indexOf(stone) : look);
      if (from >= 0 && part.rings.length - from >= 2)
        loft(add, looks, { rings: part.rings.slice(from), wear: part.wear.slice(from).map((run) => run.map(own)) });
    }
  },
  pedestal(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
};
