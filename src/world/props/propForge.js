// @ts-check
// THE PROP FORGE: DFO Online's own furniture, made in code, standing where each of Daggerfall's pieces stood - under its
// model id, so a room, a container, a seat and a tooltip read it as they read the classic one - fitted to the box the
// classic piece filled (propTable.js) and dressed in the pictures it wore. Its shape is its family's, never the classic
// model's: a family builds from the box, the side it stands against and its pictures alone.
import { registerCustomModel } from '../customModels.js';
import { meshBuilder } from '../forge/forgeMesh.js';
import { PROP_TABLE } from './propTable.js';

/** Each piece's family, by its model id (world/interior/fabricInteriorKit.js PIECES' roles; the chest stands its own). */
export const PROP_ROLES = Object.freeze({
  41000: 'bed',
  41001: 'bed',
  41002: 'canopy',
  41003: 'wardrobe',
  41004: 'wardrobe',
  41800: 'wardrobe',
  41801: 'wardrobe',
  41032: 'cupboard',
  41037: 'cupboard',
  41051: 'cupboard',
  41804: 'cupboard',
  41033: 'dresser',
  41034: 'dresser',
  41007: 'cabinet',
  41008: 'cabinet',
  41802: 'cabinet',
  41803: 'cabinet',
  41818: 'crate',
  41822: 'crate',
  41826: 'crate',
  41827: 'crate',
  41829: 'crate',
  41831: 'crate',
  41832: 'crate',
  41108: 'table',
  41112: 'table',
  41109: 'table',
  41121: 'table',
  41126: 'counter',
  41100: 'chair',
  41102: 'chair',
  41103: 'chair',
  41105: 'bench',
  41106: 'bench',
  41116: 'hearth',
  41117: 'hearth',
  41020: 'pedestal',
});

/** Texels a metre a picture is laid at, as the chest's (world/chestModel.js CHEST_TEXELS_M). */
export const PROP_TEXELS_M = 40;
/** The wood a frame wears where its piece wore no wood of its own: TEXTURE.067's plain plank, 32 x 64. */
export const PROP_WOOD = Object.freeze([67, 0, 32, 64]);
/** A seat's top over the floor (world/chairSeat.js CHAIR_SEAT_DEFAULT's), and a back's slats' thickness. */
export const PROP_SEAT_M = 0.45;

/** A builder of boxes: each face's picture laid at PROP_TEXELS_M by the face's own plane. */
function boxes() {
  const mesh = meshBuilder();
  const uvOf = (pic, corner, normal) => {
    const [, , wide, tall] = pic;
    const alongX = Math.abs(normal[0]),
      alongY = Math.abs(normal[1]);
    const [across, upward] =
      alongX >= alongY && alongX >= Math.abs(normal[2])
        ? [corner[2], corner[1]]
        : alongY >= Math.abs(normal[2])
          ? [corner[0], corner[2]]
          : [corner[0], corner[1]];
    return [(across * PROP_TEXELS_M) / wide, (-upward * PROP_TEXELS_M) / tall];
  };
  const face = (pic, corners, normal) =>
    mesh.quad(
      [pic[0], pic[1]],
      corners,
      normal,
      corners.map((corner) => uvOf(pic, corner, normal)),
    );
  /**
   * A box x0..x1, y0..y1, z0..z1 in `pic`, but the faces `skip` names ('bottom', 'top', '-x', '+x', '-z', '+z').
   * @param {number[]} pic @param {number[]} xs @param {number[]} ys @param {number[]} zs @param {string[]} [skip]
   */
  function box(pic, [x0, x1], [y0, y1], [z0, z1], skip = ['bottom']) {
    if (x1 - x0 <= 0 || y1 - y0 <= 0 || z1 - z0 <= 0) return;
    const off = new Set(skip);
    if (!off.has('+z'))
      face(
        pic,
        [
          [x0, y0, z1],
          [x1, y0, z1],
          [x1, y1, z1],
          [x0, y1, z1],
        ],
        [0, 0, 1],
      );
    if (!off.has('-z'))
      face(
        pic,
        [
          [x1, y0, z0],
          [x0, y0, z0],
          [x0, y1, z0],
          [x1, y1, z0],
        ],
        [0, 0, -1],
      );
    if (!off.has('-x'))
      face(
        pic,
        [
          [x0, y0, z0],
          [x0, y0, z1],
          [x0, y1, z1],
          [x0, y1, z0],
        ],
        [-1, 0, 0],
      );
    if (!off.has('+x'))
      face(
        pic,
        [
          [x1, y0, z1],
          [x1, y0, z0],
          [x1, y1, z0],
          [x1, y1, z1],
        ],
        [1, 0, 0],
      );
    if (!off.has('top'))
      face(
        pic,
        [
          [x0, y1, z1],
          [x1, y1, z1],
          [x1, y1, z0],
          [x0, y1, z0],
        ],
        [0, 1, 0],
      );
    if (!off.has('bottom'))
      face(
        pic,
        [
          [x0, y0, z0],
          [x1, y0, z0],
          [x1, y0, z1],
          [x0, y0, z1],
        ],
        [0, -1, 0],
      );
  }
  return { box, model: () => ({ ...mesh.model(), doors: [] }) };
}

/** The box's extents and sizes: x along it, z across (its front +z), y up from its floor. */
const frame = (/** @type {{ min: number[], max: number[] }} */ b) => {
  const [x0, y0, z0] = b.min,
    [x1, y1, z1] = b.max;
  return { x0, x1, y0, y1, z0, z1, L: x1 - x0, H: y1 - y0, D: z1 - z0 };
};
const clamp = (value, lo, hi) => Math.min(hi, Math.max(lo, value));

/** Four posts at a frame's corners, `inset` in, `side` square, from y0 up `high`. */
function posts(add, pic, fit, inset, side, y0, high) {
  for (const x of [fit.x0 + inset, fit.x1 - inset - side])
    for (const z of [fit.z0 + inset, fit.z1 - inset - side])
      add.box(pic, [x, x + side], [y0, y0 + high], [z, z + side]);
}

/** THE FAMILIES: each (its box's frame, its pictures [archive, record, w, h]) -> its parts, added to `add`. */
const FAMILIES = Object.freeze({
  bed(add, fit, [cloth, sheet = cloth]) {
    const post = clamp(fit.D * 0.06, 0.05, 0.09),
      rail = fit.y0 + fit.H * 0.42,
      top = fit.y0 + fit.H * 0.66;
    posts(add, PROP_WOOD, { ...fit, x1: fit.x0 + post }, 0, post, fit.y0, fit.H);
    posts(add, PROP_WOOD, { ...fit, x0: fit.x1 - post }, 0, post, fit.y0, fit.H * 0.8);
    add.box(
      PROP_WOOD,
      [fit.x0, fit.x0 + post * 0.6],
      [fit.y0 + fit.H * 0.3, fit.y1 - post * 0.3],
      [fit.z0 + post, fit.z1 - post],
    );
    add.box(
      PROP_WOOD,
      [fit.x1 - post * 0.6, fit.x1],
      [fit.y0 + fit.H * 0.3, fit.y0 + fit.H * 0.72],
      [fit.z0 + post, fit.z1 - post],
    );
    for (const z of [fit.z0, fit.z1 - post * 0.6])
      add.box(PROP_WOOD, [fit.x0 + post, fit.x1 - post], [fit.y0 + fit.H * 0.22, rail], [z, z + post * 0.6]);
    add.box(
      sheet,
      [fit.x0 + post, fit.x1 - post],
      [rail, top - 0.03],
      [fit.z0 + post * 0.6, fit.z1 - post * 0.6],
      ['bottom'],
    );
    const fold = fit.x0 + fit.L * 0.3;
    add.box(cloth, [fold, fit.x1 - post * 0.6], [top - 0.04, top], [fit.z0 + post * 0.3, fit.z1 - post * 0.3]);
    for (const [z0, z1] of [
      [fit.z0 + post * 0.3, fit.z0 + post * 0.32],
      [fit.z1 - post * 0.32, fit.z1 - post * 0.3],
    ])
      add.box(cloth, [fold, fit.x1 - post * 0.6], [rail - 0.06, top], [z0, z1], ['bottom', 'top']);
    add.box(
      sheet,
      [fit.x0 + post + 0.04, fold - 0.06],
      [top - 0.03, top + Math.min(0.1, fit.H * 0.2)],
      [fit.z0 + fit.D * 0.18, fit.z1 - fit.D * 0.18],
    );
  },
  canopy(add, fit, [cloth]) {
    const post = clamp(fit.D * 0.05, 0.06, 0.1),
      bedTop = fit.y0 + Math.min(0.62, fit.H * 0.3);
    FAMILIES.bed(add, { ...fit, y1: bedTop, H: bedTop - fit.y0 }, [cloth, PROP_WOOD]);
    posts(add, PROP_WOOD, fit, 0, post, fit.y0, fit.H);
    for (const z of [fit.z0, fit.z1 - post])
      add.box(PROP_WOOD, [fit.x0, fit.x1], [fit.y1 - post, fit.y1], [z, z + post]);
    for (const x of [fit.x0, fit.x1 - post])
      add.box(PROP_WOOD, [x, x + post], [fit.y1 - post, fit.y1], [fit.z0, fit.z1]);
    add.box(
      cloth,
      [fit.x0 + post, fit.x1 - post],
      [fit.y1 - post * 1.4, fit.y1 - post],
      [fit.z0 + post, fit.z1 - post],
    );
    const valance = Math.min(0.28, fit.H * 0.12);
    for (const [z0, z1] of [
      [fit.z0 - 0.01, fit.z0],
      [fit.z1, fit.z1 + 0.01],
    ])
      add.box(cloth, [fit.x0, fit.x1], [fit.y1 - post - valance, fit.y1 - post], [z0, z1], ['bottom', 'top']);
    add.box(
      cloth,
      [fit.x0 - 0.01, fit.x0],
      [fit.y0 + fit.H * 0.25, fit.y1 - post],
      [fit.z0 + post, fit.z1 - post],
      ['bottom', 'top'],
    );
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
  cupboard(add, fit, [body, door = body]) {
    const side = 0.04,
      lower = fit.y0 + fit.H * 0.45;
    for (const x of [fit.x0, fit.x1 - side])
      add.box(body, [x, x + side], [fit.y0, fit.y1], [fit.z0, fit.z1], ['-z', 'bottom']);
    add.box(body, [fit.x0 + side, fit.x1 - side], [fit.y0, fit.y1], [fit.z0, fit.z0 + 0.02], ['-z']);
    add.box(body, [fit.x0, fit.x1], [fit.y1 - side, fit.y1], [fit.z0, fit.z1], ['-z']);
    add.box(body, [fit.x0 + side, fit.x1 - side], [lower - side, lower], [fit.z0, fit.z1 - 0.01], ['-z']);
    for (let k = 1; k <= 2; k++) {
      const y = lower + ((fit.y1 - lower) * k) / 3;
      add.box(body, [fit.x0 + side, fit.x1 - side], [y - 0.025, y], [fit.z0 + 0.02, fit.z1 - 0.03], ['-z']);
    }
    const half = (fit.L - side * 2) / 2;
    for (let k = 0; k < 2; k++) {
      const x = fit.x0 + side + k * half;
      add.box(
        door,
        [x + 0.006, x + half - 0.006],
        [fit.y0 + 0.02, lower - side - 0.01],
        [fit.z1 - 0.025, fit.z1],
        ['-z', 'bottom'],
      );
    }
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
    const b = clamp(Math.min(fit.L, fit.D, fit.H) * 0.07, 0.025, 0.06);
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
  table(add, fit, [top]) {
    const slab = clamp(fit.H * 0.08, 0.04, 0.07),
      leg = clamp(Math.min(fit.L, fit.D) * 0.06, 0.05, 0.09),
      inset = Math.min(0.1, fit.D * 0.1),
      apron = 0.08;
    add.box(top, [fit.x0, fit.x1], [fit.y1 - slab, fit.y1], [fit.z0, fit.z1]);
    const lift = fit.y1 - slab;
    const along =
      fit.L > 2.6
        ? [fit.x0 + inset, (fit.x0 + fit.x1 - leg) / 2, fit.x1 - inset - leg]
        : [fit.x0 + inset, fit.x1 - inset - leg];
    for (const x of along)
      for (const z of [fit.z0 + inset, fit.z1 - inset - leg])
        add.box(PROP_WOOD, [x, x + leg], [fit.y0, lift], [z, z + leg]);
    for (const z of [fit.z0 + inset, fit.z1 - inset - leg * 0.5])
      add.box(PROP_WOOD, [fit.x0 + inset, fit.x1 - inset], [lift - apron, lift], [z, z + leg * 0.5]);
    for (const x of [fit.x0 + inset, fit.x1 - inset - leg * 0.5])
      add.box(PROP_WOOD, [x, x + leg * 0.5], [lift - apron, lift], [fit.z0 + inset + leg, fit.z1 - inset - leg]);
  },
  counter(add, fit, [body, top = body]) {
    const slab = 0.05,
      lip = 0.04,
      kick = 0.08;
    add.box(body, [fit.x0 + lip, fit.x1 - lip], [fit.y0, fit.y0 + kick], [fit.z0 + lip * 2, fit.z1 - lip * 2]);
    add.box(body, [fit.x0 + lip, fit.x1 - lip], [fit.y0 + kick, fit.y1 - slab], [fit.z0 + lip, fit.z1 - lip]);
    add.box(top, [fit.x0, fit.x1], [fit.y1 - slab, fit.y1], [fit.z0, fit.z1]);
    for (let k = 1; k < 4; k++) {
      const x = fit.x0 + lip + ((fit.L - lip * 2) * k) / 4 - 0.02;
      add.box(
        body,
        [x, x + 0.04],
        [fit.y0 + kick, fit.y1 - slab],
        [fit.z1 - lip, fit.z1 - lip + 0.015],
        ['-z', 'bottom'],
      );
    }
  },
  chair(add, fit, [wood, seat = wood]) {
    const leg = clamp(fit.L * 0.08, 0.04, 0.06),
      seatTop = fit.y0 + clamp(PROP_SEAT_M, fit.H * 0.3, fit.H * 0.6),
      pad = 0.05;
    for (const x of [fit.x0 + 0.03, fit.x1 - 0.03 - leg])
      for (const z of [fit.z0 + 0.03, fit.z1 - 0.03 - leg])
        add.box(wood, [x, x + leg], [fit.y0, seatTop - pad], [z, z + leg]);
    add.box(seat, [fit.x0, fit.x1], [seatTop - pad, seatTop], [fit.z0, fit.z1]);
    for (const x of [fit.x0 + 0.03, fit.x1 - 0.03 - leg])
      add.box(wood, [x, x + leg], [seatTop, fit.y1], [fit.z0 + 0.03, fit.z0 + 0.03 + leg]);
    for (let k = 0; k < 3; k++) {
      const y = seatTop + ((fit.y1 - seatTop) * (k + 1)) / 4;
      add.box(
        wood,
        [fit.x0 + 0.03 + leg, fit.x1 - 0.03 - leg],
        [y - 0.05, y + 0.02],
        [fit.z0 + 0.04, fit.z0 + 0.04 + leg * 0.6],
      );
    }
    add.box(wood, [fit.x0 + 0.01, fit.x1 - 0.01], [fit.y1 - 0.06, fit.y1], [fit.z0 + 0.02, fit.z0 + 0.05 + leg]);
  },
  bench(add, fit, [wood]) {
    const plank = 0.05,
      leg = 0.05,
      inset = Math.min(0.18, fit.L * 0.12);
    add.box(wood, [fit.x0, fit.x1], [fit.y1 - plank, fit.y1], [fit.z0, fit.z1]);
    for (const x of [fit.x0 + inset, fit.x1 - inset - leg])
      add.box(wood, [x, x + leg], [fit.y0, fit.y1 - plank], [fit.z0 + 0.04, fit.z1 - 0.04]);
    add.box(
      wood,
      [fit.x0 + inset + leg, fit.x1 - inset - leg],
      [fit.y0 + fit.H * 0.25, fit.y0 + fit.H * 0.25 + 0.06],
      [(fit.z0 + fit.z1) / 2 - 0.025, (fit.z0 + fit.z1) / 2 + 0.025],
    );
  },
  hearth(add, fit, [stone, hearthStone = stone]) {
    const jamb = clamp(fit.L * 0.2, 0.22, 0.45),
      mantel = 0.1,
      opening = fit.y0 + fit.H * 0.62,
      back = fit.z0 + fit.D * 0.3;
    for (const [x0, x1] of [
      [fit.x0 + 0.04, fit.x0 + jamb],
      [fit.x1 - jamb, fit.x1 - 0.04],
    ])
      add.box(stone, [x0, x1], [fit.y0, fit.y1 - mantel], [fit.z0, fit.z1 - 0.05], ['-z', 'bottom']);
    add.box(stone, [fit.x0 + jamb, fit.x1 - jamb], [fit.y0, fit.y1 - mantel], [fit.z0, back], ['-z', 'bottom']);
    add.box(stone, [fit.x0 + jamb, fit.x1 - jamb], [opening, fit.y1 - mantel], [back, fit.z1 - 0.05], ['-z', 'bottom']);
    add.box(stone, [fit.x0, fit.x1], [fit.y1 - mantel, fit.y1], [fit.z0, fit.z1], ['-z']);
    add.box(
      hearthStone,
      [fit.x0 + jamb * 0.6, fit.x1 - jamb * 0.6],
      [fit.y0, fit.y0 + 0.05],
      [back, fit.z1],
      ['-z', 'bottom'],
    );
  },
  pedestal(add, fit, [stone]) {
    const base = fit.H * 0.14,
      cap = fit.H * 0.12,
      inset = fit.L * 0.2;
    add.box(stone, [fit.x0, fit.x1], [fit.y0, fit.y0 + base], [fit.z0, fit.z1]);
    add.box(
      stone,
      [fit.x0 + inset, fit.x1 - inset],
      [fit.y0 + base, fit.y1 - cap],
      [fit.z0 + inset, fit.z1 - inset],
      ['bottom'],
    );
    add.box(
      stone,
      [fit.x0 + inset * 0.4, fit.x1 - inset * 0.4],
      [fit.y1 - cap, fit.y1],
      [fit.z0 + inset * 0.4, fit.z1 - inset * 0.4],
    );
  },
});

/**
 * THE PIECE'S MODEL (renderer.createMesh's shape, and the collider's): its family's parts in its box, in its pictures.
 * Null for an id the Prop Forge does not stand. Pure.
 * @param {number} id
 */
export function propModel(id) {
  const role = PROP_ROLES[/** @type {keyof typeof PROP_ROLES} */ (id)],
    measure = PROP_TABLE[id];
  if (!role || !measure) return null;
  const add = boxes();
  FAMILIES[role](add, frame(measure), /** @type {any} */ (measure.looks.length ? measure.looks : [PROP_WOOD]));
  return add.model();
}

let _registered = false;
/** Once: every piece the Prop Forge stands, on the custom-model door the pipeline asks before ARCH3D. */
export function registerPropModels() {
  if (_registered) return;
  _registered = true;
  for (const id of Object.keys(PROP_TABLE).map(Number))
    if (PROP_ROLES[/** @type {keyof typeof PROP_ROLES} */ (id)])
      registerCustomModel(
        id,
        () => propModel(id),
        () => true,
        { climateFree: true },
      );
}
