// @ts-check
// A treasure chart's cache is raised by its act off the chart the home holds (src/systems/naval/seaActs.js), and a page
// that acts through a home claims no cache. So where the home holds the rules a cache the page claims is none of
// them: refused, and the chart's gold paid by no claim. Where the home only watches, it is paid as before and counted.
import { flagsWith } from '../../src/net/realm/claimBook.js';

/** The claim kind of a cache the page paid itself (claimBook.js `cache`). */
const CACHE_KIND = 'cache';

/**
 * The cache claims of gain frame `m`, taken out of it where the home holds the rules (`mode` `on`). Answers them, for
 * cachesRefused. @param {any} m @param {string} mode
 */
export function cacheClaims(m, mode) {
  const caches = m.cs.filter((/** @type {any} */ c) => c.k === CACHE_KIND);
  if (caches.length && mode === 'on') m.cs = m.cs.filter((/** @type {any} */ c) => c.k !== CACHE_KIND);
  return caches;
}

/**
 * The cache claims cacheClaims found, answered on worked claims `w` in place: each refused where the home holds the
 * rules, and the finding flagged either way. @param {any} w @param {any[]} caches @param {string} mode
 */
export function cachesRefused(w, caches, mode) {
  if (!caches.length) return;
  if (mode === 'on') for (const c of caches) w.rs.push({ i: c.i, c: 0, why: 'kind' });
  w.flags = flagsWith(w.flags, mode === 'on' ? 'cache-held' : 'log-cache-held');
}
