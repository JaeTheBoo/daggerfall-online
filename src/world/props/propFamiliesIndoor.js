// @ts-check
// THE PROP FORGE'S WORKING FAMILIES: a shop's shelves and counters, lecterns, armchairs and thrones, racks, boards,
// panels, beams and hangings, ladders, troughs, carts, siege engines, boats, huts and tents - each built in its piece's
// box (`fit`, front +z) out of the parts (propParts.js), dressed in its pictures [archive, record, width, height].
import { PROP_WOOD, clampTo, lengthwise, doorAxes } from './propParts.js';
import { PROP_SEAT_M } from './propFamiliesHome.js';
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
  lectern(add, fit, looks) {
    const wood = woodLook(looks),
      base = 0.06,
      desk = fit.y0 + fit.H * 0.78;
    add.box(
      wood,
      [fit.x0 + fit.L * 0.15, fit.x1 - fit.L * 0.15],
      [fit.y0, fit.y0 + base],
      [fit.z0 + fit.D * 0.15, fit.z1 - fit.D * 0.15],
    );
    add.box(
      wood,
      [fit.cx - fit.L * 0.12, fit.cx + fit.L * 0.12],
      [fit.y0 + base, desk],
      [fit.cz - fit.D * 0.12, fit.cz + fit.D * 0.12],
    );
    add.wedge(looks[0], [fit.x0, fit.x1], [desk, fit.y1], [fit.z0, fit.z1]);
    add.box(wood, [fit.x0, fit.x1], [desk, desk + 0.03], [fit.z1 - 0.03, fit.z1]);
  },
  armchair(add, fit, looks) {
    const wood = woodLook(looks),
      cloth = faceLook(looks);
    const seat = fit.y0 + clampTo(PROP_SEAT_M, fit.H * 0.25, fit.H * 0.6),
      arm = Math.min(0.1, fit.L * 0.12),
      back = Math.min(0.12, fit.D * 0.15);
    add.box(wood, [fit.x0 + arm, fit.x1 - arm], [fit.y0, seat - 0.08], [fit.z0 + back, fit.z1 - 0.02]);
    add.box(cloth, [fit.x0 + arm, fit.x1 - arm], [seat - 0.08, seat], [fit.z0 + back, fit.z1 - 0.02]);
    for (const x of [fit.x0, fit.x1 - arm]) add.box(wood, [x, x + arm], [fit.y0, seat + 0.22], [fit.z0 + back, fit.z1]);
    add.box(wood, [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z0 + back]);
    add.box(
      cloth,
      [fit.x0 + arm, fit.x1 - arm],
      [seat, fit.y1 - 0.08],
      [fit.z0 + back, fit.z0 + back + 0.04],
      ['bottom', '-z'],
    );
  },
  throne(add, fit, looks) {
    INDOOR_FAMILIES.armchair(add, { ...fit, y1: fit.y1 - 0.12, H: fit.H - 0.12 }, looks);
    const wood = woodLook(looks),
      back = Math.min(0.12, fit.D * 0.15);
    for (const x of [fit.x0, fit.x1 - 0.1])
      add.pyramid(wood, [x, x + 0.1], [fit.y1 - 0.12, fit.y1], [fit.z0, fit.z0 + back]);
  },
  rack(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      leg = clampTo(long.D * 0.08, 0.04, 0.08);
    for (const x of [long.x0, long.x1 - leg]) {
      a.box(wood, [x, x + leg], [long.y0, long.y1], [long.cz - leg / 2, long.cz + leg / 2]);
      a.box(wood, [x, x + leg], [long.y0, long.y0 + leg], [long.z0, long.z1]);
      a.box(
        wood,
        [x, x + leg],
        [long.y0 + long.H * 0.55, long.y0 + long.H * 0.55 + leg],
        [long.z0 + long.D * 0.15, long.z1 - long.D * 0.15],
      );
    }
    for (const y of [long.y0 + long.H * 0.35, long.y0 + long.H * 0.7, long.y1 - leg])
      a.box(wood, [long.x0 + leg, long.x1 - leg], [y, y + leg * 0.8], [long.cz - leg * 0.4, long.cz + leg * 0.4]);
    // A rack that wore its goods shows them on a board between its rails.
    const goods = faceLook(looks);
    if (goods !== wood)
      a.box(
        goods,
        [long.x0 + leg, long.x1 - leg],
        [long.y0 + long.H * 0.35, long.y1 - leg],
        [long.cz - 0.01, long.cz + 0.01],
        [],
      );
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
  beam(add, fit, looks) {
    add.box(looks[0], [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1], []);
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
  ladder(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      rail = clampTo(long.L * 0.1, 0.04, 0.07);
    for (const x of [long.x0, long.x1 - rail]) a.box(looks[0], [x, x + rail], [long.y0, long.y1], [long.z0, long.z1]);
    for (let y = long.y0 + 0.3; y < long.y1 - 0.1; y += 0.3)
      a.box(
        wood,
        [long.x0 + rail, long.x1 - rail],
        [y - 0.02, y + 0.02],
        [long.cz - (long.z1 - long.z0) * 0.3, long.cz + (long.z1 - long.z0) * 0.3],
      );
  },
  trough(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wall = clampTo(long.D * 0.08, 0.03, 0.08),
      look = looks[0];
    for (const [z0, z1] of [
      [long.z0, long.z0 + wall],
      [long.z1 - wall, long.z1],
    ])
      a.box(look, [long.x0, long.x1], [long.y0, long.y1], [z0, z1]);
    for (const [x0, x1] of [
      [long.x0, long.x0 + wall],
      [long.x1 - wall, long.x1],
    ])
      a.box(look, [x0, x1], [long.y0, long.y1], [long.z0 + wall, long.z1 - wall]);
    a.box(
      looks[1] ?? look,
      [long.x0 + wall, long.x1 - wall],
      [long.y0, long.y0 + long.H * 0.3],
      [long.z0 + wall, long.z1 - wall],
    );
  },
  cart(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      wheel = Math.min(long.H * 0.45, long.D * 0.45),
      bed = long.y0 + wheel;
    const bedEnd = long.x0 + long.L * 0.68;
    a.box(looks[0], [long.x0, bedEnd], [bed, bed + 0.06], [long.z0 + 0.12, long.z1 - 0.12]);
    for (const [z0, z1] of [
      [long.z0 + 0.12, long.z0 + 0.17],
      [long.z1 - 0.17, long.z1 - 0.12],
    ])
      a.box(wood, [long.x0, bedEnd], [bed + 0.06, long.y1], [z0, z1]);
    for (const [x0, x1] of [
      [long.x0, long.x0 + 0.05],
      [bedEnd - 0.05, bedEnd],
    ])
      a.box(wood, [x0, x1], [bed + 0.06, long.y1], [long.z0 + 0.17, long.z1 - 0.17]);
    for (const z of [long.z0 + 0.05, long.z1 - 0.05]) {
      const hub = long.x0 + long.L * 0.34;
      a.wheel(wood, hub, long.y0 + wheel, z, wheel, 0.08);
    }
    for (const z of [long.z0 + 0.2, long.z1 - 0.26])
      a.box(wood, [bedEnd, long.x1], [bed - 0.04, bed + 0.02], [z, z + 0.06]);
  },
  siege(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      wheel = Math.min(0.35, long.H * 0.18),
      deck = long.y0 + wheel * 1.4;
    a.box(wood, [long.x0, long.x1], [deck, deck + 0.12], [long.z0 + 0.08, long.z1 - 0.08]);
    for (const x of [long.x0 + wheel, long.x1 - wheel])
      for (const z of [long.z0 + 0.04, long.z1 - 0.04]) a.wheel(wood, x, long.y0 + wheel, z, wheel, 0.08);
    const mid = long.x0 + long.L * 0.4;
    for (const z of [long.z0 + 0.15, long.z1 - 0.25])
      a.box(wood, [mid - 0.06, mid + 0.06], [deck + 0.12, long.y0 + long.H * 0.75], [z, z + 0.1]);
    a.box(
      wood,
      [long.x0 + 0.1, long.x1 - 0.1],
      [long.y0 + long.H * 0.75, long.y0 + long.H * 0.75 + 0.1],
      [long.cz - 0.06, long.cz + 0.06],
    );
    a.box(
      looks[0],
      [long.x1 - long.L * 0.25, long.x1 - 0.05],
      [long.y0 + long.H * 0.75, long.y1],
      [long.cz - 0.12, long.cz + 0.12],
    );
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
