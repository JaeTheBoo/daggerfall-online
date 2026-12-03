// @ts-check
// A hideout's chest and a fallen resident's remains under the character's home (server/src/homeSites.js): the home
// rolls what they hold, and the page lays its roll, never its own. The page names the site and what the road did
// there (net/realm/siteTerms.js); each answers undefined while the home is asked, the pieces to lay once it answers
// (coin as gold stacks claimed by their slot's key, systems/coinOrigin.js), or null where the home refused. With no
// home that holds the rules the page lays its own, as before.
import { spoilsNow, spoilsServed } from '../../systems/spoilHome.js';
import { coinMarked } from '../../systems/coinOrigin.js';
import { goldStack } from '../../systems/inventory.js';
import { CARAVAN_QUALITY } from '../../systems/livingWorld/caravanDoor.js';
import { SITE_ROBBED_MAX } from '../../net/realm/siteTerms.js';

/** The kinds of party that keep a counter, whose purse a band takes a share of (outlaws.js takeOf). */
const COUNTER_KINDS = new Set(['merchant', 'carter', 'pedlar']);

/** A roll's list as the pieces a container lays. @param {any[]} list */
function laid(list) {
  const out = [];
  for (const p of list) {
    if (p?.kind === 'item' && p.item && typeof p.item === 'object') out.push(p.item);
    else if (p?.kind === 'gold' && Number.isSafeInteger(p.gold) && p.gold > 0) out.push(...coinMarked([goldStack(p.gold)], { kind: 'spoil', ...(typeof p.key === 'string' ? { key: p.key } : {}) }));
  }
  return out;
}

/** The page's own roll, where the home answers that it holds no rules for spoils. */
const OWN = () => [];

/**
 * What `pool`'s site `key` lays: the page's own `local` with no home that holds the rules, else the home's roll.
 * @param {string} pool @param {string} key @param {any} t @param {() => any[]} local @returns {any[] | null | undefined}
 */
function served(pool, key, t, local) {
  if (!spoilsServed()) return local();
  const roll = spoilsNow(pool, `${pool}:${key}`.slice(0, 1024), OWN, { t });
  if (roll === undefined) return undefined;
  if (roll === null) return null;
  return roll === OWN ? local() : laid(roll());
}

/**
 * A band's chest (scenes/hideouts.js bandChest's `{ items, robbed }`) as it lays: undefined while the home is asked.
 * @param {string} band the band's key @param {{ items: any[], robbed: any[] }} take @returns {any[] | null | undefined}
 */
export function chestServed(band, take) {
  const rb = (take.robbed ?? []).slice(0, SITE_ROBBED_MAX).map((tr) => [CARAVAN_QUALITY(tr), COUNTER_KINDS.has(tr?.kind) ? 1 : 0]);
  if (!rb.length) return take.items;
  return served('hideout', band, { rb }, () => take.items);
}

/**
 * A fallen resident's remains as they lay: undefined while the home is asked. @param {any} res @param {string} key
 * @param {() => any[]} local the page's own goods @returns {any[] | null | undefined}
 */
export function remainsServed(res, key, local) {
  const t = { c: res.cls | 0, x: res.sex === 'female' ? 1 : 0, n: String(res.name ?? '?').slice(0, 64), w: res.town >>> 0, h: Number.isInteger(res.home) && res.home >= 0 ? res.home : null, i: String(res.id ?? key).slice(0, 64) };
  return served('remains', key, t, local);
}
