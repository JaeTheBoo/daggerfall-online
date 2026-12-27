// @ts-check
// The kinds of number and word a fight raises on the enhanced HUD, and how each looks until the player says otherwise.
import { t } from '../../systems/textManager.js';

/**
 * A kind of number: what the settings call it, and how it looks until the player says otherwise. PLAIN tells each part.
 * @typedef {object} NumberKind
 * @property {() => string} name @property {number} size @property {number} weight @property {number} pop
 * @property {string} color @property {string} edge @property {string} glow @property {boolean} glows
 * @property {number} top @property {'up' | 'down'} spread
 */
const DARK_EDGE = 'rgba(0,0,0,0.9)';
const DARK_HALO = 'rgba(0,0,0,0.6)';
const GOLD_EDGE = 'rgba(60,40,0,0.95)';
/** Just over the reticle: the point the player looks at is the point they struck. */
const OVER_RETICLE = 0.42;
/** At the reticle and down, where nothing the player deals starts. */
const AT_RETICLE = 0.5;

/** What every kind is unless its own row says otherwise: a plain blow of the player's. */
const PLAIN = Object.freeze({
  // the letters' size in pixels, before the player's own share of it and the HUD's scale
  size: 26,
  weight: 600,
  // `#rrggbb`, and for a dim kind two more digits that say how solid the letters are
  color: '#e6dcb8',
  // the hard shadow under the letters
  edge: DARK_EDGE,
  // the soft light round them, and whether it is in their own color, so that one the player picks lights it too
  glow: DARK_HALO,
  glows: false,
  // how far down the screen a number starts, as a share of the screen's height
  top: OVER_RETICLE,
  // which way it looks for room when its place is taken: up, away from the reticle, for what the player deals, and
  // down for what the player takes
  spread: /** @type {const} */ ('up'),
  // how much larger than its own size it grows as it appears
  pop: 1,
});
/** A blow that landed better than most: larger, in gold, with a bounce. */
const GREAT = Object.freeze({
  ...PLAIN,
  size: 36,
  weight: 700,
  color: '#f1c04f',
  edge: GOLD_EDGE,
  glow: 'rgba(241,192,79,0.45)',
  glows: true,
  pop: 1.18,
});
/** A blow that did nothing: small and dim. */
const DIM = Object.freeze({ ...PLAIN, size: 20, weight: 500, color: '#a89f88d9' });
/** Something that happened to the player. */
const MINE = Object.freeze({ ...PLAIN, top: AT_RETICLE, spread: /** @type {const} */ ('down') });

/** Every kind by its id, in the order the settings list them. The id is the kind a number carries, and `hitnum-<id>`
 *  its class on the page. @type {Readonly<Record<string, Readonly<NumberKind>>>} */
export const NUMBER_KINDS = Object.freeze({
  hit: Object.freeze({ ...PLAIN, name: () => t('menu.numbers.kind.hit', 'Damage') }),
  crit: Object.freeze({ ...GREAT, name: () => t('menu.numbers.kind.crit', 'Critical strike') }),
  backstab: Object.freeze({ ...GREAT, name: () => t('menu.numbers.kind.backstab', 'Backstab') }),
  bonus: Object.freeze({ ...PLAIN, name: () => t('menu.numbers.kind.bonus', 'Bonus damage') }),
  word: Object.freeze({
    ...PLAIN,
    size: 16,
    weight: 700,
    color: '#f1c04f',
    name: () => t('menu.numbers.kind.word', 'Combat words'),
  }),
  miss: Object.freeze({ ...DIM, name: () => t('menu.numbers.kind.miss', 'Miss') }),
  ineffective: Object.freeze({ ...DIM, name: () => t('menu.numbers.kind.ineffective', 'Ineffective') }),
  absorbed: Object.freeze({ ...DIM, name: () => t('menu.numbers.kind.absorbed', 'No damage') }),
  warded: Object.freeze({
    ...DIM,
    weight: 600,
    color: '#ffdf8e',
    name: () => t('menu.numbers.kind.warded', 'Warded'),
  }),
  heal: Object.freeze({
    ...MINE,
    color: '#8fe27f',
    edge: 'rgba(0,40,0,0.9)',
    glow: 'rgba(120,220,100,0.35)',
    glows: true,
    name: () => t('menu.numbers.kind.heal', 'Healing'),
  }),
  dodge: Object.freeze({
    ...MINE,
    size: 18,
    weight: 700,
    color: '#cfe8ff',
    edge: 'rgba(0,20,40,0.95)',
    glow: 'rgba(170,215,255,0.5)',
    glows: true,
    name: () => t('menu.numbers.kind.dodge', 'Dodge'),
  }),
  graze: Object.freeze({
    ...MINE,
    size: 18,
    weight: 700,
    color: '#d8ccaa',
    edge: 'rgba(40,30,0,0.9)',
    name: () => t('menu.numbers.kind.graze', 'Graze'),
  }),
  perfect: Object.freeze({
    ...MINE,
    size: 24,
    weight: 700,
    color: '#fff6d8',
    edge: GOLD_EDGE,
    glow: 'rgba(255,236,170,0.6)',
    glows: true,
    name: () => t('menu.numbers.kind.perfect', 'Perfect dodge'),
  }),
  armour: Object.freeze({
    ...MINE,
    size: 16,
    color: '#b7c4d1',
    edge: 'rgba(10,16,24,0.95)',
    top: 0.57,
    name: () => t('menu.numbers.kind.armour', 'Armor stopped'),
  }),
});

/** Every kind's id, in the settings' order. */
export const NUMBER_KIND_IDS = Object.freeze(Object.keys(NUMBER_KINDS));
/** A tag under a number's digits ("Backstab", a power's name) is a combat word, this many pixels before its own share. */
export const TAG_SIZE = 12;
