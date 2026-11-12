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
  const l = typeof look === 'number' ? horseLookOfCode(look) : look;
  const coat = HORSE_COATS[l.coat] ?? 'bay';
  if (coat === 'chestnut' && l.seed && ((Math.imul(l.seed | 0, 2654435761) >>> 0) / 4294967296) < CHESTNUT_FLAXEN)
    return 'flaxen';
  return COAT_MANES[/** @type {keyof typeof COAT_MANES} */ (coat)] ?? 'black';
}
/** The forged hair's light that is a lock's lightest: the forge draws the mane near black, its sheen to about this. */
export const HAIR_TOP = 0.42;

/** The eyes on the 3D horse's hide (bind metres): either side of the head, the darkest texels there. */
export const EYES = Object.freeze({ x: 0.09, y: [1.17, 1.33], z: [1.63, 1.74], dark: 48 });
/** Where the hooves' horn starts (the hide's own crown, horseModel.js horseHide) is the texel map's `hide`. */

/**
  * The shop's mount looks as materials on the Courser. Each: its hide's ramp by the bay picture's light and its glow (0..1, a share of its colour added unlit), the eyes'
 * colour and glow, the hooves', its mane's and tail's ramp and glow, and the blanket's colour. `seams` lays plates'
 * seams and rivets on the hide by place (the automaton's brass), `legs` lights the legs below a share of the hide's
 * height more (the ghost's fading into light).
 */
export const MOUNT_MATERIALS = Object.freeze({
  warhorse: Object.freeze({
    hide: MOUNT_RAMPS.obsidian,
    glow: 0,
    eyes: [255, 60, 24],
    eyesGlow: 1,
    hooves: [14, 10, 10],
    hoovesGlow: 0,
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
    hide: MOUNT_RAMPS.spectral,
    glow: 0.38,
    legs: 0.35,
    eyes: [230, 250, 255],
    eyesGlow: 1,
    hooves: [150, 205, 245],
    hoovesGlow: 0.7,
    hair: MOUNT_RAMPS.spectralMane,
    hairGlow: 0.55,
    blanket: [70, 96, 128],
  }),
  dawnfire: Object.freeze({
    hide: MOUNT_RAMPS.dawnfire,
    glow: 0.1,
    top: 0.25,
    eyes: [255, 236, 160],
    eyesGlow: 1,
    hooves: [255, 226, 140],
    hoovesGlow: 0.85,
    hair: MOUNT_RAMPS.fire,
    hairGlow: 0.8,
    blanket: [232, 206, 140],
  }),
  automaton: Object.freeze({
    hide: MOUNT_RAMPS.brass,
    glow: 0,
    seams: true,
    eyes: [110, 210, 255],
    eyesGlow: 1,
    hooves: [70, 46, 22],
    hoovesGlow: 0,
    hair: MOUNT_RAMPS.steel,
    hairGlow: 0.1,
    blanket: [92, 62, 30],
  }),
});
/** The automaton's plates on its hide: a seam every so many metres along and up, and a rivet where two cross. */
export const PLATE = Object.freeze({ along: 0.2, up: 0.17, seam: 0.012, rivet: 0.016 });
/** How bright a glow is laid over the lit colour: a glow of 1 adds this share of the material's own colour. */
export const GLOW_GAIN = 0.9;

const clamp01 = (/** @type {number} */ v) => (v < 0 ? 0 : v > 1 ? 1 : v);
/** A colour's light, as the dye weighs it (0..255). */
const lightOf = (/** @type {ArrayLike<number>} */ c, /** @type {number} */ at) => (c[at] + c[at + 1] + c[at + 2]) / 3;
const satOf = (/** @type {ArrayLike<number>} */ c, /** @type {number} */ at) => {
  const hi = Math.max(c[at], c[at + 1], c[at + 2]);
  return hi ? (hi - Math.min(c[at], c[at + 1], c[at + 2])) / hi : 0;
};
/** `ramp` at `t` (0..1) into `out` at `o`. */
function rampInto(
  /** @type {Uint8Array|number[]} */ out,
  /** @type {number} */ o,
  /** @type {readonly (readonly number[])[]} */ ramp,
  /** @type {number} */ t,
) {
  const n = ramp.length - 1,
    x = clamp01(t) * n,
    i = Math.min(n - 1, Math.floor(x)),
    f = x - i,
    a = ramp[i],
    b = ramp[i + 1];
  out[o] = Math.round(a[0] + (b[0] - a[0]) * f);
  out[o + 1] = Math.round(a[1] + (b[1] - a[1]) * f);
  out[o + 2] = Math.round(a[2] + (b[2] - a[2]) * f);
}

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
  const m = /** @type {any} */ (MOUNT_MATERIALS)[look];
  const n = map.width * map.height;
  const dyed = new Uint8Array(bay),
    glow = new Uint8Array(n);
  if (!m) return { dyed, glow };
  let lo = 255,
    hi = 0;
  for (let i = 0; i < n; i++) {
    if (!map.hide[i]) continue;
    const l = lightOf(bay, i * 4);
    if (l < lo) lo = l;
    if (l > hi) hi = l;
  }
  const span = Math.max(8, hi - lo);
  for (let i = 0; i < n; i++) {
    if (!map.placed[i]) continue;
    const o = i * 4;
    if (isEyeTexel(map, bay, i)) {
      dyed.set(m.eyes, o);
      glow[i] = Math.round(255 * m.eyesGlow);
      continue;
    }
    if (!map.hide[i]) {
      dyed.set(m.hooves, o);
      glow[i] = Math.round(255 * m.hoovesGlow);
      continue;
    }
    const t = (lightOf(bay, o) - lo) / span;
    rampInto(dyed, o, m.hide, 0.15 + 0.85 * t);
    let g = m.glow;
    const up = map.up[i];
    if (m.legs && up < m.legs) g += (1 - up / m.legs) * 0.5;
    if (m.top && map.planes[i * 9 + 8] > 0.5 && map.pos[i * 3 + 2] > 1.4) g += m.top;
    if (m.seams) {
      const y = map.pos[i * 3 + 1],
        z = map.pos[i * 3 + 2];
      const a = Math.abs(((y / PLATE.along) % 1) + 1) % 1,
        b = Math.abs(((z / PLATE.up) % 1) + 1) % 1;
      const da = Math.min(a, 1 - a) * PLATE.along,
        db = Math.min(b, 1 - b) * PLATE.up;
      if (Math.hypot(da, db) < PLATE.rivet) rampInto(dyed, o, m.hide, 0.95);
      else if (da < PLATE.seam || db < PLATE.seam) rampInto(dyed, o, m.hide, 0.12);
    }
    glow[i] = Math.round(255 * clamp01(g));
  }
  return { dyed, glow };
}

/**
 * A look's texels for the sprites' dye: `coat` the 3D horse's (`{ bay, width, height, map }`, horseCoatTexels). The
 * hide's colour and glow a texel, the mane's ramp and glow, the blanket's colour (null: the forged blanket's own).
 * @param {any} look a code or a look @param {{ bay: Uint8Array, width: number, height: number, map: any }} coat
 */
export function lookTexels(look, coat) {
  const l = typeof look === 'number' ? horseLookOfCode(look) : look;
  const key = HORSE_MOUNTS[l.mount ?? 0];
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
    };
  }
  const dyed = new Uint8Array(coat.bay);
  const plain = { ...l, mount: 0 };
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
  const { width: w, height: h, map } = coat,
    src = new Uint8Array(dyed);
  for (let y = 1; y < h - 1; y++)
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
 *  brown, and carried whole it turned a dun or a palomino green. */
const TINT_MAX = 1.25;
/** Below this saturation a dyed pixel is laid exactly grey, so the palette gives it a grey and never a tinted white. */
const GREY_UNDER = 0.06;
/** A channel past the knee, bent toward white: a pale coat keeps its light and shade instead of flattening to white. */
const knee = (/** @type {number} */ value) =>
  value <= DYE_KNEE ? value : DYE_KNEE + (255 - DYE_KNEE) * (1 - Math.exp(-(value - DYE_KNEE) / (255 - DYE_KNEE)));

/**
 * One forged hide pixel (`src` at `s`) dyed into `out` at `o` by the texel it shows (`texel`, a byte offset into the
 * look's RGBA texels): its texel's colour in the look, lit as the forge lit the bay texel there (the pixel's light over
 * the bay's), the grade's tint carried as far as the dyed texel is coloured like a coat, and its glow added unlit.
 * @param {Uint8Array} out @param {number} o @param {ArrayLike<number>} src @param {number} s @param {any} t lookTexels
 * @param {number} texel
 */
export function dyeHidePixel(out, o, src, s, t, texel) {
  const { bay, dyed, glow } = t;
  if (
    !glow &&
    dyed[texel] === bay[texel] &&
    dyed[texel + 1] === bay[texel + 1] &&
    dyed[texel + 2] === bay[texel + 2]
  ) {
    out[o] = src[s];
    out[o + 1] = src[s + 1];
    out[o + 2] = src[s + 2];
    return;
  }
  const lit = Math.min(RELIGHT_MAX, lightOf(src, s) / Math.max(8, lightOf(bay, texel)));
  const tinted = Math.min(1, satOf(dyed, texel) / Math.max(0.05, satOf(bay, texel))) * (t.tint ?? 1);
  const g = glow ? (glow[texel >> 2] / 255) * GLOW_GAIN : 0;
  for (let k = 0; k < 3; k++) {
    const tint = Math.min(
      TINT_MAX,
      Math.max(1 / TINT_MAX, src[s + k] / Math.max(8, bay[texel + k]) / Math.max(lit, 1e-3)),
    );
    out[o + k] = Math.round(Math.min(255, knee(dyed[texel + k] * (lit * tint ** tinted + g))));
  }
  if (satOf(out, o) < GREY_UNDER) out[o] = out[o + 1] = out[o + 2] = Math.round(lightOf(out, o));
}

/** One forged mane or tail pixel dyed into `out` at `o`: its light laid on the look's ramp, its glow added. */
export function dyeHairPixel(
  /** @type {Uint8Array} */ out,
  /** @type {number} */ o,
  /** @type {ArrayLike<number>} */ src,
  /** @type {number} */ s,
  /** @type {any} */ t,
) {
  const shade = clamp01(Math.max(src[s], src[s + 1], src[s + 2]) / 255 / HAIR_TOP);
  rampInto(out, o, t.hair, shade);
  if (t.hairGlow) {
    const k = 1 + t.hairGlow * GLOW_GAIN;
    for (let c = 0; c < 3; c++) out[o + c] = Math.min(255, Math.round(out[o + c] * k + 40 * t.hairGlow));
  }
}

/** One forged blanket pixel in the look's blanket colour, by the forged cloth's light against its own swatch's. */
export const BLANKET_LIGHT = 52;
export function dyeClothPixel(
  /** @type {Uint8Array} */ out,
  /** @type {number} */ o,
  /** @type {ArrayLike<number>} */ src,
  /** @type {number} */ s,
  /** @type {any} */ t,
) {
  if (!t.blanket) {
    out[o] = src[s];
    out[o + 1] = src[s + 1];
    out[o + 2] = src[s + 2];
    return;
  }
  const lit = Math.min(RELIGHT_MAX, lightOf(src, s) / BLANKET_LIGHT);
  for (let k = 0; k < 3; k++) out[o + k] = Math.round(Math.min(255, knee(t.blanket[k] * lit)));
}

/**
 * One forged horse pixel of kind `kind` (HORSE_KIND) dyed in the look (`t`, lookTexels): the hide by its texel
 * (`tx`, `ty`), the mane by its ramp, the blanket in the look's cloth, the leather and the metal as drawn.
 */
export function dyeHorsePixel(
  /** @type {Uint8Array} */ out,
  /** @type {number} */ o,
  /** @type {ArrayLike<number>} */ src,
  /** @type {number} */ s,
  /** @type {any} */ t,
  /** @type {number} */ kind,
  /** @type {number} */ tx,
  /** @type {number} */ ty,
) {
  if (kind === HORSE_KIND.hide) dyeHidePixel(out, o, src, s, t, (ty * t.width + tx) * 4);
  else if (kind === HORSE_KIND.hair) dyeHairPixel(out, o, src, s, t);
  else if (kind === HORSE_KIND.cloth) dyeClothPixel(out, o, src, s, t);
  else {
    out[o] = src[s];
    out[o + 1] = src[s + 1];
    out[o + 2] = src[s + 2];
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
export function setHorseCoatSource(/** @type {() => Promise<{ bake: any, body: { width: number, height: number, data: Uint8Array } }>} */ source) {
  _source = source;
  _coat = null;
  _looks.clear();
}
/** The 3D horse's coat and its texel map, read once: `{ bay, width, height, map }`. */
export function horseCoatTexels() {
  _coat ??= (async () => {
    const { bake, body } = await _source();
    return { bay: body.data, width: body.width, height: body.height, map: horseTexelMap(bake, body.width, body.height) };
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
  const c = Number.isInteger(code) && code > 0 ? code : 0;
  let got = _looks.get(c);
  if (got) {
    _looks.delete(c);
    _looks.set(c, got);
    return got;
  }
  got = horseCoatTexels()
    .then((coat) => lookTexels(c, coat))
    .catch(() => {
      _looks.delete(c); // asked again later: the coat may load then
      return null;
    });
  _looks.set(c, got);
  while (_looks.size > LOOKS_KEPT) _looks.delete(/** @type {number} */ (_looks.keys().next().value));
  return got;
}
