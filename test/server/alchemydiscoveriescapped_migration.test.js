// ALCHEMY DISCOVERIES CAPPED: the migration that replays each character's mixes in order on the curve that ranked them,
// and takes back what each discovery gave past 100 XP. Checked against a replay written here, on a database built from
// every migration before it; then 0249 moves what is left onto the new curve.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { ALCHEMY_DISCOVERY_XP_MOST, alchemyRankOfXp } from '../../src/net/alchemyRanks.js';
import { formerAlchemyRankXp } from '../net/osrsExperience.mjs';
import { databaseBefore, migrationSql } from './migrationsUpTo.mjs';

const CAPPED = '0248_alchemy_discoveries_capped.sql';
const RANKS_KEPT = '0249_alchemy_ranks_kept.sql';
const FORMER_RANK_XP = Array.from({ length: 101 }, (_, rank) => formerAlchemyRankXp(rank));

/** The rank an XP total reached on the former curve. @param {number} xp */
function formerRankOfXp(xp) {
  let rank = 0;
  while (rank < 100 && FORMER_RANK_XP[rank + 1] <= xp) rank++;
  return rank;
}
/** What one discovery gave at an XP total on the former curve: half the step to the next rank, rounded up. */
const formerDiscoveryAt = (/** @type {number} */ xp) => {
  const rank = formerRankOfXp(xp);
  return rank >= 100 ? 0 : Math.ceil((FORMER_RANK_XP[rank + 1] - FORMER_RANK_XP[rank]) / 2);
};

/**
 * A mix as the service credited it: `base` XP for its potions and `found` discoveries at the XP the character held
 * before it, unless `xp` names what was credited (a mix the crafter's limit clipped).
 * @typedef {{ base?: number, found?: number, xp?: number, at?: number }} Mix
 */

/**
 * A database before the migration with one player and a character for each entry of `characters`, its Alchemy track
 * the sum of its mixes' XP, each mix inserted in the order given; and a Smithing track. Answers each mix's credited XP.
 * @param {Record<string, Mix[]>} characters
 */
function stood(characters) {
  const db = databaseBefore(CAPPED);
  db.prepare("INSERT INTO players (id, guest_name, created_at, last_seen) VALUES ('pa', 'Quiet Fox', 1, 1)").run();
  const mixRow = db.prepare(`INSERT INTO prof_mixes (player, rid, char_id, keys, record, tries, made, failed, spent, worth, xp, found, at, n)
    VALUES ('pa', ?, ?, '[]', '{"e":[]}', 1, 1, 0, '[]', 0, ?, ?, ?, 'n')`);
  /** @type {Record<string, number[]>} */
  const credited = {};
  let rid = 0;
  for (const [character, mixes] of Object.entries(characters)) {
    let held = 0;
    credited[character] = [];
    for (const [i, mix] of mixes.entries()) {
      const found = mix.found ?? 0;
      const xp = mix.xp ?? (mix.base ?? 25) + found * formerDiscoveryAt(held);
      mixRow.run(`r${++rid}`, character, xp, found, mix.at ?? i);
      credited[character].push(xp);
      held += xp;
    }
    db.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES ('pa', ?, 'alchemy', ?, 7)").run(character, held);
  }
  db.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES ('pa', 'smith', 'smithing', 30000, 7)").run();
  return { db, credited };
}

/** What the migration should take back from `mixes` (each as credited): each discovery's XP past 100, by replay. */
function takenBack(/** @type {Mix[]} */ mixes, /** @type {number[]} */ credited) {
  let held = 0;
  let back = 0;
  for (const [i, mix] of mixes.entries()) {
    const found = mix.found ?? 0;
    const gave = Math.min(credited[i], found * formerDiscoveryAt(held));
    back += Math.max(0, gave - found * ALCHEMY_DISCOVERY_XP_MOST);
    held += credited[i];
  }
  return back;
}

const xpOf = (/** @type {any} */ db, /** @type {string} */ character, profession = 'alchemy') =>
  Number(db.prepare('SELECT xp FROM prof_tracks WHERE char_id = ? AND profession = ?').get(character, profession).xp);

/** Plain mixes of `base` XP each, `n` of them. */
const plain = (/** @type {number} */ n, base = 500) => Array.from({ length: n }, () => ({ base }));

test('DISCOVERIES CAPPED: a character who held new effects for the top ranks gives back what each gave past 100 XP; one who found them early gives back nothing (mutants: the cap unread, a discovery at its row\'s full XP)', () => {
  const holder = [...plain(60), { found: 1 }, ...plain(5), { found: 2 }, { found: 1 }, ...plain(3), { found: 3, base: 40 }];
  const early = [{ found: 2 }, { found: 1 }, { found: 2 }, ...plain(10, 25), { found: 1, base: 30 }];
  const { db, credited } = stood({ holder, early });
  const before = { holder: xpOf(db, 'holder'), early: xpOf(db, 'early') };
  const back = takenBack(holder, credited.holder);
  assert.ok(back > 10_000, `the held discoveries gave thousands each: ${back}`);
  assert.equal(takenBack(early, credited.early), 0, 'every early discovery was under 100 XP');
  db.exec(migrationSql(CAPPED));
  assert.equal(xpOf(db, 'holder'), before.holder - back);
  assert.equal(xpOf(db, 'early'), before.early);
  assert.equal(xpOf(db, 'smith', 'smithing'), 30000, 'another track untouched');
  const kept = db.prepare("SELECT SUM(xp) AS xp FROM prof_mixes WHERE char_id = 'holder'").get();
  assert.equal(Number(kept.xp), before.holder, 'the mixes keep the XP they were answered with');
});

test('DISCOVERIES CAPPED: the replay reads each character\'s own mixes in the order made, a second\'s ties by the order kept (mutants: the order by XP or id; one running total for all)', () => {
  // the same second: the big mix was kept first, so the discovery came at its rank, not at rank 0
  const tie = [{ base: 30_000, at: 5 }, { found: 1, at: 5 }];
  // another character's 60,000 XP of mixes does not raise this one's rank
  const quiet = [{ found: 1 }];
  const { db, credited } = stood({ tie, rich: plain(120), quiet });
  assert.ok(takenBack(tie, credited.tie) > 0);
  const before = xpOf(db, 'tie');
  db.exec(migrationSql(CAPPED));
  assert.equal(xpOf(db, 'tie'), before - takenBack(tie, credited.tie));
  assert.equal(xpOf(db, 'quiet'), credited.quiet[0], 'a discovery at its own rank 0');
});

test('DISCOVERIES CAPPED: a mix the crafter\'s limit clipped gives back only what it was credited past 100 XP a discovery; at Master a discovery gave nothing and gives back nothing', () => {
  const clipped = [...plain(60), { found: 2, xp: 150 }];
  // at Master the track is full: the mix was credited nothing
  const master = [{ base: 100_000 }, { found: 1, xp: 0 }];
  const { db, credited } = stood({ clipped, master });
  assert.equal(takenBack(clipped, credited.clipped), 0, '150 XP credited for two discoveries is under 200');
  const before = { clipped: xpOf(db, 'clipped'), master: xpOf(db, 'master') };
  db.exec(migrationSql(CAPPED));
  assert.deepEqual([xpOf(db, 'clipped'), xpOf(db, 'master')], [before.clipped, before.master]);
  // clipped past the cap's worth: a mix credited 1,000 XP for one discovery gives back 900
  const big = [...plain(60), { found: 1, xp: 1000 }];
  const second = stood({ big });
  assert.ok(formerDiscoveryAt(60 * 500) > 1000, 'the discovery was worth more than the mix was credited');
  second.db.exec(migrationSql(CAPPED));
  assert.equal(xpOf(second.db, 'big'), 60 * 500 + 1000 - 900);
});

test('DISCOVERIES CAPPED, then RANKS KEPT: XP left under rank 79 moves to the same rank on the new curve', () => {
  const holder = [...plain(14), { found: 4, base: 40 }];
  const { db, credited } = stood({ holder });
  const left = credited.holder.reduce((sum, xp) => sum + xp, 0) - takenBack(holder, credited.holder);
  assert.ok(left < 12_500, `${left} XP is under rank 79`);
  db.exec(migrationSql(CAPPED));
  assert.equal(xpOf(db, 'holder'), left);
  db.exec(migrationSql(RANKS_KEPT));
  assert.equal(alchemyRankOfXp(xpOf(db, 'holder')), formerRankOfXp(left), 'the rank the take-back left, kept');
});
