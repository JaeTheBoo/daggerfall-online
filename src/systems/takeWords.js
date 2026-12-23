// @ts-check
// The home's words for goods put into the Stores (server/src/packTakes.js), kept on the page until each put-in is
// answered. The home signs a put-in once it holds the save that marks it, and the account service asks for that
// signature where it never counted the goods. The home can only count goods it held, so the page also reads what the
// last save taken held, and saves first when the pack gained more since (net/profBook.js depositMany).
import { heldOf } from './materialsBag.js';

/** @typedef {{ landedText: string | null, onTakes?: ((words: Record<string, string>) => void) | null }} TakeHome */

/** @type {TakeHome | null} the session over the character's home, or null where no home holds the character */
let home = null;
/** @type {Map<string, string>} the home's voucher for each put-in it counted, by the put-in's id */
let words = new Map();
/** @type {{ text: string, save: any } | null} the last save taken, read once */
let landed = null;

/** The session the page saves through, or null for none: its words start empty. @param {TakeHome | null} session */
export function setTakeHome(session) {
  home = session;
  words = new Map();
  landed = null;
  if (!session) return;
  // each answer tells every put-in that still stands, so the ones it leaves out are done with
  session.onTakes = (told) => {
    if (home === session) words = new Map(Object.entries(told).filter(([, word]) => typeof word === 'string'));
  };
}

/** The home's voucher for put-in `id`, or '' for none. @param {string} id */
export const takeWordOf = (id) => words.get(id) ?? '';

/**
 * How many units of material `key` the last save the home took held in the pack, the bag and the wagon. Null where no
 * home holds the character, and 0 before the session's first save, so the page saves before it puts goods in.
 * @param {string} key @returns {number | null}
 */
export function homeHeldOf(key) {
  if (!home) return null;
  const text = home.landedText;
  if (typeof text !== 'string') return 0;
  if (landed?.text !== text) landed = { text, save: JSON.parse(text) };
  return heldOf(landed.save, key);
}
