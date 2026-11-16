// @ts-check
// THE PROP FORGE'S HOME FAMILIES: a room's furniture - beds, wardrobes, cupboards, dressers, cabinets, crates, tables,
// counters, chairs, benches, hearths and pedestals - wardrobes, dressers, cabinets and crates built in their box (`fit`,
// front +z), the rest of their measured parts (propTable.js), dressed in their pictures [archive, record, width, height].
import { PROP_WOOD, clampTo, assemble, loft, face } from './propParts.js';
import { CHAIR_SEAT_DEFAULT } from '../chairSeat.js';

/** A seat's top over the floor: the seat law's own height, so sitting reads a forged chair as before. */
export const PROP_SEAT_M = CHAIR_SEAT_DEFAULT;

/** A box-built piece's front, side and top looks, as its classic wears them (propTable's `wears`). */
const fronted = (looks, measure) => measure.wears.slice(0, 3).map((look) => looks[look] ?? looks[0]);
/** A lid's top over a piece's box, in its own look. */
const lidOn = (add, look, fit) =>
  add.quad(
    look,
    [
      [fit.x0, fit.y1, fit.z1],
      [fit.x1, fit.y1, fit.z1],
      [fit.x1, fit.y1, fit.z0],
      [fit.x0, fit.y1, fit.z0],
    ],
    [0, 1, 0],
  );

/** Each family: (its builder, its box's frame, its pictures) -> its parts, added to the builder. */
export const HOME_FAMILIES = {
  bed(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  canopy(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  wardrobe(add, fit, looks, measure) {
    const [front, side, top] = fronted(looks, measure),
      across = measure.wears[4];
    const plinth = 0.08,
      cornice = 0.07,
      lip = 0.03;
    add.box(
      side,
      [fit.x0 + lip, fit.x1 - lip],
      [fit.y0, fit.y0 + plinth],
      [fit.z0, fit.z1 - lip * 2],
      ['bottom', '-z'],
    );
    add.box(
      side,
      [fit.x0 + lip, fit.x1 - lip],
      [fit.y0 + plinth, fit.y1 - cornice],
      [fit.z0, fit.z1 - lip],
      ['bottom', '-z'],
    );
    add.box(side, [fit.x0, fit.x1], [fit.y1 - cornice, fit.y1], [fit.z0, fit.z1], ['-z', 'top']);
    lidOn(add, top, fit);
    // Its doors, the classic's front picture laid across them as many times as the classic lays it.
    const doors = fit.L > 2.4 ? 4 : 2,
      gap = 0.012,
      span = (fit.L - lip * 2 - gap * (doors + 1)) / doors;
    const each = Math.max(1, Math.round(doors / across));
    for (let k = 0; k < doors; k++) {
      const x = fit.x0 + lip + gap + k * (span + gap);
      // As one faces the front (+z) its left is +x: the doors take their shares of the picture from there.
      const shown = (doors - 1 - k) % each;
      const [y0, y1, z] = [fit.y0 + plinth + gap, fit.y1 - cornice - gap, fit.z1 - lip * 0.4];
      add.box(side, [x, x + span], [y0, y1], [fit.z1 - lip, z], ['-z', 'bottom', '+z']);
      face(
        add,
        front,
        [
          [x, y0, z],
          [x + span, y0, z],
          [x + span, y1, z],
          [x, y1, z],
        ],
        [x, y0, fit.z0],
        [shown / each, (shown + 1) / each],
      );
    }
  },
  cupboard(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  dresser(add, fit, looks, measure) {
    // A chest of drawers or doors: its front the classic's picture of them, laid once.
    const [front, side, top] = fronted(looks, measure);
    const lid = 0.04,
      lip = 0.015;
    add.box(side, [fit.x0 + lip, fit.x1 - lip], [fit.y0, fit.y1 - lid], [fit.z0, fit.z1 - lip], ['-z', 'bottom', '+z']);
    add.box(side, [fit.x0, fit.x1], [fit.y1 - lid, fit.y1], [fit.z0, fit.z1], ['-z', 'top']);
    lidOn(add, top, fit);
    const z = fit.z1 - lip;
    face(
      add,
      front,
      [
        [fit.x0 + lip, fit.y0, z],
        [fit.x1 - lip, fit.y0, z],
        [fit.x1 - lip, fit.y1 - lid, z],
        [fit.x0 + lip, fit.y1 - lid, z],
      ],
      [fit.cx, fit.y0, fit.z0],
    );
  },
  cabinet(add, fit, looks, measure) {
    // A low cupboard: its doors the classic's picture of them, laid once across the pair.
    const [front, side, top] = fronted(looks, measure);
    const lid = 0.035,
      lip = 0.02;
    add.box(side, [fit.x0 + lip, fit.x1 - lip], [fit.y0, fit.y1 - lid], [fit.z0 + lip, fit.z1 - lip], ['+z']);
    add.box(side, [fit.x0, fit.x1], [fit.y1 - lid, fit.y1], [fit.z0, fit.z1], ['top']);
    lidOn(add, top, fit);
    const half = (fit.L - lip * 2) / 2;
    for (let k = 0; k < 2; k++) {
      const x = fit.x0 + lip + k * half;
      const z = fit.z1 - lip + 0.012;
      add.box(side, [x + 0.008, x + half - 0.008], [fit.y0, fit.y1 - lid], [fit.z1 - lip, z], ['-z', 'bottom', '+z']);
      face(
        add,
        front,
        [
          [x + 0.008, fit.y0, z],
          [x + half - 0.008, fit.y0, z],
          [x + half - 0.008, fit.y1 - lid, z],
          [x + 0.008, fit.y1 - lid, z],
        ],
        [fit.cx, fit.y0, fit.z0],
        // the left door (+x, as one faces the front) the picture's left half
        [(1 - k) / 2, (2 - k) / 2],
      );
    }
  },
  crate(add, fit, looks, measure) {
    // A crate: its sides the classic's picture of boards and battens, each laid once, its lid on top.
    const [front, side, top] = fronted(looks, measure);
    add.box(top, [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1], ['bottom', '-z', '+z', '-x', '+x']);
    const middle = [fit.cx, (fit.y0 + fit.y1) / 2, fit.cz];
    const [x0, x1, y0, y1, z0, z1] = [fit.x0, fit.x1, fit.y0, fit.y1, fit.z0, fit.z1];
    for (const [look, corners] of [
      [
        front,
        [
          [x0, y0, z1],
          [x1, y0, z1],
          [x1, y1, z1],
          [x0, y1, z1],
        ],
      ],
      [
        front,
        [
          [x1, y0, z0],
          [x0, y0, z0],
          [x0, y1, z0],
          [x1, y1, z0],
        ],
      ],
      [
        side,
        [
          [x1, y0, z1],
          [x1, y0, z0],
          [x1, y1, z0],
          [x1, y1, z1],
        ],
      ],
      [
        side,
        [
          [x0, y0, z0],
          [x0, y0, z1],
          [x0, y1, z1],
          [x0, y1, z0],
        ],
      ],
    ])
      face(add, look, corners, middle);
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
      // the picture's own firebox, its fire, not the whole hearth round it again
      [0.15, 0.85],
      [0, 0.6],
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
