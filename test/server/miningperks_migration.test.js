// @ts-check
// Migration 0258 (Mining's four perks do new things): every miner may change each perk they hold once for free, and keeps
// the one they hold until then. At the service the free change costs nothing and lands at once, and the next one is paid.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import { standService } from '../accountDb.mjs';
import { GEM_PROSPECTOR, ORE_PROSPECTOR, ORE_SURVEYOR } from '../../src/net/miningPerks.js';
import { xpForRank } from '../../src/net/professionLaw.js';

const MIGRATION = '0258_mining_perks.sql';
const FOLDER = new URL('../../server-account/migrations/', import.meta.url);
const sqlOf = (/** @type {string} */ file) => readFileSync(new URL(file, FOLDER), 'utf8');

test('0258 opens a free change at each rank a miner chose at, and touches no other choice or craft', () => {
  const database = new DatabaseSync(':memory:');
  database.exec('PRAGMA foreign_keys = OFF');
  for (const file of readdirSync(FOLDER)
    .filter((name) => name.endsWith('.sql') && name < MIGRATION)
    .sort())
    database.exec(sqlOf(file));
  const put = database.prepare(
    "INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, free_respec, updated_at) VALUES ('a', ?, ?, 100000, ?, ?, ?, 1)",
  );
  const rows = /** @type {const} */ ([
    ['none', 'mining', null, null, 0],
    ['fifty', 'mining', GEM_PROSPECTOR, null, 0],
    ['hundred', 'mining', null, ORE_SURVEYOR, 0],
    ['both', 'mining', ORE_PROSPECTOR, ORE_SURVEYOR, 0],
    ['had-one', 'mining', ORE_PROSPECTOR, ORE_SURVEYOR, 1],
    ['logger', 'logging', 'lumberjack', 'forester', 0],
  ]);
  for (const row of rows) put.run(...row);
  database.exec(sqlOf(MIGRATION));
  const kept = database.prepare('SELECT char_id, profession, spec50, spec100, free_respec, xp FROM prof_tracks').all();
  const free = { none: 0, fifty: 1, hundred: 2, both: 3, 'had-one': 3, logger: 0 };
  assert.deepEqual(
    kept.map((row) => ({ ...row })),
    rows.map(([char_id, profession, spec50, spec100]) => ({
      char_id,
      profession,
      spec50,
      spec100,
      free_respec: free[char_id],
      xp: 100000,
    })),
  );
});

test('the service: the free change costs no silver and stands at once, and the next is paid', async () => {
  const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const database = service.env.DB._raw;
  const miner = await service.seated('Miner');
  database
    .prepare(
      "INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, updated_at) VALUES (?, ?, 'mining', ?, ?, 1)",
    )
    .run(miner.id, miner.character, xpForRank(60), GEM_PROSPECTOR);
  database.exec(sqlOf(MIGRATION));
  const change = (/** @type {string} */ spec, /** @type {string} */ from, /** @type {string} */ rid) =>
    service.call(
      '/v1/prof/spec',
      { character: miner.character, profession: 'mining', rank: 50, spec, from, rid },
      miner.secret,
    );
  const changed = await change(ORE_PROSPECTOR, GEM_PROSPECTOR, 'perks-000001');
  assert.equal(changed.status, 200, JSON.stringify(changed.body));
  assert.deepEqual([changed.body.free, changed.body.track.specs[50]], [true, ORE_PROSPECTOR]);
  assert.equal(database.prepare("SELECT COUNT(*) AS paid FROM marks_ledger WHERE kind = 'respec'").get().paid, 0);
  assert.deepEqual((await change(GEM_PROSPECTOR, ORE_PROSPECTOR, 'perks-000002')).body, { error: 'marks-short' });
});
