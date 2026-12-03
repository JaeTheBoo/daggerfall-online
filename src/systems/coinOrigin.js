// @ts-check
// Coin laid in a container with the source it is claimed by: a site's roll's gold by its slot's key (a hideout's
// chest, a fallen resident's remains: scenes/livingWorld/siteServed.js), a caravan counter's purse by its trip
// (systems/livingWorld/watchedOrigin.js). Its own module, with no imports, so the purse's door (gainGate.js coinTaken)
// can read it.

/** @type {WeakMap<object, { kind: string, key?: string, pf?: unknown }>} */
const sources = new WeakMap();

/** `items` with each gold stack among them claimed by `source`. Answers `items`. @param {any[]} items @param {{ kind: string, key?: string, pf?: unknown }} source */
export function coinMarked(items, source) {
  for (const it of items ?? []) if (it && typeof it === 'object' && it.group === 'Currency') sources.set(it, source);
  return items;
}
/** The source coin taken off `it` is claimed by, or null. @param {unknown} it */
export const coinOriginOf = (it) => (it && typeof it === 'object' ? (sources.get(it) ?? null) : null);
