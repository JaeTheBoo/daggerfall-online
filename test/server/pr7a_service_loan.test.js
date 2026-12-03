// A realm character's open loan (server-account/src/estateLoan.js): a character that owes the bank is not deleted, and a
// fallen's estate pays its loan before its heir takes a share. Driven through the real Worker over the real migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { freshSave, layRecord, recordOf } from '../realmSeat.mjs';
import { loanOwedOf, estateLoanOf, estateAfterLoansOf } from '../../server-account/src/estateLoan.js';
import { estateOf } from '../../src/systems/legacy/family.js';
import { REALM_EMPIRE_ACCOUNT, REALM_LETTER_TEMPLATE } from '../../src/net/realm/realmGoldLaw.js';

// a region past the Iliac Bay: the realm's banks are Tamriel's, 0..70
const FAR = 65;
const accounts = (/** @type {Record<number, object>} */ at) => {
  const out = [];
  for (const [i, a] of Object.entries(at)) out[Number(i)] = { regionIndex: Number(i), accountGold: 0, loanTotal: 0, loanDueDate: 0, hasDefaulted: false, ...a };
  return out;
};
const letter = (uid, value) => ({ uid, group: 'MiscItems', templateIndex: REALM_LETTER_TEMPLATE, value, name: 'Letter of Credit' });

test('estate loan: the loan is paid from the banks, then the coin, then the letters, and the rest written off', () => {
  const save = {
    goldPieces: 250,
    bankAccounts: accounts({ 3: { accountGold: 100 }, [REALM_EMPIRE_ACCOUNT]: { accountGold: 300 }, [FAR]: { accountGold: 200, loanTotal: 1000 } }),
    items: [letter('a', 200), letter('b', 200)],
  };
  assert.equal(loanOwedOf(save), 1000);
  assert.deepEqual(estateLoanOf(save), { owed: 1000, paid: 1000, writtenOff: 0, coin: 0, letters: 250 }, 'banks 600, coin 250, letters 150');
  const short = { goldPieces: 200, bankAccounts: accounts({ [FAR]: { accountGold: 100, loanTotal: 5000 } }), items: [letter('a', 300)] };
  assert.deepEqual(estateLoanOf(short), { owed: 5000, paid: 600, writtenOff: 4400, coin: 0, letters: 0 }, 'what nothing pays is written off');
  const bankOnly = { goldPieces: 800, bankAccounts: accounts({ [REALM_EMPIRE_ACCOUNT]: { accountGold: 900, loanTotal: 500 } }), items: [] };
  assert.deepEqual(estateLoanOf(bankOnly), { owed: 500, paid: 500, writtenOff: 0, coin: 800, letters: 0 }, 'a bank that covers it leaves the purse whole');
  assert.equal(save.goldPieces, 250, 'the save is measured, never changed');
});

test('estate loan: with no loan the estate is the family law\'s own share of the purse', () => {
  for (const gold of [0, 1, 399, 4000, 39_600, 40_000, 100_000]) {
    assert.equal(estateAfterLoansOf({ goldPieces: gold, bankAccounts: accounts({ [FAR]: { accountGold: 50 } }) }), estateOf(gold), `${gold} gold`);
  }
  assert.equal(estateAfterLoansOf({ goldPieces: 8000, bankAccounts: accounts({ [FAR]: { loanTotal: 6000 } }) }), 500, 'a quarter of the 2,000 left');
  assert.equal(estateAfterLoansOf(null), 0);
});

test('realm delete: a character with an open loan is refused until it is repaid - a loan past the Bay too', async () => {
  const S = await standService();
  const a = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', bankAccounts: accounts({ [FAR]: { loanTotal: 400 } }) }) });
  const refused = await S.call('/v1/realm/delete', { id: a.character }, a.secret);
  assert.deepEqual([refused.status, refused.body.error], [409, 'loan']);
  layRecord(S.env, a.character, freshSave({ name: 'Aldric', bankAccounts: accounts({ [REALM_EMPIRE_ACCOUNT]: { loanTotal: 1 } }) }));
  assert.equal((await S.call('/v1/realm/delete', { id: a.character }, a.secret)).body.error, 'loan', 'the Empire\'s own account');
  layRecord(S.env, a.character, freshSave({ name: 'Aldric', bankAccounts: accounts({ [REALM_EMPIRE_ACCOUNT]: { accountGold: 500 }, [FAR]: { accountGold: 10 } }) }));
  const gone = await S.call('/v1/realm/delete', { id: a.character }, a.secret);
  assert.equal(gone.status, 200, 'repaid, it goes');
  assert.equal(S.env.DB._raw.prepare('SELECT 1 AS x FROM realm_characters WHERE id = ?').get(a.character), undefined);
});

const FAM = 'fam-k1x2y3-abc123';
const line = (rev, people, extra = {}) => ({ v: 1, id: FAM, surname: 'Hlaalu', model: 'bloodline', rev, people, ...extra });

/** A line whose member 1 is played online, fell, and left `save` as its record. */
async function fallen(save) {
  const S = await standService();
  const g = await S.guest();
  const call = (path, body) => S.call(path, body, g.secret);
  assert.equal((await call('/v1/realm/lineage', { id: FAM, record: line(1, [{ id: 1 }, { id: 2 }]) })).status, 200);
  const a = (await call('/v1/realm/create', { name: 'Ysolde Hlaalu', lineage: FAM, person: 1 })).body;
  const put = await S.fetch(`https://accounts.invalid/v1/realm/${a.id}/data`, {
    method: 'PUT', body: JSON.stringify(freshSave({ characterId: a.id })), headers: { authorization: `Bearer ${g.secret}`, 'x-realm-lease': a.lease, 'x-realm-seq': '1' },
  });
  assert.equal(put.status, 200);
  layRecord(S.env, a.id, save);
  assert.equal((await call('/v1/realm/die', { id: a.id, lease: a.lease })).status, 200);
  const stored = () => JSON.parse(S.env.DB._raw.prepare('SELECT record FROM lineages WHERE id = ?').get(FAM).record);
  return { S, call, a, stored };
}
const died = { at: 5, cause: 'fell' };

test('estate loan: a fall\'s estate is held to what the record leaves once its loan is paid, and the heir gets no more', async () => {
  const { call, stored, S, a } = await fallen(freshSave({ goldPieces: 8000, bankAccounts: accounts({ [FAR]: { loanTotal: 6000 } }) }));
  const fall = await call('/v1/realm/lineage', {
    id: FAM, base: 1, record: line(2, [{ id: 1, died }, { id: 2 }], { pending: { fallenId: 1, at: 5, estate: estateOf(8000), bequest: [] } }),
  });
  assert.deepEqual(fall.body, { ok: true, rev: 2, estate: 500 }, 'written down to the quarter of what the loan left, and said');
  assert.equal(stored().pending.estate, 500);
  // the device that never heard the answer settles its own copy's 2,000 on the heir
  const settled = await call('/v1/realm/lineage', { id: FAM, base: 2, record: line(3, [{ id: 1, died }, { id: 2, estate: 2000 }]) });
  assert.deepEqual(settled.body, { ok: true, rev: 3, estate: 500 });
  assert.equal(stored().people[1].estate, 500, 'the heir is paid what the stored fall held');
  assert.equal(recordOf(S.env, a.id).bankAccounts[FAR].loanTotal, 6000, 'the record itself is read, never written');
});

test('estate loan: an heir settling a fall stored before the hold gets no more than the record leaves', async () => {
  const { call, stored, S } = await fallen(freshSave({ goldPieces: 8000, bankAccounts: accounts({ [FAR]: { loanTotal: 6000 } }) }));
  const old = line(2, [{ id: 1, died }, { id: 2, estate: 100 }], { pending: { fallenId: 1, at: 5, estate: 2000, bequest: [] } });
  S.env.DB._raw.prepare('UPDATE lineages SET record = ?, rev = 2 WHERE id = ?').run(JSON.stringify(old), FAM);
  const settled = await call('/v1/realm/lineage', { id: FAM, base: 2, record: line(3, [{ id: 1, died }, { id: 2, estate: 2100 }]) });
  assert.deepEqual(settled.body, { ok: true, rev: 3, estate: 500 });
  assert.equal(stored().people[1].estate, 600, 'what the heir held before, and the 500 the fall leaves');
});

test('estate loan: with no loan the estate stands as the device sent it, and an estate past the law is still refused', async () => {
  const { call, stored } = await fallen(freshSave({ goldPieces: 8000, bankAccounts: accounts({ [FAR]: { accountGold: 300 } }) }));
  const past = await call('/v1/realm/lineage', {
    id: FAM, base: 1, record: line(2, [{ id: 1, died }, { id: 2 }], { pending: { fallenId: 1, at: 5, estate: 99_999, bequest: [] } }),
  });
  assert.deepEqual([past.status, past.body.error, past.body.why], [400, 'lineage-law', 'estate'], 'the law refuses it whole');
  const fall = await call('/v1/realm/lineage', {
    id: FAM, base: 1, record: line(2, [{ id: 1, died }, { id: 2 }], { pending: { fallenId: 1, at: 5, estate: 2000, bequest: [] } }),
  });
  assert.deepEqual(fall.body, { ok: true, rev: 2 }, 'nothing held, nothing said');
  const settled = await call('/v1/realm/lineage', { id: FAM, base: 2, record: line(3, [{ id: 1, died }, { id: 2, estate: 2000 }]) });
  assert.deepEqual(settled.body, { ok: true, rev: 3 });
  assert.equal(stored().people[1].estate, 2000);
});
