// @ts-check
// DISENCHANT KEPT: the migration that records how much of each disenchant's Arcane Essence the Stores took. Every
// disenchant before it was refused unless all of its Essence fit, so each row keeps all of it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { databaseBefore, migrationSql } from './migrationsUpTo.mjs';

const DISENCHANT_KEPT = '0251_disenchant_kept.sql';

test('migration 0251: each disenchant made before it kept all of its Essence, and kept can never be negative', () => {
  const db = databaseBefore(DISENCHANT_KEPT);
  db.prepare("INSERT INTO players (id, guest_name, created_at, last_seen) VALUES ('pa', 'Quiet Fox', 1, 1)").run();
  const disenchant = db.prepare(`INSERT INTO prof_disenchants (player, rid, char_id, provenance, recipe, points, essence, origin, xp, at, n)
    VALUES ('pa', ?, 'c1', ?, 'ring:gold:ruby', 2160, ?, ?, 315, 1, 'x')`);
  disenchant.run('rid-1', 'a1b2c3d4e5f60718', 21, 'own');
  disenchant.run('rid-2', 'b1b2c3d4e5f60718', 42, 'loose');
  db.exec(migrationSql(DISENCHANT_KEPT));
  const rows = db.prepare('SELECT rid, essence, kept FROM prof_disenchants ORDER BY rid').all();
  assert.deepEqual(rows.map((row) => [row.rid, Number(row.essence), Number(row.kept)]), [['rid-1', 21, 21], ['rid-2', 42, 42]]);
  assert.throws(() => db.prepare("UPDATE prof_disenchants SET kept = -1 WHERE rid = 'rid-1'").run(), /CHECK/);
});
