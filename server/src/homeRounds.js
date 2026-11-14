// @ts-check
// Rounds a place's stock gave up go into the save the home holds at once (server/src/characterHome.js `_pack`). The
// game server's seat counts the arrows it may spend off the record it reads (game-server/src/shots.js), and that
// record is this save: a round known only as the piece book's room would fly as conjured, earn no Archery and never
// lodge until the next checkpoint. The room the round took is given back as it is laid, so the count the home allows
// stays the same, and the save's pack moving asks the seat to read the record again (src/net/realm/ownRead.js).
import { stacks, stackKeyOf, countOf, pieceBookOf } from '../../src/net/realm/pieceBook.js';
import { ARROW_TEMPLATE, isSummoned } from '../../src/systems/inventory.js';
import { PELLET_TEMPLATE } from '../../src/characters/thunderlockIds.js';

/** The rounds a bow or a gun spends. */
const ROUNDS = Object.freeze([ARROW_TEMPLATE, PELLET_TEMPLATE]);
/** Whether `it` is a stack of rounds. @param {any} it */
export const roundStack = (it) => it?.group === 'Weapons' && ROUNDS.includes(it.templateIndex) && stacks(it);

/**
 * The save `text` with the rounds of `bought` laid in its pack, and `book` with the room they took given back; null
 * when none is laid. Each of `bought` is the arrival as the page described it (`it`) and how many the stock gave up
 * (`n`). A round is laid only up to the room the book holds for its kind.
 * @param {string} text @param {any} book @param {{ it: any, n: number }[]} bought
 * @returns {{ save: string, book: any } | null}
 */
export function roundsLaid(text, book, bought) {
  const rounds = bought.filter((b) => roundStack(b.it) && Number.isSafeInteger(b.n) && b.n > 0);
  if (!rounds.length || typeof text !== 'string') return null;
  let save;
  try {
    save = JSON.parse(text);
  } catch {
    return null;
  }
  if (!save || typeof save !== 'object' || Array.isArray(save)) return null;
  if (!Array.isArray(save.items)) save.items = [];
  /** @type {Record<string, number>} */
  const sk = { ...(book?.sk ?? {}) };
  let laid = 0;
  for (const { it, n } of rounds) {
    const k = stackKeyOf(it);
    const given = Math.min(n, sk[k] ?? 0);
    if (given <= 0) continue;
    // a stack of the same kind takes them, never a conjured or a quest one: those the seat counts apart
    const row = save.items.find((/** @type {any} */ x) => roundStack(x) && stackKeyOf(x) === k && !x.questItem && isSummoned(x) === isSummoned(it));
    if (row) row.stackCount = countOf(row) + given;
    else save.items.push({ ...it, stackCount: given });
    sk[k] -= given;
    if (sk[k] <= 0) delete sk[k];
    laid += given;
  }
  return laid ? { save: JSON.stringify(save), book: pieceBookOf({ ...(book ?? {}), sk }) } : null;
}
