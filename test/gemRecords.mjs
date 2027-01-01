// Unknown Gems and special gems for the tests of the service: each an item with a record's id of its own, and the row the
// service keeps of it.
import { T0 } from './accountDb.mjs';
import { mintSpecialGem, mintUnknownGem } from '../src/systems/gems.js';

let made = 0;
/** A record id no other of the process has. */
export const freshRecord = () => (made += 1).toString(16).padStart(16, '0');

/** An Unknown Gem of a type, with what its row says. @param {string} type */
export const unknownGem = (type) => ({ item: mintUnknownGem(type, freshRecord()), kind: 'unknown', type, gem: null });
/** A special gem, with what its row says. @param {{ id: string, type: string }} gem of SPECIAL_GEMS */
export const specialGem = (gem) => ({
  item: mintSpecialGem(gem.id, freshRecord()),
  kind: 'special',
  type: gem.type,
  gem: gem.id,
});

/** Writes the service's row of each gem. @param {any} raw the database @param {readonly any[]} gems of the two above */
export function keepGemRows(raw, gems) {
  const row = raw.prepare(
    'INSERT OR IGNORE INTO gem_records (id, kind, type, gem, source, player, char_id, found_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)',
  );
  for (const { item, kind, type, gem } of gems)
    row.run(item.provenance, kind, type, gem, 'gemvein:1:1:1:0', 'somebody', 'r1', T0);
}
