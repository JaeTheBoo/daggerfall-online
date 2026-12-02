// @ts-check
// A treasure chart's cache hauled up (systems/naval/treasureCharts.js): two of a strongbox's lots and the chart's gold,
// said. Where a home holds the character the captain's `raiseCache` answers a promise, the home's act that pays the gold
// and lays the lots in the pack (scenes/seaHeld.js), and nothing is rolled here; else the lots are the page's own.
import { CACHE_LOTS } from '../../systems/naval/seaActs.js';
import { STRONGBOX_KEY, STRONGBOX_RARITY_TIER } from '../../systems/naval/navalPlunder.js';
import { t } from '../../systems/textManager.js';

/** The haul's words. @param {number} gold @param {number} things @param {boolean} swim @param {boolean} over */
const hauledWords = (gold, things, swim, over) =>
  t(
    'naval.cache.hauled',
    'You {swim, select, yes {drag} other {haul}} up the cache: {paid, select, yes {{gold} gold and } other {}}{things, plural, one {# thing} other {# things}}{over, select, yes { (more than you can carry)} other {}}.',
    { swim: swim ? 'yes' : 'no', paid: gold ? 'yes' : 'no', gold, things, over: over ? 'yes' : 'no' },
  );

/**
 * The cache of site `site` hauled: `deps` the naval host's (`hold`, `captain`, `say`), `give(items)` its items into the
 * boat that hauled it (its answer's `over` when the pack could not carry them all), `note(items)` the log's plunder.
 * @param {string} site @param {any} deps @param {(items: any[]) => any} give @param {(items: any[]) => void} note @param {boolean} swim
 */
export function cacheHauled(site, deps, give, note, swim) {
  const paid = deps.captain?.raiseCache?.(site) ?? 0;
  if (typeof paid?.then === 'function') {
    void paid.then((/** @type {any} */ r) => deps.say?.(r?.ok ? hauledWords(r.gold, r.things, swim, false) : r?.text ?? '', 5));
    return;
  }
  const items = [];
  for (let i = 0; i < CACHE_LOTS; i++) for (const it of deps.hold?.(STRONGBOX_KEY, STRONGBOX_RARITY_TIER) ?? []) items.push(it);
  // every lot of it kept: a pack that cannot carry it all is overladen, said
  const r = items.length ? give(items) ?? null : null;
  if (items.length) note(items);
  deps.say?.(hauledWords(paid, items.length, swim, !!r?.over), 5);
}
