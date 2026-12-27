// @ts-check
// The fonts a combat number may wear: the game's own, the free ones it ships, and one the player names.
import { t } from '../../systems/textManager.js';
import { PIXEL_STACK } from '../pixelifyFive.js';
import { SHIPPED_FONTS, injectShippedFace } from '../shippedFonts.js';
import { wearFont, wordStack } from '../textFont.js';

/** The font that is whatever the rest of the game's words are in. */
export const TEXT_FONT_ID = 'text';
/** The font the player names, from those installed on their own machine. */
export const NAMED_FONT_ID = 'system';

/** What draws the letters a shipped font lacks (they hold the Latin alphabet alone). */
const SERIF_STACK = "'Cormorant', Georgia, serif";
const SANS_STACK = 'system-ui, sans-serif';

/**
 * @typedef {object} NumberFont
 * @property {() => string} name in the settings
 * @property {string | null} stack its font-family value; null for one that is not the same for everybody
 * @property {string} [folder] the shipped font to have ready, by its folder
 * @property {boolean} [isPixel] whether its letters are whole pixels, which smoothing would blur
 */
/** A shipped font, by its own name. @type {(folder: string, others: string, isPixel?: boolean) => NumberFont} */
const shipped = (folder, others, isPixel = false) => {
  const { family } = SHIPPED_FONTS[folder];
  return Object.freeze({ name: () => family, stack: `'${family}', ${others}`, folder, isPixel });
};

/** The fonts by id, in the settings' order: like stands by like. @type {Readonly<Record<string, Readonly<NumberFont>>>} */
export const NUMBER_FONTS = Object.freeze({
  [TEXT_FONT_ID]: { name: () => t('menu.numbers.font.text', 'Same as other text'), stack: null },
  pixel: { name: () => t('menu.numbers.font.pixel', 'Pixel'), stack: PIXEL_STACK, isPixel: true },
  silkscreen: shipped('silkscreen', PIXEL_STACK, true),
  arcade: shipped('press-start-2p', PIXEL_STACK, true),
  terminal: shipped('vt323', PIXEL_STACK, true),
  serif: { name: () => t('menu.numbers.font.serif', 'Serif'), stack: SERIF_STACK },
  cinzel: shipped('cinzel', SERIF_STACK),
  metamorphous: shipped('metamorphous', SERIF_STACK),
  almendra: shipped('almendra', SERIF_STACK),
  medieval: shipped('medievalsharp', SERIF_STACK),
  uncial: shipped('uncial-antiqua', SERIF_STACK),
  blackletter: {
    name: () => t('menu.numbers.font.blackletter', 'Blackletter'),
    stack: `'Jacquard 12', ${SERIF_STACK}`,
  },
  pirata: shipped('pirata-one', SERIF_STACK),
  grenze: shipped('grenze-gotisch', SERIF_STACK),
  sans: { name: () => t('menu.numbers.font.sans', 'Sans'), stack: wordStack('sans') },
  anton: shipped('anton', SANS_STACK),
  bangers: shipped('bangers', SANS_STACK),
  creepster: shipped('creepster', SANS_STACK),
  brush: shipped('caveat-brush', SANS_STACK),
  mono: { name: () => t('menu.numbers.font.mono', 'Monospace'), stack: wordStack('mono') },
  dyslexic: {
    name: () => t('menu.numbers.font.dyslexic', 'Dyslexic'),
    stack: wordStack('dyslexic'),
    folder: 'opendyslexic',
  },
  [NAMED_FONT_ID]: { name: () => t('menu.numbers.font.system', 'My font'), stack: null },
});

/**
 * Write a node in one of the fonts, over every sheet's rule. The text font, and the player's own while it has no name,
 * leave it in its page's.
 * @param {HTMLElement} node @param {string} fontId an id of NUMBER_FONTS
 * @param {string} fontName the installed font NAMED_FONT_ID means
 */
export function wearNumberFont(node, fontId, fontName) {
  const { stack: ownStack, folder, isPixel } = NUMBER_FONTS[fontId];
  const stack = fontId === NAMED_FONT_ID ? wordStack('system', fontName) : ownStack;
  if (!stack) return;
  wearFont(node, stack);
  if (isPixel) node.style.setProperty('-webkit-font-smoothing', 'none', 'important');
  if (folder) injectShippedFace(folder, node.ownerDocument);
}
