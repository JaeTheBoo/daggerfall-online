// @ts-check
// THE PROP FORGE'S WORKING FAMILIES: a shop's shelves, lecterns, armchairs, thrones, an organ, a spinning wheel and an
// anvil, racks, boards, panels, beams and hangings, ladders, troughs, carts, siege engines, boats, huts and tents -
// built of their measured parts (propTable.js), or in their box (`fit`, front +z) where they are shelves, boards or
// panels, dressed in their pictures [archive, record, width, height].
import { PROP_WOOD, clampTo, lengthwise, assemble, face } from './propParts.js';
import { FURNITURE } from '../interior/fabricInteriorKit.js';

/** The first of `looks` that is no plain plank (TEXTURE.067) and no swatch (TEXTURE.000): a shelf's goods, a sign's
 *  face - else the first. */
export const faceLook = (looks) => looks.find(([archive]) => archive !== 67 && archive !== 0) ?? looks[0];
/** The first plank of `looks`, else the plain one. */
export const woodLook = (looks) => looks.find(([archive]) => archive === 67) ?? PROP_WOOD;

/** Each family: (its builder, its box's frame, its pictures) -> its parts, added to the builder. */
export const INDOOR_FAMILIES = {
  shelf(add, fit, looks, measure, id) {
    // A wooden case round the classic's picture of its goods, laid once a little behind its front edge as
    // Daggerfall's is, and behind its back too where it stands free of a wall.
    const goods = faceLook(looks),
      wood = woodLook(looks);
    const side = 0.04,
      kick = 0.08,
      set = Math.min(0.05, fit.D * 0.25);
    for (const x of [fit.x0, fit.x1 - side])
      add.box(wood, [x, x + side], [fit.y0, fit.y1], [fit.z0, fit.z1], ['bottom', '-z']);
    add.box(wood, [fit.x0, fit.x1], [fit.y1 - side, fit.y1], [fit.z0, fit.z1], ['-z']);
    add.box(wood, [fit.x0 + side, fit.x1 - side], [fit.y0, fit.y0 + kick], [fit.z0, fit.z1 - 0.01], ['bottom', '-z']);
    const [left, right, low, high] = [fit.x0 + side, fit.x1 - side, fit.y0 + kick, fit.y1 - side];
    const free = FURNITURE[id] && FURNITURE[id][5] === null;
    for (const [z, inside, flip] of [[fit.z1 - set, fit.z0, false], ...(free ? [[fit.z0 + set, fit.z1, true]] : [])])
      face(
        add,
        goods,
        flip
          ? [
              [right, low, z],
              [left, low, z],
              [left, high, z],
              [right, high, z],
            ]
          : [
              [left, low, z],
              [right, low, z],
              [right, high, z],
              [left, high, z],
            ],
        [fit.cx, low, inside],
      );
  },
  stepShelf(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  lectern(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  armchair(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  throne(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  organ(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  spinningWheel(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  anvil(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  rack(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  board(add, fit, looks, measure) {
    const look = looks[0];
    if (fit.H <= Math.min(fit.L, fit.D)) {
      const cover = measure?.cover ?? 15;
      const halves = [
        [fit.x0, fit.cx],
        [fit.cx, fit.x1],
      ];
      const depths = [
        [fit.z0, fit.cz],
        [fit.cz, fit.z1],
      ];
      for (let i = 0; i < 2; i++)
        for (let k = 0; k < 2; k++)
          if (cover & (1 << (i * 2 + k))) add.box(look, halves[i], [fit.y0, fit.y1], depths[k]);
      return;
    }
    const { add: a, fit: long } = lengthwise(add, fit);
    const rim = clampTo(Math.min(long.L, long.H) * 0.04, 0.02, 0.06);
    a.box(
      look,
      [long.x0 + rim, long.x1 - rim],
      [long.y0 + rim, long.y1 - rim],
      [long.z0 + long.D * 0.2, long.z1 - long.D * 0.2],
    );
    const edge = woodLook(looks);
    for (const [x0, x1] of [
      [long.x0, long.x0 + rim],
      [long.x1 - rim, long.x1],
    ])
      a.box(edge, [x0, x1], [long.y0, long.y1], [long.z0, long.z1]);
    for (const [y0, y1] of [
      [long.y0, long.y0 + rim],
      [long.y1 - rim, long.y1],
    ])
      a.box(edge, [long.x0 + rim, long.x1 - rim], [y0, y1], [long.z0, long.z1]);
  },
  panel(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  beam(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  hanging(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const z = long.cz,
      rod = Math.min(0.04, long.H * 0.03);
    a.quad(
      looks[0],
      [
        [long.x0, long.y0, z],
        [long.x1, long.y0, z],
        [long.x1, long.y1 - rod, z],
        [long.x0, long.y1 - rod, z],
      ],
      [0, 0, 1],
    );
    a.quad(
      looks[0],
      [
        [long.x1, long.y0, z],
        [long.x0, long.y0, z],
        [long.x0, long.y1 - rod, z],
        [long.x1, long.y1 - rod, z],
      ],
      [0, 0, -1],
    );
    a.box(
      woodLook(looks),
      [long.x0, long.x1],
      [long.y1 - rod, long.y1],
      [z - 0.0005, z + 0.0005 + Math.min(0.01, long.D)],
    );
  },
  ladder(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  trough(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  cart(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  siege(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  boat(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  hut(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  tent(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
};
