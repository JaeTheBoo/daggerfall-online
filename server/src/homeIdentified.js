// @ts-check
// Whether a piece is known (identified) is the home's word where it holds the rules and every skill: a counter's paid
// identification is an act it judges (tradeActs.js), and an Identify's pass is rolled by the game server
// (homeServedPieces.js), and each lays the flag on the save it holds. So a checkpoint whose piece is known where the
// save's is not is the page's own word: under `claims` `on` the piece is known no more, and the page is told so as a
// numbered change; under `log` it is only counted. A piece is held to the save's copy by its id; one the save does not
// hold yet is the arrival law's.
import { possessedItemLists } from '../../src/systems/item/possessedItems.js';
import { itemIsIdentified } from '../../src/systems/item/itemKnown.js';
import { skillsAllHeld } from '../../src/net/realm/saveOwners.js';
import { flagsWith } from '../../src/net/realm/claimBook.js';
import { SERVED_MARK } from './homeServedPieces.js';
import { arrivalNamed } from '../../src/net/realm/pieceBook.js';

/** The pieces of `paged` known where the same piece in `held` is not. @param {any} paged @param {any} held */
export function knownUnheld(paged, held) {
  const was = new Map();
  for (const list of possessedItemLists(held)) for (const it of list) if (typeof it?.uid === 'string' && !was.has(it.uid)) was.set(it.uid, it);
  /** @type {any[]} */
  const out = [];
  for (const list of possessedItemLists(paged))
    for (const it of list) {
      const h = typeof it?.uid === 'string' ? was.get(it.uid) : null;
      if (h && !itemIsIdentified(h) && itemIsIdentified(it)) out.push(it);
    }
  return out;
}

/**
 * Checkpoint `paged` (in place) held to save `heldSave` for character `h` of home `home`: answers the change that tells
 * the page its pieces are known no more, or null.
 * @param {any} home @param {any} h @param {any} paged @param {any} heldSave @param {string} mode
 */
export function identifiedHeld(home, h, paged, heldSave, mode) {
  if ((mode !== 'on' && mode !== 'log') || !skillsAllHeld() || !h?.owned) return null;
  const known = knownUnheld(paged, heldSave);
  if (!known.length) return null;
  h.flags = flagsWith(h.flags, mode === 'log' ? 'log-item-identified' : 'item-identified');
  // which pieces: a piece the server should have made known shows here by its name
  console.log(`gains: ${h.id} ${mode} save: identified ${known.length}: ${known.slice(0, 8).map((it) => arrivalNamed({ it })).join(', ')}`);
  if (mode !== 'on') return null;
  for (const it of known) it.isIdentified = false;
  return home._change(h.owned, { b: known.slice(0, 32).map((it) => JSON.parse(JSON.stringify(it))), [SERVED_MARK]: 1 });
}
