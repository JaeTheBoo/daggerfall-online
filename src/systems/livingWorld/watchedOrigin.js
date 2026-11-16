// @ts-check
// The page's half of the watched words (net/realm/claimBook.js CLAIM_WATCHED, server/src/homeWatched.js): a caravan
// escort's pay claimed as `escort` with its trip's id, and a caravan counter's pieces and purse told as `counter`
// with its trip's id, so the home takes them on the page's word under `claims on` and logs each by its own name.
import { proofTold } from '../proofTold.js';
import { coinMarked } from '../coinOrigin.js';
import { CLAIM_KEY_MAX } from '../../net/realm/claimBook.js';

const tripKey = (/** @type {unknown} */ id) => (typeof id === 'string' && id.length > 0 ? id.slice(0, 128) : null);

/** The source an escort's pay on trip `id` is claimed by: the old keyless contract where no trip is known. @param {unknown} id */
export function escortGold(id) {
  const t = tripKey(id);
  return t ? { kind: 'escort', key: t.slice(0, CLAIM_KEY_MAX), pf: t } : 'contract';
}

/**
 * `items` off trip `id`'s counter (bought, or taken where its caravan was robbed) told as the counter's: each piece
 * with its proof, a stack by its count, and its coin claimed by the trip. Answers `items`. @param {any[]} items @param {unknown} id
 */
export function counterTold(items, id) {
  const t = tripKey(id);
  if (!t) return items;
  for (const it of items ?? []) {
    if (!it || typeof it !== 'object' || it.group === 'Currency') continue;
    const n = Number.isInteger(it.stackCount) && it.stackCount > 1 ? it.stackCount : 1;
    proofTold(it, 'counter', { t, n });
  }
  return coinMarked(items, { kind: 'counter', key: t.slice(0, CLAIM_KEY_MAX), pf: { t } });
}
