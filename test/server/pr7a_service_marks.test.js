// @ts-check
// Marks sold at the Bank through a realm record: the record takes the gold in the same batch as the burn, asked first
// as every realm act is. Through a home the bank's accounts are the server's, so the gold stands after a checkpoint;
// a replayed sale pays once, and the page's account is credited as the act lands, never on a repeat.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, sessionStorageOf, T0 } from '../accountDb.mjs';
import { seatRealm, recordOf, realmActOver } from '../realmSeat.mjs';
import { accountMarks, SESSION_KEY } from '../../src/net/accountClient.js';
import { createMarksBook, MARKS_TEXT, MARKS_PENDING_KEY } from '../../src/net/marksBook.js';
import { mergeServerFields, serverFieldsOf } from '../../src/net/realm/saveOwners.js';
import { REALM_EMPIRE_ACCOUNT } from '../../src/net/realm/realmGoldLaw.js';
import { createBankAccounts } from '../../src/systems/banking.js';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
/** A bank past the Iliac Bay. */
const FAR = 65;
const jsonStore = () => {
  const m = new Map();
  return { get: (k) => m.get(k), set: (k, v) => (v == null ? m.delete(k) : m.set(k, v)), _m: m };
};

/** Anna's account, 1,000 Marks, playing a realm character whose record holds 500 gold in the Empire's account. */
async function stood(t) {
  t.mock.method(Date, 'now', () => T0 * 1000);
  const S = await standService({ MARKS_OPEN: 'on' });
  const a = await S.registered('Anna');
  S.seedMarks(a, 1000);
  const accounts = createBankAccounts(71);
  accounts[REALM_EMPIRE_ACCOUNT].accountGold = 500;
  const R = await seatRealm(S.env, a.secret, 'Anna', { name: 'Anna', level: 5, goldPieces: 100, items: [], bankAccounts: accounts });
  const sell = (marks, rid, body = {}) => S.call('/v1/marks/exchange', { marks, rid, character: R.id, realm: R.at(), region: FAR, ...body }, a.secret);
  const empire = () => recordOf(S.env, R.id).bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold;
  const marks = () => S.env.DB._raw.prepare('SELECT balance FROM marks WHERE account = ?').get(a.id).balance;
  return { S, a, R, sell, empire, marks };
}

test('the service: the record takes the gold with the burn, one sequence on, and the gold stands after a checkpoint (mutants: the record unpaid; the burn unguarded)', async (t) => {
  const { R, sell, empire, marks, S } = await stood(t);
  const before = recordOf(S.env, R.id);
  const seq = R.at().seq;
  const r = await sell(100, 'sale-000001');
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.gold, r.body.balance, r.body.realm.seq], [800, 900, seq + 1]);
  assert.equal(empire(), 1300, 'into the Empire\'s account');
  assert.equal(R.at().seq, seq + 1);
  // a checkpoint keeps the server's accounts: the page's copy from before the sale cannot take the gold back
  const kept = mergeServerFields(serverFieldsOf(recordOf(S.env, R.id)), before).save;
  assert.equal(/** @type {any} */ (kept).bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold, 1300);
  // more than held: nothing burnt, nothing paid
  const short = await sell(1000, 'sale-000002');
  assert.equal(short.status, 400, 'more than a day\'s');
  const over = await sell(250, 'sale-000003');
  assert.deepEqual([over.status, over.body.error], [409, 'marks-bank-cap']);
  assert.deepEqual([empire(), marks(), R.at().seq], [1300, 900, seq + 1], 'the record and the Marks unmoved');
});

test('the service: a replayed sale pays once - asked again it is a repeat, and at its old sequence it says where the record stands (mutants: the record asked after the line)', async (t) => {
  const { R, sell, empire, marks } = await stood(t);
  const old = R.at();
  assert.equal((await sell(50, 'sale-000010')).status, 200);
  const again = await sell(50, 'sale-000010');
  assert.deepEqual([again.status, again.body.repeat, again.body.realm], [200, true, undefined]);
  const stale = await sell(50, 'sale-000010', { realm: old });
  assert.deepEqual([stale.status, stale.body.error, stale.body.seq], [409, 'seq', old.seq + 1], 'the act landed: one sequence on');
  assert.deepEqual([empire(), marks(), R.at().seq], [900, 950, old.seq + 1], 'paid once');
  const bad = await sell(10, 'sale-000011', { region: 71 });
  assert.deepEqual([bad.status, bad.body.error], [400, 'bad-region']);
});

test('the page: through a realm record the sale is the record\'s act - the host credits as it lands, never on a repeat; a lost answer keeps the sale (mutants: the credit on a repeat; the sale asked without the record)', async (t) => {
  const { S, a, R, empire } = await stood(t);
  const store = jsonStore();
  const door = accountMarks({ fetch: S.fetch, storage: sessionStorageOf(SESSION_KEY, a) });
  const realm = realmActOver(() => R.at());
  const book = createMarksBook({ door, store, character: () => R.id, realm });
  const paid = [];
  const credit = (gold, region) => paid.push([gold, region]);
  const r = await book.sell(100, credit, FAR);
  assert.deepEqual([r.ok, r.gold, r.text], [true, 800, MARKS_TEXT.sold(100, 800)]);
  assert.deepEqual(paid, [[800, FAR]], 'credited once, as the act landed');
  assert.equal(empire(), 1300, 'and the record holds it');
  assert.equal(realm.acts, 1);
  // a sale whose answer was lost is kept, then settled: the service answers it as a repeat, and nothing is paid twice
  const dark = createMarksBook({ door: { ...door, exchange: async (...x) => { await door.exchange(...x); return { ok: false, error: 'offline' }; } }, store, character: () => R.id, realm });
  assert.equal((await dark.sell(50, credit, FAR)).text, MARKS_TEXT.kept);
  assert.equal(store.get(MARKS_PENDING_KEY)[`${a.id}|${R.id}`].lent, true, 'kept as a record\'s sale');
  assert.equal(empire(), 1700, 'the record took it as the burn landed');
  assert.equal(await book.settle(credit), MARKS_TEXT.settled(50, 400));
  assert.deepEqual(paid, [[800, FAR]], 'the repeat pays nothing on the page');
  assert.equal(store._m.has(MARKS_PENDING_KEY), false);
});

test('the page: with no record a sale is credited on the service\'s word, but a kept record\'s sale is never paid again', async (t) => {
  const { S, a, R } = await stood(t);
  const store = jsonStore();
  const door = accountMarks({ fetch: S.fetch, storage: sessionStorageOf(SESSION_KEY, a) });
  const paid = [];
  const credit = (gold, region) => paid.push([gold, region]);
  const plain = createMarksBook({ door, store, character: () => R.id });
  assert.equal((await plain.sell(10, credit, 3)).gold, 80);
  assert.deepEqual(paid, [[80, 3]]);
  // a record's sale kept from a session with a home, settled where there is none
  const lent = createMarksBook({ door: { ...door, exchange: async (...x) => { await door.exchange(...x); return { ok: false, error: 'offline' }; } }, store, character: () => R.id, realm: realmActOver(() => R.at()) });
  await lent.sell(20, credit, FAR);
  assert.equal(await plain.settle(credit), MARKS_TEXT.settled(20, 160));
  assert.deepEqual(paid, [[80, 3]], 'the record took it: no second payment');
});

test('the host hands the book the realm\'s act', () => {
  assert.match(src('src/scenes/world.js'), /realm: realmSession \? \{ act: \(o\) => realmGoldAct\(\{ \.\.\.o, session: realmSession, checkpoint: \(\) => onlineCheckpoint\(\) \}\) \} : null,\s+\/\/ a sale the record takes with the burn/);
  const idx = src('server-account/src/index.js');
  assert.match(idx, /'\/v1\/marks\/exchange': \(\) => exchangeMarks\(\{ \.\.\.ctx, bucket: env\.SAVES \}, who\.player, env, body\),/);
  assert.match(idx, /if \(r\.error === 'seq'\) return json\(\{ error: 'seq', seq: r\.seq \}, 409, origin\);\s+\/\/ a sale through a home/);
});
