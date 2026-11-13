// @ts-check
// A horse's look laid on the 3D horse's own texels, for every lane that draws the Courser: the 3D horse's body picture,
// the forge's first-person ride and its horse under a rider. A forged picture names the texel each pixel shows (its
// texel map), so each pixel takes its texel's colour in the look, lit as the forge lit the bay there. A coat is the 3D
// horse's own dye (horseCoats.js dyeHorseTexelRows); a shop mount look is a material of its own in the same texel
// space (MOUNT_MATERIALS): a hide colour by the picture's light, a glow, its eyes and hooves, a mane and tail and a
// blanket. The mane and tail take the coat's own mane colour (COAT_MANES). Pure but for the loader of the 3D horse's
// coat (horseCoatTexels), whose source a test or a tool may set.
import { HORSE_MODEL_URL, HORSE_PICTURE_URLS, horseTexelMap } from '../../world/horseModel.js';
import {
  dyeHorseTexelRows,
  horseLookOfCode,
  horseLookCode,
  HORSE_COATS,
  HORSE_MOUNTS,
  HORSE_PATTERNS,
} from './horseCoats.js';
import { MOUNT_RAMPS } from './mountPaint.js';
import { decodePng } from '../textureReplacement.js';

/** What a forged pixel of the horse shows (the texel strip's blue; tools/sprite-forge/horse.py `KIND`). */
export const HORSE_KIND = Object.freeze({ none: 0, hide: 1, hair: 2, leather: 3, cloth: 4, metal: 5 });

/** Each mane colour's ramp, dark to light (sRGB): a lock's shade by the forged hair's light. */
export const MANE_RAMPS = Object.freeze({
  black: [
    [6, 5, 5],
    [22, 19, 18],
    [48, 42, 38],
    [92, 84, 78],
  ],
  flaxen: [
    [70, 52, 30],
    [150, 120, 76],
    [214, 190, 140],
    [246, 234, 204],
  ],
  self: [
    [40, 14, 6],
    [92, 36, 14],
    [150, 70, 32],
    [196, 116, 66],
  ],
  grey: [
    [38, 38, 40],
    [96, 96, 100],
    [168, 168, 172],
    [230, 230, 234],
  ],
});
/** The mane each coat wears: black points on a bay, a dun, a buckskin and a black; flaxen on a palomino; a chestnut
 *  its own shade or flaxen by its seed (`CHESTNUT_FLAXEN` of them); grey on a grey. */
export const COAT_MANES = Object.freeze({
  bay: 'black',
  chestnut: 'self',
  black: 'black',
  grey: 'grey',
  dun: 'black',
  buckskin: 'black',
  palomino: 'flaxen',
});
export const CHESTNUT_FLAXEN = 0.35;
/** The mane look `look` (a code or a look) wears: its key in MANE_RAMPS. */
export function maneOf(look) {
  const horseLook = typeof look === 'number' ? horseLookOfCode(look) : look;
  const coat = HORSE_COATS[horseLook.coat] ?? 'bay';
  if (
    coat === 'chestnut' &&
    horseLook.seed &&
    (Math.imul(horseLook.seed | 0, 2654435761) >>> 0) / 4294967296 < CHESTNUT_FLAXEN
  )
    return 'flaxen';
  return COAT_MANES[/** @type {keyof typeof COAT_MANES} */ (coat)] ?? 'black';
}
/** The forged hair's light that is a lock's lightest: the forge draws the mane near black, its sheen to about this. */
export const HAIR_TOP = 0.42;

/** The eyes on the 3D horse's hide (bind metres): either side of the head, the darkest texels there. */
export const EYES = Object.freeze({ x: 0.09, y: [1.17, 1.33], z: [1.63, 1.74], dark: 48 });
/** Where the hooves' horn starts (the hide's own crown, horseModel.js horseHide) is the texel map's `hide`. */

/**
 * The shop's mount looks as materials on the Courser. Each: its hide's ramp by the bay picture's light and its glow
 * (0..1, a share of its colour added unlit), the eyes', the hooves', its mane's and tail's ramp and glow, its blanket.
 * `low` a second ramp the hide burns into below `lowUp` (the charger's legs), `marks` a pattern laid by the texel's
 * place (the ghost's bones, the automaton's plates), `legs` more glow toward the hooves, `dissolve` the share of the
 * hide's height a sprite's legs fade out below (their texels' `up`, from its foot to its top).
 */
export const MOUNT_MATERIALS = Object.freeze({
  warhorse: Object.freeze({
    hide: MOUNT_RAMPS.obsidian,
    glow: 0,
    eyes: [255, 60, 24],
    eyesGlow: 1,
    hooves: [150, 34, 10],
    hoovesGlow: 0.7,
    hair: [
      [4, 3, 3],
      [18, 8, 7],
      [52, 16, 10],
      [130, 34, 14],
    ],
    hairGlow: 0.08,
    blanket: [86, 12, 10],
  }),
  spectral: Object.freeze({
    hide: [
      [4, 14, 34],
      [12, 40, 80],
      [34, 86, 140],
      [90, 160, 215],
      [170, 225, 250],
    ],
    glow: 0.2,
    legs: 0.3,
    marks: 'bones',
    bones: [205, 248, 255],
    dissolve: [0.04, 0.26],
    eyes: [230, 250, 255],
    eyesGlow: 1,
    hooves: [150, 205, 245],
    hoovesGlow: 0.7,
    hair: MOUNT_RAMPS.spectralMane,
    hairGlow: 0.55,
    blanket: [40, 70, 110],
  }),
  dawnfire: Object.freeze({
    hide: [
      [120, 62, 10],
      [200, 128, 30],
      [246, 190, 70],
      [255, 232, 150],
      [255, 250, 225],
    ],
    low: [
      [60, 8, 2],
      [150, 30, 6],
      [222, 76, 14],
      [255, 132, 40],
      [255, 196, 96],
    ],
    lowUp: [0.16, 0.62],
    lowGlow: 0.4,
    glow: 0.08,
    top: 0.2,
    eyes: [255, 236, 160],
    eyesGlow: 1,
    hooves: [255, 226, 140],
    hoovesGlow: 0.9,
    hair: MOUNT_RAMPS.fire,
    hairGlow: 0.8,
    blanket: [150, 28, 12],
  }),
  automaton: Object.freeze({
    hide: [
      [34, 20, 8],
      [92, 58, 22],
      [160, 110, 44],
      [214, 168, 84],
      [248, 220, 150],
    ],
    glow: 0,
    marks: 'plates',
    seams: [36, 104, 86],
    eyes: [110, 210, 255],
    eyesGlow: 1,
    hooves: [52, 34, 16],
    hoovesGlow: 0,
    hair: [
      [30, 20, 8],
      [112, 76, 30],
      [192, 142, 64],
      [242, 204, 124],
    ],
    hairGlow: 0,
    blanket: [44, 70, 74],
  }),
});
/** The automaton's plates on its hide: a seam every so many metres along and up, and a rivet where two cross. */
export const AUTOMATON_PLATES = Object.freeze({ along: 0.26, up: 0.21, seam: 0.012, rivet: 0.018 });
/** The ghost's bones, glowing through its hide (bind metres): the spine's half width, the ribs' span along, up and
 *  their spacing and share lit, each hip's ring, the skull's nasal bone and eye sockets, the legs below a share of the
 *  hide's height on their outsides. */
export const BONES = Object.freeze({
  spine: 0.028,
  ribs: { along: [-0.28, 0.42], up: [0.98, 1.42], every: 0.09, lit: 0.32, lean: 0.18 },
  hip: { at: [0.2, -0.52, 1.36], radius: 0.075, width: 0.018 },
  skull: { from: 1.15, nose: 0.025, eye: [0.117, 1.27, 1.69], socket: [0.03, 0.046] },
  legs: 0.42,
});
/** How much of a ghost's bone glows at texel `i` of `map` (0..1). */
export function boneAt(/** @type {any} */ map, /** @type {number} */ i) {
  const x = map.pos[i * 3],
    y = map.pos[i * 3 + 1],
    z = map.pos[i * 3 + 2];
  const normalX = map.nrm[i * 3],
    normalY = map.nrm[i * 3 + 1],
    normalZ = map.nrm[i * 3 + 2];
  const bones = BONES;
  if (y > bones.skull.from) {
    if (Math.abs(x) < bones.skull.nose && (normalZ > 0.2 || normalY > 0.4)) return 1;
    const e = Math.hypot(Math.abs(x) - bones.skull.eye[0], y - bones.skull.eye[1], z - bones.skull.eye[2]);
    return e > bones.skull.socket[0] && e < bones.skull.socket[1] ? 1 : 0;
  }
  if (Math.abs(x) < bones.spine && normalZ > 0.35) return 1;
  const ribs = bones.ribs;
  if (y > ribs.along[0] && y < ribs.along[1] && z > ribs.up[0] && z < ribs.up[1] && Math.abs(normalX) > 0.45) {
    const ribPhase = ((y - ribs.along[0] + (ribs.up[1] - z) * ribs.lean) / ribs.every) % 1;
    if (ribPhase < ribs.lit) return 1;
  }
  const hipReach = Math.hypot(y - bones.hip.at[1], z - bones.hip.at[2]);
  if (
    Math.abs(normalX) > 0.4 &&
    Math.abs(Math.abs(x) - bones.hip.at[0]) < 0.12 &&
    Math.abs(hipReach - bones.hip.radius) < bones.hip.width
  )
    return 1;
  return map.up[i] < bones.legs && Math.abs(normalX) > 0.93 ? 0.8 : 0;
}
/** The 4x4 ordered dither's thresholds: a ghost's legs fade out as drawn, never as noise. */
const BAYER4 = Object.freeze([0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((k) => (k + 0.5) / 16));
/** Whether a forged hide pixel at (`x`, `y`) on its frame fades out in `look` (lookTexels): a ghost's legs, more of
 *  them toward its hooves, by its texel's height. */
export function dissolves(
  /** @type {any} */ look,
  /** @type {number} */ kind,
  /** @type {number} */ texelX,
  /** @type {number} */ texelY,
  /** @type {number} */ x,
  /** @type {number} */ y,
) {
  if (!look?.dissolve || kind !== HORSE_KIND.hide) return false;
  const [fadeFrom, fadeTo] = look.dissolve,
    up = look.up[texelY * look.width + texelX];
  return BAYER4[(y & 3) * 4 + (x & 3)] < clamp01((fadeTo - up) / (fadeTo - fadeFrom));
}
/** How bright a glow is laid over the lit colour: a glow of 1 adds this share of the material's own colour. */
export const GLOW_GAIN = 0.9;

const clamp01 = (/** @type {number} */ value) => (value < 0 ? 0 : value > 1 ? 1 : value);
/** A colour's light, as the dye weighs it (0..255). */
const lightOf = (/** @type {ArrayLike<number>} */ color, /** @type {number} */ at) =>
  (color[at] + color[at + 1] + color[at + 2]) / 3;
const satOf = (/** @type {ArrayLike<number>} */ color, /** @type {number} */ at) => {
  const hi = Math.max(color[at], color[at + 1], color[at + 2]);
  return hi ? (hi - Math.min(color[at], color[at + 1], color[at + 2])) / hi : 0;
};
/** `ramp` at `position` (0..1) into `out` at `offset`. */
function rampInto(
  /** @type {Uint8Array|number[]} */ out,
  /** @type {number} */ offset,
  /** @type {readonly (readonly number[])[]} */ ramp,
  /** @type {number} */ position,
) {
  const n = ramp.length - 1,
    x = clamp01(position) * n,
    i = Math.min(n - 1, Math.floor(x)),
    fraction = x - i,
    a = ramp[i],
    b = ramp[i + 1];
  out[offset] = Math.round(a[0] + (b[0] - a[0]) * fraction);
  out[offset + 1] = Math.round(a[1] + (b[1] - a[1]) * fraction);
  out[offset + 2] = Math.round(a[2] + (b[2] - a[2]) * fraction);
}

const _low = new Uint8Array(3);
/** Whether texel `i` of `map` is an eye (EYES), its bay colour `bay`. */
export function isEyeTexel(/** @type {any} */ map, /** @type {Uint8Array} */ bay, /** @type {number} */ i) {
  const x = Math.abs(map.pos[i * 3]),
    y = map.pos[i * 3 + 1],
    z = map.pos[i * 3 + 2];
  return (
    !!map.placed[i] &&
    x > EYES.x &&
    y > EYES.y[0] &&
    y < EYES.y[1] &&
    z > EYES.z[0] &&
    z < EYES.z[1] &&
    Math.max(bay[i * 4], bay[i * 4 + 1], bay[i * 4 + 2]) <= EYES.dark
  );
}

/**
 * Mount look `look`'s body picture: `bay` (the 3D horse's RGBA texels) laid in its material by `map`
 * (horseModel.js horseTexelMap): `{ dyed, glow }`, the colour a texel and its glow (0..255 a texel). Every texel the
 * horse draws is laid: the hide by its light on the bay, the eyes and the hooves their own.
 * @param {Uint8Array} bay @param {any} map @param {string} look
 */
export function mountBodyTexels(bay, map, look) {
  const material = /** @type {any} */ (MOUNT_MATERIALS)[look];
  const n = map.width * map.height;
  const dyed = new Uint8Array(bay),
    glow = new Uint8Array(n);
  if (!material) return { dyed, glow };
  let lo = 255,
    hi = 0;
  for (let i = 0; i < n; i++) {
    if (!map.hide[i]) continue;
    const light = lightOf(bay, i * 4);
    if (light < lo) lo = light;
    if (light > hi) hi = light;
  }
  const span = Math.max(8, hi - lo);
  for (let i = 0; i < n; i++) {
    if (!map.placed[i]) continue;
    const offset = i * 4;
    if (isEyeTexel(map, bay, i)) {
      dyed.set(material.eyes, offset);
      glow[i] = Math.round(255 * material.eyesGlow);
      continue;
    }
    if (!map.hide[i]) {
      dyed.set(material.hooves, offset);
      glow[i] = Math.round(255 * material.hoovesGlow);
      continue;
    }
    const shade = 0.15 + 0.85 * ((lightOf(bay, offset) - lo) / span);
    const up = map.up[i];
    rampInto(dyed, offset, material.hide, shade);
    let glowLevel = material.glow;
    if (material.low) {
      // burning into its second ramp below lowUp, glowing as it does
      const k = 1 - clamp01((up - material.lowUp[0]) / (material.lowUp[1] - material.lowUp[0]));
      rampInto(_low, 0, material.low, shade);
      for (let channel = 0; channel < 3; channel++)
        dyed[offset + channel] = Math.round(dyed[offset + channel] + (_low[channel] - dyed[offset + channel]) * k);
      glowLevel += k * material.lowGlow;
    }
    if (material.legs && up < material.legs) glowLevel += (1 - up / material.legs) * 0.35;
    if (material.top && map.nrm[i * 3 + 2] > 0.6 && map.pos[i * 3 + 2] > 1.4) glowLevel += material.top;
    if (material.marks === 'bones') {
      const b = boneAt(map, i);
      if (b) {
        for (let channel = 0; channel < 3; channel++)
          dyed[offset + channel] = Math.round(
            dyed[offset + channel] + (material.bones[channel] - dyed[offset + channel]) * b,
          );
        glowLevel = Math.max(glowLevel, b);
      }
    } else if (material.marks === 'plates') {
      const y = map.pos[i * 3 + 1],
        z = map.pos[i * 3 + 2];
      const a = Math.abs(((y / AUTOMATON_PLATES.along) % 1) + 1) % 1,
        b = Math.abs(((z / AUTOMATON_PLATES.up) % 1) + 1) % 1;
      const seamAlong = Math.min(a, 1 - a) * AUTOMATON_PLATES.along,
        seamUp = Math.min(b, 1 - b) * AUTOMATON_PLATES.up;
      if (Math.hypot(seamAlong, seamUp) < AUTOMATON_PLATES.rivet) rampInto(dyed, offset, material.hide, 0.97);
      else if (seamAlong < AUTOMATON_PLATES.seam || seamUp < AUTOMATON_PLATES.seam) dyed.set(material.seams, offset);
    }
    glow[i] = Math.round(255 * clamp01(glowLevel));
  }
  return { dyed, glow };
}

/**
 * A look's texels for the sprites' dye: `coat` the 3D horse's (`{ bay, width, height, map }`, horseCoatTexels). The
 * hide's colour and glow a texel, the mane's ramp and glow, the blanket's colour (null: the forged blanket's own).
 * @param {any} look a code or a look @param {{ bay: Uint8Array, width: number, height: number, map: any }} coat
 */
export function lookTexels(look, coat) {
  const horseLook = typeof look === 'number' ? horseLookOfCode(look) : look;
  const key = HORSE_MOUNTS[horseLook.mount ?? 0];
  const material = key && key !== 'none' ? /** @type {any} */ (MOUNT_MATERIALS)[key] : null;
  if (material) {
    const { dyed, glow } = mountBodyTexels(coat.bay, coat.map, key);
    return {
      bay: coat.bay,
      dyed,
      glow,
      width: coat.width,
      hair: material.hair,
      hairGlow: material.hairGlow,
      blanket: material.blanket,
      mount: key,
      tint: 0, // its own colours, never the coat grade's tint
      up: coat.map.up,
      dissolve: material.dissolve ?? null,
    };
  }
  const dyed = new Uint8Array(coat.bay);
  const plain = { ...horseLook, mount: 0 };
  if (horseLookCode(plain)) dyeHorseTexelRows(coat.bay, dyed, coat.width, plain, coat.map, 0, coat.height);
  if (HORSE_PATTERNS[plain.pattern] === 'roan') softenRoan(dyed, coat);
  return {
    bay: coat.bay,
    dyed,
    glow: null,
    width: coat.width,
    hair: MANE_RAMPS[maneOf(plain)],
    hairGlow: 0,
    blanket: null,
    mount: null,
  };
}

/** A roan's white hairs, a texel each, as a sprite sees them: a pixel takes one texel, so the hairs read as noise. Each
 *  hide texel takes ROAN_SOFT of its eight neighbours' mean, so the flecks are a sheen of white through the coat. */
export const ROAN_SOFT = 0.6;
function softenRoan(/** @type {Uint8Array} */ dyed, /** @type {any} */ coat) {
  const { width: w, height, map } = coat,
    src = new Uint8Array(dyed);
  for (let y = 1; y < height - 1; y++)
    for (let x = 1; x < w - 1; x++) {
      const i = y * w + x;
      if (!map.hide[i]) continue;
      for (let k = 0; k < 3; k++) {
        let sum = 0,
          n = 0;
        for (let dy = -1; dy <= 1; dy++)
          for (let dx = -1; dx <= 1; dx++) {
            const j = i + dy * w + dx;
            if ((dx || dy) && map.hide[j]) {
              sum += src[j * 4 + k];
              n++;
            }
          }
        if (n) dyed[i * 4 + k] = Math.round(src[i * 4 + k] * (1 - ROAN_SOFT) + (sum / n) * ROAN_SOFT);
      }
    }
}

/** Where a dyed channel starts to bend toward white rather than stop at it, and the most a texel's light is carried by. */
export const DYE_KNEE = 190;
const RELIGHT_MAX = 4;
/** The most the forge's grade may tint a channel of a dyed coat: the grade moves the bay toward Daggerfall's olive
 *  brown, and carried whole it turned a dun or a palomino green. It is carried only onto a dye within TINT_HUE degrees
 *  of the bay's own hue, fading to none there: a yellow coat takes the olive as green. */
const TINT_MAX = 1.25;
const TINT_HUE = 12;
/** How far apart two texels' hues are, in degrees (0..180). */
function hueApart(/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b, /** @type {number} */ at) {
  const hue = (/** @type {ArrayLike<number>} */ color) => {
    const red = color[at],
      green = color[at + 1],
      blue = color[at + 2],
      hi = Math.max(red, green, blue),
      chroma = hi - Math.min(red, green, blue);
    if (!chroma) return 0;
    const sector =
      hi === red
        ? ((green - blue) / chroma) % 6
        : hi === green
          ? (blue - red) / chroma + 2
          : (red - green) / chroma + 4;
    return (sector * 60 + 360) % 360;
  };
  const apart = Math.abs(hue(a) - hue(b)) % 360;
  return apart > 180 ? 360 - apart : apart;
}
/** Below this saturation a dyed pixel is laid exactly grey, so the palette gives it a grey and never a tinted white. */
const GREY_UNDER = 0.06;
/** A channel past the knee, bent toward white: a pale coat keeps its light and shade instead of flattening to white. */
const knee = (/** @type {number} */ value) =>
  value <= DYE_KNEE ? value : DYE_KNEE + (255 - DYE_KNEE) * (1 - Math.exp(-(value - DYE_KNEE) / (255 - DYE_KNEE)));

/**
 * One forged hide pixel (`src` at `sourceAt`) dyed into `out` at `offset` by the texel it shows (`texel`, a byte
 * offset into the look's RGBA texels): its texel's colour in the look, lit as the forge lit the bay texel there (the pixel's light over
 * the bay's), the grade's tint carried as far as the dyed texel is coloured like a coat, and its glow added unlit.
 * @param {Uint8Array} out @param {number} offset @param {ArrayLike<number>} src @param {number} sourceAt
 * @param {any} look lookTexels
 * @param {number} texel
 */
export function dyeHidePixel(out, offset, src, sourceAt, look, texel) {
  const { bay, dyed, glow } = look;
  if (!glow && dyed[texel] === bay[texel] && dyed[texel + 1] === bay[texel + 1] && dyed[texel + 2] === bay[texel + 2]) {
    out[offset] = src[sourceAt];
    out[offset + 1] = src[sourceAt + 1];
    out[offset + 2] = src[sourceAt + 2];
    return;
  }
  const lit = Math.min(RELIGHT_MAX, lightOf(src, sourceAt) / Math.max(8, lightOf(bay, texel)));
  const tinted =
    Math.min(1, satOf(dyed, texel) / Math.max(0.05, satOf(bay, texel))) *
    (look.tint ?? 1) *
    Math.max(0, 1 - hueApart(dyed, bay, texel) / TINT_HUE);
  const glowAdd = glow ? (glow[texel >> 2] / 255) * GLOW_GAIN : 0;
  for (let k = 0; k < 3; k++) {
    const tint = Math.min(
      TINT_MAX,
      Math.max(1 / TINT_MAX, src[sourceAt + k] / Math.max(8, bay[texel + k]) / Math.max(lit, 1e-3)),
    );
    out[offset + k] = Math.round(Math.min(255, knee(dyed[texel + k] * (lit * tint ** tinted + glowAdd))));
  }
  if (satOf(out, offset) < GREY_UNDER)
    out[offset] = out[offset + 1] = out[offset + 2] = Math.round(lightOf(out, offset));
}

/** One forged mane or tail pixel dyed into `out` at `offset`: its light laid on the look's ramp, its glow added. */
export function dyeHairPixel(
  /** @type {Uint8Array} */ out,
  /** @type {number} */ offset,
  /** @type {ArrayLike<number>} */ src,
  /** @type {number} */ sourceAt,
  /** @type {any} */ look,
) {
  const shade = clamp01(Math.max(src[sourceAt], src[sourceAt + 1], src[sourceAt + 2]) / 255 / HAIR_TOP);
  rampInto(out, offset, look.hair, shade);
  if (look.hairGlow) {
    const k = 1 + look.hairGlow * GLOW_GAIN;
    for (let channel = 0; channel < 3; channel++)
      out[offset + channel] = Math.min(255, Math.round(out[offset + channel] * k + 40 * look.hairGlow));
  }
}

/** One forged blanket pixel in the look's blanket colour, by the forged cloth's light against its own swatch's. */
export const BLANKET_LIGHT = 52;
export function dyeClothPixel(
  /** @type {Uint8Array} */ out,
  /** @type {number} */ offset,
  /** @type {ArrayLike<number>} */ src,
  /** @type {number} */ sourceAt,
  /** @type {any} */ look,
) {
  if (!look.blanket) {
    out[offset] = src[sourceAt];
    out[offset + 1] = src[sourceAt + 1];
    out[offset + 2] = src[sourceAt + 2];
    return;
  }
  const lit = Math.min(RELIGHT_MAX, lightOf(src, sourceAt) / BLANKET_LIGHT);
  for (let k = 0; k < 3; k++) out[offset + k] = Math.round(Math.min(255, knee(look.blanket[k] * lit)));
}

/**
 * One forged horse pixel of kind `kind` (HORSE_KIND) dyed in the look (`look`, lookTexels): the hide by its texel
 * (`texelX`, `texelY`), the mane by its ramp, the blanket in the look's cloth, the leather and the metal as drawn.
 */
export function dyeHorsePixel(
  /** @type {Uint8Array} */ out,
  /** @type {number} */ offset,
  /** @type {ArrayLike<number>} */ src,
  /** @type {number} */ sourceAt,
  /** @type {any} */ look,
  /** @type {number} */ kind,
  /** @type {number} */ texelX,
  /** @type {number} */ texelY,
) {
  if (kind === HORSE_KIND.hide) dyeHidePixel(out, offset, src, sourceAt, look, (texelY * look.width + texelX) * 4);
  else if (kind === HORSE_KIND.hair) dyeHairPixel(out, offset, src, sourceAt, look);
  else if (kind === HORSE_KIND.cloth) dyeClothPixel(out, offset, src, sourceAt, look);
  else {
    out[offset] = src[sourceAt];
    out[offset + 1] = src[sourceAt + 1];
    out[offset + 2] = src[sourceAt + 2];
  }
}

/** Where the 3D horse's coat and texel map come from: the game's bake and body picture, read once. A test or a tool
 *  in node sets its own (`setHorseCoatSource`). */
/** @type {() => Promise<{ bake: any, body: { width: number, height: number, data: Uint8Array } }>} */
let _source = async () => {
  const [bake, bytes] = await Promise.all([
    fetch(HORSE_MODEL_URL).then((response) => response.json()),
    fetch(HORSE_PICTURE_URLS.body).then((response) => response.arrayBuffer()),
  ]);
  return { bake, body: await decodePng(new Uint8Array(bytes)) };
};
/** @type {Promise<{ bay: Uint8Array, width: number, height: number, map: any }> | null} */
let _coat = null;
/** Set where the 3D horse's bake and body picture are read from: `source()` answers `{ bake, body }`. */
export function setHorseCoatSource(
  /** @type {() => Promise<{ bake: any, body: { width: number, height: number, data: Uint8Array } }>} */ source,
) {
  _source = source;
  _coat = null;
  _looks.clear();
}
/** The 3D horse's coat and its texel map, read once: `{ bay, width, height, map }`. */
export function horseCoatTexels() {
  _coat ??= (async () => {
    const { bake, body } = await _source();
    return {
      bay: body.data,
      width: body.width,
      height: body.height,
      map: horseTexelMap(bake, body.width, body.height),
    };
  })();
  _coat.catch(() => {
    _coat = null;
  });
  return _coat;
}
/** Looks laid, kept by code, the oldest let go past LOOKS_KEPT. */
const LOOKS_KEPT = 16;
/** @type {Map<number, Promise<any>>} */
const _looks = new Map();
/** Look `code`'s texels (lookTexels) over the 3D horse's coat, laid once and kept; null where the coat will not load. */
export function lookTexelsOf(/** @type {number} */ code) {
  const lookCode = Number.isInteger(code) && code > 0 ? code : 0;
  let got = _looks.get(lookCode);
  if (got) {
    _looks.delete(lookCode);
    _looks.set(lookCode, got);
    return got;
  }
  got = horseCoatTexels()
    .then((coat) => lookTexels(lookCode, coat))
    .catch(() => {
      _looks.delete(lookCode); // asked again later: the coat may load then
      return null;
    });
  _looks.set(lookCode, got);
  while (_looks.size > LOOKS_KEPT) _looks.delete(/** @type {number} */ (_looks.keys().next().value));
  return got;
}
