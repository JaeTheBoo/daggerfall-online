// What a blow of mine on a body the relay runs (him, a crystal, one of his host) carries out, when the game server rolls
// it (net/bossBlowLaw.js: the court's welcome says `bb`). The server rolls the blow whole, its to-hit too, so a swing or
// a shaft that reached a body goes out even when it missed here, or the server's to-hit would come on top of this
// machine's. A spell goes out named, its place and key in my book, as the server casts it from my record; one it cannot
// name (an item's, a round of a lasting harm) goes out not at all. Under the page's own numbers nothing changes: a blow
// under one point is none.
import { spellKey } from '../../net/gsWire.js';
import { HIT_KINDS } from '../../net/gate/gateBrain.js';

let servedBy = () => false;
/** @type {[number, number] | null} */
let named = null;

/** The court's word of who rolls my blows, asked as each blow goes. @param {() => boolean} fn */
export function setBossServed(fn) {
  servedBy = typeof fn === 'function' ? fn : () => false;
}
/** Whether the game server rolls my blows in the court now. */
export const bossServed = () => !!servedBy();

/**
 * Runs `fn` with spell `sp` named as my book holds it (its place, else the first with its key): the claim `fn` sends
 * carries it. @template T @param {any} sp @param {any[] | null | undefined} book @param {() => T} fn @returns {T}
 */
export function namingSpell(sp, book, fn) {
  const was = named;
  named = bookName(sp, book);
  try {
    return fn();
  } finally {
    named = was;
  }
}
/** A spell's name in `book`, or null when the book holds none with its key. @param {any} sp @param {any} book @returns {[number, number] | null} */
function bookName(sp, book) {
  if (!sp || !Array.isArray(book)) return null;
  const key = spellKey(sp);
  let at = book.indexOf(sp);
  if (at < 0) at = book.findIndex((o) => o && spellKey(o) === key);
  return at >= 0 ? [at, key] : null;
}

/**
 * What a claim of `dmg` of kind `r` adds to its frame, or null when it goes out not at all.
 * @param {number} r @param {number} dmg @returns {{ sp?: [number, number] } | null}
 */
export function blowTerms(r, dmg) {
  if (!bossServed()) return dmg >= 1 ? {} : null;
  if (r !== HIT_KINDS.Spell) return {};
  return named ? { sp: named } : null;
}
