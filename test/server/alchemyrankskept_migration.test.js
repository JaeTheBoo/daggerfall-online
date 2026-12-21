// ALCHEMY RANKS KEPT: the migration that moves each character's Alchemy XP onto the curve whose ranks 1 to 78 cost
// 2 x rank², keeping the rank it held. Run on a database built from every migration before it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import { ALCHEMY_RANK_XP, alchemyRankOfXp } from '../../src/net/alchemyRanks.js';
import { trackXpForRank } from '../../src/net/professionLaw.js';
import { formerAlchemyRankXp } from '../net/osrsExperience.mjs';

const RANKS_KEPT = '0248_alchemy_ranks_kept.sql';
const sql = (file) => readFileSync(new URL(`../../server-account/migrations/${file}`, import.meta.url), 'utf8');
const BEFORE = readdirSync(new URL('../../server-account/migrations', import.meta.url))
  .filter((file) => file.endsWith('.sql') && file < RANKS_KEPT)
  .sort();

/** The XP from which both curves are the same: rank 79's. */
const CURVES_MEET_XP = 12500;
/** XP totals well past where the curves meet, held by characters the migration must leave alone. */
const PAST_THE_MEETING = [12500, 13000, 50000, 99999, 100000];
const FORMER_RANK_XP = Array.from({ length: 101 }, (_, rank) => formerAlchemyRankXp(rank));

/** The rank an XP total reached on the former curve. @param {number} xp */
function formerRankOfXp(xp) {
  let rank = 0;
  while (rank < 100 && FORMER_RANK_XP[rank + 1] <= xp) rank++;
  return rank;
}

/**
 * A database at the migration before RANKS KEPT, one player, a character for each Alchemy XP total in `alchemyXps`
 * (`a<xp>`), and one character's Smithing at `smithingXp`; then the migration run.
 * @param {number[]} alchemyXps @param {number} smithingXp
 */
function migrated(alchemyXps, smithingXp) {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON');
  for (const file of BEFORE) db.exec(sql(file));
  db.prepare("INSERT INTO players (id, guest_name, created_at, last_seen) VALUES ('pa', 'Quiet Fox', 1, 1)").run();
  const track = db.prepare(
    "INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, updated_at) VALUES ('pa', ?, ?, ?, ?, 7)",
  );
  for (const xp of alchemyXps) track.run(`a${xp}`, 'alchemy', xp, xp >= FORMER_RANK_XP[50] ? 'brewer' : null);
  track.run('smith', 'smithing', smithingXp, null);
  db.exec(sql(RANKS_KEPT));
  return db;
}

/** Each Alchemy row's XP after the migration, by the XP it held before. @param {DatabaseSync} db */
function alchemyXpByFormer(db) {
  const rows = db.prepare("SELECT char_id, xp FROM prof_tracks WHERE profession = 'alchemy'").all();
  return new Map(rows.map((row) => [Number(String(row.char_id).slice(1)), Number(row.xp)]));
}

test('RANKS KEPT: the former curve the test reads is the one Alchemy climbed', () => {
  assert.deepEqual(
    [1, 13, 18, 50, 78, 79, 93, 100].map((rank) => FORMER_RANK_XP[rank]),
    [1, 13, 25, 705, 11321, 12500, 50000, 100000],
  );
  for (let rank = 79; rank <= 100; rank++) assert.equal(ALCHEMY_RANK_XP[rank], FORMER_RANK_XP[rank], `rank ${rank}`);
  assert.equal(CURVES_MEET_XP, ALCHEMY_RANK_XP[79]);
});

test('RANKS KEPT: every XP total below rank 79 keeps its rank and its order, and its share of the rank, rounded down', () => {
  const formerXps = Array.from({ length: CURVES_MEET_XP }, (_, xp) => xp);
  const after = alchemyXpByFormer(migrated(formerXps, 0));
  let previous = -1;
  for (const formerXp of formerXps) {
    const xp = after.get(formerXp);
    const rank = formerRankOfXp(formerXp);
    assert.equal(alchemyRankOfXp(xp), rank, `${formerXp} XP stays rank ${rank}, now ${xp} XP`);
    assert.ok(xp >= previous, `${formerXp} XP is not behind the total below it`);
    const formerSpan = FORMER_RANK_XP[rank + 1] - FORMER_RANK_XP[rank];
    const newSpan = ALCHEMY_RANK_XP[rank + 1] - ALCHEMY_RANK_XP[rank];
    const shareOfNewSpan = Math.floor(((formerXp - FORMER_RANK_XP[rank]) * newSpan) / formerSpan);
    assert.equal(xp, ALCHEMY_RANK_XP[rank] + shareOfNewSpan, `${formerXp} XP's share`);
    previous = xp;
  }
});

test('RANKS KEPT: a rank-50 Brewer held one XP short of 51 stays under the cap, and every start of a rank moves to its start', () => {
  const capBefore = FORMER_RANK_XP[51] - 1;
  const after = alchemyXpByFormer(migrated([capBefore, ...FORMER_RANK_XP.slice(0, 79)], 0));
  assert.equal(alchemyRankOfXp(after.get(capBefore)), 50);
  assert.ok(after.get(capBefore) <= trackXpForRank('alchemy', 51) - 1, 'under the cap a craft not specialized stops at');
  for (let rank = 0; rank <= 78; rank++) assert.equal(after.get(FORMER_RANK_XP[rank]), ALCHEMY_RANK_XP[rank], `rank ${rank}`);
});

test('RANKS KEPT: XP from rank 79 up, another track, the choices and the time of a row stay as they were', () => {
  const smithingXp = 400;
  const db = migrated([...PAST_THE_MEETING, 705], smithingXp);
  const after = alchemyXpByFormer(db);
  for (const xp of PAST_THE_MEETING) assert.equal(after.get(xp), xp, `${xp} XP`);
  const rows = db.prepare('SELECT char_id, profession, xp, spec50, updated_at FROM prof_tracks ORDER BY char_id').all();
  assert.deepEqual(
    rows.map((row) => ({ ...row })).filter((row) => row.char_id === 'smith' || row.char_id === 'a705'),
    [
      { char_id: 'a705', profession: 'alchemy', xp: 5000, spec50: 'brewer', updated_at: 7 },
      { char_id: 'smith', profession: 'smithing', xp: smithingXp, spec50: null, updated_at: 7 },
    ],
  );
});
