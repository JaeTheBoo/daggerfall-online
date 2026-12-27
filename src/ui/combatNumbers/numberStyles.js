// @ts-check
// How the player has the combat numbers look: which kinds show, and each kind's font, size, weight, slant and color.
//
// The choices have a shelf of their own, not a row in uiPrefs.js: that file is part of the relay's bundle, and a look
// on one player's screen is nothing the relay should be deployed for. The shelf holds only what the player chose, so a
// default that changes reaches everyone who never touched it.
import { appStorage } from '../../systems/appStorage.js';
import { t } from '../../systems/textManager.js';
import { PIXEL_STACK } from '../pixelifyFive.js';
import { cleanFamily, injectDyslexicFace, wearFont, wordStack } from '../textFont.js';
import { NUMBER_KINDS, NUMBER_KIND_IDS } from './numberKinds.js';

/** Where the choices are kept. */
export const NUMBER_STYLES_KEY = 'dagger.combatNumbers.v1';

/** The least and most of a kind's own size the player may ask for, and what one press moves it by. */
export const NUMBER_SIZE_MIN = 0.5;
export const NUMBER_SIZE_MAX = 2.5;
export const NUMBER_SIZE_STEP = 0.1;

/** The font that is whatever the rest of the game's words are in. */
export const TEXT_FONT_ID = 'text';
/** The font the player names, from those installed on their own machine. */
export const NAMED_FONT_ID = 'system';

/** The fonts a kind may wear, by id, in the settings' order. @type {Readonly<Record<string, () => string>>} */
export const NUMBER_FONTS = Object.freeze({
  [TEXT_FONT_ID]: () => t('menu.numbers.font.text', 'Same as other text'),
  pixel: () => t('menu.numbers.font.pixel', 'Pixel'),
  serif: () => t('menu.numbers.font.serif', 'Serif'),
  blackletter: () => t('menu.numbers.font.blackletter', 'Blackletter'),
  sans: () => t('menu.numbers.font.sans', 'Sans'),
  mono: () => t('menu.numbers.font.mono', 'Monospace'),
  dyslexic: () => t('menu.numbers.font.dyslexic', 'Dyslexic'),
  [NAMED_FONT_ID]: () => t('menu.numbers.font.system', 'My font'),
});
/** The faces of the game's own that text settings do not offer. */
const GAME_STACKS = Object.freeze({
  pixel: PIXEL_STACK,
  serif: "'Cormorant', Georgia, serif",
  blackletter: "'Jacquard 12', 'Cormorant', Georgia, serif",
});

/**
 * A kind's look, every part of it answered: `font` an id of NUMBER_FONTS, `fontName` the installed font NAMED_FONT_ID
 * means, `size` the share of the kind's own size, `color` as `#rrggbb`.
 * @typedef {object} NumberStyle
 * @property {boolean} shown @property {string} font @property {string} fontName @property {number} size
 * @property {boolean} bold @property {boolean} italic @property {string} color
 */
/** From this weight on, letters read as bold. */
const BOLD_FROM = 600;
/** The weights bold and plain letters are drawn at when the player chose. The pixel face at 400 is thinner than a
 *  screen pixel and greys out, so plain is 500. */
const BOLD_WEIGHT = 700;
const PLAIN_WEIGHT = 500;
/** The shadow under letters of the player's own color, dark whatever the color, so they read over any ground. */
const CHOSEN_EDGE = 'rgba(0,0,0,0.9)';
/** How solid the light round such letters is, as the two digits that end a color. */
const CHOSEN_GLOW = '73';

/** What a choice must be to be believed: the shelf may have been edited by hand or written by another version.
 *  @type {Record<string, (value: any) => boolean>} */
const MAKES_SENSE = {
  shown: (value) => typeof value === 'boolean',
  font: (value) => Object.hasOwn(NUMBER_FONTS, value),
  fontName: (value) => typeof value === 'string',
  size: (value) => Number.isFinite(value) && value >= NUMBER_SIZE_MIN && value <= NUMBER_SIZE_MAX,
  bold: (value) => typeof value === 'boolean',
  italic: (value) => typeof value === 'boolean',
  color: (value) => /^#[0-9a-f]{6}$/i.test(value),
};

/** The player's choices by kind, read from the shelf once. @type {Record<string, Partial<NumberStyle>> | null} */
let chosenStyles = null;

/** Those of `stored`'s choices that make sense for a kind there is. @param {any} stored */
function believable(stored) {
  /** @type {Record<string, Partial<NumberStyle>>} */
  const styles = {};
  for (const kindId of NUMBER_KIND_IDS) {
    const choices = Object.entries(stored?.[kindId] ?? {}).filter(([part, value]) => MAKES_SENSE[part]?.(value));
    if (choices.length) styles[kindId] = Object.fromEntries(choices);
  }
  return styles;
}

function chosen() {
  if (chosenStyles) return chosenStyles;
  let stored = null;
  try {
    stored = JSON.parse(appStorage()?.getItem(NUMBER_STYLES_KEY) ?? 'null');
  } catch (error) {
    console.warn('[combat numbers] the stored look is unreadable; using the default', error);
  }
  chosenStyles = believable(stored);
  return chosenStyles;
}

/** @param {Record<string, Partial<NumberStyle>>} styles */
function keep(styles) {
  chosenStyles = styles;
  try {
    if (Object.keys(styles).length) appStorage()?.setItem(NUMBER_STYLES_KEY, JSON.stringify(styles));
    else appStorage()?.removeItem(NUMBER_STYLES_KEY);
  } catch (error) {
    console.warn('[combat numbers] the look could not be saved', error);
  }
}

/** Whether the page wears Daggerfall Online Grimoire, whose own face has one weight and draws no kind bold. */
const wearsOneWeight = () => globalThis.document?.documentElement?.dataset?.plusDress === 'grimoire';

/** How a kind looks before the player chooses. @param {string} kindId @returns {NumberStyle} */
function shippedStyle(kindId, font = TEXT_FONT_ID) {
  const kind = NUMBER_KINDS[kindId];
  return {
    shown: true,
    font: TEXT_FONT_ID,
    fontName: '',
    size: 1,
    bold: kind.weight >= BOLD_FROM && !(font === TEXT_FONT_ID && wearsOneWeight()),
    italic: false,
    color: kind.color.slice(0, '#rrggbb'.length),
  };
}

/** How a kind looks now. @param {string} kindId an id of NUMBER_KINDS @returns {NumberStyle} */
export function numberStyle(kindId) {
  const choices = chosen()[kindId];
  return { ...shippedStyle(kindId, choices?.font), ...choices };
}

/** Whether the player has a kind (or, with none named, any kind) looking other than it ships. @param {string} [kindId] */
export function numberStyleChanged(kindId) {
  const kindIds = kindId ? [kindId] : NUMBER_KIND_IDS;
  return kindIds.some((id) => {
    const choices = chosen()[id];
    const shipped = shippedStyle(id, choices?.font);
    return Object.entries(choices ?? {}).some(
      ([part, value]) => value !== shipped[/** @type {keyof NumberStyle} */ (part)],
    );
  });
}

/** Give some kinds a new look, in part or whole. @param {readonly string[]} kindIds @param {Partial<NumberStyle>} changes */
export function setNumberStyle(kindIds, changes) {
  const cleaned = changes.fontName === undefined ? changes : { ...changes, fontName: cleanFamily(changes.fontName) };
  const styles = { ...chosen() };
  for (const kindId of kindIds) styles[kindId] = { ...styles[kindId], ...cleaned };
  keep(believable(styles));
}

/** Put some kinds back to how they ship. @param {readonly string[]} [kindIds] every kind when none is named */
export function resetNumberStyle(kindIds = NUMBER_KIND_IDS) {
  keep(Object.fromEntries(Object.entries(chosen()).filter(([kindId]) => !kindIds.includes(kindId))));
}

/**
 * Write a node in one of the fonts a kind may wear, over every sheet's rule. The text font, and the player's own while
 * it has no name, leave it in its page's.
 * @param {HTMLElement} node @param {string} font an id of NUMBER_FONTS
 * @param {string} fontName the installed font NAMED_FONT_ID means
 */
export function wearNumberFont(node, font, fontName) {
  const stack = GAME_STACKS[/** @type {keyof typeof GAME_STACKS} */ (font)] ?? wordStack(font, fontName);
  if (!stack) return;
  wearFont(node, stack);
  if (stack === PIXEL_STACK) node.style.setProperty('-webkit-font-smoothing', 'none', 'important');
  if (font === 'dyslexic') injectDyslexicFace(node.ownerDocument);
}

/**
 * Dress a number (or a tag) on the page as its kind looks now. The player's own choices are written over every sheet's
 * rule: the text font setting and Grimoire both restyle all words.
 * @param {HTMLElement} node @param {string} kindId an id of NUMBER_KINDS
 * @param {number} [size] its letters' size before the player's share, when it is not the kind's own
 */
export function dressNumber(node, kindId, size = NUMBER_KINDS[kindId].size) {
  const kind = NUMBER_KINDS[kindId];
  const style = numberStyle(kindId);
  const choices = chosen()[kindId] ?? {};
  const put = (/** @type {string} */ name, /** @type {string | number} */ value) =>
    node.style.setProperty(name, String(value));
  const insist = (/** @type {string} */ name, /** @type {string} */ value) =>
    node.style.setProperty(name, value, 'important');
  put('--num-size', size * style.size);
  put('--num-color', choices.color ?? kind.color);
  put('--num-edge', choices.color ? CHOSEN_EDGE : kind.edge);
  put('--num-glow', choices.color && kind.glows ? `${choices.color}${CHOSEN_GLOW}` : kind.glow);
  if (choices.bold === undefined) put('--num-weight', kind.weight);
  else insist('font-weight', String(style.bold ? BOLD_WEIGHT : PLAIN_WEIGHT));
  if (style.italic) insist('font-style', 'italic');
  wearNumberFont(node, style.font, style.fontName);
  // Grimoire turns off made-up bold and italic letters, and its own face has neither
  if (choices.bold !== undefined || style.italic) insist('font-synthesis', 'weight style');
}

/** For tests: forget what was read, so the shelf is read again. */
export function _forgetNumberStylesForTests() {
  chosenStyles = null;
}
