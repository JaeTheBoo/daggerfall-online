// Alchemy as a craft of its own: the law (professionLaw.js) lists it as the eleventh track on its own rank curve, with
// its choices off Provisioning and three at rank 100; the crafter's limit is three crafts, each read on its curve; and
// migration 0244 starts every Alchemy track at 0, takes Alchemy's choices off Provisioning and keeps the Transmuters;
// 0245 moves the open potion writs to Alchemy.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import {
  PROFESSIONS, SPECIALISATIONS, CRAFTS_ABOVE_JOURNEYMAN, trackOf, disciplinesOf, specOk, craftXpCap, craftLimitOf,
  trackXpForRank, trackRankOfXp, xpForRank, PROF_XP_MAX,
} from '../../src/net/professionLaw.js';
import { ALCHEMY_RANK_XP } from '../../src/net/alchemyRanks.js';
import { craftCapSql } from '../../server-account/src/professions.js';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const MIGRATIONS = readdirSync(new URL('../../server-account/migrations', import.meta.url)).filter((f) => f.endsWith('.sql')).sort();

test('Alchemy is the eleventh track, a craft of its own between Provisioning and Enchanting', () => {
  assert.equal(PROFESSIONS.length, 11);
  assert.deepEqual(PROFESSIONS.filter((p) => p.kind === 'crafting').map((p) => p.id), ['smithing', 'building', 'outfitting', 'provisioning', 'alchemy', 'enchanting']);
  assert.equal(trackOf('alchemy'), 'alchemy');
  assert.deepEqual(disciplinesOf('provisioning'), ['cooking']);
  assert.deepEqual(disciplinesOf('alchemy'), ['alchemy']);
  assert.equal(CRAFTS_ABOVE_JOURNEYMAN, 3);
});

test("Provisioning offers Cooking's choices alone; Alchemy offers its own, three at 100, each one chosen", () => {
  assert.deepEqual(SPECIALISATIONS.provisioning[50].map((s) => s.id), ['cook', 'field-cook']);
  assert.deepEqual(SPECIALISATIONS.provisioning[100].map((s) => s.id), ['chef', 'provisioner']);
  assert.deepEqual(SPECIALISATIONS.alchemy[50].map((s) => s.id), ['brewer', 'distiller']);
  assert.deepEqual(SPECIALISATIONS.alchemy[100].map((s) => s.id), ['master-alchemist', 'transmuter', 'frugal']);
  assert.equal(specOk('provisioning', 50, 'brewer'), false, "Provisioning no longer takes Alchemy's choice");
  assert.equal(specOk('alchemy', 100, 'transmuter'), true);
  assert.equal(specOk('alchemy', 100, 'frugal'), true, 'Frugal is chosen, since the Potion Maker spends ingredients');
});

test('each track reads its own curve: Alchemy its table, every other 10 x rank²', () => {
  for (const rank of [0, 25, 50, 51, 93, 100]) {
    assert.equal(trackXpForRank('alchemy', rank), ALCHEMY_RANK_XP[rank]);
    assert.equal(trackXpForRank('provisioning', rank), xpForRank(rank));
  }
  assert.equal(trackRankOfXp('alchemy', 5000), 50);
  assert.equal(trackRankOfXp('provisioning', 5000), 22);
  assert.equal(trackRankOfXp('cooking', 25000), 50, "a discipline reads its craft's curve");
});

test("the crafter's limit holds a fourth craft at 50, one XP short of rank 51 on that craft's own curve", () => {
  const three = { smithing: 60, building: 55, outfitting: 51 };
  assert.equal(craftXpCap('alchemy', three, ['alchemy']), ALCHEMY_RANK_XP[51] - 1);
  assert.equal(craftXpCap('enchanting', three, ['enchanting']), xpForRank(51) - 1);
  assert.equal(craftXpCap('alchemy', { smithing: 60, building: 55 }, ['alchemy']), PROF_XP_MAX, 'two past leaves room for a third');
  assert.equal(craftXpCap('alchemy', { smithing: 60, building: 55 }), ALCHEMY_RANK_XP[51] - 1, 'held on its own curve until its player specializes in it');
  // Alchemy past Journeyman on its own curve counts toward a fourth craft's limit
  const limit = craftLimitOf(
    [{ profession: 'alchemy', xp: ALCHEMY_RANK_XP[51] }, { profession: 'smithing', xp: xpForRank(60) }, { profession: 'building', xp: xpForRank(52) }, { profession: 'enchanting', xp: 100 }],
    'enchanting',
  );
  assert.deepEqual(limit.by, ['smithing', 'building', 'alchemy']);
  assert.equal(limit.cap, xpForRank(51) - 1);
});

test("the service's limit in SQL agrees with the law over Alchemy's curve", () => {
  const db = new DatabaseSync(':memory:');
  db.exec('CREATE TABLE prof_tracks (player TEXT, char_id TEXT, profession TEXT, xp INTEGER)');
  db.exec('CREATE TABLE prof_places (player TEXT, char_id TEXT, profession TEXT, at INTEGER)');
  for (const craft of ['enchanting', 'alchemy']) db.prepare("INSERT INTO prof_places VALUES ('a', 'c', ?, 0)").run(craft);
  const put = db.prepare('INSERT INTO prof_tracks VALUES (?, ?, ?, ?)');
  const capOf = (profession) => db.prepare(`SELECT ${craftCapSql("'a'", "'c'", profession)} AS cap`).get().cap;
  put.run('a', 'c', 'smithing', xpForRank(60));
  put.run('a', 'c', 'building', xpForRank(51));
  put.run('a', 'c', 'alchemy', ALCHEMY_RANK_XP[51] - 1);
  assert.equal(capOf('enchanting'), PROF_XP_MAX, "Alchemy one short of its rank 51 is not past Journeyman");
  db.prepare("UPDATE prof_tracks SET xp = ? WHERE profession = 'alchemy'").run(ALCHEMY_RANK_XP[51]);
  assert.equal(capOf('enchanting'), xpForRank(51) - 1, 'at its own rank 51 it is, though 778 XP is rank 8 on the shared curve');
  put.run('a', 'c', 'outfitting', xpForRank(70));
  db.prepare("UPDATE prof_tracks SET xp = 0 WHERE profession = 'alchemy'").run();
  assert.equal(capOf('alchemy'), ALCHEMY_RANK_XP[51] - 1, "Alchemy held at its own rank 51's XP, one short");
});

/** Every migration before 0244 applied, `rows` written as Provisioning stood, then 0244: the tracks as it leaves them. */
function split(rows) {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = OFF');
  for (const f of MIGRATIONS.filter((m) => m < '0244')) db.exec(src(`server-account/migrations/${f}`));
  const put = db.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, respec_rank, respec_to, respec_at, spec50_at, spec100_at, free_respec, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1)');
  for (const r of rows) put.run('a', r.c, r.prof ?? 'provisioning', r.xp ?? 0, r.s50 ?? null, r.s100 ?? null, r.rr ?? null, r.rt ?? null, r.ra ?? null, r.s50at ?? null, r.s100at ?? null, r.free ?? 0);
  db.exec(src('server-account/migrations/0244_alchemy_track.sql'));
  const out = {};
  for (const t of db.prepare('SELECT * FROM prof_tracks ORDER BY char_id, profession').all()) {
    out[`${t.char_id}|${t.profession}`] = { xp: t.xp, s50: t.spec50, s100: t.spec100, rr: t.respec_rank, rt: t.respec_to, ra: t.respec_at, s50at: t.spec50_at, s100at: t.spec100_at, free: t.free_respec };
  }
  return out;
}

test("0244: Provisioning keeps its XP and Cooking's choices; Alchemy's come off it, trial and all, and no Alchemy track stands", () => {
  const out = split([
    { c: 'cook', xp: 40000, s50: 'cook', s100: null, s50at: 7 },
    { c: 'brewer', xp: 90000, s50: 'brewer', s100: 'master-alchemist', s50at: 5, s100at: 6 },
    { c: 'mixed', xp: 100000, s50: 'distiller', s100: 'chef' },
    { c: 'stray', prof: 'alchemy', xp: 30000, s50: 'brewer' },
    { c: 'smith', prof: 'smithing', xp: 50000, s50: 'weaponsmith' },
  ]);
  assert.deepEqual(out['cook|provisioning'], { xp: 40000, s50: 'cook', s100: null, rr: null, rt: null, ra: null, s50at: 7, s100at: null, free: 0 });
  assert.deepEqual(out['brewer|provisioning'], { xp: 90000, s50: null, s100: null, rr: null, rt: null, ra: null, s50at: null, s100at: null, free: 0 });
  assert.deepEqual(out['mixed|provisioning'], { xp: 100000, s50: null, s100: 'chef', rr: null, rt: null, ra: null, s50at: null, s100at: null, free: 0 });
  assert.equal(out['stray|alchemy'], undefined, 'a stray Alchemy row carries nothing over');
  assert.equal(out['smith|smithing'].s50, 'weaponsmith', 'the other tracks untouched');
  assert.equal(Object.keys(out).filter((k) => k.endsWith('|alchemy')).length, 0, 'only a Transmuter starts with an Alchemy track');
});

test('0244: a Transmuter keeps transmuting on a new Alchemy track at 0, free to change once at 100; a change to it counts, a change away does not', () => {
  const out = split([
    { c: 'tm', xp: 100000, s50: 'cook', s100: 'transmuter' },
    { c: 'tm-by-change', xp: 100000, s100: 'chef', rr: 100, rt: 'transmuter', ra: 50 },
    { c: 'left-tm', xp: 100000, s100: 'transmuter', rr: 100, rt: 'chef', ra: 50 },
  ]);
  assert.deepEqual(out['tm|alchemy'], { xp: 0, s50: null, s100: 'transmuter', rr: null, rt: null, ra: null, s50at: null, s100at: null, free: 2 });
  assert.deepEqual(out['tm|provisioning'], { xp: 100000, s50: 'cook', s100: null, rr: null, rt: null, ra: null, s50at: null, s100at: null, free: 0 });
  assert.equal(out['tm-by-change|alchemy'].s100, 'transmuter');
  assert.deepEqual(out['tm-by-change|provisioning'], { xp: 100000, s50: null, s100: 'chef', rr: null, rt: null, ra: 50, s50at: null, s100at: null, free: 2 });
  assert.equal(out['left-tm|alchemy'], undefined, 'one who changed to Chef is not a Transmuter');
  assert.equal(out['left-tm|provisioning'].s100, null, 'the Transmuter under the change comes off');
  assert.equal(out['left-tm|provisioning'].rt, 'chef', 'the change to Chef stands');
});

test("0244: a change written for Alchemy's choice is dropped, its lock kept; falling back to a Cooking choice makes the rank free once", () => {
  const out = split([
    { c: 'to-brewer', xp: 30000, s50: 'cook', rr: 50, rt: 'brewer', ra: 99, free: 0 },
    { c: 'to-distiller-bare', xp: 30000, s50: 'brewer', rr: 50, rt: 'distiller', ra: 99 },
  ]);
  assert.deepEqual(out['to-brewer|provisioning'], { xp: 30000, s50: 'cook', s100: null, rr: null, rt: null, ra: 99, s50at: null, s100at: null, free: 1 });
  assert.deepEqual(out['to-distiller-bare|provisioning'], { xp: 30000, s50: null, s100: null, rr: null, rt: null, ra: 99, s50at: null, s100at: null, free: 0 });
});

/** Every migration before 0245 applied, `rows` written as the crafting writs stood, then 0245: the table it leaves. */
function writs(rows) {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = OFF');
  for (const f of MIGRATIONS.filter((m) => m < '0245')) db.exec(src(`server-account/migrations/${f}`));
  const put = db.prepare(`INSERT INTO craft_writs (id, player, owner, day, slot, product, faction, tier, qty, pay, xp, renown, track,
    expires_at, filled_at, filled_char, xp_given, goods, rid, n) VALUES (?, 'a', 'c1', 20383, ?, ?, 33, 1, 4, 32, 64, 48, ?, 99, ?, ?, ?, ?, ?, ?)`);
  for (const r of rows) put.run(r.id, r.slot, r.product, r.track, r.filled ?? null, r.filled ? 'c2' : null, r.filled ? 64 : null, r.goods ?? null, r.rid ?? null, r.n ?? null);
  const before = db.prepare('SELECT * FROM craft_writs ORDER BY id').all();
  db.exec(src('server-account/migrations/0245_alchemy_writs.sql'));
  return { db, before, after: db.prepare('SELECT * FROM craft_writs ORDER BY id').all() };
}

test("0245: a potion writ still open moves to Alchemy; a filled one keeps the track it paid, and every other column stands", () => {
  const { before, after } = writs([
    { id: 'open-potion', slot: 0, product: 'potion:healing', track: 'provisioning', n: 'x1' },
    { id: 'filled-potion', slot: 1, product: 'potion:stamina', track: 'provisioning', filled: 500, goods: '["a"]', rid: 'r1' },
    { id: 'open-dish', slot: 2, product: 'dish:stew', track: 'provisioning' },
  ]);
  assert.deepEqual(after.map((r) => [r.id, r.track]), [['filled-potion', 'provisioning'], ['open-dish', 'provisioning'], ['open-potion', 'alchemy']]);
  assert.deepEqual(after.map((r) => ({ ...r, track: null })), before.map((r) => ({ ...r, track: null })), 'nothing else moves');
});

test('0245: the rebuilt table takes an Alchemy writ, refuses a track no craft is, and keeps its four indexes and its one writ a slot', () => {
  const { db } = writs([{ id: 'kit', slot: 2, product: 'kit:iron', track: 'smithing' }]);
  const put = db.prepare(`INSERT INTO craft_writs (id, player, owner, day, slot, product, faction, tier, qty, pay, xp, renown, track, expires_at)
    VALUES (?, 'a', 'c1', ?, ?, 'potion:healing', 33, 1, 4, 32, 64, 48, ?, 99)`);
  put.run('new', 20384, 0, 'alchemy');
  assert.throws(() => put.run('bad', 20384, 1, 'cooking'), /CHECK/);
  assert.throws(() => put.run('twice', 20384, 0, 'alchemy'), /UNIQUE/);
  const indexes = db.prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'craft_writs' AND name LIKE 'idx_%' ORDER BY name").all().map((r) => r.name);
  assert.deepEqual(indexes, ['idx_craft_writs_day', 'idx_craft_writs_open', 'idx_craft_writs_rid', 'idx_craft_writs_taken']);
  assert.equal(db.prepare("SELECT COUNT(*) AS n FROM sqlite_master WHERE name = 'craft_writs_new'").get().n, 0, 'the copy renamed, none left over');
});
