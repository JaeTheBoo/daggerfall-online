// The service's signed word on a work's goods (server-account/src/madeWords.js) goes to the character that asked for the
// work: the same request from another character of the account is answered with no word, for every kind of work. Driven
// through the real service over its real tables (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { realmJoinAt, seatRealm } from '../realmSeat.mjs';
import { madeWordOf } from '../../server-account/src/madeWords.js';
import { readMadeWord } from '../../src/net/realm/madeGrant.js';
import { reforgeEssence } from '../../src/net/temperLaw.js';

const WORKED_AT = 1_790_000_000;
const REFORGED_TIER = 'rare';

/** Each signed route, the table its request is kept in, and an answer that puts something in the pack or on a piece. */
const SIGNED_WORKS = Object.freeze([
  ['/v1/prof/brew', 'prof_brews', { potion: 'healing', count: 2, potent: 0 }],
  ['/v1/prof/mix', 'prof_mixes', { record: { e: [['restoreHealth', 1, 0]] }, made: 1, worth: 1 }],
  ['/v1/stores/withdraw', 'prof_withdrawals', { material: 'metal:iron', qty: 5 }],
  ['/v1/prof/harvest', 'node_harvests', { carry: true, material: 'metal:iron', qty: 1 }],
  ['/v1/prof/temper', 'prof_tempers', { recipe: 'longsword:steel', quality: 2 }],
  ['/v1/prof/reforge', 'prof_reforges', { tier: REFORGED_TIER, essence: reforgeEssence(REFORGED_TIER, 0), seed: 7 }],
]);

/** Lays a row in `table` with the `known` columns. A filler, outside the table's checks, is in each other one it needs. */
function layRow(raw, table, known) {
  const columns = raw.prepare(`PRAGMA table_info(${table})`).all();
  const row = { ...known };
  for (const { name, type, notnull, dflt_value: preset } of columns) {
    if (!(name in row) && notnull && preset === null) row[name] = type === 'TEXT' ? 'filler' : 1;
  }
  const names = Object.keys(row);
  raw.exec('PRAGMA ignore_check_constraints = ON');
  raw.prepare(`INSERT INTO ${table} (${names.join(', ')}) VALUES (${names.map(() => '?').join(', ')})`).run(...Object.values(row));
  raw.exec('PRAGMA ignore_check_constraints = OFF');
}

test('each work is signed for the character that asked for it, and for no other of the account', async () => {
  const s = await standService();
  const mac = await s.registered('Mac');
  const ctx = { db: s.env.DB, subtle: globalThis.crypto.subtle, nowS: WORKED_AT + 60 };
  for (const [index, [path, table, made]] of SIGNED_WORKS.entries()) {
    const rid = `made-word-${String(index).padStart(6, '0')}`;
    layRow(s.env.DB._raw, table, { player: mac.id, rid, char_id: 'char-asker', at: WORKED_AT });
    const wordFor = (character) => madeWordOf(ctx, s.env, mac, path, { character, rid }, { ok: true, ...made });

    const { mw } = await wordFor('char-asker');
    const claims = readMadeWord(mw);
    assert.deepEqual([claims?.h, claims?.i], ['char-asker', WORKED_AT], `${path}: its own character's word, at the work's time`);
    assert.deepEqual(await wordFor('char-other'), {}, `${path}: another character's request has no word`);
    assert.deepEqual(await wordFor('char-asker'), { mw }, `${path}: its own character hears the same word again`);
  }
});

test('a withdrawal asked again: its own character is answered the same word, another of the account none', async () => {
  const s = await standService({ PROFESSIONS_OPEN: 'on' });
  const mac = await s.seated('Mac');
  const drawn = { material: 'metal:iron', qty: 5, rid: 'made-word-withdrawal' };
  s.env.DB._raw
    .prepare("INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)")
    .run(mac.id, mac.character, drawn.material, drawn.qty);
  const taken = await s.call('/v1/stores/withdraw', { character: mac.character, ...drawn }, mac.secret);
  assert.equal(readMadeWord(taken.body.mw)?.h, mac.character, JSON.stringify(taken.body));

  const other = (await seatRealm(s.env, mac.secret, 'Alty')).id;
  await realmJoinAt(s.env, mac.secret, other);
  const elsewhere = await s.call('/v1/stores/withdraw', { character: other, ...drawn }, mac.secret);
  assert.deepEqual([elsewhere.status, elsewhere.body.mw], [200, undefined]);
  const again = await s.call('/v1/stores/withdraw', { character: mac.character, ...drawn }, mac.secret);
  assert.deepEqual([again.body.repeat, again.body.mw], [true, taken.body.mw]);
});
