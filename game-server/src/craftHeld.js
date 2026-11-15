// @ts-check
// What a craft's rule reads that no page may say (actVerdict.js judged): the judge lays it over the act's arguments
// from the save the home sent, so a value a page put there is never read. The Codex's imprint asks the codex as that
// save holds it (systems/loot/lootImprint.js codexFoundIn).
import { craftKind } from '../../src/net/realm/actKinds.js';
import { CODEX_SAVE_VENDOR } from '../../src/systems/loot/lootImprint.js';

/**
 * Act `k`'s arguments `a` with the save's own words on top, for a craft; any other act's as they came.
 * @param {string} k @param {any} a @param {any} save
 */
export function craftHeld(k, a, save) {
  if (!craftKind(k)) return a;
  const own = { ...(a ?? {}) };
  delete own.cx;
  if (k === 'imprint') own.cx = save?.modData?.[CODEX_SAVE_VENDOR] ?? null;
  return own;
}
