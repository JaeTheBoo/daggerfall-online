// @ts-check
// The load gifts: what a character from before each gift is given once as its save is restored (systems/save/save.js
// restorePlayer), told to its home under the kind `gift` with the gift's name as its proof (systems/giftProofs.js). The
// home holds them by the save it checked out (server/src/homeGifts.js): a gift whose mark that save held below its value
// is owed, and each owed piece is taken in once. Pure: the page, the home and the tests read one table.
import { STARTER_DECK } from '../iliac/iliacCards.js';

/** The kind a gift arrives under, and its prover's name. */
export const GIFT_KIND = 'gift';
/** The group every gift's piece is of (UselessItems2). */
export const GIFT_GROUP = 'UselessItems2';
/** The templates of the gifts' pieces (walletItem.js, iliacItems.js, cardWorthLaw.js, lockpickRow.js, gateSpoils.js),
 *  pinned by test. */
export const GIFT_TEMPLATES = Object.freeze({
  wallet: 580,
  binder: 582,
  card: 581,
  picks: 584,
  stones: 572,
  book: 577,
});
/** How many stones and picks a gift is (gateSpoils.js PORTAL_GIFT_STONES, lockpickItem.js LOCKPICK_KIT). */
export const GIFT_STONES = 10;
export const GIFT_PICKS = 5;

/**
 * Each gift by its name: the save's mark, the mark's value once given (each gift's `*_GIFT`), and whether the class
 * must hold Lockpicking for it (`picks`).
 * @type {Readonly<Record<string, { mark: string, at: number, picks?: true }>>}
 */
export const GIFTS = Object.freeze({
  wallet: { mark: 'walletGift', at: 1 },
  binder: { mark: 'binderGift', at: 1 },
  picks: { mark: 'lockpickGift', at: 1, picks: true },
  stones: { mark: 'portalGift', at: 1 },
  book: { mark: 'portalBookGift', at: 1 },
});

/** The starter deck as the binder's gift hands it: each card's count. */
const DECK = (() => {
  /** @type {Map<string, number>} */
  const n = new Map();
  for (const id of STARTER_DECK) n.set(id, (n.get(id) ?? 0) + 1);
  return n;
})();

/** The gifts a save's marks say are not given yet. @param {any} save @returns {string[]} */
export function giftsOwedOf(save) {
  if (!save || typeof save !== 'object') return [];
  return Object.entries(GIFTS)
    .filter(([, g]) => !(Number.isSafeInteger(save[g.mark]) && save[g.mark] >= g.at))
    .map(([name]) => name);
}

/** Lockpicking's skill number (skills.js SKILLS), pinned by test. */
export const GIFT_LOCKPICKING = 13;
/** Whether a class holds Lockpicking at all (lockpickItem.js careerPicksLocks). @param {any} save */
const picksLocks = (save) => {
  const c = save?.career;
  return (
    !!c && [c.primarySkills, c.majorSkills, c.minorSkills].some((l) => Array.isArray(l) && l.includes(GIFT_LOCKPICKING))
  );
};

/**
 * What gift `name` gives as piece `it`, for the character of `save`: the proof's id it is spent by and, for a stack,
 * how many the gift gives (`n`). Null when the piece is none the gift gives.
 * @param {string} name @param {any} it @param {any} save @returns {{ id: string, n?: number } | null}
 */
export function giftPieceOf(name, it, save) {
  if (!Object.hasOwn(GIFTS, name) || !it || typeof it !== 'object' || it.group !== GIFT_GROUP) return null;
  const t = it.templateIndex;
  if (name === 'wallet' || name === 'book') return t === GIFT_TEMPLATES[name] ? { id: `gift:${name}` } : null;
  if (name === 'stones') return t === GIFT_TEMPLATES.stones ? { id: 'gift:stones', n: GIFT_STONES } : null;
  if (name === 'picks')
    return t === GIFT_TEMPLATES.picks && picksLocks(save) ? { id: 'gift:picks', n: GIFT_PICKS } : null;
  // the binder is the binder and its starter deck's cards, each kind of card a stack of its own
  if (t === GIFT_TEMPLATES.binder) return { id: 'gift:binder' };
  const n = t === GIFT_TEMPLATES.card && typeof it.card === 'string' ? DECK.get(it.card) : undefined;
  return n ? { id: `gift:binder:${it.card}`, n } : null;
}
