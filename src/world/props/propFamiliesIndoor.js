// @ts-check
// THE PROP FORGE'S WORKING FAMILIES: a shop's shelves and counters, lecterns, armchairs and thrones, racks, boards,
// panels, beams and hangings, ladders, troughs, carts, siege engines, boats, huts and tents - each built in its piece's
// box (`fit`, front +z) out of the parts (propParts.js), dressed in its pictures [archive, record, width, height].
import { PROP_WOOD, clampTo, lengthwise, doorAxes, assemble } from './propParts.js';
import { DOOR_FRAME_M } from './propDoors.js';

/** The first of `looks` that is no plain plank (TEXTURE.067) and no swatch (TEXTURE.000): a shelf's goods, a sign's
 *  face - else the first. */
export const faceLook = (looks) => looks.find(([archive]) => archive !== 67 && archive !== 0) ?? looks[0];
/** The first plank of `looks`, else the plain one. */
export const woodLook = (looks) => looks.find(([archive]) => archive === 67) ?? PROP_WOOD;

/** Each family: (its builder, its box's frame, its pictures) -> its parts, added to the builder. */
export const INDOOR_FAMILIES = {
  shelf(add, fit, looks) {
    const goods = faceLook(looks),
      wood = woodLook(looks);
    const side = 0.04,
      back = 0.02;
    for (const x of [fit.x0, fit.x1 - side])
      add.box(wood, [x, x + side], [fit.y0, fit.y1], [fit.z0, fit.z1], ['bottom', '-z']);
    add.box(wood, [fit.x0, fit.x1], [fit.y1 - side, fit.y1], [fit.z0, fit.z1], ['-z']);
    add.box(
      wood,
      [fit.x0 + side, fit.x1 - side],
      [fit.y0, fit.y0 + 0.08],
      [fit.z0 + back, fit.z1 - 0.01],
      ['bottom', '-z'],
    );
    add.box(
      goods,
      [fit.x0 + side, fit.x1 - side],
      [fit.y0 + 0.08, fit.y1 - side],
      [fit.z0, fit.z0 + back],
      ['bottom', '-z'],
    );
    const boards = clampTo(Math.round(fit.H / 0.45), 2, 5);
    for (let k = 1; k < boards; k++) {
      const y = fit.y0 + 0.08 + ((fit.y1 - side - fit.y0 - 0.08) * k) / boards;
      add.box(wood, [fit.x0 + side, fit.x1 - side], [y - 0.025, y], [fit.z0 + back, fit.z1 - 0.01], ['-z']);
    }
  },
  stepShelf(add, fit, looks) {
    const split = fit.z0 + fit.D * 0.45;
    INDOOR_FAMILIES.shelf(add, { ...fit, z1: split, D: split - fit.z0 }, looks);
    const wood = woodLook(looks),
      top = fit.y0 + fit.H * 0.42;
    add.box(faceLook(looks), [fit.x0 + 0.02, fit.x1 - 0.02], [fit.y0, top - 0.04], [split, fit.z1 - 0.02], ['-z']);
    add.box(wood, [fit.x0, fit.x1], [top - 0.04, top], [split, fit.z1], ['-z']);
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
  panel(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    a.box(looks[0], [long.x0, long.x1], [long.y0, long.y1 - 0.04], [long.z0 + long.D * 0.1, long.z1 - long.D * 0.1]);
    a.box(woodLook(looks), [long.x0, long.x1], [long.y1 - 0.04, long.y1], [long.z0, long.z1]);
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
    const { add: a, fit: long, doors } = lengthwise(add, fit, measure.doors);
    const hull = looks[0],
      wood = woodLook(looks),
      door = doors[0];
    const deck = door ? Math.min(door.a[1], door.b[1], door.c[1]) : long.y0 + long.H * 0.42,
      bow = long.x1 - long.L * 0.18,
      inset = long.D * 0.18,
      inside = [long.cx, (long.y0 + deck) / 2, long.cz];
    const keel = [
      [long.x0, long.y0, long.z0 + inset],
      [bow, long.y0, long.z0 + inset],
      [bow, long.y0, long.z1 - inset],
      [long.x0, long.y0, long.z1 - inset],
    ];
    const rail = [
      [long.x0, deck, long.z0],
      [bow, deck, long.z0],
      [bow, deck, long.z1],
      [long.x0, deck, long.z1],
    ];
    const prow = [long.x1, deck, long.cz];
    a.facing(hull, [keel[0], keel[1], rail[1], rail[0]], inside);
    a.facing(hull, [keel[2], keel[3], rail[3], rail[2]], inside);
    a.facing(hull, [keel[3], keel[0], rail[0], rail[3]], inside);
    a.facing(hull, [keel[1], rail[1], prow], inside);
    a.facing(hull, [keel[2], prow, rail[2]], inside);
    a.facing(hull, [keel[1], prow, keel[2]], [long.cx, deck, long.cz]);
    a.facing(wood, rail, [long.cx, long.y0, long.cz]);
    a.facing(wood, [rail[1], prow, rail[2]], [long.cx, long.y0, long.cz]);
    let mast = long.x0 + long.L * 0.55;
    if (door) {
      // A boat with a door: a deckhouse behind it, its face the door's plane, the mast clear behind the house.
      const face = door.a[0],
        away = -Math.sign(door.n[0]) || -1,
        run = Math.min(6, long.L * 0.2);
      const across = [door.a[2], door.b[2], door.c[2]],
        head = Math.max(door.a[1], door.b[1], door.c[1]);
      a.box(
        wood,
        [Math.min(face, face + away * run), Math.max(face, face + away * run)],
        [deck, Math.min(long.y1, head + 0.4)],
        [Math.max(long.z0 + inset, Math.min(...across) - 1), Math.min(long.z1 - inset, Math.max(...across) + 1)],
      );
      mast = clampTo(face + away * (run + 2), long.x0 + 1, bow - 1);
    } else {
      const cabin = long.x0 + long.L * 0.22;
      a.box(
        wood,
        [long.x0, cabin],
        [deck, deck + (long.y1 - deck) * 0.32],
        [long.z0 + long.D * 0.15, long.z1 - long.D * 0.15],
      );
    }
    const girth = Math.max(0.12, long.D * 0.03);
    a.box(wood, [mast - girth, mast + girth], [deck, long.y1], [long.cz - girth, long.cz + girth]);
    a.box(
      wood,
      [mast - girth, mast + girth],
      [long.y1 - (long.y1 - deck) * 0.3, long.y1 - (long.y1 - deck) * 0.28],
      [long.z0 + long.D * 0.1, long.z1 - long.D * 0.1],
    );
  },
  hut(add, fit, looks, measure) {
    const door = measure.doors?.[0];
    const { add: a, fit: long } = door ? { add, fit } : lengthwise(add, fit);
    const wall = looks[0],
      roof = looks[1] ?? looks[0];
    // A hut with a door: its front wall is the door's plane, its eaves over the door's head.
    const head = door ? Math.max(door.a[1], door.b[1], door.c[1]) : long.y0;
    const eaves = clampTo(Math.max(long.y0 + long.H * 0.62, head + 0.1), long.y0, long.y1 - 0.15),
      over = Math.min(0.25, long.D * 0.06);
    a.box(
      wall,
      [long.x0 + over, long.x1 - over],
      [long.y0, eaves],
      [long.z0 + over, door ? door.a[2] : long.z1 - over],
    );
    a.gable(roof, [long.x0, long.x1], [eaves, long.y1], [long.z0, long.z1], 'x', wall);
    a.quad(
      roof,
      [
        [long.x0, eaves, long.z0],
        [long.x1, eaves, long.z0],
        [long.x1, eaves, long.z1],
        [long.x0, eaves, long.z1],
      ],
      [0, -1, 0],
    );
  },
  tent(add, fit, looks, measure) {
    const cloth = looks[0],
      door = measure.doors?.[0];
    if (!door) {
      add.pyramid(cloth, [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1]);
      const pole = woodLook(looks);
      return add.box(pole, [fit.cx - 0.04, fit.cx + 0.04], [fit.y0, fit.y1], [fit.cz - 0.04, fit.cz + 0.04]);
    }
    // A tent with a door: a lean-to set square to it, its front the door's own plane up to a ridge over the door's head,
    // flat over the door's frame, then sloping to the ground, as wide and deep as its box allows - so nothing stands
    // before the door.
    const { corners, centre, n, across, up, width } = doorAxes(door);
    const sill = Math.min(...corners.map((point) => point[1])),
      head = Math.max(...corners.map((point) => point[1])),
      ground = fit.y0;
    const ridge = Math.min(fit.y1, head + 0.25);
    const level = [n[0], 0, n[2]].map((value) => value / (Math.hypot(n[0], n[2]) || 1));
    // The front runs down the door's own plane past its sill to the ground.
    const rise = (y) => [
      centre[0] + (up[0] / up[1]) * (y - centre[1]),
      y,
      centre[2] + (up[2] / up[1]) * (y - centre[1]),
    ];
    const foot = rise(ground);
    const at = (point, side, back) => [
      point[0] + across[0] * side - level[0] * back,
      point[1],
      point[2] + across[2] * side - level[2] * back,
    ];
    const inside = (point) =>
      point[0] >= fit.x0 - 0.011 &&
      point[0] <= fit.x1 + 0.011 &&
      point[2] >= fit.z0 - 0.011 &&
      point[2] <= fit.z1 + 0.011;
    const top = rise(ridge),
      flat = DOOR_FRAME_M * 5;
    for (const [half, deep] of [
      [width / 2 + 1.2, 3],
      [width / 2 + 0.6, 2],
      [width / 2 + 0.2, 1.2],
    ]) {
      const [frontLeft, frontRight, topLeft, topRight, ridgeLeft, ridgeRight, backLeft, backRight] = [
        at(foot, -half, 0),
        at(foot, half, 0),
        at(top, -half, 0),
        at(top, half, 0),
        at(top, -half, flat),
        at(top, half, flat),
        at(foot, -half, deep),
        at(foot, half, deep),
      ];
      if (![frontLeft, frontRight, topLeft, topRight, ridgeLeft, ridgeRight, backLeft, backRight].every(inside))
        continue;
      const mid = [(frontLeft[0] + backRight[0]) / 2, (ground * 2 + ridge) / 3, (frontLeft[2] + backRight[2]) / 2];
      add.facing(cloth, [frontLeft, frontRight, topRight, topLeft], mid);
      add.facing(cloth, [topLeft, topRight, ridgeRight, ridgeLeft], mid);
      add.facing(cloth, [ridgeLeft, ridgeRight, backRight, backLeft], mid);
      add.facing(cloth, [frontLeft, topLeft, ridgeLeft, backLeft], mid);
      add.facing(cloth, [frontRight, backRight, ridgeRight, topRight], mid);
      return;
    }
  },
};
