// @ts-check
// A WORLD 2.0 TOWN'S DRESSING AS MODELS: each culture's props (settle2Dressing.js places them), built from boxes, rings
// and sheets in the shells' lane (settle2Features.js, a prop's third sub). A model is a pure function of its code: its
// kind, how far its footing reaches down past its standing level, and a variant (a banner's colours, a jar's count).
// Its frame is a feature's: -z its facing, x across it, y up from where it stands. Its pictures are Daggerfall's own:
// the family's stone, roofs and planks, swapped by climate as a block's are, the interiors' cloth, barrels, wheels and
// banners, the lit lantern and the fire pit (self-lit at night), and TEXTURE.000 and .001's solid colours for paint.
import { MeshBuilder } from '../detStandIns.js';

// ---- the pictures ----------------------------------------------------------------------------------------------------
const STONE = [117, 0],
  DARK = [117, 2],
  LEDGE = [129, 0],
  THATCH = [169, 0],
  MOSS = [169, 1],
  TILE = [169, 2],
  SHINGLE = [169, 3],
  PLANK = [171, 3],
  CARVED = [167, 0],
  MARBLE = [170, 0],
  WATER = [85, 0],
  SOIL = [0, 45],
  BARREL_END = [50, 3],
  LOG_END = [86, 0],
  WHEEL = [91, 0],
  STRAW = [88, 2],
  WICKER = [88, 3],
  GLOW = [101, 9],
  FIRE = [101, 5];
/** Woods by tone (TEXTURE.067, a ship's planking), darkest last. */
const WOOD = Object.freeze([
  [67, 0],
  [67, 1],
  [67, 2],
  [67, 3],
  [67, 4],
  [67, 5],
  [67, 6],
  [67, 7],
]);
/** Cloth: brown, tan, green, blue, gold and red (TEXTURE.049's hangings). */
const CLOTH = Object.freeze({
  brown: [49, 0],
  tan: [49, 1],
  green: [49, 2],
  blue: [49, 4],
  gold: [49, 5],
  red: [49, 6],
});
/** Daggerfall's banners (TEXTURE.057): the house shield, the lion, the raven, and the moon and sun. */
const BANNER = Object.freeze({ shield: [57, 2], lion: [57, 4], raven: [57, 5], moons: [57, 1] });
/** Paint: TEXTURE.000 and .001 are one palette colour a record (.001's from index 128). */
const PAINT = Object.freeze({
  red: [1, 117],
  crimson: [1, 116],
  scarlet: [1, 114],
  gold: [1, 105],
  saffron: [1, 108],
  amber: [1, 104],
  ochre: [0, 13],
  white: [0, 112],
  pale: [0, 113],
  ash: [0, 121],
  bone: [0, 65],
  black: [1, 94],
  iron: [0, 79],
  blue: [0, 101],
  navy: [0, 105],
  teal: [1, 5],
  tealDark: [1, 9],
  green: [1, 68],
  leaf: [1, 36],
  greenDark: [1, 41],
  sprout: [1, 66],
  crystal: [1, 0],
  frost: [0, 96],
  purple: [0, 55],
  plum: [0, 58],
  rose: [0, 49],
  moon: [0, 80],
  terracotta: [0, 36],
  clay: [0, 39],
  leather: [0, 40],
  brown: [0, 42],
  hide: [0, 43],
  bark: [0, 44],
  barkDark: [0, 46],
  bronze: [0, 24],
  silver: [0, 81],
  steel: [0, 84],
  meat: [1, 58],
});
/** The parts of a picture a face shows: [left, top, right, bottom], shares of its width and height. The lantern's glass
 *  and the fire pit's flames alone, so no black round them shows. */
const CROP = Object.freeze({
  glass: [0.28, 0.32, 0.72, 0.8],
  flame: [0.36, 0.5, 0.64, 0.78],
  whole: [0, 0, 1, 1],
  round: [0.06, 0.06, 0.94, 0.94],
});

/** A culture's look on its town's own well and stalls: the well's roof (TEXTURE.169's record: thatch, moss, tile,
 *  shingle) and its stalls' cloth (STALL_CLOTH's). */
export const STYLE_FEATURE_LOOK = Object.freeze({
  redguard: { wellRoof: 2, cloth: 1 },
  nord: { wellRoof: 3, cloth: 3 },
  dunmer: { wellRoof: 1, cloth: 3 },
  bosmer: { wellRoof: 1, cloth: 3 },
  argonian: { wellRoof: 0, cloth: 3 },
  breton: { wellRoof: 3, cloth: 2 },
  altmer: { wellRoof: 2, cloth: 2 },
  khajiit: { wellRoof: 2, cloth: 1 },
  imperial: { wellRoof: 2, cloth: 0 },
});
/** A stall's cloths: terracotta paint, and Daggerfall's red, blue and brown hangings (TEXTURE.049). */
export const STALL_CLOTH = Object.freeze([PAINT.terracotta, CLOTH.red, CLOTH.blue, CLOTH.brown]);

// ---- exact rings: square roots alone, no approximated function --------------------------------------------------------
const SQRT3_HALF = Math.sqrt(3) / 2,
  COS_SIXTEENTH = Math.sqrt(2 + Math.SQRT2) / 2,
  SIN_SIXTEENTH = Math.sqrt(2 - Math.SQRT2) / 2;
/** A circle's first quarter turned through the other three: (x, z) to (-z, x). */
function quarterTurns(first) {
  const out = [];
  for (let quarter = 0; quarter < 4; quarter++)
    for (const [x, z] of first)
      out.push(quarter === 0 ? [x, z] : quarter === 1 ? [-z, x] : quarter === 2 ? [-x, -z] : [z, -x]);
  return out;
}
const RING16 = quarterTurns([
  [1, 0],
  [COS_SIXTEENTH, SIN_SIXTEENTH],
  [Math.SQRT1_2, Math.SQRT1_2],
  [SIN_SIXTEENTH, COS_SIXTEENTH],
]);
const RING12 = quarterTurns([
  [1, 0],
  [SQRT3_HALF, 0.5],
  [0.5, SQRT3_HALF],
]);
/** A unit circle of `sides` (4, 6, 8, 12 or 16) from +x round toward +z; `turned` (4, 6 or 8 sides), half a side on (a
 *  square's sides square to the axes). */
export function ringOf(sides, turned = false) {
  if (![4, 6, 8, 12, 16].includes(sides) || (turned && sides > 8))
    throw new Error(`settle2: no ring of ${sides} sides`);
  if (sides === 12 || sides === 6) return RING12.filter((_, k) => k % (12 / sides) === (turned ? 6 / sides : 0));
  const every = 16 / sides;
  return RING16.filter((_, k) => k % every === (turned ? every / 2 : 0));
}

// ---- vectors ---------------------------------------------------------------------------------------------------------
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const plus = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const times = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => times(a, 1 / (Math.sqrt(dot(a, a)) || 1));

// ---- the shapes ------------------------------------------------------------------------------------------------------
/** A box from (x0, y0, z0) to (x1, y1, z1), its four sides and its top (`topTex`); its pictures a metre and six tenths a
 *  repeat. */
function box(builder, tex, x0, y0, z0, x1, y1, z1, topTex = tex) {
  const point = (x, y, z) => [x, y, z],
    span = (w, height) => [
      [0, -height / 1.6],
      [w / 1.6, -height / 1.6],
      [w / 1.6, 0],
      [0, 0],
    ];
  builder.quad(
    tex,
    point(x1, y0, z0),
    point(x0, y0, z0),
    point(x0, y1, z0),
    point(x1, y1, z0),
    [0, 0, -1],
    span(x1 - x0, y1 - y0),
  );
  builder.quad(
    tex,
    point(x0, y0, z1),
    point(x1, y0, z1),
    point(x1, y1, z1),
    point(x0, y1, z1),
    [0, 0, 1],
    span(x1 - x0, y1 - y0),
  );
  builder.quad(
    tex,
    point(x1, y0, z1),
    point(x1, y0, z0),
    point(x1, y1, z0),
    point(x1, y1, z1),
    [1, 0, 0],
    span(z1 - z0, y1 - y0),
  );
  builder.quad(
    tex,
    point(x0, y0, z0),
    point(x0, y0, z1),
    point(x0, y1, z1),
    point(x0, y1, z0),
    [-1, 0, 0],
    span(z1 - z0, y1 - y0),
  );
  builder.quad(
    topTex,
    point(x0, y1, z0),
    point(x0, y1, z1),
    point(x1, y1, z1),
    point(x1, y1, z0),
    [0, 1, 0],
    span(x1 - x0, z1 - z0),
  );
}
/** A box about the y axis, `half` either way across and along, from y0 to y1. */
const block = (builder, tex, half, y0, y1, topTex = tex) => box(builder, tex, -half, y0, -half, half, y1, half, topTex);
/** The uv of a crop's four corners, bottom left first. */
const cropUv = (/** @type {number[]} */ [left, top, right, bottom]) => [
  [left, -bottom],
  [right, -bottom],
  [right, -top],
  [left, -top],
];
/** A ring's sides from `bottomRadius` at y to `topRadius` at y + `height` about (x, z), capped over with `cap`; `inward`,
 *  seen from inside (a basin's wall); `crop`, each side the picture's crop. */
function frustum(builder, tex, [x, y, z], height, bottomRadius, topRadius, sides = 8, cap = tex, options = {}) {
  const ring = ringOf(sides, options.turned),
    slope = (bottomRadius - topRadius) / height,
    flip = options.inward ? -1 : 1;
  const at = (corner, radius, up) => [x + corner[0] * radius, y + up, z + corner[1] * radius];
  for (let k = 0; k < ring.length; k++) {
    const a = ring[k],
      b = ring[(k + 1) % ring.length],
      mid = unit([a[0] + b[0], 0, a[1] + b[1]]);
    const normal = unit([mid[0] * flip, slope * flip, mid[2] * flip]),
      chord =
        Math.sqrt((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])) * Math.max(bottomRadius, topRadius);
    const crop = options.crop ?? (tex === GLOW ? CROP.glass : null),
      uv = crop
        ? cropUv(crop)
        : [
            [(k * chord) / 1.6, -height / 1.6],
            [((k + 1) * chord) / 1.6, -height / 1.6],
            [((k + 1) * chord) / 1.6, 0],
            [(k * chord) / 1.6, 0],
          ];
    builder.quad(
      tex,
      at(a, bottomRadius, 0),
      at(b, bottomRadius, 0),
      at(b, topRadius, height),
      at(a, topRadius, height),
      normal,
      uv,
    );
    if (cap && topRadius > 0)
      builder.tri(cap, [x, y + height, z], at(a, topRadius, height), at(b, topRadius, height), [0, flip, 0]);
  }
}
/** A vessel turned on its profile: [up, radius] from its foot, each band its own picture (`bands`, one fewer than the
 *  points), its mouth closed with `mouth`. */
function vessel(builder, [x, y, z], profile, bands, mouth, sides = 12) {
  for (let i = 0; i + 1 < profile.length; i++) {
    const [y0, from] = profile[i],
      [y1, to] = profile[i + 1];
    frustum(
      builder,
      bands[Math.min(i, bands.length - 1)],
      [x, y + y0, z],
      y1 - y0,
      from,
      to,
      sides,
      i + 2 === profile.length ? mouth : null,
    );
  }
}
/** A flat ring at y between two radii, facing up (or down). */
function annulus(builder, tex, [x, y, z], outer, inner, sides = 8, up = 1) {
  const ring = ringOf(sides);
  for (let k = 0; k < ring.length; k++) {
    const a = ring[k],
      b = ring[(k + 1) % ring.length];
    builder.quad(
      tex,
      [x + a[0] * inner, y, z + a[1] * inner],
      [x + b[0] * inner, y, z + b[1] * inner],
      [x + b[0] * outer, y, z + b[1] * outer],
      [x + a[0] * outer, y, z + a[1] * outer],
      [0, up, 0],
    );
  }
}
/** A round of `sides` about `centre` in the plane of `across` and `up` (unit), facing `normal` (and back, `twoSided`), a
 *  picture's crop laid over it, its top at `up`. */
function disc(builder, tex, centre, radius, across, up, normal, crop = CROP.round, sides = 12, twoSided = false) {
  const [left, top, right, bottom] = crop,
    ring = ringOf(sides);
  const point = ([cos, sin]) => plus(centre, plus(times(across, cos * radius), times(up, sin * radius)));
  const uvOf = ([cos, sin]) => [left + ((cos + 1) / 2) * (right - left), -(top + ((1 - sin) / 2) * (bottom - top))];
  const middle = [(left + right) / 2, -(top + bottom) / 2];
  for (let k = 0; k < ring.length; k++) {
    const a = ring[k],
      b = ring[(k + 1) % ring.length];
    builder.tri(tex, centre, point(a), point(b), normal, middle, uvOf(a), uvOf(b));
    if (twoSided) builder.tri(tex, centre, point(a), point(b), times(normal, -1), middle, uvOf(a), uvOf(b));
  }
}
/** A flat panel about `centre`: `right` and `up` its half-extents (the viewer's right and up), facing `normal`, a picture's
 *  crop over it; `twoSided`, a cloth seen from behind too. */
function panel(builder, tex, centre, right, up, normal, crop = CROP.whole, twoSided = false) {
  const bottomLeft = sub(sub(centre, right), up),
    bottomRight = sub(plus(centre, right), up),
    topRight = plus(plus(centre, right), up),
    topLeft = plus(sub(centre, right), up);
  builder.quad(tex, bottomLeft, bottomRight, topRight, topLeft, normal, cropUv(crop));
  if (twoSided) builder.quad(tex, bottomRight, bottomLeft, topLeft, topRight, times(normal, -1), cropUv(crop));
}
/** A cloth both ways from four corners in turn (an awning, a hide, a wing). */
function sheet(builder, tex, bottomLeft, bottomRight, topRight, topLeft) {
  const normal = unit(cross(sub(bottomRight, bottomLeft), sub(topLeft, bottomLeft)));
  builder.sheet(tex, bottomLeft, bottomRight, topRight, topLeft, normal, [
    [0, -1],
    [1, -1],
    [1, 0],
    [0, 0],
  ]);
}
/** A triangle of cloth both ways. */
function pennant(builder, tex, a, b, cos) {
  const normal = unit(cross(sub(b, a), sub(cos, a)));
  builder.tri(tex, a, b, cos, normal, [0, -1], [1, -1], [0.5, 0]);
  builder.tri(tex, a, b, cos, times(normal, -1), [0, -1], [1, -1], [0.5, 0]);
}
/** A round pole from `from` to `to`, its radius narrowing from `fromRadius` to `toRadius`, its far end capped. */
function tube(builder, tex, from, to, fromRadius, toRadius = fromRadius, sides = 6, cap = tex) {
  const axis = unit(sub(to, from)),
    side = unit(cross(axis, Math.abs(axis[1]) > 0.95 ? [0, 0, -1] : [0, 1, 0])),
    over = cross(side, axis),
    ring = ringOf(sides),
    length = Math.sqrt(dot(sub(to, from), sub(to, from))),
    slope = (fromRadius - toRadius) / (length || 1);
  const at = (end, [cos, sin], radius) => plus(end, plus(times(side, cos * radius), times(over, sin * radius)));
  for (let k = 0; k < ring.length; k++) {
    const a = ring[k],
      b = ring[(k + 1) % ring.length],
      mid = unit(plus(times(side, a[0] + b[0]), times(over, a[1] + b[1])));
    const normal = unit(plus(mid, times(axis, slope)));
    builder.quad(
      tex,
      at(from, a, fromRadius),
      at(from, b, fromRadius),
      at(to, b, toRadius),
      at(to, a, toRadius),
      normal,
      [
        [0, -length / 1.6],
        [0.25, -length / 1.6],
        [0.25, 0],
        [0, 0],
      ],
    );
    if (cap && toRadius > 0) builder.tri(cap, to, at(to, a, toRadius), at(to, b, toRadius), axis);
  }
}
/** A squared timber from `from` to `to`: `halfWide` across it (square to `hint`) and `halfDeep` over it, its ends capped. */
function beam(builder, tex, from, to, halfWide, halfDeep = halfWide, hint = null) {
  const axis = unit(sub(to, from)),
    side = unit(cross(axis, hint ?? (Math.abs(axis[1]) > 0.95 ? [0, 0, -1] : [0, 1, 0]))),
    over = cross(side, axis),
    length = Math.sqrt(dot(sub(to, from), sub(to, from)));
  const corner = (end, a, b) => plus(end, plus(times(side, a * halfWide), times(over, b * halfDeep)));
  const faces = [
    [1, -1, 1, 1, side],
    [1, 1, -1, 1, over],
    [-1, 1, -1, -1, times(side, -1)],
    [-1, -1, 1, -1, times(over, -1)],
  ];
  for (const [sideFrom, overFrom, sideTo, overTo, normal] of faces)
    builder.quad(
      tex,
      corner(from, sideFrom, overFrom),
      corner(from, sideTo, overTo),
      corner(to, sideTo, overTo),
      corner(to, sideFrom, overFrom),
      normal,
      [
        [0, -length / 1.6],
        [0.3, -length / 1.6],
        [0.3, 0],
        [0, 0],
      ],
    );
  for (const [end, normal] of [
    [to, axis],
    [from, times(axis, -1)],
  ])
    builder.quad(tex, corner(end, -1, -1), corner(end, 1, -1), corner(end, 1, 1), corner(end, -1, 1), normal);
}
/** A flame: two crossed blades of the fire pit's own fire, from `base` up `tall`, `wide` across. */
function flame(builder, [x, y, z], wide, tall) {
  const [left, top, right, bottom] = CROP.flame;
  for (const [alongX, alongZ] of [
    [1, 0],
    [0, 1],
  ]) {
    const a = [x - alongX * wide * 0.5, y, z - alongZ * wide * 0.5],
      b = [x + alongX * wide * 0.5, y, z + alongZ * wide * 0.5],
      tip = [x, y + tall, z],
      normal = [alongZ, 0, -alongX];
    builder.tri(FIRE, a, b, tip, normal, [left, -bottom], [right, -bottom], [(left + right) / 2, -top]);
    builder.tri(FIRE, a, b, tip, times(normal, -1), [left, -bottom], [right, -bottom], [(left + right) / 2, -top]);
  }
}
/** Glowing coals: the fire's crop laid flat in a round at y. */
const coals = (builder, centre, radius, sides = 8) =>
  disc(builder, FIRE, centre, radius, [1, 0, 0], [0, 0, -1], [0, 1, 0], CROP.flame, sides);
/** A lantern of iron and lit glass about (x, y, z): its glass `half` across and `tall` high over y, its cap a pyramid. */
function lantern(builder, [x, y, z], half, tall, frame = PAINT.iron) {
  box(builder, frame, x - half - 0.02, y - 0.06, z - half - 0.02, x + half + 0.02, y, z + half + 0.02);
  frustum(builder, GLOW, [x, y, z], tall, half * Math.SQRT2, half * Math.SQRT2, 4, null, {
    turned: true,
    crop: CROP.glass,
  });
  frustum(builder, frame, [x, y + tall, z], tall * 0.55, (half + 0.04) * Math.SQRT2, 0, 4, null, { turned: true });
}
/** A wheel of `radius` about `centre`, its face across `across`: Daggerfall's wheel both ways, its rim a ring. */
function wheel(builder, centre, radius, across) {
  const normal = unit(cross(across, [0, 1, 0]));
  disc(builder, WHEEL, plus(centre, times(normal, 0.04)), radius, across, [0, 1, 0], normal, CROP.round, 12);
  disc(
    builder,
    WHEEL,
    plus(centre, times(normal, -0.04)),
    radius,
    times(across, -1),
    [0, 1, 0],
    times(normal, -1),
    CROP.round,
    12,
  );
}
/** A barrel on its side or upright: from `from` to `to`, its belly wider than its ends, iron hoops, its heads its lid. */
function barrel(builder, from, to, radius) {
  const quarter = (k) => plus(from, times(sub(to, from), k));
  tube(builder, WOOD[3], from, quarter(0.5), radius * 0.86, radius, 12, null);
  tube(builder, WOOD[3], to, quarter(0.5), radius * 0.86, radius, 12, null);
  for (const k of [0.16, 0.84])
    tube(builder, PAINT.iron, quarter(k - 0.04), quarter(k + 0.04), radius * 0.95, radius * 0.95, 12, null);
  const axis = unit(sub(to, from)),
    across = unit(cross(axis, Math.abs(axis[1]) > 0.95 ? [0, 0, -1] : [0, 1, 0])),
    up = cross(across, axis);
  disc(builder, BARREL_END, to, radius * 0.86, across, up, axis, CROP.round, 12);
  disc(builder, BARREL_END, from, radius * 0.86, times(across, -1), up, times(axis, -1), CROP.round, 12);
}
/** A square shaft from y0 to y1 narrowing from `bottomHalf` to `topHalf`, its sides square to the axes. */
const shaft = (builder, tex, y0, y1, bottomHalf, topHalf, cap = tex) =>
  frustum(builder, tex, [0, y0, 0], y1 - y0, bottomHalf * Math.SQRT2, topHalf * Math.SQRT2, 4, cap, { turned: true });
/** A gabled roof over x0..x1, its ridge along z from z0 to z1, its eaves at `eave` and its ridge at `ridge`; its ends
 *  closed with `gableTex`. */
function gable(builder, tex, gableTex, x0, x1, z0, z1, eave, ridge) {
  const mid = (x0 + x1) / 2;
  sheet(builder, tex, [x0, eave, z0], [x0, eave, z1], [mid, ridge, z1], [mid, ridge, z0]);
  sheet(builder, tex, [x1, eave, z1], [x1, eave, z0], [mid, ridge, z0], [mid, ridge, z1]);
  for (const z of [z0, z1])
    builder.tri(gableTex, [x0, eave, z], [x1, eave, z], [mid, ridge, z], [0, 0, Math.sign(z - (z0 + z1) / 2) || -1]);
}
/** An eight-rayed star (the Divines', Auri-El's sun) of `radius` about `centre`, facing -z and +z. */
function star(builder, tex, centre, radius) {
  const ring = ringOf(16);
  for (let k = 0; k < 16; k++) {
    const a = ring[k],
      b = ring[(k + 1) % 16],
      radiusA = k % 2 ? radius * 0.42 : radius,
      radiusB = k % 2 ? radius : radius * 0.42;
    const pointA = [centre[0] + a[0] * radiusA, centre[1] + a[1] * radiusA, centre[2]],
      pointB = [centre[0] + b[0] * radiusB, centre[1] + b[1] * radiusB, centre[2]];
    builder.tri(tex, centre, pointA, pointB, [0, 0, -1]);
    builder.tri(tex, centre, pointA, pointB, [0, 0, 1]);
  }
}
/** A creature's horn or a branch: a chain of tapering poles through `points`. */
function limb(builder, tex, points, fromRadius, toRadius, sides = 6) {
  for (let i = 0; i + 1 < points.length; i++) {
    const a = fromRadius + ((toRadius - fromRadius) * i) / (points.length - 1),
      b = fromRadius + ((toRadius - fromRadius) * (i + 1)) / (points.length - 1);
    tube(builder, tex, points[i], points[i + 1], a, b, sides);
  }
}

// ---- the kinds -------------------------------------------------------------------------------------------------------
// Each kind: its footprint [across, along its facing] (metres, about its anchor), its height, `hung` (on a building's
// face, its back at +z: no ground of its own) and its model, from `low` (its footing's foot, at or under the lowest
// ground under it) up. The order is the codes': a kind is only ever added at the end.

/** Redguard: a Yokudan obelisk, its pyramidion gilt. */
function obelisk(builder, low) {
  box(builder, STONE, -1.2, low, -1.2, 1.2, 0.35, 1.2);
  box(builder, STONE, -0.85, 0.35, -0.85, 0.85, 0.7, 0.85);
  shaft(builder, STONE, 0.7, 6.2, 0.45, 0.3, null);
  shaft(builder, PAINT.gold, 1.4, 1.55, 0.45, 0.44, null);
  shaft(builder, PAINT.ochre, 3.6, 3.75, 0.39, 0.38, null);
  shaft(builder, PAINT.gold, 6.2, 6.9, 0.3, 0, null);
}
/** Redguard: a courtyard fountain, its rim tiled blue and teal, a gilt spout over its bowl. */
function tiledFountain(builder, low) {
  frustum(builder, STONE, [0, low, 0], 0.6 - low, 2.2, 2.2, 8, null);
  frustum(builder, PAINT.blue, [0, 0.22, 0], 0.26, 2.23, 2.23, 8, null);
  annulus(builder, PAINT.teal, [0, 0.6, 0], 2.2, 1.9);
  frustum(builder, PAINT.navy, [0, 0.35, 0], 0.25, 1.9, 1.9, 8, null, { inward: true });
  disc(builder, WATER, [0, 0.35, 0], 1.9, [1, 0, 0], [0, 0, -1], [0, 1, 0], CROP.whole, 8);
  vessel(
    builder,
    [0, 0.35, 0],
    [
      [0, 0.26],
      [1.05, 0.22],
      [1.3, 0.7],
    ],
    [STONE, PAINT.teal],
    WATER,
  );
  vessel(
    builder,
    [0, 1.55, 0],
    [
      [0, 0.1],
      [0.45, 0.07],
      [0.55, 0.13],
      [0.65, 0],
    ],
    [PAINT.gold],
    null,
  );
}
/** Redguard: a striped market awning on palm-timber poles over a counter of wares. */
function awning(builder, low) {
  for (const [x, z, tall] of [
    [-1.2, -0.8, 2.1],
    [1.2, -0.8, 2.1],
    [-1.2, 0.8, 2.6],
    [1.2, 0.8, 2.6],
  ])
    box(builder, WOOD[2], x - 0.05, low, z - 0.05, x + 0.05, tall, z + 0.05);
  for (let k = 0; k < 6; k++) {
    const x0 = -1.35 + (k * 2.7) / 6,
      x1 = -1.35 + ((k + 1) * 2.7) / 6;
    sheet(
      builder,
      k % 2 ? PAINT.ochre : CLOTH.red,
      [x1, 2.1, -0.95],
      [x0, 2.1, -0.95],
      [x0, 2.62, 0.9],
      [x1, 2.62, 0.9],
    );
    sheet(
      builder,
      k % 2 ? PAINT.ochre : CLOTH.red,
      [x1, 1.85, -0.95],
      [x0, 1.85, -0.95],
      [x0, 2.1, -0.95],
      [x1, 2.1, -0.95],
    );
  }
  box(builder, PLANK, -1.0, low, -0.35, 1.0, 0.85, 0.3, WOOD[1]);
  for (const x of [-0.6, 0, 0.55])
    vessel(
      builder,
      [x, 0.85, -0.05],
      [
        [0, 0.08],
        [0.16, 0.14],
        [0.32, 0.06],
        [0.36, 0.08],
      ],
      [PAINT.terracotta],
      PAINT.iron,
      8,
    );
}
/** Redguard: tall water jars, banded blue, on a stone sill. */
function waterJars(builder, low, variant) {
  box(builder, STONE, -0.7, low, -0.45, 0.7, 0.12, 0.45);
  const spots =
    variant % 2
      ? [
          [-0.38, 0.05],
          [0.38, 0.05],
        ]
      : [
          [-0.42, 0.12],
          [0.4, 0.12],
          [0, -0.15],
        ];
  for (const [x, z] of spots)
    vessel(
      builder,
      [x, 0.12, z],
      [
        [0, 0.14],
        [0.33, 0.27],
        [0.63, 0.29],
        [0.73, 0.28],
        [0.93, 0.18],
        [1.03, 0.1],
        [1.1, 0.13],
      ],
      [PAINT.terracotta, PAINT.terracotta, PAINT.navy, PAINT.terracotta, PAINT.clay, PAINT.terracotta],
      PAINT.iron,
    );
}
/** Redguard: a date palm in a raised planter, its fronds drooping round its crown. */
function palm(builder, low) {
  box(builder, STONE, -0.65, low, -0.65, 0.65, 0.6, 0.65, SOIL);
  const top = [0.42, 4.6, 0.1];
  limb(builder, PAINT.bark, [[0, 0.6, 0], [0.12, 2.1, 0], [0.32, 3.5, 0.06], top], 0.17, 0.11, 6);
  const ring = ringOf(8);
  ring.forEach(([cos, sin], k) => {
    const out = [cos, 0, sin],
      side = [-sin * 0.14, 0, cos * 0.14],
      mid = plus(plus(top, times(out, 0.9)), [0, 0.22, 0]),
      tip = plus(plus(top, times(out, 1.8)), [0, -0.6, 0]);
    const tex = k % 2 ? PAINT.greenDark : PAINT.green;
    sheet(builder, tex, sub(top, side), plus(top, side), plus(mid, times(side, 2)), sub(mid, times(side, 2)));
    sheet(
      builder,
      tex,
      sub(mid, times(side, 2)),
      plus(mid, times(side, 2)),
      plus(tip, times(side, 0.3)),
      sub(tip, times(side, 0.3)),
    );
  });
  for (const [cos, sin] of ringOf(4, true))
    box(
      builder,
      PAINT.saffron,
      top[0] + cos * 0.18 - 0.06,
      top[1] - 0.45,
      top[2] + sin * 0.18 - 0.06,
      top[0] + cos * 0.18 + 0.06,
      top[1] - 0.15,
      top[2] + sin * 0.18 + 0.06,
    );
}
/** Redguard: a brazier's bronze bowl of fire on a sandstone pillar. */
function brazier(builder, low) {
  shaft(builder, STONE, low, 1.0, 0.32, 0.25, null);
  block(builder, DARK, 0.34, 1.0, 1.1);
  frustum(builder, PAINT.bronze, [0, 1.1, 0], 0.3, 0.2, 0.42, 8, null);
  coals(builder, [0, 1.37, 0], 0.4);
  flame(builder, [0, 1.37, 0], 0.5, 0.55);
}
/** Nord: a runestone, its faces carved in knotwork. */
function runestone(builder, low) {
  box(builder, DARK, -0.8, low, -0.5, 0.8, 0.25, 0.5);
  const rise = 3.0;
  box(builder, DARK, -0.55, 0.25, -0.2, 0.55, rise, 0.2, DARK);
  panel(builder, CARVED, [0, 1.6, -0.205], [-0.5, 0, 0], [0, 1.3, 0], [0, 0, -1]);
  panel(builder, CARVED, [0, 1.6, 0.205], [0.5, 0, 0], [0, 1.3, 0], [0, 0, 1]);
  gable(builder, DARK, DARK, -0.55, 0.55, -0.2, 0.2, rise, rise + 0.35);
  panel(builder, PAINT.scarlet, [0, 2.75, -0.21], [-0.35, 0, 0], [0, 0.06, 0], [0, 0, -1]);
}
/** Nord: a fire pit ringed with stones, a cauldron hung over it from an iron tripod. */
function fireCauldron(builder, low) {
  for (const [cos, sin] of ringOf(8))
    box(builder, DARK, cos * 0.75 - 0.17, low, sin * 0.75 - 0.15, cos * 0.75 + 0.17, 0.25, sin * 0.75 + 0.15);
  coals(builder, [0, 0.06, 0], 0.58);
  for (const [cos, sin] of ringOf(6))
    tube(builder, PAINT.barkDark, [cos * 0.5, 0.08, sin * 0.5], [-cos * 0.1, 0.22, -sin * 0.1], 0.06, 0.05, 6);
  flame(builder, [0, 0.1, 0], 0.5, 0.55);
  for (const [cos, sin] of ringOf(6).filter((_, k) => k % 2 === 0))
    tube(builder, PAINT.iron, [cos * 0.85, low, sin * 0.85], [0, 1.75, 0], 0.035, 0.03, 4);
  tube(builder, PAINT.iron, [0, 1.75, 0], [0, 1.15, 0], 0.015, 0.015, 4);
  vessel(
    builder,
    [0, 0.72, 0],
    [
      [0, 0.16],
      [0.18, 0.3],
      [0.4, 0.31],
      [0.44, 0.27],
    ],
    [PAINT.iron],
    PAINT.brown,
    12,
  );
}
/** Nord: mead barrels, two on a cradle and one on them. */
function meadBarrels(builder, low) {
  for (const z of [-0.35, 0.35]) box(builder, PLANK, -0.85, low, z - 0.08, 0.85, 0.15, z + 0.08);
  for (const x of [-0.42, 0.42]) barrel(builder, [x, 0.53, -0.5], [x, 0.53, 0.5], 0.36);
  barrel(builder, [0, 1.13, -0.48], [0, 1.13, 0.48], 0.34);
}
/** Nord: split logs stacked under a shingled lean-to. */
function woodpile(builder, low) {
  for (const z of [-0.3, 0.3]) box(builder, WOOD[6], -0.95, low, z - 0.06, 0.95, 0.08, z + 0.06);
  for (let row = 0; row < 4; row++)
    for (let col = 0; col < 7 - (row % 2); col++) {
      const x = -0.78 + col * 0.26 + (row % 2) * 0.13,
        y = 0.2 + row * 0.22;
      tube(builder, PAINT.bark, [x, y, 0.42], [x, y, -0.42], 0.11, 0.11, 6, null);
      disc(builder, LOG_END, [x, y, -0.42], 0.11, [-1, 0, 0], [0, 1, 0], [0, 0, -1], CROP.round, 6);
    }
  for (const [x, z, tall] of [
    [-1.0, -0.45, 1.3],
    [1.0, -0.45, 1.3],
    [-1.0, 0.45, 1.6],
    [1.0, 0.45, 1.6],
  ])
    box(builder, WOOD[6], x - 0.06, low, z - 0.06, x + 0.06, tall, z + 0.06);
  sheet(builder, SHINGLE, [1.1, 1.3, -0.6], [-1.1, 1.3, -0.6], [-1.1, 1.62, 0.5], [1.1, 1.62, 0.5]);
}
/** The colours a Nord shield is painted in, by its variant. */
const SHIELD_PAINT = Object.freeze([
  [PAINT.crimson, PAINT.white],
  [PAINT.navy, PAINT.ochre],
  [PAINT.greenDark, PAINT.white],
  [PAINT.black, PAINT.gold],
  [PAINT.crimson, PAINT.black],
  [PAINT.navy, PAINT.white],
]);
/** Nord: a round shield on the wall beside a door, painted in halves, its boss and rim iron. */
function shield(builder, low, variant) {
  const [first, second] = SHIELD_PAINT[variant % SHIELD_PAINT.length],
    ring = ringOf(12),
    centre = [0, 1.85, 0],
    radius = 0.42;
  for (let k = 0; k < 12; k++) {
    const a = ring[k],
      b = ring[(k + 1) % 12],
      tex = k < 6 ? first : second;
    builder.tri(
      tex,
      centre,
      [a[0] * radius, centre[1] + a[1] * radius, 0],
      [b[0] * radius, centre[1] + b[1] * radius, 0],
      [0, 0, -1],
    );
  }
  tube(builder, PAINT.iron, [0, 1.85, 0.04], [0, 1.85, -0.03], radius + 0.03, radius + 0.03, 12, null);
  tube(builder, PAINT.iron, [0, 1.85, 0], [0, 1.85, -0.1], 0.09, 0.03, 8);
  box(builder, WOOD[6], -0.3, 1.8, 0.0, 0.3, 1.9, 0.1);
}
/** Nord: a stag's antlers on a carved board beside a door. */
function antlers(builder) {
  box(builder, WOOD[6], -0.25, 1.75, 0.09, 0.25, 2.35, 0.15);
  box(builder, PAINT.bone, -0.1, 1.95, -0.05, 0.1, 2.2, 0.09);
  for (const side of [-1, 1]) {
    limb(
      builder,
      PAINT.bone,
      [
        [side * 0.08, 2.2, 0.02],
        [side * 0.25, 2.45, -0.01],
        [side * 0.4, 2.75, 0.02],
        [side * 0.45, 3.0, 0.04],
      ],
      0.04,
      0.02,
      4,
    );
    limb(
      builder,
      PAINT.bone,
      [
        [side * 0.25, 2.45, -0.01],
        [side * 0.15, 2.7, -0.08],
      ],
      0.03,
      0.015,
      4,
    );
    limb(
      builder,
      PAINT.bone,
      [
        [side * 0.4, 2.75, 0.02],
        [side * 0.3, 2.95, -0.08],
      ],
      0.025,
      0.012,
      4,
    );
  }
}
/** Nord: a heavy timber post with an iron lantern hung from its arm toward the street. */
function lanternPost(builder, low) {
  box(builder, DARK, -0.2, low, 0.15, 0.2, 0.3, 0.55);
  box(builder, WOOD[6], -0.12, 0.3, 0.23, 0.12, 3.1, 0.47);
  beam(builder, WOOD[6], [0, 3.0, 0.47], [0, 3.0, -0.5], 0.06, 0.07);
  beam(builder, WOOD[6], [0, 2.4, 0.3], [0, 2.95, -0.1], 0.04, 0.04);
  tube(builder, PAINT.iron, [0, 2.95, -0.42], [0, 2.75, -0.42], 0.012, 0.012, 4);
  lantern(builder, [0, 2.3, -0.42], 0.11, 0.32);
}
/** Dunmer: a Tribunal shrine, three steles for Almalexia, Sotha Sil and Vivec round a censer. */
function tribunalShrine(builder, low) {
  frustum(builder, DARK, [0, low, 0], 0.3 - low, 1.2, 1.15, 6, DARK);
  frustum(builder, DARK, [0, 0.3, 0], 0.25, 0.9, 0.88, 6, STONE);
  const marks = [PAINT.gold, PAINT.teal, PAINT.blue];
  ringOf(6)
    .filter((_, k) => k % 2 === 1)
    .forEach(([cos, sin], k) => {
      beam(builder, STONE, [cos * 0.62, 0.55, sin * 0.62], [cos * 0.42, 2.45, sin * 0.42], 0.24, 0.06, [cos, 0, sin]);
      frustum(builder, PAINT.gold, [cos * 0.42, 2.45, sin * 0.42], 0.3, 0.12, 0, 4, null);
      const face = [-cos, 0, -sin];
      panel(
        builder,
        marks[k],
        [cos * 0.45, 1.5, sin * 0.45],
        [-sin * 0.12, 0, cos * 0.12],
        [cos * -0.02, 0.4, sin * -0.02],
        face,
      );
    });
  vessel(
    builder,
    [0, 0.55, 0],
    [
      [0, 0.06],
      [0.45, 0.05],
      [0.55, 0.25],
      [0.7, 0.28],
    ],
    [PAINT.iron, PAINT.gold, PAINT.gold],
    null,
    8,
  );
  coals(builder, [0, 1.22, 0], 0.26);
  flame(builder, [0, 1.22, 0], 0.3, 0.4);
}
/** Dunmer: a Velothi paper lantern hung from a curved post. */
function paperLantern(builder, low) {
  box(builder, DARK, -0.18, low, 0.12, 0.18, 0.25, 0.48);
  limb(
    builder,
    PAINT.barkDark,
    [
      [0, 0.25, 0.3],
      [0, 2.4, 0.3],
      [0, 2.8, 0.1],
      [0, 2.85, -0.27],
    ],
    0.08,
    0.05,
    6,
  );
  tube(builder, PAINT.black, [0, 2.85, -0.27], [0, 2.5, -0.27], 0.012, 0.012, 4);
  frustum(builder, PAINT.black, [0, 2.44, -0.27], 0.06, 0.12, 0.08, 8, PAINT.black);
  frustum(builder, GLOW, [0, 2.08, -0.27], 0.18, 0.13, 0.21, 8, null, { crop: CROP.glass });
  frustum(builder, GLOW, [0, 2.26, -0.27], 0.18, 0.21, 0.13, 8, null, { crop: CROP.glass });
  frustum(builder, PAINT.black, [0, 2.0, -0.27], 0.08, 0.06, 0.13, 8, PAINT.black);
}
/** Dunmer: a basalt guar trough brimming with water. */
function guarTrough(builder, low) {
  box(builder, DARK, -1.2, low, -0.45, 1.2, 0.55, 0.45, WATER);
  box(builder, DARK, -1.2, 0.55, -0.45, 1.2, 0.72, -0.33);
  box(builder, DARK, -1.2, 0.55, 0.33, 1.2, 0.72, 0.45);
  box(builder, DARK, -1.2, 0.55, -0.33, -1.08, 0.72, 0.33);
  box(builder, DARK, 1.08, 0.55, -0.33, 1.2, 0.72, 0.33);
}
/** Dunmer: an ancestor's ward, a bone-white stele with a lit niche and an ash urn. */
function ancestorWard(builder, low) {
  box(builder, DARK, -0.45, low, -0.3, 0.45, 0.3, 0.3);
  box(builder, PAINT.bone, -0.3, 0.3, -0.15, 0.3, 1.9, 0.15);
  panel(builder, PAINT.black, [0, 1.25, -0.152], [-0.17, 0, 0], [0, 0.25, 0], [0, 0, -1]);
  flame(builder, [0, 1.02, -0.18], 0.1, 0.22);
  box(builder, PAINT.gold, -0.32, 1.78, -0.17, 0.32, 1.86, 0.17);
  vessel(
    builder,
    [0, 1.9, 0],
    [
      [0, 0.09],
      [0.15, 0.17],
      [0.3, 0.12],
      [0.36, 0.14],
    ],
    [PAINT.ash],
    PAINT.black,
    8,
  );
}
/** Dunmer: woven baskets heaped with saltrice. */
function saltriceBaskets(builder, low) {
  for (const [x, z, tall] of [
    [-0.38, 0.12, 0.5],
    [0.38, 0.12, 0.42],
    [0, -0.14, 0.36],
  ]) {
    frustum(builder, WICKER, [x, low, z], tall - low, 0.22, 0.3, 12, null);
    frustum(builder, PAINT.pale, [x, tall - 0.02, z], 0.12, 0.29, 0.06, 12, PAINT.pale);
  }
}
/** Dunmer: netch leather stretched to dry on a rack. */
function netchRack(builder, low) {
  for (const x of [-1.0, 1.0]) box(builder, PAINT.barkDark, x - 0.06, low, -0.06, x + 0.06, 2.05, 0.06);
  beam(builder, PAINT.barkDark, [-1.08, 1.95, 0], [1.08, 1.95, 0], 0.05);
  beam(builder, PAINT.barkDark, [-1.0, 0.5, 0], [1.0, 0.5, 0], 0.04);
  sheet(builder, PAINT.leather, [-0.05, 0.62, -0.03], [-0.9, 0.72, -0.03], [-0.85, 1.9, -0.03], [-0.15, 1.9, -0.03]);
  sheet(builder, PAINT.plum, [0.9, 0.7, -0.03], [0.1, 0.6, -0.03], [0.12, 1.9, -0.03], [0.85, 1.9, -0.03]);
}
/** Bosmer: Y'ffre's shrine of living root arched over a mossy stone, a seed of green light on it. */
function yffreShrine(builder, low) {
  box(builder, DARK, -0.5, low, -0.5, 0.5, 0.6, 0.5, MOSS);
  for (const [cos, sin] of ringOf(4, true))
    limb(
      builder,
      PAINT.bark,
      [
        [cos * 1.15, low, sin * 1.15],
        [cos * 1.05, 0.4, sin * 1.05],
        [cos * 0.95, 1.3, sin * 0.95],
        [cos * 0.55, 2.25, sin * 0.55],
        [0, 2.65, 0],
      ],
      0.17,
      0.08,
      6,
    );
  vessel(
    builder,
    [0, 2.45, 0],
    [
      [0, 0.3],
      [0.25, 0.85],
      [0.5, 0.75],
      [0.7, 0.3],
      [0.78, 0],
    ],
    [PAINT.leaf, PAINT.greenDark, PAINT.leaf],
    null,
    8,
  );
  frustum(builder, PAINT.sprout, [0, 0.6, 0], 0.18, 0, 0.12, 4, null);
  frustum(builder, PAINT.sprout, [0, 0.78, 0], 0.18, 0.12, 0, 4, null);
}
/** Bosmer: a totem of bone and hide, a skull on its top. */
function boneTotem(builder, low) {
  frustum(builder, DARK, [0, low, 0], 0.35 - low, 0.45, 0.3, 8, DARK);
  for (let k = 0; k < 7; k++)
    frustum(builder, PAINT.bone, [0, 0.35 + k * 0.38, 0], 0.38, k % 2 ? 0.09 : 0.12, k % 2 ? 0.12 : 0.09, 6, null);
  beam(builder, PAINT.bone, [-0.45, 2.2, 0], [0.45, 2.2, 0], 0.04);
  beam(builder, PAINT.bone, [0, 1.65, -0.38], [0, 1.65, 0.38], 0.035);
  for (const x of [-0.42, 0.42])
    sheet(builder, PAINT.hide, [x - 0.07, 1.55, 0], [x + 0.07, 1.55, 0], [x + 0.06, 2.18, 0], [x - 0.06, 2.18, 0]);
  box(builder, PAINT.bone, -0.12, 3.01, -0.14, 0.12, 3.24, 0.12);
  for (const x of [-0.06, 0.06])
    panel(builder, PAINT.black, [x, 3.15, -0.142], [-0.03, 0, 0], [0, 0.03, 0], [0, 0, -1]);
  for (const side of [-1, 1])
    limb(
      builder,
      PAINT.bone,
      [
        [side * 0.1, 3.18, 0],
        [side * 0.3, 3.3, 0.04],
        [side * 0.35, 3.5, 0.02],
      ],
      0.035,
      0.015,
      4,
    );
}
/** Bosmer: a lantern of amber resin hung from a bone crook. */
function resinLantern(builder, low) {
  frustum(builder, DARK, [0, low, 0.3], 0.2 - low, 0.2, 0.16, 6, DARK);
  limb(
    builder,
    PAINT.bone,
    [
      [0, 0.2, 0.3],
      [0, 1.4, 0.3],
      [0, 2.5, 0.27],
      [0, 2.8, 0.05],
      [0, 2.75, -0.3],
    ],
    0.07,
    0.04,
    6,
  );
  tube(builder, PAINT.hide, [0, 2.75, -0.3], [0, 2.42, -0.3], 0.01, 0.01, 4);
  vessel(
    builder,
    [0, 2.02, -0.3],
    [
      [0, 0.05],
      [0.12, 0.17],
      [0.28, 0.17],
      [0.4, 0.05],
    ],
    [GLOW],
    PAINT.bone,
    8,
  );
  frustum(builder, PAINT.bone, [0, 2.34, -0.3], 0.1, 0.09, 0.03, 8, PAINT.bone);
}
/** Bosmer: a hunter's stall of meat, hide and bone ware under a hide awning on bone poles - the Meat Mandate. */
function huntStall(builder, low) {
  for (const [x, z, tall] of [
    [-1.1, -0.7, 2.0],
    [1.1, -0.7, 2.0],
    [-1.1, 0.7, 2.4],
    [1.1, 0.7, 2.4],
  ])
    frustum(builder, PAINT.bone, [x, low, z], tall - low, 0.06, 0.045, 6);
  sheet(builder, PAINT.hide, [1.25, 2.0, -0.85], [-1.25, 2.0, -0.85], [-1.25, 2.42, 0.82], [1.25, 2.42, 0.82]);
  box(builder, DARK, -0.95, low, -0.3, 0.95, 0.75, 0.3, PAINT.leather);
  beam(builder, PAINT.bone, [-1.1, 1.85, -0.7], [1.1, 1.85, -0.7], 0.03);
  for (const x of [-0.7, -0.25, 0.25, 0.7]) {
    tube(builder, PAINT.hide, [x, 1.85, -0.7], [x, 1.62, -0.7], 0.01, 0.01, 4);
    box(builder, PAINT.meat, x - 0.08, 1.2, -0.75, x + 0.08, 1.62, -0.65);
  }
  for (const x of [-0.55, 0, 0.5]) box(builder, PAINT.bone, x - 0.12, 0.75, -0.1, x + 0.12, 0.85, 0.12);
}
/** Bosmer: a hide stretched to dry in a hoop of bone, on bone legs. */
function hideRack(builder, low) {
  for (const x of [-0.75, 0.75]) tube(builder, PAINT.bone, [x, low, 0.1], [x * 0.9, 2.0, 0], 0.05, 0.04, 6);
  const ring = ringOf(12),
    centre = [0, 1.2, 0],
    radius = 0.72;
  for (let k = 0; k < 12; k++) {
    const a = ring[k],
      b = ring[(k + 1) % 12];
    tube(
      builder,
      PAINT.bone,
      plus(centre, [a[0] * radius, a[1] * radius, 0]),
      plus(centre, [b[0] * radius, b[1] * radius, 0]),
      0.03,
      0.03,
      4,
      null,
    );
  }
  disc(builder, PAINT.hide, centre, radius * 0.9, [1, 0, 0], [0, 1, 0], [0, 0, -1], CROP.whole, 12, true);
}
/** Bosmer: squat clay jars of rotmeth, their mouths tied with hide. */
function rotmethJars(builder, low) {
  box(builder, DARK, -0.6, low, -0.4, 0.6, 0.08, 0.4);
  for (const [x, z] of [
    [-0.3, 0.1],
    [0.32, 0.12],
    [0, -0.2],
  ])
    vessel(
      builder,
      [x, 0.08, z],
      [
        [0, 0.16],
        [0.2, 0.3],
        [0.42, 0.27],
        [0.52, 0.14],
        [0.6, 0.17],
      ],
      [PAINT.clay, PAINT.clay, PAINT.clay, PAINT.hide],
      PAINT.hide,
    );
}
/** Argonian: a Hist sapling in a ring of standing stones, amber sap on its bark. */
function histShrine(builder, low) {
  for (const [cos, sin] of ringOf(6))
    box(builder, DARK, cos * 1.35 - 0.18, low, sin * 1.35 - 0.14, cos * 1.35 + 0.18, 0.75, sin * 1.35 + 0.14, MOSS);
  frustum(builder, SOIL, [0, low, 0], 0.3 - low, 1.0, 0.65, 8, SOIL);
  limb(
    builder,
    PAINT.barkDark,
    [
      [0, 0.2, 0],
      [0.18, 1.3, 0.05],
      [-0.12, 2.3, -0.05],
      [0.05, 2.75, 0],
    ],
    0.28,
    0.16,
    8,
  );
  for (const [cos, sin] of ringOf(4))
    limb(
      builder,
      PAINT.barkDark,
      [
        [cos * 0.1, 0.6, sin * 0.1],
        [cos * 0.5, 0.3, sin * 0.5],
        [cos * 0.75, 0.25, sin * 0.75],
      ],
      0.1,
      0.05,
      6,
    );
  vessel(
    builder,
    [0, 2.45, 0],
    [
      [0, 0.35],
      [0.18, 1.35],
      [0.38, 1.25],
      [0.6, 0.45],
      [0.66, 0],
    ],
    [PAINT.sprout, PAINT.leaf, PAINT.sprout, PAINT.leaf],
    null,
    8,
  );
  for (const [x, y, z] of [
    [0.24, 1.0, -0.12],
    [-0.18, 1.7, -0.1],
    [0.1, 1.4, 0.24],
  ])
    box(builder, PAINT.amber, x - 0.05, y - 0.07, z - 0.05, x + 0.05, y + 0.07, z + 0.05);
}
/** Argonian: fish hung to dry from an A-framed rack. */
function fishRack(builder, low) {
  for (const x of [-1.0, 1.0])
    for (const z of [-1, 1]) tube(builder, WOOD[7], [x, low, z * 0.45], [x, 1.9, -z * 0.08], 0.04, 0.035, 6);
  beam(builder, WOOD[7], [-1.05, 1.78, 0], [1.05, 1.78, 0], 0.035);
  for (let k = 0; k < 7; k++) {
    const x = -0.78 + k * 0.26,
      tex = k % 2 ? PAINT.steel : PAINT.silver;
    tube(builder, PAINT.hide, [x, 1.78, 0], [x, 1.58, 0], 0.006, 0.006, 4, null);
    sheet(builder, tex, [x, 1.58, 0], [x + 0.08, 1.38, 0], [x, 1.05, 0], [x - 0.08, 1.38, 0]);
    pennant(builder, tex, [x - 0.07, 0.95, 0], [x + 0.07, 0.95, 0], [x, 1.07, 0]);
  }
}
/** Argonian: reed creels with lids, and a flat tray with the day's catch. */
function reedBaskets(builder, low) {
  for (const [x, z] of [
    [-0.38, 0.12],
    [0.12, 0.18],
  ]) {
    frustum(builder, WICKER, [x, low, z], 0.72 - low, 0.2, 0.24, 12, null);
    frustum(builder, STRAW, [x, 0.72, z], 0.16, 0.26, 0.02, 12, null);
  }
  frustum(builder, WICKER, [0.36, low, -0.15], 0.16 - low, 0.24, 0.28, 12, STRAW);
  sheet(builder, PAINT.silver, [0.22, 0.17, -0.15], [0.38, 0.17, -0.2], [0.52, 0.17, -0.15], [0.38, 0.17, -0.1]);
}
/** Argonian: woven eel traps laid on trestles, mouths wide and tails narrow. */
function eelTraps(builder, low) {
  for (const x of [-0.7, 0.7])
    for (const z of [-1, 1]) tube(builder, WOOD[7], [x, low, z * 0.4], [x, 0.55, -z * 0.05], 0.035, 0.03, 4);
  for (const [z, y] of [
    [-0.22, 0.75],
    [0.22, 0.75],
    [0, 1.12],
  ]) {
    tube(builder, WICKER, [-1.0, y, z], [0.95, y, z], 0.2, 0.06, 8, null);
    for (const x of [-0.6, 0, 0.55])
      tube(
        builder,
        PAINT.barkDark,
        [x - 0.03, y, z],
        [x + 0.03, y, z],
        0.2 - ((x + 1.0) / 1.95) * 0.14 + 0.01,
        0.2 - ((x + 1.0) / 1.95) * 0.14 + 0.01,
        8,
        null,
      );
  }
}
/** Argonian: a carved post of painted glyph blocks, a fire bowl on its head. */
function carvedPost(builder, low) {
  const paint = [WOOD[6], PAINT.teal, PAINT.ochre, PAINT.scarlet, PAINT.tealDark];
  block(builder, WOOD[6], 0.24, low, 0.2);
  for (let k = 0; k < 5; k++) {
    const y = 0.2 + k * 0.48,
      half = k % 2 ? 0.17 : 0.2;
    block(builder, paint[k], half, y, y + 0.46);
    for (const [cos, sin] of ringOf(4))
      panel(
        builder,
        PAINT.black,
        [cos * (half + 0.003), y + 0.23, sin * (half + 0.003)],
        [-sin * half * 0.45, 0, cos * half * 0.45],
        [0, 0.1, 0],
        [cos, 0, sin],
      );
  }
  frustum(builder, DARK, [0, 2.6, 0], 0.22, 0.12, 0.3, 8, null);
  coals(builder, [0, 2.8, 0], 0.28);
  flame(builder, [0, 2.8, 0], 0.32, 0.45);
}
/** Argonian: a dugout canoe drawn up on the bank, its paddle across it. */
function dugout(builder, low) {
  const stations = [
    [-1.6, 0.04, 0.12],
    [-1.15, 0.3, 0.34],
    [0, 0.4, 0.42],
    [1.15, 0.3, 0.34],
    [1.6, 0.04, 0.12],
  ];
  const rim = 0.5,
    section = (/** @type {number[]} */ [x, half, deep]) => [
      [x, rim, -half],
      [x, rim - deep * 0.65, -half * 0.8],
      [x, rim - deep, 0],
      [x, rim - deep * 0.65, half * 0.8],
      [x, rim, half],
    ];
  for (let i = 0; i + 1 < stations.length; i++) {
    const a = section(stations[i]),
      b = section(stations[i + 1]);
    for (let k = 0; k < 4; k++) sheet(builder, k === 1 || k === 2 ? WOOD[4] : WOOD[3], a[k], b[k], b[k + 1], a[k + 1]);
  }
  for (const x of [-0.8, 0.8]) box(builder, DARK, x - 0.15, low, -0.18, x + 0.15, 0.14, 0.18);
  beam(builder, WOOD[6], [-0.6, 0.52, -0.1], [0.4, 0.52, 0.1], 0.025, 0.02);
  panel(builder, WOOD[6], [0.55, 0.53, 0.13], [0.15, 0, 0.03], [-0.02, 0, 0.09], [0, 1, 0], CROP.whole, true);
}
/** Breton: a market cross, its head the eight-rayed star of the Divines. */
function marketCross(builder, low) {
  frustum(builder, STONE, [0, low, 0], 0.3 - low, 1.3, 1.3, 8, LEDGE);
  frustum(builder, STONE, [0, 0.3, 0], 0.3, 1.0, 1.0, 8, LEDGE);
  frustum(builder, STONE, [0, 0.6, 0], 0.3, 0.7, 0.7, 8, LEDGE);
  frustum(builder, STONE, [0, 0.9, 0], 3.1, 0.18, 0.14, 8, null);
  frustum(builder, DARK, [0, 4.0, 0], 0.22, 0.2, 0.26, 8, DARK);
  frustum(builder, STONE, [0, 4.22, 0], 0.45, 0.06, 0.06, 6, null);
  star(builder, PAINT.gold, [0, 4.85, 0], 0.36);
}
/** Breton: a lord's banner on a tall pole, one of Daggerfall's own heraldic devices by its variant. */
function heraldicBanner(builder, low, variant) {
  const device = [BANNER.shield, BANNER.lion, BANNER.raven][variant % 3];
  block(builder, DARK, 0.18, low, 0.25);
  tube(builder, WOOD[5], [0, 0.25, 0.05], [0, 4.2, 0.05], 0.05, 0.04, 6);
  frustum(builder, PAINT.gold, [0, 4.2, 0.05], 0.18, 0.08, 0, 6, null);
  beam(builder, WOOD[5], [-0.46, 3.95, 0], [0.46, 3.95, 0], 0.03);
  panel(builder, device, [0, 3.05, -0.04], [-0.42, 0, 0], [0, 0.88, 0], [0, 0, -1], CROP.whole, true);
}
/** Breton: a flower box on legs before a cottage, its blooms of every colour. */
function flowerBox(builder, low) {
  for (const [x, z] of [
    [-0.55, -0.2],
    [0.55, -0.2],
    [-0.55, 0.2],
    [0.55, 0.2],
  ])
    box(builder, PLANK, x - 0.04, low, z - 0.04, x + 0.04, 0.45, z + 0.04);
  box(builder, WOOD[1], -0.6, 0.45, -0.25, 0.6, 0.75, 0.25, SOIL);
  box(builder, PAINT.green, -0.55, 0.75, -0.2, 0.55, 0.9, 0.2, PAINT.leaf);
  const blooms = [PAINT.scarlet, PAINT.ochre, PAINT.rose, PAINT.white, PAINT.purple];
  for (let k = 0; k < 10; k++) {
    const x = -0.45 + (k % 5) * 0.22 + (k > 4 ? 0.1 : 0),
      z = k > 4 ? 0.08 : -0.1;
    box(builder, blooms[(k * 3) % 5], x - 0.05, 0.9, z - 0.05, x + 0.05, 0.98, z + 0.05);
  }
}
/** Breton: a wayshrine of the Eight, a roofed niche on a stone post with the Divines' star and a candle. */
function wayshrine(builder, low) {
  block(builder, STONE, 0.16, low, 1.2);
  box(builder, PLANK, -0.35, 1.2, -0.25, 0.35, 1.85, 0.25);
  panel(builder, PAINT.black, [0, 1.52, -0.252], [-0.25, 0, 0], [0, 0.26, 0], [0, 0, -1]);
  star(builder, PAINT.gold, [0, 1.6, -0.26], 0.14);
  box(builder, PAINT.white, -0.03, 1.26, -0.24, 0.03, 1.36, -0.18);
  flame(builder, [0, 1.36, -0.21], 0.06, 0.1);
  gable(builder, TILE, PLANK, -0.45, 0.45, -0.32, 0.32, 1.85, 2.2);
}
/** Breton: a hay cart, its wheels Daggerfall's, its bed heaped with hay. */
function hayCart(builder, low) {
  box(builder, WOOD[2], -1.0, 0.55, -0.62, 1.0, 0.85, 0.62, THATCH);
  box(builder, THATCH, -0.9, 0.85, -0.55, 0.9, 1.3, 0.55, THATCH);
  box(builder, THATCH, -0.65, 1.3, -0.4, 0.65, 1.5, 0.4, THATCH);
  for (const z of [-0.72, 0.72]) {
    wheel(builder, [0.1, 0.5, z], 0.5, [1, 0, 0]);
    box(builder, DARK, -0.1, low, z - 0.08, 0.3, 0.06, z + 0.08);
  }
  tube(builder, PAINT.iron, [0.1, 0.5, -0.8], [0.1, 0.5, 0.8], 0.04, 0.04, 6);
  for (const z of [-0.4, 0.4]) beam(builder, WOOD[5], [-1.0, 0.6, z], [-1.38, low + 0.06, z], 0.04, 0.04);
}
/** Breton: a lamp post, its lantern under a little tiled roof. */
function lampPost(builder, low) {
  block(builder, DARK, 0.2, low, 0.35);
  block(builder, WOOD[6], 0.08, 0.35, 2.6);
  lantern(builder, [0, 2.66, 0], 0.13, 0.36);
  frustum(builder, TILE, [0, 3.0, 0], 0.32, 0.3, 0, 4, null, { turned: true });
}
/** Altmer: a reflecting pool in a marble kerb, a crystal on each corner. */
function reflectingPool(builder, low) {
  box(builder, MARBLE, -2.6, low, -1.3, 2.6, 0.35, -1.0);
  box(builder, MARBLE, -2.6, low, 1.0, 2.6, 0.35, 1.3);
  box(builder, MARBLE, -2.6, low, -1.0, -2.3, 0.35, 1.0);
  box(builder, MARBLE, 2.3, low, -1.0, 2.6, 0.35, 1.0);
  box(builder, PAINT.navy, -2.3, low, -1.0, 2.3, 0.22, 1.0, WATER);
  for (const [x, z] of [
    [-2.45, -1.15],
    [2.45, -1.15],
    [-2.45, 1.15],
    [2.45, 1.15],
  ]) {
    box(builder, MARBLE, x - 0.15, 0.35, z - 0.15, x + 0.15, 0.8, z + 0.15);
    frustum(builder, PAINT.crystal, [x, 0.8, z], 0.2, 0, 0.12, 4, null);
    frustum(builder, PAINT.frost, [x, 1.0, z], 0.25, 0.12, 0, 4, null);
  }
}
/** Altmer: a crystal lamp pylon, white and banded in gold. */
function crystalPylon(builder, low) {
  block(builder, MARBLE, 0.3, low, 0.3);
  shaft(builder, MARBLE, 0.3, 3.2, 0.17, 0.09, null);
  for (const y of [0.9, 2.6]) shaft(builder, PAINT.gold, y, y + 0.08, 0.16, 0.15, null);
  for (const [cos, sin] of ringOf(4))
    beam(builder, PAINT.gold, [cos * 0.08, 3.2, sin * 0.08], [cos * 0.16, 3.42, sin * 0.16], 0.015);
  frustum(builder, PAINT.crystal, [0, 3.2, 0], 0.3, 0, 0.14, 4, null);
  frustum(builder, PAINT.frost, [0, 3.5, 0], 0.32, 0.14, 0, 4, null);
}
/** Altmer: an ancestor in marble on a plinth, a gilt staff in one hand. */
function marbleStatue(builder, low) {
  box(builder, MARBLE, -0.5, low, -0.5, 0.5, 1.0, 0.5);
  box(builder, MARBLE, -0.58, 1.0, -0.58, 0.58, 1.15, 0.58);
  panel(builder, PAINT.gold, [0, 0.6, -0.505], [-0.25, 0, 0], [0, 0.1, 0], [0, 0, -1]);
  frustum(builder, PAINT.white, [0, 1.15, 0], 1.25, 0.34, 0.19, 8, null);
  frustum(builder, PAINT.white, [0, 2.4, 0], 0.35, 0.19, 0.22, 8, null);
  box(builder, PAINT.white, -0.28, 2.62, -0.13, 0.28, 2.82, 0.13);
  vessel(
    builder,
    [0, 2.82, 0],
    [
      [0, 0.07],
      [0.05, 0.1],
      [0.18, 0.11],
      [0.3, 0.06],
    ],
    [PAINT.white],
    PAINT.white,
    8,
  );
  beam(builder, PAINT.white, [-0.27, 2.74, 0], [-0.33, 2.15, -0.05], 0.06);
  beam(builder, PAINT.white, [0.27, 2.74, 0], [0.38, 2.3, -0.14], 0.06);
  tube(builder, PAINT.gold, [0.4, 1.15, -0.18], [0.4, 3.35, -0.18], 0.025, 0.025, 6);
  frustum(builder, PAINT.frost, [0.4, 3.35, -0.18], 0.12, 0.07, 0, 4, null);
}
/** Altmer: a white banner trimmed in gold, Auri-El's sun on it, on a marble pole. */
function goldBanner(builder, low) {
  block(builder, MARBLE, 0.18, low, 0.25);
  tube(builder, PAINT.white, [0, 0.25, 0.05], [0, 4.3, 0.05], 0.05, 0.04, 6);
  frustum(builder, PAINT.gold, [0, 4.3, 0.05], 0.3, 0.07, 0, 4, null);
  beam(builder, PAINT.gold, [-0.46, 4.0, 0], [0.46, 4.0, 0], 0.03);
  panel(builder, PAINT.white, [0, 3.0, -0.04], [-0.4, 0, 0], [0, 0.95, 0], [0, 0, -1], CROP.whole, true);
  for (const x of [-0.37, 0.37])
    panel(builder, PAINT.gold, [x, 3.0, -0.05], [-0.03, 0, 0], [0, 0.95, 0], [0, 0, -1], CROP.whole, true);
  pennant(builder, PAINT.gold, [-0.4, 2.05, -0.04], [0.4, 2.05, -0.04], [0, 1.75, -0.04]);
  star(builder, PAINT.gold, [0, 3.2, -0.06], 0.26);
}
/** Altmer: a topiary clipped into three rounds, in a marble urn. */
function topiary(builder, low) {
  frustum(builder, MARBLE, [0, low, 0], 0.6 - low, 0.38, 0.48, 8, SOIL);
  tube(builder, PAINT.bark, [0, 0.6, 0], [0, 1.9, 0], 0.04, 0.04, 6);
  for (const [y, radius, tex] of /** @type {Array<[number, number, number[]]>} */ ([
    [0.62, 0.42, PAINT.leaf],
    [1.32, 0.3, PAINT.greenDark],
    [1.82, 0.2, PAINT.leaf],
  ]))
    vessel(
      builder,
      [0, y, 0],
      [
        [0, radius * 0.4],
        [radius * 0.5, radius],
        [radius * 1.2, radius],
        [radius * 1.6, radius * 0.4],
        [radius * 1.7, 0.01],
      ],
      [tex],
      tex,
      8,
    );
}
/** Altmer: a marble bench, its ends gilt. */
function marbleBench(builder, low) {
  for (const x of [-0.7, 0.7]) box(builder, MARBLE, x - 0.09, low, -0.25, x + 0.09, 0.45, 0.25);
  box(builder, MARBLE, -0.9, 0.45, -0.3, 0.9, 0.55, 0.3);
  for (const x of [-0.9, 0.9]) box(builder, PAINT.gold, x - 0.04, 0.45, -0.31, x + 0.04, 0.56, 0.31);
}
/** Khajiit: a shrine of the twin moons, Masser and Secunda, an offering of moon sugar at its foot. */
function moonShrine(builder, low) {
  box(builder, STONE, -0.8, low, -0.4, 0.8, 0.3, 0.4);
  box(builder, STONE, -0.55, 0.3, -0.12, 0.55, 2.2, 0.12);
  gable(builder, STONE, STONE, -0.55, 0.55, -0.12, 0.12, 2.2, 2.6);
  disc(builder, PAINT.rose, [-0.12, 1.65, -0.14], 0.32, [-1, 0, 0], [0, 1, 0], [0, 0, -1], CROP.whole, 12);
  disc(builder, PAINT.moon, [0.25, 2.0, -0.15], 0.18, [-1, 0, 0], [0, 1, 0], [0, 0, -1], CROP.whole, 12);
  vessel(
    builder,
    [0, 0.3, -0.27],
    [
      [0, 0.08],
      [0.08, 0.13],
    ],
    [PAINT.gold],
    PAINT.white,
    8,
  );
  frustum(builder, PAINT.white, [0, 0.38, -0.27], 0.08, 0.11, 0.02, 8, null);
  for (const x of [-0.42, 0.42]) {
    box(builder, PAINT.white, x - 0.03, 0.3, -0.31, x + 0.03, 0.42, -0.25);
    flame(builder, [x, 0.42, -0.28], 0.06, 0.1);
  }
}
/** Khajiit: carpets for sale hung over a line between two poles. */
function carpetLine(builder, low, variant) {
  for (const x of [-1.4, 1.4]) tube(builder, WOOD[5], [x, low, 0], [x, 2.45, 0], 0.05, 0.04, 6);
  tube(builder, PAINT.hide, [-1.4, 2.32, 0], [1.4, 2.32, 0], 0.012, 0.012, 4);
  const rugs = [CLOTH.red, CLOTH.blue, CLOTH.gold, CLOTH.tan];
  for (let k = 0; k < 3; k++) {
    const x = -0.88 + k * 0.88,
      tex = rugs[(variant + k) % rugs.length],
      z = (k % 2) * 0.02 - 0.01;
    panel(builder, tex, [x, 1.46, z], [-0.4, 0, 0], [0, 0.85, 0], [0, 0, -1], CROP.whole, true);
    panel(builder, PAINT.gold, [x, 0.58, z], [-0.4, 0, 0], [0, 0.04, 0], [0, 0, -1], CROP.whole, true);
  }
}
/** Khajiit: a spice table, heaps of saffron, pepper and white moon sugar in clay bowls under a striped shade. */
function spiceStall(builder, low) {
  for (const [x, z] of [
    [-0.8, -0.45],
    [0.8, -0.45],
    [-0.8, 0.45],
    [0.8, 0.45],
  ])
    box(builder, PLANK, x - 0.04, low, z - 0.04, x + 0.04, 0.6, z + 0.04);
  box(builder, CLOTH.red, -0.88, 0.55, -0.55, 0.88, 0.62, 0.55);
  const heaps = [PAINT.saffron, PAINT.scarlet, PAINT.white, PAINT.ochre, PAINT.sprout, PAINT.white];
  heaps.forEach((tex, k) => {
    const x = -0.55 + (k % 3) * 0.55,
      z = k < 3 ? -0.25 : 0.25;
    frustum(builder, PAINT.clay, [x, 0.62, z], 0.1, 0.12, 0.17, 8, null);
    frustum(builder, tex, [x, 0.7, z], 0.16, 0.16, 0.02, 8, null);
  });
  tube(builder, WOOD[5], [0, low, 0.5], [0, 2.3, 0.5], 0.04, 0.035, 6);
  for (let k = 0; k < 4; k++)
    sheet(
      builder,
      k % 2 ? CLOTH.gold : CLOTH.red,
      [-0.9 + k * 0.45, 2.1, -0.6],
      [-0.45 + k * 0.45, 2.1, -0.6],
      [-0.45 + k * 0.45, 2.3, 0.6],
      [-0.9 + k * 0.45, 2.3, 0.6],
    );
}
/** Khajiit: a caravan's covered wagon, its hood of striped canvas. */
function caravanWagon(builder, low) {
  box(builder, WOOD[1], -1.4, 0.6, -0.75, 1.4, 1.1, 0.75, WOOD[2]);
  const arch = [
    [-0.8, 1.1],
    [-0.72, 1.7],
    [-0.38, 2.05],
    [0.38, 2.05],
    [0.72, 1.7],
    [0.8, 1.1],
  ];
  for (let k = 0; k + 1 < arch.length; k++) {
    const tex = k % 2 ? CLOTH.tan : CLOTH.red,
      [z0, y0] = arch[k],
      [z1, y1] = arch[k + 1];
    sheet(builder, tex, [-1.3, y0, z0], [1.3, y0, z0], [1.3, y1, z1], [-1.3, y1, z1]);
    for (const x of [-1.3, 1.3]) builder.tri(CLOTH.brown, [x, 1.1, 0], [x, y0, z0], [x, y1, z1], [Math.sign(x), 0, 0]);
  }
  for (const x of [-1.0, 1.0])
    for (const z of [-0.85, 0.85]) {
      wheel(builder, [x, 0.55, z], 0.55, [1, 0, 0]);
      box(builder, DARK, x - 0.2, low, z - 0.08, x + 0.2, 0.05, z + 0.08);
    }
  beam(builder, WOOD[5], [-1.4, 0.65, 0], [-1.68, low + 0.06, 0], 0.05, 0.05);
}
/** Khajiit: a string of lanterns between two slender poles, lit and dyed in turn. */
function lanternString(builder, low) {
  for (const x of [-1.5, 1.5]) tube(builder, WOOD[5], [x, low, 0], [x, 2.95, 0], 0.045, 0.035, 6);
  const sag = [
    [-1.5, 2.88],
    [-0.75, 2.66],
    [0, 2.58],
    [0.75, 2.66],
    [1.5, 2.88],
  ];
  for (let k = 0; k + 1 < sag.length; k++)
    tube(builder, PAINT.hide, [sag[k][0], sag[k][1], 0], [sag[k + 1][0], sag[k + 1][1], 0], 0.01, 0.01, 4, null);
  const dyes = [GLOW, PAINT.scarlet, GLOW, PAINT.teal, GLOW];
  for (let k = 0; k < 5; k++) {
    const x = -1.0 + k * 0.5,
      y = 2.6 + ((x * x) / 2.25) * 0.28 - 0.32;
    tube(builder, PAINT.hide, [x, y + 0.3, 0], [x, y + 0.2, 0], 0.006, 0.006, 4, null);
    frustum(builder, dyes[k], [x, y, 0], 0.2, 0.09, 0.09, 6, null, dyes[k] === GLOW ? { crop: CROP.glass } : {});
    frustum(builder, PAINT.black, [x, y + 0.2, 0], 0.04, 0.09, 0.03, 6, PAINT.black);
  }
}
/** Khajiit: rolled carpets heaped on a cushion. */
function rugPile(builder, low) {
  box(builder, CLOTH.red, -0.7, low, -0.45, 0.7, 0.15, 0.45);
  const rolls = [
    [-0.25, 0.27, CLOTH.blue],
    [0.0, 0.27, CLOTH.gold],
    [0.25, 0.27, CLOTH.green],
    [-0.12, 0.49, CLOTH.red],
    [0.13, 0.49, CLOTH.tan],
  ];
  for (const [z, y, tex] of rolls) tube(builder, tex, [-0.6, y, z], [0.6, y, z], 0.12, 0.12, 8, PAINT.black);
}
/** Imperial: a bronze dragon rearing on a marble plinth - Akatosh's, the Empire's own. */
function dragonStatue(builder, low) {
  box(builder, MARBLE, -1.0, low, -1.0, 1.0, 1.35, 1.0);
  box(builder, DARK, -1.1, 1.35, -1.1, 1.1, 1.5, 1.1);
  const bronze = PAINT.bronze,
    dark = [0, 28];
  beam(builder, bronze, [0, 1.55, 0.45], [0, 2.6, 0.0], 0.28, 0.22);
  beam(builder, bronze, [0, 2.55, 0.02], [0, 3.25, -0.35], 0.14, 0.13);
  beam(builder, bronze, [0, 3.25, -0.35], [0, 3.3, -0.85], 0.12, 0.1);
  beam(builder, dark, [0, 3.14, -0.4], [0, 3.12, -0.8], 0.09, 0.03);
  for (const side of [-1, 1]) {
    limb(
      builder,
      dark,
      [
        [side * 0.06, 3.38, -0.38],
        [side * 0.14, 3.55, -0.18],
        [side * 0.18, 3.62, 0.0],
      ],
      0.035,
      0.012,
      4,
    );
    box(builder, PAINT.gold, side * 0.1 - 0.025, 3.3, -0.66, side * 0.1 + 0.025, 3.35, -0.61);
    limb(
      builder,
      bronze,
      [
        [side * 0.18, 2.45, -0.05],
        [side * 0.55, 2.95, 0.2],
        [side * 1.0, 3.3, 0.45],
      ],
      0.05,
      0.025,
      6,
    );
    sheet(
      builder,
      dark,
      [side * 0.18, 2.45, -0.05],
      [side * 1.0, 3.3, 0.45],
      [side * 0.95, 2.35, 0.65],
      [side * 0.25, 2.05, 0.3],
    );
    limb(
      builder,
      bronze,
      [
        [side * 0.22, 1.8, 0.45],
        [side * 0.3, 1.55, 0.2],
        [side * 0.3, 1.5, 0.05],
      ],
      0.08,
      0.05,
      6,
    );
    limb(
      builder,
      bronze,
      [
        [side * 0.2, 2.35, -0.12],
        [side * 0.26, 2.2, -0.42],
        [side * 0.24, 2.3, -0.55],
      ],
      0.06,
      0.035,
      6,
    );
  }
  limb(
    builder,
    bronze,
    [
      [0, 1.6, 0.6],
      [0.5, 1.56, 0.85],
      [0.85, 1.56, 0.45],
      [0.75, 1.56, -0.2],
      [0.45, 1.56, -0.55],
    ],
    0.14,
    0.03,
    6,
  );
}
/** Imperial: the Empire's banner, crimson and gold, its dragon device gilt. */
function imperialBanner(builder, low) {
  block(builder, DARK, 0.18, low, 0.25);
  tube(builder, WOOD[6], [0, 0.25, 0.05], [0, 4.2, 0.05], 0.05, 0.04, 6);
  frustum(builder, PAINT.gold, [0, 4.2, 0.05], 0.22, 0.08, 0, 6, null);
  beam(builder, PAINT.gold, [-0.47, 3.95, 0], [0.47, 3.95, 0], 0.03);
  panel(builder, PAINT.crimson, [0, 3.1, -0.04], [-0.42, 0, 0], [0, 0.82, 0], [0, 0, -1], CROP.whole, true);
  for (const x of [-0.39, 0.39])
    panel(builder, PAINT.gold, [x, 3.1, -0.05], [-0.03, 0, 0], [0, 0.82, 0], [0, 0, -1], CROP.whole, true);
  pennant(builder, PAINT.crimson, [-0.42, 2.28, -0.04], [0, 2.28, -0.04], [-0.21, 1.95, -0.04]);
  pennant(builder, PAINT.crimson, [0, 2.28, -0.04], [0.42, 2.28, -0.04], [0.21, 1.95, -0.04]);
  for (const side of [-1, 1])
    pennant(builder, PAINT.gold, [0, 3.0, -0.06], [side * 0.28, 3.45, -0.06], [side * 0.12, 2.9, -0.06]);
  frustum(builder, PAINT.gold, [0, 2.65, -0.06], 0.3, 0.08, 0.08, 4, null);
}
/** Imperial: a two-tiered marble fountain in a round basin. */
function imperialFountain(builder, low) {
  frustum(builder, MARBLE, [0, low, 0], 0.55 - low, 2.1, 2.1, 16, null);
  annulus(builder, MARBLE, [0, 0.55, 0], 2.1, 1.85, 16);
  frustum(builder, MARBLE, [0, 0.4, 0], 0.15, 1.85, 1.85, 16, null, { inward: true });
  disc(builder, WATER, [0, 0.4, 0], 1.85, [1, 0, 0], [0, 0, -1], [0, 1, 0], CROP.whole, 16);
  vessel(
    builder,
    [0, 0.4, 0],
    [
      [0, 0.3],
      [0.8, 0.25],
      [1.05, 0.85],
    ],
    [MARBLE],
    WATER,
    16,
  );
  vessel(
    builder,
    [0, 1.45, 0],
    [
      [0, 0.15],
      [0.55, 0.13],
      [0.7, 0.45],
    ],
    [MARBLE],
    WATER,
    12,
  );
  frustum(builder, PAINT.gold, [0, 2.15, 0], 0.35, 0.08, 0, 8, null);
}
/** Imperial: a milestone, its band cut with the miles to the Imperial City. */
function milestone(builder, low) {
  block(builder, DARK, 0.3, low, 0.15);
  frustum(builder, STONE, [0, 0.15, 0], 0.95, 0.22, 0.2, 8, null);
  frustum(builder, PAINT.ash, [0, 0.72, 0], 0.16, 0.225, 0.22, 8, null);
  frustum(builder, STONE, [0, 1.1, 0], 0.12, 0.24, 0.18, 8, STONE);
}
/** Imperial: a Legion standard, its crimson vexillum fringed in gold under a gilt dragon's wings. */
function legionStandard(builder, low) {
  block(builder, DARK, 0.2, low, 0.3);
  tube(builder, WOOD[6], [0, 0.3, 0.05], [0, 3.45, 0.05], 0.04, 0.035, 6);
  beam(builder, PAINT.gold, [-0.42, 3.0, 0.02], [0.42, 3.0, 0.02], 0.025);
  panel(builder, PAINT.crimson, [0, 2.6, -0.02], [-0.37, 0, 0], [0, 0.38, 0], [0, 0, -1], CROP.whole, true);
  panel(builder, PAINT.gold, [0, 2.18, -0.02], [-0.37, 0, 0], [0, 0.05, 0], [0, 0, -1], CROP.whole, true);
  for (const y of [1.6, 1.9])
    disc(builder, PAINT.gold, [0, y, -0.0], 0.1, [-1, 0, 0], [0, 1, 0], [0, 0, -1], CROP.whole, 8, true);
  disc(builder, PAINT.gold, [0, 3.55, 0.05], 0.12, [-1, 0, 0], [0, 1, 0], [0, 0, -1], CROP.whole, 8, true);
  for (const side of [-1, 1])
    pennant(builder, PAINT.gold, [0, 3.55, 0.04], [side * 0.36, 3.85, 0.04], [side * 0.16, 3.42, 0.04]);
}
/** Imperial: amphorae of Colovian wine stood in a wooden rack. */
function amphorae(builder, low) {
  for (const z of [-0.3, 0.3]) beam(builder, PLANK, [-0.68, 0.38, z], [0.68, 0.38, z], 0.04);
  for (const [x, z] of [
    [-0.66, -0.3],
    [0.66, -0.3],
    [-0.66, 0.3],
    [0.66, 0.3],
  ])
    box(builder, PLANK, x - 0.04, low, z - 0.04, x + 0.04, 0.42, z + 0.04);
  for (const x of [-0.42, 0, 0.42]) {
    vessel(
      builder,
      [x, 0.05, 0],
      [
        [0, 0.02],
        [0.3, 0.17],
        [0.6, 0.21],
        [0.9, 0.15],
        [1.1, 0.07],
        [1.16, 0.09],
      ],
      [PAINT.terracotta, PAINT.terracotta, PAINT.clay, PAINT.terracotta, PAINT.terracotta],
      PAINT.iron,
      8,
    );
    for (const side of [-1, 1])
      beam(builder, PAINT.terracotta, [x + side * 0.07, 1.08, 0], [x + side * 0.15, 0.92, 0], 0.015);
  }
}
/** Imperial: a fluted column of a street lamp, its iron lantern on top. */
function ironLamp(builder, low) {
  block(builder, STONE, 0.22, low, 0.4);
  frustum(builder, MARBLE, [0, 0.4, 0], 2.1, 0.1, 0.08, 8, null);
  block(builder, PAINT.iron, 0.12, 2.5, 2.58);
  lantern(builder, [0, 2.64, 0], 0.14, 0.34);
  frustum(builder, PAINT.iron, [0, 3.1, 0], 0.12, 0.04, 0, 6, null);
}

/** The kinds that come in more than one look, and how many: a jar's count, a shield's paint, a banner's device, a
 *  carpet's cloth. */
const VARIANTS = Object.freeze({ waterJars: 2, shield: SHIELD_PAINT.length, heraldicBanner: 3, carpetLine: 4 });
/** Every kind, in its codes' order: { key, size: [across, along] metres, tall, hung, variants, build }. */
export const DRESS_KINDS = Object.freeze(
  /** @type {Array<[string, [number, number], number, (builder: any, low: number, variant: number) => void, boolean?]>} */ ([
    ['obelisk', [2.4, 2.4], 6.9, obelisk],
    ['tiledFountain', [4.6, 4.6], 2.2, tiledFountain],
    ['awning', [2.8, 1.9], 2.65, awning],
    ['waterJars', [1.4, 0.9], 1.25, waterJars],
    ['palm', [1.3, 1.3], 4.85, palm],
    ['brazier', [0.8, 0.8], 1.95, brazier],
    ['runestone', [1.6, 1.0], 3.35, runestone],
    ['fireCauldron', [1.9, 1.9], 1.8, fireCauldron],
    ['meadBarrels', [1.8, 1.1], 1.5, meadBarrels],
    ['woodpile', [2.2, 1.2], 1.65, woodpile],
    ['shield', [1.0, 0.2], 2.3, shield, true],
    ['antlers', [1.0, 0.3], 3.0, antlers, true],
    ['lanternPost', [0.5, 1.1], 3.1, lanternPost],
    ['tribunalShrine', [2.4, 2.4], 2.75, tribunalShrine],
    ['paperLantern', [0.5, 1.0], 2.9, paperLantern],
    ['guarTrough', [2.4, 0.9], 0.72, guarTrough],
    ['ancestorWard', [0.9, 0.6], 2.3, ancestorWard],
    ['saltriceBaskets', [1.4, 0.9], 0.62, saltriceBaskets],
    ['netchRack', [2.3, 0.6], 2.05, netchRack],
    ['yffreShrine', [2.6, 2.6], 3.25, yffreShrine],
    ['boneTotem', [1.0, 1.0], 3.5, boneTotem],
    ['resinLantern', [0.5, 1.0], 2.85, resinLantern],
    ['huntStall', [2.6, 1.8], 2.42, huntStall],
    ['hideRack', [1.7, 0.5], 2.0, hideRack],
    ['rotmethJars', [1.3, 1.0], 0.7, rotmethJars],
    ['histShrine', [3.1, 3.1], 3.1, histShrine],
    ['fishRack', [2.2, 1.0], 1.9, fishRack],
    ['reedBaskets', [1.4, 0.9], 0.9, reedBaskets],
    ['eelTraps', [2.1, 1.0], 1.35, eelTraps],
    ['carvedPost', [0.6, 0.6], 3.25, carvedPost],
    ['dugout', [3.3, 1.4], 0.6, dugout],
    ['marketCross', [2.6, 2.6], 5.25, marketCross],
    ['heraldicBanner', [1.0, 0.5], 4.4, heraldicBanner],
    ['flowerBox', [1.3, 0.6], 1.0, flowerBox],
    ['wayshrine', [0.9, 0.7], 2.2, wayshrine],
    ['hayCart', [2.8, 1.8], 1.5, hayCart],
    ['lampPost', [0.5, 0.5], 3.35, lampPost],
    ['reflectingPool', [5.2, 2.6], 1.25, reflectingPool],
    ['crystalPylon', [0.6, 0.6], 3.85, crystalPylon],
    ['marbleStatue', [1.2, 1.2], 3.5, marbleStatue],
    ['goldBanner', [1.0, 0.5], 4.6, goldBanner],
    ['topiary', [1.0, 1.0], 2.2, topiary],
    ['marbleBench', [1.9, 0.7], 0.56, marbleBench],
    ['moonShrine', [1.6, 0.8], 2.6, moonShrine],
    ['carpetLine', [3.0, 0.5], 2.45, carpetLine],
    ['spiceStall', [1.9, 1.3], 2.3, spiceStall],
    ['caravanWagon', [3.5, 2.0], 2.1, caravanWagon],
    ['lanternString', [3.2, 0.4], 2.95, lanternString],
    ['rugPile', [1.4, 0.9], 0.61, rugPile],
    ['dragonStatue', [2.4, 2.4], 3.85, dragonStatue],
    ['imperialBanner', [1.0, 0.5], 4.45, imperialBanner],
    ['imperialFountain', [4.4, 4.4], 2.5, imperialFountain],
    ['milestone', [0.6, 0.6], 1.22, milestone],
    ['legionStandard', [0.8, 0.5], 3.85, legionStandard],
    ['amphorae', [1.4, 0.7], 1.21, amphorae],
    ['ironLamp', [0.5, 0.5], 3.22, ironLamp],
  ]).map(([key, size, tall, build, hung = false]) =>
    Object.freeze({ key, size, tall, hung, variants: VARIANTS[key] ?? 1, build }),
  ),
);
/** A kind's index by its key. */
export const DRESS_INDEX = Object.freeze(Object.fromEntries(DRESS_KINDS.map((kind, index) => [kind.key, index])));

// ---- the code: a kind, its footing and its variant --------------------------------------------------------------------
/** A footing's step (metres) and the most it reaches down; the variants a kind may take. */
export const DRESS_STEP_M = 0.1,
  DRESS_FOOT_STEPS = 31,
  DRESS_VARIANTS = 16;
/** A prop's code (the shells' lane's prop sub takes it whole): its kind's index, its footing in steps (the most taken), its
 *  variant. @param {number} index @param {number} footSteps @param {number} variant */
export const dressCode = (index, footSteps, variant = 0) =>
  (index & 127) | (Math.max(0, Math.min(DRESS_FOOT_STEPS, footSteps)) << 7) | ((variant & (DRESS_VARIANTS - 1)) << 12);
/** A code's shape: its kind, footprint, height, whether hung, its footing (metres) and its variant; null for none.
 *  @param {number} code */
export function dressShapeOf(code) {
  const index = code & 127,
    kind = DRESS_KINDS[index];
  if (!kind) return null;
  return {
    kind: 'dress',
    dress: kind.key,
    index,
    size: kind.size,
    tall: kind.tall,
    hung: kind.hung,
    foot: ((code >> 7) & 31) * DRESS_STEP_M,
    variant: (code >> 12) & (DRESS_VARIANTS - 1),
  };
}
/** A prop's model (dfMeshToModel's shape, metres) from its shape. @param {{ index: number, foot: number, variant: number }} shape */
export function dressModel(shape) {
  const kind = DRESS_KINDS[shape.index];
  if (!kind) return null;
  const builder = new MeshBuilder();
  kind.build(builder, -shape.foot, shape.variant);
  return builder.build();
}
