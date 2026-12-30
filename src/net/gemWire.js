// @ts-check
// The `gem` frame, both ways between the game server (game-server/src/seatGems.js) and the page of the player whose
// special gems it says something of (scenes/gsGemHost.js). Down: what the gems did in the room, for the page to draw
// and to keep count by. Up: what only the page knows, a broken shield, a perfect dodge, an ill that ran its time, a jump
// that came down in the open country, a technique that acts by itself and the hand it went from, and where the player's
// sworn Revenant stands. A leaf over the effects' own list and the wire's bounds.
import { DAMAGE_ELEMENTS } from '../systems/loot/damageAffixes.js';
import { GEM_EFFECTS } from '../systems/specialGems/effectNumbers.js';
import { readHitHand } from './gsHand.js';
import { COORD_MAX, GS_VIT_MOST } from './gsWire.js';

/** The most shows one frame carries, and the most enemies one show names. */
export const GEM_SHOWS_MAX = 24;
export const GEM_SHOW_FOES_MAX = 16;
/** The most seconds and the highest count one show says. */
const GEM_SECONDS_MAX = 60;
const GEM_COUNT_MAX = GS_VIT_MOST;
/** The highest number of an enemy, a room's own or an encounter's. */
const FOE_NUMBER_MAX = 0xffff_ffff;
/** How often a page says where its sworn Revenant stands, in milliseconds. */
export const GEM_WORDS_MS = 500;
/** What a page says of itself. */
export const GEM_WORDS = Object.freeze(['shield', 'dodge', 'cure', 'landed', 'sworn', 'technique']);
/** The longest id of a technique. */
const TECHNIQUE_ID_MAX = 32;

/** @typedef {import('../systems/specialGems/effectNumbers.js').GemEffect} GemEffect */
/**
 * @typedef {object} GemShowWire what an effect did, by its short names on the wire
 * @property {GemEffect} e the effect @property {number} [i] the enemy it is on @property {number[]} [o] those it reached
 * @property {number[]} [p] a place in the room's frame @property {number} [n] a count @property {number} [s] seconds
 * @property {string} [el] the element it wears
 * @property {number} [r] what the player's sworn Revenant gains of health, or loses under 0
 */
const finite = (/** @type {unknown} */ value) => typeof value === 'number' && Number.isFinite(value);
const between = (/** @type {any} */ value, /** @type {number} */ least, /** @type {number} */ most) =>
  finite(value) && value >= least && value <= most;
const placeOk = (/** @type {any} */ place) =>
  Array.isArray(place) && place.length === 3 && place.every((at) => between(at, -COORD_MAX, COORD_MAX));
const foeOk = (/** @type {any} */ number) => Number.isSafeInteger(number) && Math.abs(number) <= FOE_NUMBER_MAX;

/**
 * @typedef {object} GemWord what a page says: the enemy whose blow was dodged, where the sworn Revenant stands and its most
 *   health, or a technique's id and the piece it went from
 * @property {'shield' | 'dodge' | 'cure' | 'landed' | 'sworn' | 'technique'} e
 * @property {number} [i] @property {number[]} [p] @property {number} [h] @property {string} [tc]
 * @property {import('./gsHand.js').GsHand} [hand] @property {true} [offHand]
 */

/** An enemy's number on this frame: an encounter's goes under 0. @param {{ i: number, enc?: boolean }} foe */
export const gemFoeNumber = (foe) => (foe.enc ? -foe.i : foe.i);

/** One show of a frame, or null for a malformed one. @param {any} said @returns {GemShowWire | null} */
function readShow(said) {
  if (!said || typeof said !== 'object' || !Object.hasOwn(GEM_EFFECTS, said.e)) return null;
  if (said.i !== undefined && !foeOk(said.i)) return null;
  if (said.o !== undefined && !(Array.isArray(said.o) && said.o.length <= GEM_SHOW_FOES_MAX && said.o.every(foeOk)))
    return null;
  if (said.p !== undefined && !placeOk(said.p)) return null;
  if (said.n !== undefined && !between(said.n, 0, GEM_COUNT_MAX)) return null;
  if (said.s !== undefined && !between(said.s, 0, GEM_SECONDS_MAX)) return null;
  if (said.r !== undefined && !between(said.r, -GS_VIT_MOST, GS_VIT_MOST)) return null;
  if (said.el !== undefined && !DAMAGE_ELEMENTS.includes(said.el)) return null;
  const { e, i, o, p, n, s, el, r } = said;
  return { e, i, o, p, n, s, el, r };
}

/** The shows of a server's frame, those well made. @param {any} frame @returns {GemShowWire[]} */
export const readGemShows = (frame) =>
  (Array.isArray(frame?.l) ? frame.l.slice(0, GEM_SHOWS_MAX) : []).map(readShow).filter(Boolean);

/** The word of a technique that went, or null for a malformed one. @param {any} frame @returns {GemWord | null} */
function readTechnique(frame) {
  const { tc, oh } = frame;
  const hand = readHitHand(frame);
  if (typeof tc !== 'string' || !tc || tc.length > TECHNIQUE_ID_MAX || hand === null) return null;
  if (oh != null && oh !== 1) return null;
  return { e: 'technique', tc, ...(hand ? { hand } : {}), ...(oh === 1 ? { offHand: true } : {}) };
}

/** A page's word, or null for a malformed one. @param {any} frame @returns {GemWord | null} */
export function readGemWord(frame) {
  if (!frame || !GEM_WORDS.includes(frame.e)) return null;
  if (frame.e === 'dodge') return foeOk(frame.i) && frame.i < 0 ? { e: 'dodge', i: frame.i } : null;
  if (frame.e === 'technique') return readTechnique(frame);
  if (frame.e !== 'sworn') return { e: frame.e };
  if (frame.p === undefined) return { e: 'sworn' };
  return placeOk(frame.p) && between(frame.h, 1, GS_VIT_MOST) ? { e: 'sworn', p: frame.p, h: frame.h } : null;
}
