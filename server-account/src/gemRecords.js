// @ts-check
// The service's records of the gems that are one of a kind (gem_records): an Unknown Gem's row is written as it is found
// (gemHarvest.js) and names the gem in the pack by its id. A save's gems are held to those rows, as its crafted pieces
// are held to the craft's (judge.js judgeProducts).
import { UNKNOWN_GEM_TEMPLATE_BASE } from '../../src/net/unknownGemLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';

/** How many ids one statement asks about: D1 binds at most 100 a statement. */
const RECORD_CHUNK = 90;

/**
 * The gems of a save that no record stands behind: an id the service never wrote, one of another type, one already
 * spent, or one shown twice. The finding is a crafted piece's ('provenance'), so staff read it as they read that.
 * @param {any} db @param {{ id: string, t: number }[]} gems (judge.js judgeSave `gems`)
 * @returns {Promise<{ code: string, at: string, t: number }[]>}
 */
export async function judgeGemRecords(db, gems) {
  const ids = [...new Set(gems.map((gem) => gem.id))];
  /** @type {Map<string, { type: string, spent: boolean }>} */
  const records = new Map();
  for (let from = 0; from < ids.length; from += RECORD_CHUNK) {
    const chunk = ids.slice(from, from + RECORD_CHUNK);
    const { results = [] } = await db
      .prepare(`SELECT id, type, spent_at FROM gem_records WHERE id IN (${chunk.map(() => '?').join(', ')})`)
      .bind(...chunk)
      .all();
    for (const row of results) records.set(row.id, { type: row.type, spent: row.spent_at != null });
  }
  const seen = new Set();
  return gems
    .filter((gem) => {
      const record = records.get(gem.id);
      const isLawful =
        !!record &&
        !record.spent &&
        !seen.has(gem.id) &&
        UNKNOWN_GEM_TYPES.indexOf(record.type) === gem.t - UNKNOWN_GEM_TEMPLATE_BASE;
      seen.add(gem.id);
      return !isLawful;
    })
    .map((gem) => ({ code: 'provenance', at: gem.id, t: gem.t }));
}
