// @ts-check
// THE HARBOUR QUARTER'S BUILDINGS: the tavern, the chandlery, the warehouse, the fishermen's cottages, the net shed,
// the smokehouse, the fish market, the well, the street lamp and a boat drawn up on the sand. Each stands in its frame
// (x across, y up from its floor, its front along +z) in the port's own pictures (world/portArt.js) through the yards'
// face kit. Faces are wound outward and the collider is the same triangles; ropes, nets, cloths and hung signs hang
// (drawn, met by rays, no body). Every roof's top is a roof's picture (shingle, slate, thatch) that winter can snow on.
// Pure: no renderer, no GL, no clock. Not a DFU member.
import { YARD_MESH_KIT, YARD_SINK, YARD_TILE_M, SIGN_BOARD } from './merchantYards/merchantYardModels.js';
import { PORT_ARCHIVE, PORT_REC, BUNTING_FLAGS } from './portArt.js';
import { beam, logZ } from './shipyardModel.js';

const { faces, hexa, box, drum, signboard, assemble, uvOf } = YARD_MESH_KIT;
const PIC = PORT_REC;

/** Each building's half extents, metres: its footprint is [-hx, hx] x [-hz, hz] in its own frame. */
export const HARBOUR_FOOT = Object.freeze({
  tavern: Object.freeze({ hx: 5.5, hz: 4.5 }),
  chandlery: Object.freeze({ hx: 3.8, hz: 3.2 }),
  warehouse: Object.freeze({ hx: 6, hz: 4.5 }),
  cottage: Object.freeze({ hx: 3.2, hz: 2.7 }),
  netshed: Object.freeze({ hx: 2.6, hz: 2.2 }),
  smokehouse: Object.freeze({ hx: 2.2, hz: 2.2 }),
  market: Object.freeze({ hx: 4.5, hz: 3 }),
  well: Object.freeze({ hx: 1.1, hz: 1.1 }),
  lamp: Object.freeze({ hx: 0.3, hz: 0.3 }),
  boat: Object.freeze({ hx: 1.2, hz: 2.8 }),
});
/** How many looks a kind has: the cottages are built as 'cottage0', 'cottage1' and 'cottage2'. */
export const HARBOUR_VARIANTS = Object.freeze({ cottage: 3 });
/** Where people stand ([x, z]) and where each lantern's glass is centred ([x, y, z]), in each building's frame. */
export const HARBOUR_POINTS = Object.freeze({
  market: Object.freeze({ fishmonger: Object.freeze([-2.0, -0.6]) }),
  netshed: Object.freeze({ fisher: Object.freeze([0.3, 1.85]) }),
  warehouse: Object.freeze({ porter: Object.freeze([-1.9, 3.0]) }),
  tavern: Object.freeze({ lantern: Object.freeze([-1.2, 2.05, 1.9]) }),
  chandlery: Object.freeze({ lantern: Object.freeze([2.05, 2.0, 0.9]) }),
  lamp: Object.freeze({ lantern: Object.freeze([0, 3.23, 0]) }),
});

/** @param {number[]} a @param {number[]} b */
const minus = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
/** @param {number[]} a @param {number[]} b */
const plus = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
/** @param {number[]} a @param {number} by */
const times = (a, by) => [a[0] * by, a[1] * by, a[2] * by];
/** @param {number[]} a @param {number[]} b */
const crossOf = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** @param {number[]} a */
const unitOf = (a) => times(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));
/** @param {number[]} a @param {number[]} b */
const dotOf = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** A triangle wound to face `out`: its picture's middle at its first corner, or `uvs` at its corners.
 *  @param {any} mesh @param {number} rec @param {number[]} first @param {number[]} second @param {number[]} third
 *  @param {number[]} out @param {number[][] | null} [uvs] */
function triFacing(mesh, rec, first, second, third, out, uvs = null) {
  const flat = (/** @type {number[]} */ point) => [0.5 + (point[0] - first[0]) * 2, 0.5 + (point[2] - first[2]) * 2];
  const [firstUv, secondUv, thirdUv] = uvs ?? [[0.5, 0.5], flat(second), flat(third)];
  if (dotOf(crossOf(minus(second, first), minus(third, first)), out) < 0)
    mesh.tri(rec, first, third, second, firstUv, thirdUv, secondUv);
  else mesh.tri(rec, first, second, third, firstUv, secondUv, thirdUv);
}
/** A quad drawn both ways (a net, a flag, a sail of cloth): its faces along `normal` and against it.
 *  @param {any} mesh @param {number} rec @param {number[][]} corners @param {number[][]} uvs
 *  @param {number[]} normal */
function twoSided(mesh, rec, corners, uvs, normal) {
  for (const out of [normal, times(normal, -1)])
    mesh.quad(rec, corners[0], corners[1], corners[2], corners[3], uvs[0], uvs[1], uvs[2], uvs[3], out);
}

/** A ROUND TIMBER (an oar's loom, a winch's barrel, a hoop) from `start` to `end`: `sides` faces round it, its radius
 *  `radius` at the start and `endRadius` at the end, both ends capped in `ends`.
 *  @param {any} mesh @param {number} rec @param {number[]} start @param {number[]} end @param {number} radius
 *  @param {{ sides?: number, ends?: number, endRadius?: number }} [opts] */
function rod(mesh, rec, start, end, radius, { sides = 8, ends = rec, endRadius = radius } = {}) {
  const along = unitOf(minus(end, start));
  const across = unitOf(crossOf(along, Math.abs(along[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0])),
    other = crossOf(along, across);
  const round = (/** @type {number} */ ang) => plus(times(across, Math.cos(ang)), times(other, Math.sin(ang)));
  const ringAt = (/** @type {number[]} */ centre, /** @type {number} */ size, /** @type {number} */ k) =>
    plus(centre, times(round((k / sides) * Math.PI * 2), size));
  const len = Math.hypot(...minus(end, start)) / YARD_TILE_M,
    step = (2 * Math.PI * radius) / sides / YARD_TILE_M;
  for (let k = 0; k < sides; k++) {
    const out = round(((k + 0.5) / sides) * Math.PI * 2);
    mesh.quad(
      rec,
      ringAt(start, radius, k),
      ringAt(start, radius, k + 1),
      ringAt(end, endRadius, k + 1),
      ringAt(end, endRadius, k),
      [0, k * step],
      [0, (k + 1) * step],
      [len, (k + 1) * step],
      [len, k * step],
      out,
    );
    triFacing(mesh, ends, start, ringAt(start, radius, k), ringAt(start, radius, k + 1), times(along, -1));
    if (endRadius > 0) triFacing(mesh, ends, end, ringAt(end, endRadius, k), ringAt(end, endRadius, k + 1), along);
  }
}

/** A BOARD from `start` to `end`, `wide` across along `across` (a unit at right angles to it) and `thick` through:
 *  a timber laid flat on a wall, an oar's blade.
 *  @param {any} mesh @param {number} rec @param {number[]} start @param {number[]} end @param {number[]} across
 *  @param {number} wide @param {number} thick */
function plankAlong(mesh, rec, start, end, across, wide, thick) {
  const through = unitOf(crossOf(unitOf(minus(end, start)), across));
  const corner = (/** @type {number[]} */ point, /** @type {number} */ side, /** @type {number} */ face) =>
    plus(point, plus(times(across, (side * wide) / 2), times(through, (face * thick) / 2)));
  hexa(
    mesh,
    rec,
    [
      corner(start, -1, -1),
      corner(start, 1, -1),
      corner(start, 1, 1),
      corner(start, -1, 1),
      corner(end, -1, -1),
      corner(end, 1, -1),
      corner(end, 1, 1),
      corner(end, -1, 1),
    ],
    { under: true },
  );
}

/** @typedef {{ axis: 'x' | 'z', sign: number, at: number }} Wall a wall's outer face: the axis its outward normal
 *  runs along, which way, and the face's plane on that axis */
/** @param {'x' | 'z'} axis @param {number} sign @param {number} at @returns {Wall} */
const wallOf = (axis, sign, at) => ({ axis, sign, at });
/** A box on a wall's face: `from`..`to` along the wall (x on a wall facing z, z on one facing x), `low`..`high` up, and
 *  `back`..`out` out from the face (a negative depth runs into the wall).
 *  @param {any} mesh @param {number} rec @param {Wall} wall @param {number} from @param {number} to @param {number} low
 *  @param {number} high @param {number} back @param {number} out @param {object} [opts] */
function onWall(mesh, rec, wall, from, to, low, high, back, out, opts = {}) {
  const near = wall.at + wall.sign * back,
    far = wall.at + wall.sign * out;
  const lo = Math.min(near, far),
    hi = Math.max(near, far);
  if (wall.axis === 'z') box(mesh, rec, from, low, lo, to, high, hi, opts);
  else box(mesh, rec, lo, low, from, hi, high, to, opts);
}
/** A point on a wall: `along` it, `up` and `out` from its face. @param {Wall} wall @param {number} along
 *  @param {number} up @param {number} out */
const wallPoint = (wall, along, up, out) => {
  const depth = wall.at + wall.sign * out;
  return wall.axis === 'z' ? [along, up, depth] : [depth, up, along];
};
/** A flat picture on a wall (a door, a window's glass) `out` proud of its face, its left edge on a viewer's left (the
 *  world is left-handed: facing a wall that looks along +z, +x is on the viewer's left), tiled `tiles` times.
 *  @param {any} mesh @param {number} rec @param {Wall} wall @param {number} from @param {number} to @param {number} low
 *  @param {number} high @param {number} [out] @param {number[]} [tiles] */
function panel(mesh, rec, wall, from, to, low, high, out = 0.02, tiles = [1, 1]) {
  const leftAtTo = (wall.axis === 'z') === wall.sign > 0;
  const [uFrom, uTo] = leftAtTo ? [tiles[0], 0] : [0, tiles[0]];
  mesh.quad(
    rec,
    wallPoint(wall, from, low, out),
    wallPoint(wall, to, low, out),
    wallPoint(wall, to, high, out),
    wallPoint(wall, from, high, out),
    [uFrom, tiles[1]],
    [uTo, tiles[1]],
    [uTo, 0],
    [uFrom, 0],
    wall.axis === 'z' ? [0, 0, wall.sign] : [wall.sign, 0, 0],
  );
}

/** A WINDOW in a wall: its leaded glass, its jambs, a head over it and a sill under it (`sill` null: none), a mullion
 *  and a transom across it, and with `shutters` a shutter either side, two iron straps on each.
 *  @param {any} mesh @param {Wall} wall @param {number} from @param {number} to @param {number} low
 *  @param {number} high
 *  @param {{ frame?: number, sill?: number | null, head?: number, shutters?: boolean, bars?: boolean }} [opts] */
function windowOn(mesh, wall, from, to, low, high, opts = {}) {
  const { frame = PIC.wood, sill = PIC.wood, head = frame, shutters = false, bars = true } = opts;
  const wide = to - from,
    tall = high - low;
  panel(mesh, PIC.window, wall, from, to, low, high, 0.02, [
    Math.max(1, Math.round(wide / 0.45)),
    Math.max(1, Math.round(tall / 0.45)),
  ]);
  onWall(mesh, frame, wall, from - 0.07, from, low, high, 0, 0.08);
  onWall(mesh, frame, wall, to, to + 0.07, low, high, 0, 0.08);
  onWall(mesh, head, wall, from - 0.1, to + 0.1, high, high + 0.12, 0, 0.1, { under: true });
  if (sill !== null) onWall(mesh, sill, wall, from - 0.1, to + 0.1, low - 0.08, low, 0, 0.13, { under: true });
  if (bars) {
    const mid = (from + to) / 2,
      transom = low + tall * 0.62;
    onWall(mesh, frame, wall, mid - 0.025, mid + 0.025, low, high, 0, 0.05);
    onWall(mesh, frame, wall, from, mid - 0.025, transom - 0.025, transom + 0.025, 0, 0.05);
    onWall(mesh, frame, wall, mid + 0.025, to, transom - 0.025, transom + 0.025, 0, 0.05);
  }
  if (!shutters) return;
  const leaf = Math.min(0.55, wide / 2);
  for (const [lo, hi] of [
    [from - 0.075 - leaf, from - 0.075],
    [to + 0.075, to + 0.075 + leaf],
  ]) {
    onWall(mesh, PIC.plank, wall, lo, hi, low, high, 0.025, 0.065);
    for (const strap of [low + tall * 0.2, low + tall * 0.8])
      onWall(mesh, PIC.iron, wall, lo + 0.04, hi - 0.03, strap - 0.025, strap + 0.025, 0.065, 0.08);
  }
}
/** A DOOR in a wall: its studded boards, its jambs and lintel, an iron ring on it and a step before it (`step` null:
 *  none). @param {any} mesh @param {Wall} wall @param {number} from @param {number} to @param {number} high
 *  @param {{ frame?: number, step?: number | null, stepOut?: number }} [opts] */
function doorOn(mesh, wall, from, to, high, { frame = PIC.wood, step = PIC.stone, stepOut = 0.4 } = {}) {
  panel(mesh, PIC.door, wall, from, to, 0, high, 0.02);
  onWall(mesh, frame, wall, from - 0.1, from, 0, high, 0, 0.1);
  onWall(mesh, frame, wall, to, to + 0.1, 0, high, 0, 0.1);
  onWall(mesh, frame, wall, from - 0.14, to + 0.14, high, high + 0.16, 0, 0.13, { under: true });
  const ring = from + (to - from) * 0.78;
  onWall(mesh, PIC.iron, wall, ring - 0.04, ring + 0.04, 1.0, 1.1, 0.02, 0.05);
  if (step !== null) onWall(mesh, step, wall, from - 0.18, to + 0.18, 0, 0.15, -0.04, stepOut);
}
/** A LANTERN round the light at `at` (its glass's middle): the glass, an iron floor and cap, a post at each corner, a
 *  pyramid roof and a knob; on a wall, an iron arm over it from a plate on the wall, and a stay under the arm.
 *  @param {any} mesh @param {ReadonlyArray<number>} at @param {Wall | null} [wall] */
function lantern(mesh, at, wall = null) {
  const [x, y, z] = at;
  box(mesh, PIC.glass, x - 0.08, y - 0.13, z - 0.08, x + 0.08, y + 0.13, z + 0.08);
  box(mesh, PIC.iron, x - 0.11, y - 0.18, z - 0.11, x + 0.11, y - 0.13, z + 0.11, { under: true });
  box(mesh, PIC.iron, x - 0.11, y + 0.13, z - 0.11, x + 0.11, y + 0.17, z + 0.11, { under: true });
  for (const dx of [-0.095, 0.095])
    for (const dz of [-0.095, 0.095])
      box(mesh, PIC.iron, x + dx - 0.012, y - 0.13, z + dz - 0.012, x + dx + 0.012, y + 0.13, z + dz + 0.012);
  const roofAt = (/** @type {number} */ half, /** @type {number} */ up) => [
    [x - half, up, z - half],
    [x + half, up, z - half],
    [x + half, up, z + half],
    [x - half, up, z + half],
  ];
  hexa(mesh, PIC.iron, [...roofAt(0.125, y + 0.17), ...roofAt(0.025, y + 0.29)]);
  drum(mesh, PIC.iron, x, z, 6, 0.035, 0.035, y + 0.29, y + 0.35, PIC.iron);
  if (!wall) return;
  const along = wall.axis === 'z' ? x : z,
    out = ((wall.axis === 'z' ? z : x) - wall.at) * wall.sign;
  onWall(mesh, PIC.iron, wall, along - 0.05, along + 0.05, y + 0.05, y + 0.58, 0, 0.015);
  beam(mesh, PIC.iron, wallPoint(wall, along, y + 0.48, 0.015), wallPoint(wall, along, y + 0.48, out + 0.03), 0.035);
  beam(mesh, PIC.iron, wallPoint(wall, along, y + 0.12, 0.015), wallPoint(wall, along, y + 0.46, out * 0.7), 0.025);
  beam(mesh, PIC.iron, [x, y + 0.46, z], [x, y + 0.35, z], 0.018);
}

/** A BARREL standing at (x, z) from `low`: its staves bellied to `radius` at its middle, two iron hoops, its head.
 *  @param {any} mesh @param {number} x @param {number} z @param {number} radius @param {number} height
 *  @param {number} [head] @param {number} [low] */
function barrel(mesh, x, z, radius, height, head = PIC.wood, low = 0) {
  const foot = radius * 0.88;
  drum(mesh, PIC.plank, x, z, 10, foot, radius, low, low + height / 2, PIC.plank);
  drum(mesh, PIC.plank, x, z, 10, radius, foot, low + height / 2, low + height, head);
  for (const at of [0.14, 0.86]) {
    const size = foot + (radius - foot) * (1 - Math.abs(at - 0.5) * 2) + 0.012;
    drum(mesh, PIC.iron, x, z, 10, size, size, low + at * height - 0.03, low + at * height + 0.03, PIC.iron);
  }
}
/** A CRATE of boards, a batten round it near its foot and near its head.
 *  @param {any} mesh @param {number} x0 @param {number} y0 @param {number} z0 @param {number} x1 @param {number} y1
 *  @param {number} z1 @param {number} [top] */
function crate(mesh, x0, y0, z0, x1, y1, z1, top = PIC.plank) {
  box(mesh, PIC.plank, x0, y0, z0, x1, y1, z1, { top });
  for (const [lo, hi] of [
    [y0 + 0.03, y0 + 0.09],
    [y1 - 0.09, y1 - 0.03],
  ])
    box(mesh, PIC.wood, x0 - 0.015, lo, z0 - 0.015, x1 + 0.015, hi, z1 + 0.015);
}
/** A COIL of rope at (x, z) from `low`: `tiers` flat turns, each smaller than the one under it.
 *  @param {any} mesh @param {number} x @param {number} z @param {number} radius @param {number} [tiers]
 *  @param {number} [low] */
function coil(mesh, x, z, radius, tiers = 2, low = 0) {
  for (let k = 0; k < tiers; k++) {
    const size = radius - k * 0.09;
    drum(mesh, PIC.rope, x, z, 12, size, size, low + k * 0.11, low + (k + 1) * 0.11, PIC.rope);
  }
}
/** A LOBSTER POT at (x, z) from `low`: a withy basket, its netted top, a wooden ring at its foot.
 *  @param {any} mesh @param {number} x @param {number} z @param {number} [low] */
function lobsterPot(mesh, x, z, low = 0) {
  drum(mesh, PIC.hay, x, z, 10, 0.26, 0.21, low, low + 0.4, PIC.net);
  drum(mesh, PIC.wood, x, z, 10, 0.27, 0.27, low, low + 0.05, PIC.wood);
}
/** A CHIMNEY STACK from `low` to `top` over x0..x1 by z0..z1: the stack, a capping course over it, a pot at each x
 *  of `pots` along its middle. @param {any} mesh @param {number} x0 @param {number} z0 @param {number} x1
 *  @param {number} z1
 *  @param {number} low @param {number} top @param {number[]} pots */
function chimney(mesh, x0, z0, x1, z1, low, top, pots) {
  box(mesh, PIC.stone, x0, low, z0, x1, top, z1);
  box(mesh, PIC.stone, x0 - 0.06, top, z0 - 0.06, x1 + 0.06, top + 0.12, z1 + 0.06, { top: PIC.tar, under: true });
  for (const x of pots) drum(mesh, PIC.tar, x, (z0 + z1) / 2, 8, 0.1, 0.08, top + 0.12, top + 0.42, PIC.iron);
}

/** @typedef {{ ridgeFrom: number, ridgeTo: number, eaveFrom: number, eaveTo: number, wallH: number, ridge: number,
 *  along: 'x' | 'z', walls: number, roof: number, gables?: number, slab?: number, thick?: number, eaves?: number,
 *  verge?: number, wallT?: number, base?: number }} Shell a house's body: ridgeFrom..ridgeTo along its ridge (on the
 *  `along` axis), eaveFrom..eaveTo across it (its walls' outer faces), its walls' and roof's pictures and measures */
/** A point of a shell's frame. @param {Shell} spec @param {number} a @param {number} y @param {number} b */
const shellPoint = (spec, a, y, b) => (spec.along === 'x' ? [a, y, b] : [b, y, a]);
/** The roof's middle across the shell and its fall a metre out. @param {Shell} spec */
const roofOf = (spec) => {
  const mid = (spec.eaveFrom + spec.eaveTo) / 2;
  return { mid, slope: (spec.ridge - spec.wallH) / (mid - spec.eaveFrom) };
};
/** The roof's top over a point `b` across it. @param {Shell} spec @param {number} b */
const roofTop = (spec, b) => {
  const { mid, slope } = roofOf(spec);
  return spec.ridge - Math.abs(b - mid) * slope;
};
/** A HOUSE'S SHELL: its four walls from its base, its two gables up under the roof, and the roof's two slabs from the
 *  ridge out past the walls by `eaves` and past the gables by `verge`, their tops worn in `roof`.
 *  @param {any} mesh @param {Shell} spec */
function shell(mesh, spec) {
  const { ridgeFrom, ridgeTo, eaveFrom, eaveTo, wallH, ridge, walls } = spec,
    wallT = spec.wallT ?? 0.3,
    thick = spec.thick ?? 0.14,
    eaves = spec.eaves ?? 0.4,
    verge = spec.verge ?? 0.3,
    base = spec.base ?? -YARD_SINK;
  const at = (/** @type {number} */ a, /** @type {number} */ y, /** @type {number} */ b) => shellPoint(spec, a, y, b);
  const block = (/** @type {number[]} */ lo, /** @type {number[]} */ hi) =>
    hexa(mesh, walls, [
      at(lo[0], lo[1], lo[2]),
      at(hi[0], lo[1], lo[2]),
      at(hi[0], lo[1], hi[2]),
      at(lo[0], lo[1], hi[2]),
      at(lo[0], hi[1], lo[2]),
      at(hi[0], hi[1], lo[2]),
      at(hi[0], hi[1], hi[2]),
      at(lo[0], hi[1], hi[2]),
    ]);
  block([ridgeFrom, base, eaveFrom], [ridgeTo, wallH, eaveFrom + wallT]);
  block([ridgeFrom, base, eaveTo - wallT], [ridgeTo, wallH, eaveTo]);
  block([ridgeFrom, base, eaveFrom + wallT], [ridgeFrom + wallT, wallH, eaveTo - wallT]);
  block([ridgeTo - wallT, base, eaveFrom + wallT], [ridgeTo, wallH, eaveTo - wallT]);
  const { mid, slope } = roofOf(spec);
  for (const [lo, hi] of [
    [ridgeFrom, ridgeFrom + wallT],
    [ridgeTo - wallT, ridgeTo],
  ])
    hexa(mesh, spec.gables ?? walls, [
      at(lo, wallH, eaveFrom),
      at(hi, wallH, eaveFrom),
      at(hi, wallH, eaveTo),
      at(lo, wallH, eaveTo),
      at(lo, ridge - thick, mid - 0.01),
      at(hi, ridge - thick, mid - 0.01),
      at(hi, ridge - thick, mid + 0.01),
      at(lo, ridge - thick, mid + 0.01),
    ]);
  const alongOf = (/** @type {number[]} */ point) => (spec.along === 'x' ? point[0] : point[2]),
    acrossOf = (/** @type {number[]} */ point) => (spec.along === 'x' ? point[2] : point[0]);
  const roofUv = (/** @type {number[]} */ point, /** @type {number[]} */ normal) =>
    normal[1] > 0.3
      ? [alongOf(point) / YARD_TILE_M, Math.abs(acrossOf(point) - mid) / YARD_TILE_M]
      : uvOf(point, normal);
  const lo = ridgeFrom - verge,
    hi = ridgeTo + verge,
    low = wallH - eaves * slope;
  for (const edge of [eaveFrom - eaves, eaveTo + eaves])
    hexa(
      mesh,
      spec.slab ?? PIC.plank,
      [
        at(lo, ridge - thick, mid),
        at(hi, ridge - thick, mid),
        at(hi, low - thick, edge),
        at(lo, low - thick, edge),
        at(lo, ridge, mid),
        at(hi, ridge, mid),
        at(hi, low, edge),
        at(lo, low, edge),
      ],
      { top: spec.roof, under: true, uv: roofUv },
    );
}
/** A ROOF'S DRESS: a capping along its ridge (`cap`, `capW` each side and `capH` over it), a bargeboard down each
 *  slope of each gable and a rafter's tail under its eaves every `tailStep` along the walls.
 *  @param {any} mesh @param {Shell} spec
 *  @param {{ cap?: number, capW?: number, capH?: number, boards?: boolean, tailStep?: number }} [opts] */
function roofDress(mesh, spec, { cap = PIC.wood, capW = 0.11, capH = 0.07, boards = true, tailStep = 0.6 } = {}) {
  const { ridgeFrom, ridgeTo, eaveFrom, eaveTo, wallH, ridge } = spec,
    thick = spec.thick ?? 0.14,
    eaves = spec.eaves ?? 0.4,
    verge = spec.verge ?? 0.3;
  const { mid, slope } = roofOf(spec);
  const at = (/** @type {number} */ a, /** @type {number} */ y, /** @type {number} */ b) => shellPoint(spec, a, y, b);
  const lo = ridgeFrom - verge,
    hi = ridgeTo + verge,
    low = wallH - eaves * slope;
  const corners = (/** @type {number[]} */ from, /** @type {number[]} */ to) => [
    at(from[0], from[1], from[2]),
    at(to[0], from[1], from[2]),
    at(to[0], from[1], to[2]),
    at(from[0], from[1], to[2]),
    at(from[0], to[1], from[2]),
    at(to[0], to[1], from[2]),
    at(to[0], to[1], to[2]),
    at(from[0], to[1], to[2]),
  ];
  hexa(mesh, cap, corners([lo - 0.02, ridge - 0.04, mid - capW], [hi + 0.02, ridge + capH, mid + capW]), {
    under: true,
  });
  if (boards)
    for (const [near, far] of [
      [lo - 0.05, lo - 0.01],
      [hi + 0.01, hi + 0.05],
    ])
      for (const edge of [eaveFrom - eaves, eaveTo + eaves])
        hexa(
          mesh,
          PIC.wood,
          [
            at(near, ridge - 0.29, mid),
            at(far, ridge - 0.29, mid),
            at(far, low - 0.29, edge),
            at(near, low - 0.29, edge),
            at(near, ridge - 0.03, mid),
            at(far, ridge - 0.03, mid),
            at(far, low - 0.03, edge),
            at(near, low - 0.03, edge),
          ],
          { under: true },
        );
  if (!(tailStep > 0)) return;
  const under = (/** @type {number} */ b) => ridge - thick - Math.abs(b - mid) * slope - 0.065;
  for (let a = ridgeFrom + 0.3; a < ridgeTo - 0.2; a += tailStep)
    for (const [wallB, edge] of [
      [eaveFrom + 0.05, eaveFrom - eaves + 0.04],
      [eaveTo - 0.05, eaveTo + eaves - 0.04],
    ])
      beam(mesh, PIC.wood, at(a, under(wallB), wallB), at(a, under(edge), edge), 0.07, 0.09);
}
/** QUOINS: dressed stones at the four corners of x0..x1 by z0..z1 from `low` to `high`, proud of the walls, long and
 *  short in turn. @param {any} mesh @param {number} x0 @param {number} z0 @param {number} x1 @param {number} z1
 *  @param {number} low @param {number} high */
function quoins(mesh, x0, z0, x1, z1, low, high) {
  for (const [x, inX] of [
    [x0, 1],
    [x1, -1],
  ])
    for (const [z, inZ] of [
      [z0, 1],
      [z1, -1],
    ])
      for (let y = low, k = 0; y + 0.2 < high; y += 0.3, k++) {
        const alongX = k % 2 ? 0.22 : 0.42,
          alongZ = k % 2 ? 0.42 : 0.22;
        const spanX = [x - inX * 0.03, x + inX * alongX],
          spanZ = [z - inZ * 0.03, z + inZ * alongZ];
        box(
          mesh,
          PIC.stone,
          Math.min(...spanX),
          y,
          Math.min(...spanZ),
          Math.max(...spanX),
          Math.min(high, y + 0.27),
          Math.max(...spanZ),
        );
      }
}
/** BATTENS over a plank wall's joints from `from` to `to` every `step`, up from `low` to `top(at)`, clear of each of
 *  `gaps` ([from, to] along the wall). @param {any} mesh @param {number} rec @param {Wall} wall @param {number} from
 *  @param {number} to @param {number} step @param {number} low @param {(at: number) => number} top
 *  @param {number[][]} gaps */
function battens(mesh, rec, wall, from, to, step, low, top, gaps) {
  for (let at = from; at <= to + 1e-9; at += step)
    if (gaps.every(([lo, hi]) => at + 0.04 < lo || at - 0.04 > hi) && top(at) > low + 0.3)
      onWall(mesh, rec, wall, at - 0.035, at + 0.035, low, top(at), 0, 0.03);
}

/** A BRACE laid flat on a wall's face from [along, up] to [along, up], `wide` across, 4.5 cm proud.
 *  @param {any} mesh @param {Wall} wall @param {number[]} from @param {number[]} to @param {number} [wide] */
function brace(mesh, wall, from, to, wide = 0.12) {
  const start = wallPoint(wall, from[0], from[1], 0.0225),
    end = wallPoint(wall, to[0], to[1], 0.0225);
  const normal = wall.axis === 'z' ? [0, 0, 1] : [1, 0, 0];
  plankAlong(mesh, PIC.wood, start, end, unitOf(crossOf(normal, minus(end, start))), wide, 0.045);
}

// ── THE TAVERN ──────────────────────────────────────────────────────────────────────────────────────────────────────
/** The tavern: its ground floor of stone, its upper storey whitewashed and timber-framed and jettied out over the
 *  street, a slate roof along x with a chimney at each gable. */
const TAVERN = Object.freeze({ x0: -5.0, x1: 5.0, z0: -4.0, front: 1.6, jetty: 1.9, ground: 2.9, floor: 3.1 });
/** @type {Shell} */
const TAVERN_UPPER = Object.freeze({
  ridgeFrom: TAVERN.x0,
  ridgeTo: TAVERN.x1,
  eaveFrom: TAVERN.z0,
  eaveTo: TAVERN.jetty,
  wallH: 5.7,
  ridge: 8.2,
  along: /** @type {const} */ ('x'),
  walls: PIC.whitewash,
  roof: PIC.slate,
  thick: 0.16,
  eaves: 0.45,
  verge: 0.35,
  base: TAVERN.floor,
});
/** Where the tavern's sign hangs: its plane across the street (x), its span out from the wall (z) and up (y). */
const TAVERN_SIGN = Object.freeze({ x: 1.5, z0: 2.05, z1: 3.65, y0: 3.45, y1: 4.15, arm: 4.38 });

/** The ground floor: its stone walls and their plinth, the floor's beam round them on which the upper storey stands. */
function tavernGround(/** @type {any} */ mesh) {
  const { x0, x1, z0, front, jetty, ground, floor } = TAVERN,
    base = -YARD_SINK;
  box(mesh, PIC.stone, x0, base, z0, x1, ground, z0 + 0.5);
  box(mesh, PIC.stone, x0, base, front - 0.5, x1, ground, front);
  box(mesh, PIC.stone, x0, base, z0 + 0.5, x0 + 0.5, ground, front - 0.5);
  box(mesh, PIC.stone, x1 - 0.5, base, z0 + 0.5, x1, ground, front - 0.5);
  for (const [lo, hi] of [
    [x0 - 0.06, -0.78],
    [0.78, x1 + 0.06],
  ]) {
    box(mesh, PIC.stone, lo, base, front - 0.1, hi, 0.3, front + 0.06);
    box(mesh, PIC.stone, lo, base, z0 - 0.06, hi, 0.3, z0 + 0.1);
  }
  box(mesh, PIC.stone, x0 - 0.06, base, z0 + 0.1, x0 + 0.1, 0.3, front - 0.1);
  box(mesh, PIC.stone, x1 - 0.1, base, z0 + 0.1, x1 + 0.06, 0.3, front - 0.1);
  const band = { under: true };
  box(mesh, PIC.wood, x0 - 0.06, ground, front - 0.5, x1 + 0.06, floor, jetty + 0.06, band);
  box(mesh, PIC.wood, x0 - 0.06, ground, z0 - 0.06, x1 + 0.06, floor, z0 + 0.5, band);
  box(mesh, PIC.wood, x0 - 0.06, ground, z0 + 0.5, x0 + 0.5, floor, front - 0.5, band);
  box(mesh, PIC.wood, x1 - 0.5, ground, z0 + 0.5, x1 + 0.06, floor, front - 0.5, band);
  // the jetty's brackets, from the stone up under the beam
  for (const x of [-4.6, -1.65, 1.65, 4.6]) beam(mesh, PIC.wood, [x, 2.3, front + 0.02], [x, 2.86, jetty], 0.12);
  // its doors, its windows: stone-framed and leaded, a stone step at each door
  const street = wallOf('z', 1, front),
    yard = wallOf('z', -1, z0),
    stone = { frame: PIC.stone, sill: PIC.stone };
  doorOn(mesh, street, -0.6, 0.6, 2.2);
  doorOn(mesh, yard, -0.5, 0.5, 2.0);
  for (const [lo, hi] of [
    [-3.6, -2.4],
    [2.4, 3.6],
  ])
    windowOn(mesh, street, lo, hi, 0.9, 2.0, stone);
  for (const [lo, hi] of [
    [-3.2, -2.2],
    [2.2, 3.2],
  ])
    windowOn(mesh, yard, lo, hi, 0.9, 1.9, stone);
  for (const side of [-1, 1]) windowOn(mesh, wallOf('x', side, side < 0 ? x0 : x1), 0.0, 0.9, 1.0, 1.9, stone);
}
/** The upper storey's frame over its whitewash: corner posts, a sill rail, a middle rail and a wall plate, studs
 *  between its shuttered windows, close studs under and over them, and braces in the panels; a collar and king post
 *  on each gable. */
function tavernFrame(/** @type {any} */ mesh) {
  const { x0, x1, z0, jetty, floor } = TAVERN,
    top = TAVERN_UPPER.wallH,
    wood = PIC.wood;
  /** A timber of the frame on a wall's face, `low`..`high` up (the storey's height unless given).
   *  @param {Wall} wall @param {number} from @param {number} to @param {number} [low] @param {number} [high] */
  const timber = (wall, from, to, low = floor, high = top) => onWall(mesh, wood, wall, from, to, low, high, 0, 0.045);
  const front = wallOf('z', 1, jetty),
    back = wallOf('z', -1, z0);
  const fronts = [
      [-3.5, -2.5],
      [-0.5, 0.5],
      [2.5, 3.5],
    ],
    backs = [
      [-3.0, -2.0],
      [2.0, 3.0],
    ];
  for (const [wall, windows, studs] of /** @type {Array<[Wall, number[][], number[]]>} */ ([
    [front, fronts, [-4.45, -1.5, 1.5, 4.45]],
    [back, backs, [-4.3, 0, 4.3]],
  ])) {
    timber(wall, x0, x0 + 0.18);
    timber(wall, x1 - 0.18, x1);
    timber(wall, x0, x1, floor, floor + 0.14);
    timber(wall, x0, x1, 3.42, 3.5);
    timber(wall, x0, x1, top - 0.18, top);
    for (const x of studs) timber(wall, x - 0.07, x + 0.07);
    for (const [lo, hi] of windows) {
      windowOn(mesh, wall, lo, hi, 3.6, 4.7, { shutters: true });
      for (let x = lo - 0.05; x <= hi + 0.06; x += (hi - lo + 0.1) / 3) {
        timber(wall, x - 0.04, x + 0.04, floor + 0.14, 3.42);
        timber(wall, x - 0.04, x + 0.04, 4.82, top - 0.18);
      }
    }
  }
  for (const side of [-1, 1]) brace(mesh, back, [side * 0.07, floor + 0.14], [side * 1.2, top - 0.18]);
  for (const side of [-1, 1]) {
    const wall = wallOf('x', side, side < 0 ? x0 : x1);
    timber(wall, z0 - 0.045, z0 + 0.18);
    timber(wall, jetty - 0.18, jetty + 0.045);
    timber(wall, z0, jetty, floor, floor + 0.14);
    timber(wall, z0, jetty, 3.98, 4.06);
    timber(wall, z0, jetty, top - 0.18, top);
    for (const z of [-2.65, -1.05, 0.55]) timber(wall, z - 0.07, z + 0.07);
    for (const [from, to] of [
      [z0 + 0.18, -2.72],
      [jetty - 0.18, 0.62],
    ])
      brace(mesh, wall, [from, floor + 0.14], [to, top - 0.18]);
    // the gable's collar and king post
    timber(wall, -2.4, 0.3, 6.55, 6.7);
    timber(wall, -1.12, -0.98, top, roofTop(TAVERN_UPPER, -1.05) - 0.35);
  }
}
/** The street front's furniture: the hood over the door on its brackets, the lantern by it, the sign hung from its
 *  iron arm, a bench either side of the door and a barrel table with stools before each. */
function tavernStreet(/** @type {any} */ mesh) {
  const { front } = TAVERN;
  hexa(
    mesh,
    PIC.plank,
    [
      [-1.0, 2.74, front],
      [1.0, 2.74, front],
      [1.0, 2.42, 2.42],
      [-1.0, 2.42, 2.42],
      [-1.0, 2.82, front],
      [1.0, 2.82, front],
      [1.0, 2.5, 2.42],
      [-1.0, 2.5, 2.42],
    ],
    {
      top: PIC.slate,
      under: true,
      uv: (point, normal) =>
        normal[1] > 0.3 ? [point[0] / YARD_TILE_M, (point[2] - front) / YARD_TILE_M] : uvOf(point, normal),
    },
  );
  for (const side of [-1, 1]) {
    const x = side * 1.01,
      far = side * 1.05;
    hexa(
      mesh,
      PIC.wood,
      [
        [x, 2.6, front],
        [far, 2.6, front],
        [far, 2.28, 2.44],
        [x, 2.28, 2.44],
        [x, 2.84, front],
        [far, 2.84, front],
        [far, 2.52, 2.44],
        [x, 2.52, 2.44],
      ],
      { under: true },
    );
    beam(mesh, PIC.wood, [side * 0.85, 1.95, front + 0.02], [side * 0.85, 2.44, 2.3], 0.08);
  }
  lantern(mesh, HARBOUR_POINTS.tavern.lantern, wallOf('z', 1, front));
  tavernSign(mesh);
  for (const side of [-1, 1]) {
    const lo = side < 0 ? -4.3 : 1.75,
      hi = side < 0 ? -1.75 : 4.3;
    box(mesh, PIC.plank, lo, 0.42, 1.74, hi, 0.48, 2.1, { top: PIC.wood, under: true });
    for (const x of [lo + 0.15, (lo + hi) / 2, hi - 0.15])
      for (const z of [1.8, 2.04]) box(mesh, PIC.wood, x - 0.03, 0, z - 0.03, x + 0.03, 0.42, z + 0.03);
    const tableX = side * 3.0,
      tableZ = 3.35;
    barrel(mesh, tableX, tableZ, 0.33, 0.92);
    drum(mesh, PIC.wood, tableX, tableZ, 12, 0.5, 0.5, 0.92, 0.97, PIC.wood);
    for (const [dx, dz] of [
      [0.12, 0.1],
      [-0.18, -0.06],
    ]) {
      drum(mesh, PIC.wood, tableX + dx, tableZ + dz, 8, 0.045, 0.045, 0.97, 1.1, PIC.canvas);
      box(mesh, PIC.iron, tableX + dx + 0.045, 1.0, tableZ + dz - 0.01, tableX + dx + 0.08, 1.07, tableZ + dz + 0.01);
    }
    drum(mesh, PIC.stone, tableX - 0.05, tableZ + 0.22, 8, 0.07, 0.05, 0.97, 1.17, PIC.stone);
    for (const turn of [0, 1, 2]) {
      const ang = side * (turn * 2.1 + 0.3),
        stoolX = tableX + Math.cos(ang) * 0.78,
        stoolZ = tableZ + Math.sin(ang) * 0.78;
      drum(mesh, PIC.wood, stoolX, stoolZ, 8, 0.05, 0.05, 0, 0.4, PIC.wood);
      drum(mesh, PIC.plank, stoolX, stoolZ, 8, 0.18, 0.18, 0.4, 0.46, PIC.wood);
    }
  }
}
/** The TAVERN sign: a board across the street's line, hung on two rods from an iron arm out of the upper storey, a
 *  stay over the arm; its two faces each read from their own side. */
function tavernSign(/** @type {any} */ mesh) {
  const { x, z0, z1, y0, y1, arm } = TAVERN_SIGN,
    near = x - SIGN_BOARD.t / 2,
    far = x + SIGN_BOARD.t / 2,
    wall = TAVERN.jetty + 0.045;
  box(mesh, PIC.iron, x - 0.06, arm - 0.22, wall, x + 0.06, arm + 0.25, wall + 0.02);
  mesh.hang(true);
  beam(mesh, PIC.iron, [x, arm, wall + 0.02], [x, arm, z1 + 0.15], 0.05);
  beam(mesh, PIC.iron, [x, arm + 0.55, wall + 0.02], [x, arm + 0.03, z0 + 1.1], 0.03);
  mesh.quad(
    PIC.signTavern,
    [near, y1, z1],
    [near, y1, z0],
    [near, y0, z0],
    [near, y0, z1],
    [0, 0],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 0, 0],
  );
  mesh.quad(
    PIC.signTavern,
    [far, y1, z0],
    [far, y1, z1],
    [far, y0, z1],
    [far, y0, z0],
    [0, 0],
    [1, 0],
    [1, 1],
    [0, 1],
    [1, 0, 0],
  );
  const ends = [0, 0],
    grain = [0.1, 1];
  for (const [y, up] of [
    [y1, 1],
    [y0, -1],
  ])
    mesh.quad(PIC.wood, [near, y, z0], [far, y, z0], [far, y, z1], [near, y, z1], ends, grain, grain, ends, [0, up, 0]);
  for (const [z, out] of [
    [z0, -1],
    [z1, 1],
  ])
    mesh.quad(PIC.wood, [near, y0, z], [far, y0, z], [far, y1, z], [near, y1, z], ends, grain, grain, ends, [
      0,
      0,
      out,
    ]);
  for (const rodZ of [z0 + 0.12, z1 - 0.12])
    box(mesh, PIC.iron, x - 0.015, y1, rodZ - 0.015, x + 0.015, arm, rodZ + 0.015);
  mesh.hang(false);
}

/** THE TAVERN, in its own frame. */
function buildTavern() {
  const mesh = faces();
  tavernGround(mesh);
  shell(mesh, TAVERN_UPPER);
  roofDress(mesh, TAVERN_UPPER, { cap: PIC.slate, capW: 0.13, capH: 0.09 });
  for (const side of [-1, 1]) {
    const [lo, hi] = side < 0 ? [-4.95, -4.35] : [4.35, 4.95];
    chimney(mesh, lo, -1.5, hi, -0.6, 5.0, 9.3, [lo + 0.17, hi - 0.17]);
  }
  tavernFrame(mesh);
  tavernStreet(mesh);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE CHANDLERY ───────────────────────────────────────────────────────────────────────────────────────────────────
/** The chandlery: plank walls on a stone footing under a shingle roof along x, its shop window and door to the
 *  street. @type {Shell} */
const CHANDLERY = Object.freeze({
  ridgeFrom: -3.3,
  ridgeTo: 3.3,
  eaveFrom: -2.9,
  eaveTo: 0.6,
  wallH: 3.0,
  ridge: 4.4,
  along: /** @type {const} */ ('x'),
  walls: PIC.plank,
  roof: PIC.shingle,
  wallT: 0.16,
  thick: 0.12,
  eaves: 0.35,
  verge: 0.3,
});
/** A plank building's frame: a stone footing proud of its walls (open at `doors`, [from, to] along its front), a corner
 *  post at each corner and a wall plate along its two long walls under the eaves.
 *  @param {any} mesh @param {Shell} spec @param {number} footH @param {number[][]} doors */
function plankFrame(mesh, spec, footH, doors) {
  const { ridgeFrom, ridgeTo, eaveFrom, eaveTo, wallH } = spec,
    at = (/** @type {number} */ a, /** @type {number} */ y, /** @type {number} */ b) => shellPoint(spec, a, y, b);
  const block = (/** @type {number} */ rec, /** @type {number[]} */ lo, /** @type {number[]} */ hi, opts = {}) => {
    const [near, far] = [at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])];
    box(
      mesh,
      rec,
      Math.min(near[0], far[0]),
      lo[1],
      Math.min(near[2], far[2]),
      Math.max(near[0], far[0]),
      hi[1],
      Math.max(near[2], far[2]),
      opts,
    );
  };
  const front = spec.along === 'x' ? eaveTo : ridgeTo,
    cuts = [-Infinity, ...doors.flat(), Infinity];
  for (let k = 0; k < cuts.length; k += 2) {
    const lo = Math.max(cuts[k], (spec.along === 'x' ? ridgeFrom : eaveFrom) - 0.08),
      hi = Math.min(cuts[k + 1], (spec.along === 'x' ? ridgeTo : eaveTo) + 0.08);
    box(mesh, PIC.stone, lo, -YARD_SINK, front - 0.1, hi, footH, front + 0.08);
  }
  const back = spec.along === 'x' ? eaveFrom : ridgeFrom,
    left = spec.along === 'x' ? ridgeFrom : eaveFrom,
    right = spec.along === 'x' ? ridgeTo : eaveTo;
  box(mesh, PIC.stone, left - 0.08, -YARD_SINK, back - 0.08, right + 0.08, footH, back + 0.1);
  box(mesh, PIC.stone, left - 0.08, -YARD_SINK, back + 0.1, left + 0.1, footH, front - 0.1);
  box(mesh, PIC.stone, right - 0.1, -YARD_SINK, back + 0.1, right + 0.08, footH, front - 0.1);
  for (const [x, inX] of [
    [left, 1],
    [right, -1],
  ])
    for (const [z, inZ] of [
      [back, 1],
      [front, -1],
    ]) {
      const spanX = [x - inX * 0.04, x + inX * 0.21],
        spanZ = [z - inZ * 0.04, z + inZ * 0.21];
      box(
        mesh,
        PIC.wood,
        Math.min(...spanX),
        footH,
        Math.min(...spanZ),
        Math.max(...spanX),
        wallH - 0.02,
        Math.max(...spanZ),
      );
    }
  for (const b of [eaveFrom, eaveTo]) {
    const out = b === eaveFrom ? -1 : 1;
    block(PIC.wood, [ridgeFrom - 0.05, wallH - 0.2, b - out * 0.02], [ridgeTo + 0.05, wallH - 0.02, b + out * 0.05]);
  }
}
/** The chandlery's front: its shop window over a stall board of wares under a canvas awning, its door, its lantern,
 *  the CHANDLER board on its post, and coils, barrels, oars, a crate and an anchor on the apron. */
function chandleryFront(/** @type {any} */ mesh) {
  const street = wallOf('z', 1, CHANDLERY.eaveTo),
    wallZ = CHANDLERY.eaveTo;
  windowOn(mesh, street, -2.7, -0.5, 0.9, 2.1, { sill: null, bars: false });
  for (const x of [-2.15, -1.6, -1.05]) onWall(mesh, PIC.wood, street, x - 0.025, x + 0.025, 0.9, 2.1, 0, 0.05);
  onWall(mesh, PIC.wood, street, -2.7, -0.5, 1.7, 1.75, 0, 0.05);
  box(mesh, PIC.plank, -2.85, 0.8, wallZ, -0.35, 0.87, wallZ + 0.52, { top: PIC.wood, under: true });
  for (const x of [-2.6, -0.6]) beam(mesh, PIC.iron, [x, 0.42, wallZ + 0.01], [x, 0.78, wallZ + 0.42], 0.03);
  coil(mesh, -2.42, wallZ + 0.26, 0.13, 1, 0.87);
  coil(mesh, -2.07, wallZ + 0.3, 0.11, 2, 0.87);
  drum(mesh, PIC.tar, -1.68, wallZ + 0.28, 8, 0.08, 0.08, 0.87, 1.01, PIC.tar);
  drum(mesh, PIC.brass, -1.32, wallZ + 0.26, 8, 0.11, 0.06, 0.87, 1.04, PIC.brass);
  box(mesh, PIC.wood, -0.95, 0.87, wallZ + 0.2, -0.75, 1.13, wallZ + 0.3);
  box(mesh, PIC.iron, -0.87, 1.13, wallZ + 0.23, -0.83, 1.22, wallZ + 0.27);
  doorOn(mesh, street, 0.5, 1.5, 2.2);
  lantern(mesh, HARBOUR_POINTS.chandlery.lantern, street);
  battens(mesh, PIC.wood, street, -3.0, 3.0, 0.45, 0.35, () => 2.8, [
    [-2.95, -0.25],
    [0.3, 1.7],
    [1.92, 2.18],
  ]);
  // the awning over the window, on its batten and two iron rods
  box(mesh, PIC.wood, -3.0, 2.5, wallZ, -0.2, 2.62, wallZ + 0.06);
  mesh.hang(true);
  hexa(mesh, PIC.canvas, [
    [-2.95, 2.52, wallZ + 0.06],
    [-0.25, 2.52, wallZ + 0.06],
    [-0.25, 2.2, 1.9],
    [-2.95, 2.2, 1.9],
    [-2.95, 2.55, wallZ + 0.06],
    [-0.25, 2.55, wallZ + 0.06],
    [-0.25, 2.23, 1.9],
    [-2.95, 2.23, 1.9],
  ]);
  twoSided(
    mesh,
    PIC.canvas,
    [
      [-2.95, 2.2, 1.91],
      [-0.25, 2.2, 1.91],
      [-0.25, 2.03, 1.91],
      [-2.95, 2.03, 1.91],
    ],
    [
      [0, 0],
      [2.2, 0],
      [2.2, 0.15],
      [0, 0.15],
    ],
    [0, 0, 1],
  );
  for (const x of [-2.9, -0.3]) beam(mesh, PIC.iron, [x, 2.2, wallZ + 0.01], [x, 2.18, 1.88], 0.025);
  mesh.hang(false);
  // the CHANDLER board on its gallows post at the apron's corner
  const postX = 3.35,
    postZ = 2.85,
    armY = 3.3;
  box(mesh, PIC.wood, postX - 0.1, -YARD_SINK, postZ - 0.1, postX + 0.1, 3.75, postZ + 0.1);
  box(mesh, PIC.wood, 1.4, armY, postZ - 0.07, postX + 0.1, armY + 0.14, postZ + 0.07, { under: true });
  beam(mesh, PIC.wood, [postX - 0.08, 3.68, postZ], [2.6, armY + 0.16, postZ], 0.07);
  signboard(mesh, PIC.signChandler, 2.35, armY - 0.22 - SIGN_BOARD.h / 2, postZ, armY);
  // the oars leant on the wall, blades up, and a crate of blocks at their feet
  for (const x of [2.6, 2.85, 3.1]) {
    rod(mesh, PIC.wood, [x, 0, 1.35], [x, 2.45, wallZ + 0.07], 0.03, { sides: 6 });
    plankAlong(mesh, PIC.plank, [x, 1.75, wallZ + 0.267], [x, 2.43, wallZ + 0.075], [1, 0, 0], 0.15, 0.025);
  }
  crate(mesh, 2.45, 0, 1.5, 3.15, 0.5, 2.0);
  // coils and barrels on the apron, and a small anchor laid on the ground
  coil(mesh, -2.95, 1.75, 0.42, 3);
  coil(mesh, -2.2, 2.55, 0.32, 2);
  barrel(mesh, -1.2, 2.55, 0.3, 0.85);
  barrel(mesh, -0.55, 2.75, 0.3, 0.85, PIC.tar);
  const crown = [-3.6, 0.05, 2.87];
  rod(mesh, PIC.iron, crown, [-2.75, 0.05, 2.87], 0.04, { sides: 6 });
  for (const side of [-1, 1]) {
    const tip = [-3.42, 0.06, 2.87 + side * 0.27];
    rod(mesh, PIC.iron, crown, tip, 0.035, { sides: 6 });
    box(mesh, PIC.iron, tip[0] - 0.04, 0, tip[2] - 0.06, tip[0] + 0.1, 0.1, tip[2] + 0.06);
  }
  rod(mesh, PIC.wood, [-2.85, 0, 2.87], [-2.85, 0.55, 2.87], 0.035, { sides: 6 });
  for (let k = 0; k < 6; k++) {
    const ang = (k / 6) * Math.PI * 2,
      next = ((k + 1) / 6) * Math.PI * 2;
    rod(
      mesh,
      PIC.iron,
      [-2.62 + Math.cos(ang) * 0.09, 0.1 + Math.sin(ang) * 0.09, 2.87],
      [-2.62 + Math.cos(next) * 0.09, 0.1 + Math.sin(next) * 0.09, 2.87],
      0.018,
      { sides: 5 },
    );
  }
}
/** The chandlery's sides and back: their battens, a window to each side and one to the back, a stovepipe out of the
 *  back slope. */
function chandleryRest(/** @type {any} */ mesh) {
  const { ridgeFrom, ridgeTo, eaveFrom, eaveTo, wallH } = CHANDLERY;
  for (const side of [-1, 1]) {
    const wall = wallOf('x', side, side < 0 ? ridgeFrom : ridgeTo);
    windowOn(mesh, wall, -1.6, -0.8, 1.1, 2.0, { shutters: true });
    battens(
      mesh,
      PIC.wood,
      wall,
      eaveFrom + 0.35,
      eaveTo - 0.3,
      0.45,
      0.35,
      (z) => Math.min(roofTop(CHANDLERY, z) - 0.3, 4.0),
      [[-2.25, -0.15]],
    );
  }
  const yard = wallOf('z', -1, eaveFrom);
  windowOn(mesh, yard, 0.6, 1.4, 1.1, 1.9, { shutters: true });
  battens(mesh, PIC.wood, yard, ridgeFrom + 0.35, ridgeTo - 0.3, 0.45, 0.35, () => wallH - 0.2, [[-0.05, 2.05]]);
  rod(mesh, PIC.iron, [2.4, 3.0, -2.2], [2.4, 4.75, -2.2], 0.09, { sides: 8 });
  drum(mesh, PIC.iron, 2.4, -2.2, 8, 0.16, 0.04, 4.75, 4.95, PIC.iron);
}

/** THE CHANDLERY, in its own frame. */
function buildChandlery() {
  const mesh = faces();
  shell(mesh, CHANDLERY);
  roofDress(mesh, CHANDLERY);
  plankFrame(mesh, CHANDLERY, 0.35, [[0.32, 1.68]]);
  chandleryFront(mesh);
  chandleryRest(mesh);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE WAREHOUSE ───────────────────────────────────────────────────────────────────────────────────────────────────
/** The warehouse: plank walls on a stone footing, its shingled gable to the street over wide double doors and a loft
 *  door, a hoist beam out of the gable under a little hood. @type {Shell} */
const WAREHOUSE = Object.freeze({
  ridgeFrom: -4.1,
  ridgeTo: 1.9,
  eaveFrom: -4.2,
  eaveTo: 4.2,
  wallH: 4.6,
  ridge: 7.9,
  along: /** @type {const} */ ('z'),
  walls: PIC.plank,
  roof: PIC.shingle,
  wallT: 0.18,
  thick: 0.14,
  eaves: 0.4,
  verge: 0.35,
});
/** A CART WHEEL standing in the y-z plane (its axle along x) at `centre`: an iron tyre on a wooden felloe, six spokes
 *  and a hub. @param {any} mesh @param {number[]} centre @param {number} radius */
function cartWheel(mesh, centre, radius) {
  const [x, y, z] = centre,
    half = 0.035;
  const ringAt = (/** @type {number} */ size, /** @type {number} */ ang, /** @type {number} */ side) => [
    x + side * half,
    y + Math.sin(ang) * size,
    z + Math.cos(ang) * size,
  ];
  for (const [rec, inner, outer] of [
    [PIC.iron, radius - 0.04, radius],
    [PIC.wood, radius - 0.11, radius - 0.04],
  ])
    for (let k = 0; k < 12; k++) {
      const a = (k / 12) * Math.PI * 2,
        b = ((k + 1) / 12) * Math.PI * 2;
      hexa(mesh, rec, [
        ringAt(inner, a, -1),
        ringAt(outer, a, -1),
        ringAt(outer, b, -1),
        ringAt(inner, b, -1),
        ringAt(inner, a, 1),
        ringAt(outer, a, 1),
        ringAt(outer, b, 1),
        ringAt(inner, b, 1),
      ]);
    }
  for (let k = 0; k < 6; k++) {
    const ang = (k / 6) * Math.PI * 2 + 0.26;
    beam(mesh, PIC.wood, ringAt(0.07, ang, 0), ringAt(radius - 0.09, ang, 0), 0.04, 0.045);
  }
  rod(mesh, PIC.wood, [x - 0.07, y, z], [x + 0.07, y, z], 0.08, { ends: PIC.iron });
}
/** The warehouse's street front: its double doors (straps, rings, a threshold), the loft door over them, the hoist
 *  beam and its hood, the block, its rope and hook (hung) and the fall belayed on a cleat by the doors. */
function warehouseFront(/** @type {any} */ mesh) {
  const street = wallOf('z', 1, WAREHOUSE.ridgeTo),
    wallZ = WAREHOUSE.ridgeTo;
  panel(mesh, PIC.door, street, -1.4, 0, 0, 3.2);
  panel(mesh, PIC.door, street, 0, 1.4, 0, 3.2);
  onWall(mesh, PIC.wood, street, -0.05, 0.05, 0, 3.2, 0.02, 0.07);
  for (const [lo, hi] of [
    [-1.62, -1.4],
    [1.4, 1.62],
  ])
    onWall(mesh, PIC.wood, street, lo, hi, 0, 3.2, 0, 0.14);
  onWall(mesh, PIC.wood, street, -1.7, 1.7, 3.2, 3.45, 0, 0.16, { under: true });
  for (const y of [0.5, 1.6, 2.7])
    for (const [lo, hi] of [
      [-1.36, -0.25],
      [0.25, 1.36],
    ])
      onWall(mesh, PIC.iron, street, lo, hi, y - 0.04, y + 0.04, 0.02, 0.045);
  for (const x of [-0.16, 0.16]) onWall(mesh, PIC.iron, street, x - 0.04, x + 0.04, 1.25, 1.33, 0.02, 0.05);
  box(mesh, PIC.stone, -1.6, 0, wallZ - 0.04, 1.6, 0.12, wallZ + 0.5);
  onWall(mesh, PIC.wood, street, WAREHOUSE.eaveFrom, WAREHOUSE.eaveTo, 4.5, 4.7, 0, 0.06);
  panel(mesh, PIC.door, street, -0.7, 0.7, 5.0, 6.5);
  for (const [lo, hi] of [
    [-0.85, -0.7],
    [0.7, 0.85],
  ])
    onWall(mesh, PIC.wood, street, lo, hi, 5.0, 6.5, 0, 0.1);
  onWall(mesh, PIC.wood, street, -0.9, 0.9, 6.5, 6.65, 0, 0.12, { under: true });
  onWall(mesh, PIC.wood, street, -0.9, 0.9, 4.88, 5.0, 0, 0.22, { under: true });
  battens(mesh, PIC.wood, street, -3.85, 3.85, 0.5, 0.7, (x) => roofTop(WAREHOUSE, x) - 0.3, [[-1.78, 1.78]]);
  // the hoist beam, its hood, its block, rope and hook, and the fall to the cleat
  beam(mesh, PIC.wood, [0, 7.05, wallZ - 0.9], [0, 7.05, 3.3], 0.22);
  for (const side of [-1, 1]) {
    const out = side * 0.45;
    hexa(
      mesh,
      PIC.plank,
      [
        [0, 7.44, wallZ],
        [out, 7.12, wallZ],
        [out, 7.12, 3.45],
        [0, 7.44, 3.45],
        [0, 7.5, wallZ],
        [out, 7.18, wallZ],
        [out, 7.18, 3.45],
        [0, 7.5, 3.45],
      ],
      { top: PIC.shingle, under: true },
    );
    hexa(
      mesh,
      PIC.wood,
      [
        [0, 7.26, 3.46],
        [out, 6.94, 3.46],
        [out, 6.94, 3.5],
        [0, 7.26, 3.5],
        [0, 7.48, 3.46],
        [out, 7.16, 3.46],
        [out, 7.16, 3.5],
        [0, 7.48, 3.5],
      ],
      { under: true },
    );
  }
  box(mesh, PIC.wood, -0.09, 6.62, 3.08, 0.09, 6.9, 3.24, { under: true });
  box(mesh, PIC.iron, -0.02, 6.9, 3.14, 0.02, 6.95, 3.18);
  box(mesh, PIC.iron, 1.47, 1.47, wallZ + 0.14, 1.63, 1.53, wallZ + 0.18);
  mesh.hang(true);
  beam(mesh, PIC.rope, [0, 6.62, 3.12], [0, 2.75, 3.12], 0.03);
  beam(mesh, PIC.iron, [0, 2.75, 3.12], [0, 2.56, 3.12], 0.025);
  beam(mesh, PIC.iron, [0, 2.56, 3.12], [0, 2.64, 3.03], 0.025);
  beam(mesh, PIC.rope, [0.05, 6.64, 3.2], [1.55, 1.53, wallZ + 0.18], 0.025);
  mesh.hang(false);
}
/** The warehouse's sides and back - their battens, shuttered windows high up, a loft window in the back gable - and
 *  what stands by it: crates stacked left of the doors, barrels right of them, a hand cart loaded along its side. */
function warehouseYard(/** @type {any} */ mesh) {
  const { ridgeFrom, ridgeTo, eaveFrom, eaveTo, wallH } = WAREHOUSE;
  for (const side of [-1, 1]) {
    const wall = wallOf('x', side, side < 0 ? eaveFrom : eaveTo);
    for (const [lo, hi] of [
      [-3.2, -2.4],
      [-0.6, 0.2],
    ])
      windowOn(mesh, wall, lo, hi, 2.6, 3.4, { shutters: true });
    battens(mesh, PIC.wood, wall, ridgeFrom + 0.35, ridgeTo - 0.3, 0.5, 0.7, () => wallH - 0.2, [
      [-3.85, -1.75],
      [-1.25, 0.85],
    ]);
  }
  const yard = wallOf('z', -1, ridgeFrom);
  windowOn(mesh, yard, -0.5, 0.5, 5.2, 6.0, { bars: false });
  battens(mesh, PIC.wood, yard, eaveFrom + 0.35, eaveTo - 0.3, 0.5, 0.7, (x) => roofTop(WAREHOUSE, x) - 0.3, [
    [-0.65, 0.65],
  ]);
  // crates stacked left of the doors, barrels right of them
  crate(mesh, -4.1, 0, 2.15, -3.3, 0.75, 2.95);
  crate(mesh, -3.25, 0, 2.2, -2.5, 0.7, 2.9);
  crate(mesh, -4.0, 0.75, 2.25, -3.35, 1.35, 2.85);
  crate(mesh, -3.95, 0, 3.05, -3.2, 0.65, 3.75);
  box(mesh, PIC.canvas, -3.15, 0.7, 2.3, -2.62, 0.95, 2.78);
  for (const [x, z, head] of [
    [2.45, 2.5, PIC.wood],
    [3.15, 2.4, PIC.tar],
    [3.85, 2.55, PIC.wood],
    [2.8, 3.2, PIC.tar],
  ])
    barrel(mesh, x, z, 0.32, 0.9, head);
  barrel(mesh, 3.15, 2.4, 0.22, 0.5, PIC.wood, 0.9);
  // the hand cart: its wheels on their axle, a bed on two bearers run forward into its handles, a leg under them
  for (const x of [4.62, 5.78]) cartWheel(mesh, [x, 0.42, -1.0], 0.42);
  rod(mesh, PIC.iron, [4.55, 0.42, -1.0], [5.85, 0.42, -1.0], 0.03, { sides: 6 });
  for (const x of [4.85, 5.55]) {
    box(mesh, PIC.wood, x - 0.05, 0.48, -1.85, x + 0.05, 0.62, 0.6, { under: true });
    box(mesh, PIC.wood, x - 0.03, 0, 0.32, x + 0.03, 0.48, 0.38);
  }
  rod(mesh, PIC.wood, [4.75, 0.55, 0.55], [5.65, 0.55, 0.55], 0.03, { sides: 6 });
  box(mesh, PIC.plank, 4.7, 0.62, -1.75, 5.7, 0.68, -0.2, { under: true });
  for (const [x0, z0, x1, z1] of [
    [4.7, -1.75, 4.74, -0.2],
    [5.66, -1.75, 5.7, -0.2],
    [4.74, -1.75, 5.66, -1.71],
    [4.74, -0.24, 5.66, -0.2],
  ])
    box(mesh, PIC.plank, x0, 0.68, z0, x1, 0.92, z1, { top: PIC.wood });
  box(mesh, PIC.canvas, 4.78, 0.68, -1.6, 5.18, 0.98, -1.0);
  box(mesh, PIC.canvas, 5.2, 0.68, -0.9, 5.6, 0.95, -0.4);
  coil(mesh, 5.42, -1.4, 0.2, 1, 0.68);
}

/** THE WAREHOUSE, in its own frame. */
function buildWarehouse() {
  const mesh = faces();
  shell(mesh, WAREHOUSE);
  roofDress(mesh, WAREHOUSE);
  plankFrame(mesh, WAREHOUSE, 0.7, [[-1.62, 1.62]]);
  warehouseFront(mesh);
  warehouseYard(mesh);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE FISHERMEN'S COTTAGES ────────────────────────────────────────────────────────────────────────────────────────
/** A cottage's body, x0..x1 by z0..z1 (its walls' outer faces), and its three looks: whitewash under thatch with a
 *  tarred skirt, stone under slate with shutters, whitewash on a stone plinth with quoins under shingles. */
const COTTAGE = Object.freeze({ x0: -2.5, x1: 2.5, z0: -2.2, z1: 1.3 });
const COTTAGE_LOOKS = Object.freeze([
  Object.freeze({
    walls: PIC.whitewash,
    roof: PIC.thatch,
    wallH: 2.5,
    ridge: 4.6,
    thick: 0.32,
    eaves: 0.4,
    chimney: 1,
    door: Object.freeze([-0.45, 0.45]),
    windows: Object.freeze([Object.freeze([-1.75, -1.05]), Object.freeze([1.05, 1.75])]),
  }),
  Object.freeze({
    walls: PIC.stone,
    roof: PIC.slate,
    wallH: 2.4,
    ridge: 3.85,
    thick: 0.14,
    eaves: 0.3,
    chimney: -1,
    door: Object.freeze([0.2, 1.0]),
    windows: Object.freeze([Object.freeze([-1.75, -1.05]), Object.freeze([1.55, 2.05])]),
  }),
  Object.freeze({
    walls: PIC.whitewash,
    roof: PIC.shingle,
    wallH: 2.4,
    ridge: 4.0,
    thick: 0.12,
    eaves: 0.35,
    chimney: 1,
    door: Object.freeze([-0.45, 0.35]),
    windows: Object.freeze([Object.freeze([-1.9, -1.2]), Object.freeze([0.9, 1.6])]),
  }),
]);
/** A BASE COURSE round x0..x1 by z0..z1 up to `high`, `out` proud of the walls, open at the front's door (`door`).
 *  @param {any} mesh @param {number} rec @param {number} x0 @param {number} z0 @param {number} x1 @param {number} z1
 *  @param {number} high @param {number} out @param {ReadonlyArray<number>} door */
function baseCourse(mesh, rec, x0, z0, x1, z1, high, out, door) {
  const low = -YARD_SINK;
  box(mesh, rec, x0 - out, low, z1 - 0.1, door[0] - 0.18, high, z1 + out);
  box(mesh, rec, door[1] + 0.18, low, z1 - 0.1, x1 + out, high, z1 + out);
  box(mesh, rec, x0 - out, low, z0 - out, x1 + out, high, z0 + 0.1);
  box(mesh, rec, x0 - out, low, z0 + 0.1, x0 + 0.1, high, z1 - 0.1);
  box(mesh, rec, x1 - 0.1, low, z0 + 0.1, x1 + out, high, z1 - 0.1);
}
/** A cottage's shell as the shell builder takes it. @param {number} look */
function cottageShell(look) {
  const style = COTTAGE_LOOKS[look];
  return /** @type {Shell} */ ({
    ridgeFrom: COTTAGE.x0,
    ridgeTo: COTTAGE.x1,
    eaveFrom: COTTAGE.z0,
    eaveTo: COTTAGE.z1,
    wallH: style.wallH,
    ridge: style.ridge,
    along: 'x',
    walls: style.walls,
    roof: style.roof,
    slab: style.roof === PIC.thatch ? PIC.thatch : PIC.plank,
    thick: style.thick,
    eaves: style.eaves,
    verge: 0.3,
    wallT: 0.35,
  });
}
/** A FISHERMAN'S COTTAGE in one of its looks: its shell and roof, a chimney at one gable, its door over a step and two
 *  windows to the street, one to the back and one in the other gable; and by it its own gear - lobster pots and a coil,
 *  a net drying on its frame, or a water butt and a bench. @param {number} look */
function buildCottage(look) {
  const mesh = faces(),
    style = COTTAGE_LOOKS[look],
    spec = cottageShell(look),
    { x0, x1, z0, z1 } = COTTAGE,
    stone = style.walls === PIC.stone;
  shell(mesh, spec);
  if (style.roof === PIC.thatch) {
    roofDress(mesh, spec, { cap: PIC.thatch, capW: 0.24, capH: 0.14, boards: false, tailStep: 0 });
    const { mid } = roofOf(spec);
    for (const side of [-1, 1]) {
      const z = mid + side * 0.42;
      rod(mesh, PIC.wood, [x0 - 0.25, roofTop(spec, z) + 0.02, z], [x1 + 0.25, roofTop(spec, z) + 0.02, z], 0.025, {
        sides: 5,
      });
    }
  } else if (style.roof === PIC.slate) roofDress(mesh, spec, { cap: PIC.slate, capW: 0.12, capH: 0.08, tailStep: 0 });
  else roofDress(mesh, spec);
  const [stackLo, stackHi] = style.chimney > 0 ? [1.85, 2.35] : [-2.35, -1.85];
  chimney(mesh, stackLo, -0.75, stackHi, -0.15, style.wallH - 0.4, style.ridge + 0.85, [(stackLo + stackHi) / 2]);
  if (look === 0) baseCourse(mesh, PIC.tar, x0, z0, x1, z1, 0.4, 0.02, style.door);
  if (look === 2) {
    baseCourse(mesh, PIC.stone, x0, z0, x1, z1, 0.45, 0.05, style.door);
    quoins(mesh, x0, z0, x1, z1, 0.45, style.wallH - 0.05);
  }
  const street = wallOf('z', 1, z1),
    opening = { frame: PIC.wood, sill: PIC.stone, head: stone ? PIC.stone : PIC.wood, shutters: look === 1 };
  doorOn(mesh, street, style.door[0], style.door[1], 1.85);
  for (const [lo, hi] of style.windows) windowOn(mesh, street, lo, hi, 0.95, 1.6, opening);
  windowOn(mesh, wallOf('z', -1, z0), -0.4, 0.4, 1.0, 1.6, { ...opening, shutters: false });
  windowOn(mesh, wallOf('x', -style.chimney, style.chimney > 0 ? x0 : x1), -0.85, -0.15, 1.0, 1.6, {
    ...opening,
    shutters: false,
  });
  if (look === 0) {
    lobsterPot(mesh, 0.95, 1.75);
    lobsterPot(mesh, 0.95, 1.75, 0.4);
    lobsterPot(mesh, 1.6, 1.95);
    coil(mesh, -1.0, 1.95, 0.3, 2);
  } else if (look === 1) {
    for (const z of [-1.5, 0.6]) box(mesh, PIC.wood, 2.8, -YARD_SINK, z - 0.05, 2.9, 1.9, z + 0.05);
    box(mesh, PIC.wood, 2.81, 1.82, -1.6, 2.89, 1.9, 0.7, { under: true });
    mesh.hang(true);
    for (const side of [-1, 1])
      mesh.quad(
        PIC.net,
        [2.85 + side * 0.05, 0.3, -1.42],
        [2.85 + side * 0.05, 0.3, 0.52],
        [2.85 + side * 0.02, 1.81, 0.52],
        [2.85 + side * 0.02, 1.81, -1.42],
        [0, 0],
        [3.2, 0],
        [3.2, -2.5],
        [0, -2.5],
        [side, 0, 0],
      );
    mesh.hang(false);
    lobsterPot(mesh, -2.1, 1.85);
  } else {
    barrel(mesh, 2.87, 0.9, 0.3, 0.95, PIC.water);
    box(mesh, PIC.plank, 0.75, 0.42, 1.42, 1.75, 0.47, 1.74, { top: PIC.wood, under: true });
    for (const x of [0.85, 1.65]) box(mesh, PIC.wood, x - 0.03, 0, 1.47, x + 0.03, 0.42, 1.69);
  }
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE NET SHED ────────────────────────────────────────────────────────────────────────────────────────────────────
/** The net shed: tall and narrow, of tarred boards on a stone footing, its steep shingled gable to the street.
 *  @type {Shell} */
const NETSHED = Object.freeze({
  ridgeFrom: -2.0,
  ridgeTo: 1.1,
  eaveFrom: -1.4,
  eaveTo: 1.4,
  wallH: 3.6,
  ridge: 5.4,
  along: /** @type {const} */ ('z'),
  walls: PIC.tar,
  roof: PIC.shingle,
  wallT: 0.15,
  thick: 0.12,
  eaves: 0.3,
  verge: 0.3,
});
/** THE NET SHED, in its own frame: its wide doors and the loft door over them with a hoist hook, tarred battens, a
 *  shuttered window high on one side; nets drying on their rail along that side, floats along their heads; oars leant
 *  on the other side; a basket of floats, lobster pots and a buoy at its front. */
function buildNetshed() {
  const mesh = faces(),
    { ridgeFrom, ridgeTo, eaveFrom, eaveTo } = NETSHED,
    street = wallOf('z', 1, ridgeTo);
  shell(mesh, NETSHED);
  roofDress(mesh, NETSHED, { tailStep: 0.55 });
  plankFrame(mesh, NETSHED, 0.3, [[-0.93, 0.93]]);
  panel(mesh, PIC.door, street, -0.75, 0, 0, 2.4);
  panel(mesh, PIC.door, street, 0, 0.75, 0, 2.4);
  onWall(mesh, PIC.wood, street, -0.04, 0.04, 0, 2.4, 0.02, 0.06);
  for (const [lo, hi] of [
    [-0.9, -0.75],
    [0.75, 0.9],
  ])
    onWall(mesh, PIC.wood, street, lo, hi, 0, 2.4, 0, 0.11);
  onWall(mesh, PIC.wood, street, -0.95, 0.95, 2.4, 2.56, 0, 0.13, { under: true });
  for (const y of [0.45, 1.95])
    for (const [lo, hi] of [
      [-0.71, -0.12],
      [0.12, 0.71],
    ])
      onWall(mesh, PIC.iron, street, lo, hi, y - 0.035, y + 0.035, 0.02, 0.045);
  onWall(mesh, PIC.stone, street, -0.93, 0.93, 0, 0.15, -0.04, 0.35);
  panel(mesh, PIC.door, street, -0.35, 0.35, 3.85, 4.55);
  onWall(mesh, PIC.wood, street, -0.45, 0.45, 4.55, 4.67, 0, 0.1, { under: true });
  onWall(mesh, PIC.wood, street, -0.45, 0.45, 3.75, 3.85, 0, 0.16, { under: true });
  beam(mesh, PIC.iron, [0, 4.95, ridgeTo - 0.1], [0, 4.95, ridgeTo + 0.45], 0.05);
  beam(mesh, PIC.iron, [0, 4.95, ridgeTo + 0.42], [0, 4.7, ridgeTo + 0.42], 0.025);
  battens(mesh, PIC.tar, street, -1.15, 1.15, 0.4, 0.3, (x) => roofTop(NETSHED, x) - 0.3, [[-0.98, 0.98]]);
  const far = wallOf('x', 1, eaveTo),
    near = wallOf('x', -1, eaveFrom);
  windowOn(mesh, far, -1.2, -0.6, 2.5, 3.0, { shutters: true, sill: null });
  battens(mesh, PIC.tar, far, ridgeFrom + 0.22, ridgeTo - 0.3, 0.4, 0.3, () => 3.4, [[-1.65, -0.15]]);
  battens(mesh, PIC.tar, near, ridgeFrom + 0.22, ridgeTo - 0.3, 0.4, 0.3, () => 3.4, []);
  battens(
    mesh,
    PIC.tar,
    wallOf('z', -1, ridgeFrom),
    eaveFrom + 0.3,
    eaveTo - 0.3,
    0.4,
    0.3,
    (x) => roofTop(NETSHED, x) - 0.3,
    [],
  );
  // the nets on their rail, floats along their heads
  for (const z of [-1.6, 0.7]) box(mesh, PIC.wood, 2.1, -YARD_SINK, z - 0.05, 2.2, 2.3, z + 0.05);
  box(mesh, PIC.wood, 2.11, 2.2, -1.7, 2.19, 2.3, 0.8, { under: true });
  mesh.hang(true);
  for (const side of [-1, 1]) {
    mesh.quad(
      PIC.net,
      [2.15 + side * 0.06, 0.35, -1.5],
      [2.15 + side * 0.06, 0.35, 0.6],
      [2.15 + side * 0.02, 2.19, 0.6],
      [2.15 + side * 0.02, 2.19, -1.5],
      [0, 0],
      [3.5, 0],
      [3.5, -3.1],
      [0, -3.1],
      [side, 0, 0],
    );
    for (let z = -1.4; z < 0.6; z += 0.35)
      drum(mesh, PIC.wood, 2.15 + side * 0.035, z, 6, 0.035, 0.035, 2.02, 2.1, PIC.wood);
  }
  mesh.hang(false);
  // the oars leant on the near side, blades up
  for (const z of [-1.3, -0.95, -0.6]) {
    const foot = [-2.05, 0, z],
      head = [eaveFrom - 0.07, 2.5, z],
      at = (/** @type {number} */ up) => plus(foot, times(minus(head, foot), up / 2.5));
    rod(mesh, PIC.wood, foot, head, 0.03, { sides: 6 });
    plankAlong(mesh, PIC.plank, at(1.8), at(2.48), [0, 0, 1], 0.15, 0.025);
  }
  // at its front: a basket of floats, lobster pots, a buoy
  drum(mesh, PIC.hay, -1.85, 1.6, 10, 0.27, 0.32, 0, 0.45, PIC.hay);
  for (const [dx, dz] of [
    [-0.1, -0.08],
    [0.1, 0.02],
    [-0.02, 0.14],
  ])
    drum(mesh, PIC.wood, -1.85 + dx, 1.6 + dz, 6, 0.06, 0.06, 0.45, 0.55, PIC.wood);
  lobsterPot(mesh, 1.85, 1.6);
  lobsterPot(mesh, 1.85, 1.6, 0.4);
  drum(mesh, PIC.tar, 1.3, 1.95, 8, 0.12, 0.2, 0, 0.3, PIC.tar);
  drum(mesh, PIC.tar, 1.3, 1.95, 8, 0.2, 0.06, 0.3, 0.5, PIC.tar);
  drum(mesh, PIC.iron, 1.3, 1.95, 6, 0.03, 0.03, 0.5, 0.62, PIC.iron);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE SMOKEHOUSE ──────────────────────────────────────────────────────────────────────────────────────────────────
/** The smokehouse: a small stone house under a slate gable to the street, a louvred vent astride its ridge.
 *  @type {Shell} */
const SMOKEHOUSE = Object.freeze({
  ridgeFrom: -1.9,
  ridgeTo: 0.5,
  eaveFrom: -1.7,
  eaveTo: 0.5,
  wallH: 2.3,
  ridge: 3.4,
  along: /** @type {const} */ ('z'),
  walls: PIC.stone,
  roof: PIC.slate,
  wallT: 0.35,
  thick: 0.14,
  eaves: 0.3,
  verge: 0.25,
});
/** The vent astride the smokehouse's ridge: four posts, louvres slanting down and out on its two sides, boarded ends,
 *  and its own little slate gable. */
function smokeVent(/** @type {any} */ mesh) {
  const mid = roofOf(SMOKEHOUSE).mid,
    z0 = -1.0,
    z1 = -0.4;
  for (const dx of [-0.3, 0.3])
    for (const z of [z0, z1]) box(mesh, PIC.wood, mid + dx - 0.03, 3.0, z - 0.03, mid + dx + 0.03, 3.85, z + 0.03);
  for (const z of [z0, z1]) box(mesh, PIC.plank, mid - 0.27, 3.0, z - 0.015, mid + 0.27, 3.85, z + 0.015);
  for (const side of [-1, 1])
    for (let k = 0; k < 4; k++) {
      const low = 3.14 + k * 0.17,
        outer = mid + side * 0.32,
        inner = mid + side * 0.2;
      hexa(mesh, PIC.wood, [
        [outer, low, z0 + 0.03],
        [inner, low + 0.1, z0 + 0.03],
        [inner, low + 0.1, z1 - 0.03],
        [outer, low, z1 - 0.03],
        [outer, low + 0.025, z0 + 0.03],
        [inner, low + 0.125, z0 + 0.03],
        [inner, low + 0.125, z1 - 0.03],
        [outer, low + 0.025, z1 - 0.03],
      ]);
    }
  for (const side of [-1, 1])
    hexa(
      mesh,
      PIC.plank,
      [
        [mid, 4.05, z0 - 0.15],
        [mid, 4.05, z1 + 0.15],
        [mid + side * 0.45, 3.8, z1 + 0.15],
        [mid + side * 0.45, 3.8, z0 - 0.15],
        [mid, 4.1, z0 - 0.15],
        [mid, 4.1, z1 + 0.15],
        [mid + side * 0.45, 3.85, z1 + 0.15],
        [mid + side * 0.45, 3.85, z0 - 0.15],
      ],
      { top: PIC.slate, under: true },
    );
  box(mesh, PIC.slate, mid - 0.06, 4.06, z0 - 0.17, mid + 0.06, 4.15, z1 + 0.17, { under: true });
}
/** THE SMOKEHOUSE, in its own frame: its shell and vent, a low door over a step, an iron stoking hatch in its side; a
 *  rack of fish drying on three slatted shelves under a little pent roof beside it, a crate of fish, a woodpile, a
 *  chopping block with its axe. */
function buildSmokehouse() {
  const mesh = faces(),
    { ridgeTo, eaveTo } = SMOKEHOUSE;
  shell(mesh, SMOKEHOUSE);
  roofDress(mesh, SMOKEHOUSE, { cap: PIC.slate, capW: 0.12, capH: 0.08, tailStep: 0 });
  smokeVent(mesh);
  const street = wallOf('z', 1, ridgeTo),
    side = wallOf('x', 1, eaveTo);
  doorOn(mesh, street, -1.0, -0.25, 1.75, { stepOut: 0.35 });
  panel(mesh, PIC.iron, side, -0.9, -0.4, 0.25, 0.7);
  onWall(mesh, PIC.stone, side, -1.0, -0.3, 0.7, 0.82, 0, 0.08, { under: true });
  onWall(mesh, PIC.stone, side, -1.0, -0.3, 0.15, 0.25, 0, 0.1);
  box(mesh, PIC.iron, eaveTo + 0.02, 0.44, -0.5, eaveTo + 0.06, 0.5, -0.42);
  // the drying rack: its posts, three slatted shelves of fish, a pent roof of shingles over them
  for (const x of [0.95, 2.05])
    for (const z of [-1.6, -0.15, 1.3])
      box(mesh, PIC.wood, x - 0.05, -YARD_SINK, z - 0.05, x + 0.05, x < 1 ? 2.1 : 1.97, z + 0.05);
  for (const y of [0.7, 1.15, 1.6])
    box(mesh, PIC.plank, 0.88, y - 0.04, -1.72, 2.12, y, 1.42, { top: PIC.fish, under: true });
  hexa(
    mesh,
    PIC.plank,
    [
      [0.82, 2.08, -1.78],
      [2.18, 1.94, -1.78],
      [2.18, 1.94, 1.48],
      [0.82, 2.08, 1.48],
      [0.82, 2.14, -1.78],
      [2.18, 2.0, -1.78],
      [2.18, 2.0, 1.48],
      [0.82, 2.14, 1.48],
    ],
    { top: PIC.shingle, under: true },
  );
  crate(mesh, 1.2, 0, 1.6, 1.9, 0.4, 2.1, PIC.fish);
  // the woodpile, its logs along z; the chopping block and its axe
  for (const [row, columns] of /** @type {Array<[number, number[]]>} */ ([
    [0, [-2.05, -1.81, -1.57, -1.33]],
    [1, [-1.93, -1.69, -1.45]],
    [2, [-1.81, -1.57]],
  ]))
    for (const x of columns) logZ(mesh, PIC.wood, x, 0.12 + row * 0.21, 0.88, 1.95, 0.12, { sides: 7, end: PIC.plank });
  drum(mesh, PIC.wood, 0.2, 1.5, 9, 0.26, 0.24, 0, 0.45, PIC.plank);
  box(mesh, PIC.iron, 0.14, 0.4, 1.4, 0.22, 0.54, 1.56);
  beam(mesh, PIC.wood, [0.18, 0.5, 1.48], [0.55, 0.92, 1.72], 0.04);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE FISH MARKET ─────────────────────────────────────────────────────────────────────────────────────────────────
/** The market's canopy: its posts (x by z), the plates and tie beams on them, its ridge and its eaves. */
const MARKET = Object.freeze({
  posts: Object.freeze({ xs: Object.freeze([-3.9, 0, 3.9]), zs: Object.freeze([-2.2, 2.2]) }),
  plate: 2.75,
  ridge: 4.2,
  edge: 2.75,
  verge: 4.4,
  thick: 0.12,
});
/** The canopy's roof top a distance `across` from its ridge (its fall: a metre's 0.435). @param {number} across */
const marketRoof = (across) => MARKET.ridge - Math.abs(across) * 0.435;
/** The canopy: its six posts, the plates along x and tie beams across on them, a king post on each tie beam to the
 *  ridge beam, knee braces, rafters under its two shingled slabs, bargeboards and a ridge board, and a line of bunting
 *  along its front. */
function marketCanopy(/** @type {any} */ mesh) {
  const { posts, plate, ridge, edge, verge, thick } = MARKET,
    top = plate + 0.2;
  for (const x of posts.xs)
    for (const z of posts.zs) {
      box(mesh, PIC.wood, x - 0.1, -YARD_SINK, z - 0.1, x + 0.1, plate, z + 0.1);
      for (const dx of [-1, 1])
        if (Math.abs(x + dx * 0.55) < 4.0)
          beam(mesh, PIC.wood, [x + dx * 0.08, 2.15, z], [x + dx * 0.55, plate, z], 0.08);
      beam(mesh, PIC.wood, [x, 2.15, z - Math.sign(z) * 0.08], [x, plate, z - Math.sign(z) * 0.55], 0.08);
    }
  for (const z of posts.zs) box(mesh, PIC.wood, -4.15, plate, z - 0.11, 4.15, top, z + 0.11, { under: true });
  for (const x of posts.xs) {
    box(mesh, PIC.wood, x - 0.09, plate + 0.05, -2.32, x + 0.09, top, 2.32, { under: true });
    box(mesh, PIC.wood, x - 0.08, top, -0.08, x + 0.08, 3.92, 0.08);
    for (const side of [-1, 1]) beam(mesh, PIC.wood, [x, top + 0.05, side * 1.3], [x, 3.75, side * 0.06], 0.07);
  }
  box(mesh, PIC.wood, -4.2, 3.86, -0.08, 4.2, 4.0, 0.08, { under: true });
  const uv = (/** @type {number[]} */ point, /** @type {number[]} */ normal) =>
    normal[1] > 0.3 ? [point[0] / YARD_TILE_M, Math.abs(point[2]) / YARD_TILE_M] : uvOf(point, normal);
  const low = marketRoof(edge);
  for (const side of [-1, 1]) {
    const z = side * edge;
    hexa(
      mesh,
      PIC.plank,
      [
        [-verge, ridge - thick, 0],
        [verge, ridge - thick, 0],
        [verge, low - thick, z],
        [-verge, low - thick, z],
        [-verge, ridge, 0],
        [verge, ridge, 0],
        [verge, low, z],
        [-verge, low, z],
      ],
      { top: PIC.shingle, under: true, uv },
    );
    for (let x = -4.0; x <= 4.01; x += 0.8)
      beam(
        mesh,
        PIC.wood,
        [x, marketRoof(0.15) - thick - 0.06, side * 0.15],
        [x, low - thick - 0.06, z - side * 0.04],
        0.07,
        0.09,
      );
    for (const [near, far] of [
      [-verge - 0.05, -verge - 0.01],
      [verge + 0.01, verge + 0.05],
    ])
      hexa(
        mesh,
        PIC.wood,
        [
          [near, ridge - 0.29, 0],
          [far, ridge - 0.29, 0],
          [far, low - 0.29, z],
          [near, low - 0.29, z],
          [near, ridge - 0.03, 0],
          [far, ridge - 0.03, 0],
          [far, low - 0.03, z],
          [near, low - 0.03, z],
        ],
        { under: true },
      );
  }
  box(mesh, PIC.wood, -verge - 0.02, ridge - 0.04, -0.1, verge + 0.02, ridge + 0.07, 0.1, { under: true });
  // the bunting along the front plate: a cord, and its flags hanging from it in turn
  const front = posts.zs[1] + 0.13,
    flags = [BUNTING_FLAGS.saltire, BUNTING_FLAGS.band, BUNTING_FLAGS.chequer, BUNTING_FLAGS.border];
  mesh.hang(true);
  rod(mesh, PIC.rope, [-3.75, plate - 0.03, front], [3.75, plate - 0.03, front], 0.008, { sides: 4 });
  for (let k = 0; k < 12; k++) {
    const x = -3.5 + k * 0.62,
      [left, upper, right, lower] = flags[k % 4];
    const uvs = [
      [right, upper],
      [left, upper],
      [(left + right) / 2, lower],
    ];
    for (const out of [
      [0, 0, 1],
      [0, 0, -1],
    ])
      triFacing(
        mesh,
        PIC.bunting,
        [x - 0.15, plate - 0.04, front],
        [x + 0.15, plate - 0.04, front],
        [x, plate - 0.36, front],
        out,
        uvs,
      );
  }
  mesh.hang(false);
}
/** A TRESTLE TABLE x0..x1 by z0..z1, its top at `high` worn in `top`: two splayed trestles, a stretcher between them.
 *  @param {any} mesh @param {number} x0 @param {number} z0 @param {number} x1 @param {number} z1 @param {number} high
 *  @param {number} top */
function trestleTable(mesh, x0, z0, x1, z1, high, top) {
  box(mesh, PIC.plank, x0, high - 0.05, z0, x1, high, z1, { top, under: true });
  const midZ = (z0 + z1) / 2;
  for (const x of [x0 + 0.3, x1 - 0.3]) {
    box(mesh, PIC.wood, x - 0.04, high - 0.11, z0 + 0.08, x + 0.04, high - 0.05, z1 - 0.08, { under: true });
    for (const side of [-1, 1])
      beam(mesh, PIC.wood, [x, high - 0.11, midZ + side * 0.22], [x, 0, midZ + side * 0.4], 0.05);
  }
  box(mesh, PIC.wood, x0 + 0.34, 0.28, midZ - 0.03, x1 - 0.34, 0.34, midZ + 0.03, { under: true });
}
/** THE FISH MARKET, in its own frame: its canopy, two trestle tables laid with fish, a board and knife on one, a beam
 *  scale hung between them; baskets and crates of fish, a barrel, a bucket and the fishmonger's stool. */
function buildMarket() {
  const mesh = faces();
  marketCanopy(mesh);
  trestleTable(mesh, -3.3, 0.2, -0.7, 1.1, 0.85, PIC.fish);
  trestleTable(mesh, 0.7, 0.2, 3.3, 1.1, 0.85, PIC.fish);
  box(mesh, PIC.wood, -1.5, 0.85, 0.3, -1.1, 0.88, 0.6);
  box(mesh, PIC.iron, -1.45, 0.85, 0.66, -1.2, 0.86, 0.69);
  box(mesh, PIC.wood, -1.12, 0.85, 0.65, -1.02, 0.875, 0.7);
  // the scale on its chain from the middle tie beam: its beam and two pans on their chains
  mesh.hang(true);
  beam(mesh, PIC.iron, [0, MARKET.plate + 0.05, 0.65], [0, 1.64, 0.65], 0.015);
  beam(mesh, PIC.iron, [-0.42, 1.6, 0.65], [0.42, 1.6, 0.65], 0.03);
  for (const x of [-0.38, 0.38]) {
    for (let k = 0; k < 3; k++) {
      const ang = (k / 3) * Math.PI * 2 + 0.5;
      beam(mesh, PIC.iron, [x, 1.59, 0.65], [x + Math.cos(ang) * 0.13, 1.21, 0.65 + Math.sin(ang) * 0.13], 0.008);
    }
    drum(mesh, PIC.brass, x, 0.65, 10, 0.1, 0.16, 1.12, 1.2, PIC.brass);
  }
  mesh.hang(false);
  // baskets and crates of fish, a barrel, a bucket of water, the stool behind the table
  for (const [x, z] of [
    [-3.7, 1.6],
    [3.65, 1.7],
    [1.05, 1.75],
  ])
    drum(mesh, PIC.hay, x, z, 10, 0.24, 0.3, 0, 0.4, PIC.fish);
  crate(mesh, 2.4, 0, -0.9, 3.1, 0.4, -0.3, PIC.fish);
  crate(mesh, 2.5, 0.4, -0.85, 3.0, 0.75, -0.35, PIC.fish);
  crate(mesh, -3.6, 0, -1.2, -2.9, 0.4, -0.6, PIC.fish);
  barrel(mesh, 3.75, -1.3, 0.3, 0.85);
  drum(mesh, PIC.plank, 1.4, -0.4, 10, 0.13, 0.16, 0, 0.3, PIC.water);
  drum(mesh, PIC.wood, -1.15, -0.5, 8, 0.05, 0.05, 0, 0.45, PIC.wood);
  drum(mesh, PIC.plank, -1.15, -0.5, 8, 0.17, 0.17, 0.45, 0.5, PIC.wood);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE WELL ────────────────────────────────────────────────────────────────────────────────────────────────────────
/** A RING of stone about the middle: twelve blocks from radius `inner` to `outer`, `low` to `high`, half a block off
 *  the axes. @param {any} mesh @param {number} inner @param {number} outer @param {number} low @param {number} high */
function stoneRing(mesh, inner, outer, low, high) {
  const at = (/** @type {number} */ size, /** @type {number} */ ang, /** @type {number} */ y) => [
    Math.cos(ang) * size,
    y,
    Math.sin(ang) * size,
  ];
  for (let k = 0; k < 12; k++) {
    const a = ((k + 0.5) / 12) * Math.PI * 2,
      b = ((k + 1.5) / 12) * Math.PI * 2;
    hexa(mesh, PIC.stone, [
      at(inner, a, low),
      at(outer, a, low),
      at(outer, b, low),
      at(inner, b, low),
      at(inner, a, high),
      at(outer, a, high),
      at(outer, b, high),
      at(inner, b, high),
    ]);
  }
}
/** THE WELL, in its own frame: its round stone head and coping round the water, two posts carrying a little shingled
 *  roof, a winch between them with its rope wound on and its crank, and the bucket hung in the mouth. */
function buildWell() {
  const mesh = faces();
  stoneRing(mesh, 0.6, 0.85, -YARD_SINK, 0.75);
  stoneRing(mesh, 0.55, 0.9, 0.75, 0.85);
  for (let k = 0; k < 12; k++) {
    const a = ((k + 0.5) / 12) * Math.PI * 2,
      b = ((k + 1.5) / 12) * Math.PI * 2;
    triFacing(
      mesh,
      PIC.water,
      [0, 0.25, 0],
      [Math.cos(a) * 0.6, 0.25, Math.sin(a) * 0.6],
      [Math.cos(b) * 0.6, 0.25, Math.sin(b) * 0.6],
      [0, 1, 0],
    );
  }
  for (const side of [-1, 1]) {
    box(mesh, PIC.wood, side * 0.72 - 0.07, 0.6, -0.07, side * 0.72 + 0.07, 2.2, 0.07);
    beam(mesh, PIC.wood, [side * 0.72, 1.85, 0], [side * 0.36, 2.2, 0], 0.06);
  }
  box(mesh, PIC.wood, -0.85, 2.2, -0.07, 0.85, 2.34, 0.07, { under: true });
  for (const side of [-1, 1]) {
    const z = side * 1.0;
    hexa(
      mesh,
      PIC.plank,
      [
        [-0.95, 2.44, 0],
        [0.95, 2.44, 0],
        [0.95, 1.89, z],
        [-0.95, 1.89, z],
        [-0.95, 2.5, 0],
        [0.95, 2.5, 0],
        [0.95, 1.95, z],
        [-0.95, 1.95, z],
      ],
      {
        top: PIC.shingle,
        under: true,
        uv: (point, normal) =>
          normal[1] > 0.3 ? [point[0] / YARD_TILE_M, Math.abs(point[2]) / YARD_TILE_M] : uvOf(point, normal),
      },
    );
    box(mesh, PIC.wood, -0.95, 2.07, side * 0.5 - 0.04, 0.95, 2.15, side * 0.5 + 0.04, { under: true });
    for (const x of [-0.99, 0.96])
      hexa(
        mesh,
        PIC.wood,
        [
          [x, 2.28, 0],
          [x + 0.03, 2.28, 0],
          [x + 0.03, 1.73, z],
          [x, 1.73, z],
          [x, 2.48, 0],
          [x + 0.03, 2.48, 0],
          [x + 0.03, 1.93, z],
          [x, 1.93, z],
        ],
        { under: true },
      );
  }
  box(mesh, PIC.wood, -1.0, 2.46, -0.06, 1.0, 2.55, 0.06, { under: true });
  // the winch: its axle, its barrel with the rope wound on, its crank and handle
  rod(mesh, PIC.iron, [-0.85, 1.25, 0], [0.85, 1.25, 0], 0.025, { sides: 6 });
  rod(mesh, PIC.wood, [-0.45, 1.25, 0], [0.45, 1.25, 0], 0.11);
  rod(mesh, PIC.rope, [-0.3, 1.25, 0], [0.3, 1.25, 0], 0.125);
  beam(mesh, PIC.iron, [0.85, 1.25, 0], [0.95, 1.25, 0], 0.03);
  beam(mesh, PIC.iron, [0.95, 1.25, 0], [0.95, 1.0, 0.1], 0.03);
  rod(mesh, PIC.wood, [0.95, 1.0, 0.1], [1.08, 1.0, 0.1], 0.025, { sides: 6 });
  // the bucket hung in the mouth on the rope
  mesh.hang(true);
  rod(mesh, PIC.rope, [0.1, 1.13, 0], [0.1, 0.96, 0], 0.012, { sides: 4 });
  drum(mesh, PIC.plank, 0.1, 0, 10, 0.13, 0.16, 0.62, 0.85, PIC.water);
  drum(mesh, PIC.iron, 0.1, 0, 10, 0.165, 0.165, 0.79, 0.83, PIC.iron);
  for (const side of [-1, 1]) beam(mesh, PIC.iron, [0.1 + side * 0.16, 0.82, 0], [0.1, 0.96, 0], 0.012);
  mesh.hang(false);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE STREET LAMP ─────────────────────────────────────────────────────────────────────────────────────────────────
/** THE STREET LAMP, in its own frame: a stepped stone base, a timber post banded in iron with a ladder bar across it,
 *  four scroll brackets and the lantern at its head. */
function buildLamp() {
  const mesh = faces(),
    [x, y, z] = HARBOUR_POINTS.lamp.lantern;
  box(mesh, PIC.stone, x - 0.25, -YARD_SINK, z - 0.25, x + 0.25, 0.35, z + 0.25);
  box(mesh, PIC.stone, x - 0.18, 0.35, z - 0.18, x + 0.18, 0.55, z + 0.18);
  box(mesh, PIC.wood, x - 0.07, 0.55, z - 0.07, x + 0.07, y - 0.23, z + 0.07);
  for (const band of [0.75, 1.9, y - 0.4])
    box(mesh, PIC.iron, x - 0.08, band - 0.03, z - 0.08, x + 0.08, band + 0.03, z + 0.08, { under: true });
  rod(mesh, PIC.iron, [x - 0.26, 2.55, z], [x + 0.26, 2.55, z], 0.02, { sides: 6 });
  box(mesh, PIC.iron, x - 0.1, y - 0.23, z - 0.1, x + 0.1, y - 0.18, z + 0.1, { under: true });
  for (const [dx, dz] of [
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
  ])
    beam(mesh, PIC.iron, [x + dx * 0.07, y - 0.55, z + dz * 0.07], [x + dx * 0.16, y - 0.19, z + dz * 0.16], 0.02);
  lantern(mesh, HARBOUR_POINTS.lamp.lantern);
  return assemble(mesh, PORT_ARCHIVE);
}

// ── THE BOAT ────────────────────────────────────────────────────────────────────────────────────────────────────────
/** The rowing boat: her transom stern and her stem along z, her greatest half-breadth, her lap (how far each strake's
 *  lower edge stands out over the one under it) and her strakes' edges up her side (0 at the keel, 1 at the sheer). */
const BOAT = Object.freeze({
  stern: -2.1,
  bow: 2.1,
  half: 0.7,
  lap: 0.018,
  strakes: Object.freeze([0, 0.3, 0.55, 0.78, 1]),
});
/** Her lines a fraction `along` from her stern (0) to her stem (1): her half-breadth, her keel's height and her
 *  sheer's. @param {number} along */
function boatLines(along) {
  const half = Math.max(0.04, BOAT.half * Math.sin(Math.PI * (0.25 + 0.75 * along)));
  const keel = 0.06 + 0.3 * Math.max(0, (along - 0.72) / 0.28) ** 2 + 0.1 * Math.max(0, (0.12 - along) / 0.12) ** 2;
  return {
    half,
    keel,
    sheer: 0.62 + 0.3 * (along - 0.45) ** 2 + 0.12 * along ** 3,
    z: BOAT.stern + along * (BOAT.bow - BOAT.stern),
  };
}
/** A point of her side: `along` her, `up` her section (0 the keel, 1 the sheer) on `side` (+1 her starboard, +x), and
 *  `out` off her planking (her section's own outward). @param {number} along @param {number} up @param {number} side
 *  @param {number} out */
function boatPoint(along, up, side, out) {
  const { half, keel, sheer, z } = boatLines(along),
    ang = (up * Math.PI) / 2,
    depth = sheer - keel;
  const normal = unitOf([side * Math.sin(ang) * depth, -Math.cos(ang) * half, 0]);
  return plus([side * half * Math.sin(ang), keel + depth * (1 - Math.cos(ang)), z], times(normal, out));
}
/** Her clinker planking: each strake lapped over the one under it, both its faces drawn; her transom across her
 *  stern. */
function boatHull(/** @type {any} */ mesh) {
  const stations = Array.from({ length: 12 }, (_, i) => i / 11),
    edges = BOAT.strakes;
  for (const side of [-1, 1])
    for (let k = 0; k < edges.length - 1; k++) {
      const low = edges[k],
        high = Math.min(1, edges[k + 1] + 0.035);
      for (let i = 0; i < stations.length - 1; i++) {
        const [from, to] = [stations[i], stations[i + 1]];
        const corners = [
          boatPoint(from, low, side, BOAT.lap),
          boatPoint(to, low, side, BOAT.lap),
          boatPoint(to, high, side, 0),
          boatPoint(from, high, side, 0),
        ];
        const mid = (low + high) / 2,
          out = minus(boatPoint((from + to) / 2, mid, side, 1), boatPoint((from + to) / 2, mid, side, 0));
        const zFrom = corners[0][2] / YARD_TILE_M,
          zTo = corners[1][2] / YARD_TILE_M;
        twoSided(
          mesh,
          PIC.hull,
          corners,
          [
            [zFrom, low * 4],
            [zTo, low * 4],
            [zTo, high * 4],
            [zFrom, high * 4],
          ],
          out,
        );
      }
    }
  for (let k = 0; k < edges.length - 1; k++) {
    const [low, high] = [edges[k], edges[k + 1]];
    twoSided(
      mesh,
      PIC.hull,
      [boatPoint(0, low, -1, 0), boatPoint(0, low, 1, 0), boatPoint(0, high, 1, 0), boatPoint(0, high, -1, 0)],
      [
        [0, low * 4],
        [1, low * 4],
        [1, high * 4],
        [0, high * 4],
      ],
      [0, 0, -1],
    );
  }
}
/** Her timbers: the keel, the stem and the sternpost, a gunwale along each side, frames inside her planking, two
 *  thwarts and the sternsheets, bottom boards, thole pins at her rowing thwart. */
function boatTimbers(/** @type {any} */ mesh) {
  const keelAt = (/** @type {number} */ along) => {
    const { keel, z } = boatLines(along);
    return [0, keel - 0.045, z];
  };
  const keelRun = [0.02, 0.2, 0.4, 0.6, 0.72, 0.8, 0.88, 0.95, 1].map(keelAt);
  for (let k = 0; k < keelRun.length - 1; k++)
    beam(mesh, k < 4 ? PIC.tar : PIC.wood, keelRun[k], keelRun[k + 1], 0.08, 0.1);
  const bow = boatLines(1);
  beam(mesh, PIC.wood, keelRun[keelRun.length - 1], [0, bow.sheer + 0.1, bow.z + 0.06], 0.08, 0.1);
  const stern = boatLines(0);
  beam(mesh, PIC.wood, [0, stern.keel - 0.03, stern.z - 0.04], [0, stern.sheer + 0.05, stern.z - 0.08], 0.08, 0.06);
  for (const side of [-1, 1])
    for (let i = 0; i < 11; i++) {
      const [from, to] = [Math.max(0.01, i / 11), Math.min(0.97, (i + 1) / 11)];
      if (from >= to) continue;
      beam(mesh, PIC.wood, boatPoint(from, 1, side, 0.045), boatPoint(to, 1, side, 0.045), 0.06, 0.06);
      beam(mesh, PIC.wood, boatPoint(from, 0.97, side, -0.05), boatPoint(to, 0.97, side, -0.05), 0.05, 0.05);
    }
  for (const along of [0.15, 0.3, 0.45, 0.55, 0.7, 0.85])
    for (const side of [-1, 1]) {
      const ups = [0.06, 0.3, 0.55, 0.78, 0.97];
      for (let k = 0; k < ups.length - 1; k++)
        beam(mesh, PIC.wood, boatPoint(along, ups[k], side, -0.06), boatPoint(along, ups[k + 1], side, -0.06), 0.04);
    }
  for (const [along, drop] of [
    [0.38, 0.2],
    [0.62, 0.2],
    [0.1, 0.24],
  ]) {
    const { sheer, z } = boatLines(along),
      reach = Math.abs(boatPoint(along, 0.8, 1, -0.08)[0]);
    box(mesh, PIC.plank, -reach, sheer - drop - 0.04, z - (along < 0.2 ? 0.25 : 0.12), reach, sheer - drop, z + 0.12, {
      top: PIC.wood,
      under: true,
    });
  }
  for (const x of [-0.2, 0, 0.2]) {
    const from = boatLines(0.2).z,
      to = boatLines(0.6).z;
    box(mesh, PIC.plank, x - 0.08, 0.12, from, x + 0.08, 0.14, to, { top: PIC.wood });
  }
  for (const side of [-1, 1])
    for (const dz of [-0.06, 0.06]) {
      const [pinX, pinY, pinZ] = boatPoint(0.5, 1, side, 0.045);
      box(mesh, PIC.iron, pinX - 0.012, pinY + 0.03, pinZ + dz - 0.012, pinX + 0.012, pinY + 0.15, pinZ + dz + 0.012);
    }
}
/** THE BOAT, in its own frame (y 0 the sand): her hull and timbers, a coil and a bailer in her, her two oars laid on
 *  the sand beside her, her painter run from her stem to a stake. */
function buildBoat() {
  const mesh = faces();
  boatHull(mesh);
  boatTimbers(mesh);
  coil(mesh, 0, 0, 0.18, 1, 0.14);
  drum(mesh, PIC.wood, 0.05, -1.0, 8, 0.09, 0.07, 0.14, 0.24, PIC.wood);
  for (const [x, from, to] of [
    [0.93, -1.5, 1.3],
    [1.08, 1.3, -1.5],
  ]) {
    const dir = Math.sign(to - from);
    rod(mesh, PIC.wood, [x, 0.03, from], [x, 0.03, to - dir * 0.55], 0.03, { sides: 6 });
    plankAlong(mesh, PIC.plank, [x, 0.03, to - dir * 0.6], [x, 0.03, to], [1, 0, 0], 0.15, 0.025);
    rod(mesh, PIC.wood, [x, 0.03, from - dir * 0.12], [x, 0.03, from], 0.022, { sides: 6 });
  }
  const bow = boatLines(1);
  box(mesh, PIC.wood, 0.33, -YARD_SINK, 2.6, 0.39, 0.25, 2.66);
  mesh.hang(true);
  rod(mesh, PIC.rope, [0, bow.sheer + 0.04, bow.z + 0.08], [0.18, 0.025, 2.42], 0.015, { sides: 4 });
  rod(mesh, PIC.rope, [0.18, 0.025, 2.42], [0.36, 0.2, 2.63], 0.015, { sides: 4 });
  mesh.hang(false);
  return assemble(mesh, PORT_ARCHIVE);
}

/** The builders by kind; a cottage's look by its number. */
const BUILDERS = Object.freeze({
  tavern: buildTavern,
  cottage: () => buildCottage(0),
  chandlery: buildChandlery,
  warehouse: buildWarehouse,
  netshed: buildNetshed,
  smokehouse: buildSmokehouse,
  market: buildMarket,
  well: buildWell,
  lamp: buildLamp,
  boat: buildBoat,
});
/** A harbour building's model by kind (a HARBOUR_FOOT key, or 'cottage0'..'cottage2'), in its own frame: the renderer's
 *  model shape and the collider's, under PORT_ARCHIVE. Pure.
 *  @param {string} kind */
export function buildHarbourModel(kind) {
  const look = /^cottage(\d)$/.exec(kind);
  if (look) return buildCottage(Number(look[1]) % HARBOUR_VARIANTS.cottage);
  const build = BUILDERS[/** @type {keyof typeof BUILDERS} */ (kind)];
  if (!build) throw new Error(`no harbour building '${kind}'`);
  return build();
}
