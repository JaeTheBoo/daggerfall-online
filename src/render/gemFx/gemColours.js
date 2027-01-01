// @ts-check
// The colours of the gem effects, as tables from a picture's palette index to a colour on screen. Each table picks from
// Daggerfall's own palette, so a recoloured puff looks like a picture of the game. Pure.
import { heldBetween, partWay } from './fixedRandom.js';

/** Colours in a palette. */
export const PALETTE_COLOURS = 256;
/** The palette's last colours move or stand for see-through, so no table picks them. */
const PICKED_COLOURS = 240;
/** The violet run of the palette, from light to dark. */
const VIOLET_RUN = Object.freeze([80, 81, 83, 53, 54, 55, 56, 57, 58]);

/** @typedef {readonly [number, number, number]} Rgb */
/** @typedef {(index: number) => Rgb | null} ColourOf null for an index that the table leaves out */

/** The makers of tables over one palette. @param {Uint8Array} palette 256 colours of three bytes */
function makersOf(palette) {
  /** @type {(index: number) => Rgb} */
  const plain = (index) => [palette[index * 3], palette[index * 3 + 1], palette[index * 3 + 2]];
  const light = (/** @type {number} */ index) => {
    const [red, green, blue] = plain(index);
    return (red * 0.3 + green * 0.59 + blue * 0.11) / 255;
  };
  /** The palette's own colour nearest to one. @type {(red: number, green: number, blue: number) => Rgb} */
  const nearest = (red, green, blue) => {
    let best = 1;
    let least = Infinity;
    for (let index = 1; index < PICKED_COLOURS; index++) {
      const [r, g, b] = plain(index);
      const apart = (r - red) ** 2 + (g - green) ** 2 + (b - blue) ** 2;
      if (apart < least) [best, least] = [index, apart];
    }
    return plain(best);
  };
  /** @type {(dark: Rgb, bright: Rgb, share: number) => Rgb} */
  const between = (dark, bright, share) =>
    nearest(partWay(dark[0], bright[0], share), partWay(dark[1], bright[1], share), partWay(dark[2], bright[2], share));
  return {
    plain,
    light,
    nearest,
    /** By brightness onto a ramp of the palette. @type {(start: number, steps?: number, darker?: number, gain?: number) => ColourOf} */
    ramp:
      (start, steps = 16, darker = 0, gain = 1) =>
      (index) =>
        plain(start + heldBetween(Math.round((1 - light(index) * gain) * (steps - 1)) + darker, 0, steps - 1)),
    /** One ramp for another, every other colour left alone. @type {(from: number, to: number) => ColourOf} */
    swap: (from, to) => (index) => plain(index >= from && index < from + 16 ? to + index - from : index),
    /** By brightness from dark to bright. The darkest specks are left out, so an old puff breaks up.
     *  @type {(dark: Rgb, bright: Rgb) => ColourOf} */
    blend: (dark, bright) => (index) =>
      light(index) < 0.3 ? null : between(dark, bright, heldBetween((light(index) - 0.3) / 0.54)),
    /** By brightness from dark to bright, with nothing left out.
     *  @type {(low: number, gain: number, dark: Rgb, bright: Rgb) => ColourOf} */
    toned: (low, gain, dark, bright) => (index) => between(dark, bright, heldBetween(low + light(index) * gain)),
  };
}

/** The tables by name, over the palette's makers. */
const TABLES = Object.freeze({
  plain: ({ plain }) => plain,
  dust: ({ blend }) => blend([104, 88, 66], [172, 160, 138]),
  dustDark: ({ blend }) => blend([82, 68, 50], [152, 138, 116]),
  dustDarkest: ({ blend }) => blend([60, 50, 38], [112, 100, 84]),
  basalt: ({ ramp }) => ramp(112, 15, 1, 1.12),
  vine: ({ swap }) => swap(144, 192),
  sand: ({ blend }) => blend([112, 94, 68], [204, 184, 144]),
  grains: ({ blend }) => blend([176, 140, 90], [240, 206, 150]),
  smoke: ({ blend }) => blend([52, 48, 46], [112, 108, 104]),
  cloud: ({ blend }) => blend([72, 78, 92], [178, 186, 204]),
  water: ({ blend }) => blend([36, 74, 116], [150, 196, 216]),
  foam: ({ blend }) => blend([104, 150, 186], [240, 248, 248]),
  gold: ({ blend }) => blend([132, 92, 24], [255, 238, 140]),
  fog: ({ blend }) => blend([92, 92, 94], [196, 196, 194]),
  fogDark: ({ blend }) => blend([76, 76, 78], [160, 160, 160]),
  fogDarkest: ({ blend }) => blend([58, 58, 60], [124, 124, 126]),
  stone: ({ toned }) => toned(0.1, 1.5, [38, 38, 38], [206, 204, 198]),
  stoneDust: ({ blend }) => blend([92, 92, 86], [206, 206, 196]),
  flame: ({ blend }) => blend([150, 40, 6], [255, 232, 120]),
  flameDark: ({ blend }) => blend([120, 28, 4], [244, 156, 44]),
  ghostBlade: ({ toned }) => toned(-0.05, 2, [40, 84, 150], [250, 252, 255]),
  ghostBladeNew: ({ toned }) => toned(0.3, 2, [40, 84, 150], [250, 252, 255]),
  venom: ({ blend }) => blend([34, 92, 16], [196, 250, 92]),
  labradorBlue: ({ blend }) => blend([22, 74, 128], [150, 226, 255]),
  labradorGreen: ({ blend }) => blend([18, 104, 96], [186, 250, 206]),
  moon: ({ blend }) => blend([126, 122, 104], [255, 252, 226]),
  spectre: ({ toned }) => toned(0.16, 1.7, [52, 84, 120], [238, 250, 255]),
  steel: ({ toned }) => toned(0, 1.3, [78, 84, 96], [244, 248, 252]),
  plate: ({ blend }) => blend([66, 76, 98], [244, 249, 255]),
  pebble: ({ toned }) => toned(0.12, 1.75, [52, 50, 48], [226, 220, 206]),
  mist: ({ blend }) => blend([138, 150, 170], [250, 252, 255]),
  lilac: ({ toned }) => toned(0, 1.05, [84, 30, 140], [236, 164, 252]),
  violet: violetOf,
  arcane: (makers) => {
    const violet = violetOf(makers);
    return (index) => (makers.light(index) > 0.62 ? makers.nearest(236, 206, 250) : violet(index));
  },
});

/** @typedef {ReturnType<typeof makersOf>} Makers */
/** @typedef {keyof typeof TABLES} GemColour a table's name */

/** Everything but the darkest onto the palette's violets. @param {Makers} makers @returns {ColourOf} */
function violetOf({ plain, light }) {
  return (index) =>
    light(index) < 0.2
      ? null
      : plain(VIOLET_RUN[Math.round((1 - heldBetween((light(index) - 0.2) / 0.65)) * (VIOLET_RUN.length - 1))]);
}

/** Each table's row in the picture of them all. @type {Readonly<Record<GemColour, number>>} */
export const GEM_COLOUR_ROWS = /** @type {any} */ (
  Object.freeze(Object.fromEntries(Object.keys(TABLES).map((name, row) => [name, row])))
);
/** The colours of things that give no light of their own: the scene's light falls on them. */
const LIT_COLOURS = new Set(
  /** @type {GemColour[]} */ ([
    ...['dust', 'dustDark', 'dustDarkest', 'basalt', 'vine', 'sand', 'grains', 'smoke', 'cloud'],
    ...['fog', 'fogDark', 'fogDarkest', 'stone', 'stoneDust', 'pebble', 'water', 'foam', 'mist'],
  ]),
);
/** Whether a colour is lit by the scene, and gives no light itself. @param {GemColour} colour */
export const isLitColour = (colour) => LIT_COLOURS.has(colour);

/**
 * Every table as one picture: a row a table, a column an index, four bytes a colour. An alpha of 0 leaves the index out,
 * as index 0 always is.
 * @param {Uint8Array} palette 256 colours of three bytes @returns {{ width: number, height: number, pixels: Uint8Array }}
 */
export function gemColourPicture(palette) {
  const makers = makersOf(palette);
  const tables = Object.values(TABLES);
  const pixels = new Uint8Array(PALETTE_COLOURS * tables.length * 4);
  tables.forEach((make, row) => {
    const colourOf = /** @type {ColourOf} */ (/** @type {any} */ (make)(makers));
    for (let index = 1; index < PALETTE_COLOURS; index++) {
      const colour = colourOf(index);
      if (colour) pixels.set([...colour, 255], (row * PALETTE_COLOURS + index) * 4);
    }
  });
  return { width: PALETTE_COLOURS, height: tables.length, pixels };
}
