// The seal on the game server's read of a seat's record (src/net/gsRecLaw.js): only a read sealed under GS_PASS_KEY,
// whole and fresh, names a seat, at a time held to the relay's clock.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sealGsRec, openGsRec, gsRecFieldsOk, GS_REC_STALE_MS } from '../../src/net/gsRecLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';

const CI = 'r0123456789abcdef0001';
const NOW = 1_800_000_000_000;
const read = (over = {}) => ({ ci: CI, s: 'acct-one', seat: '0123456789abcdef', at: NOW, ...over });

test('gs rec: a sealed read opens to its character, account, seat and time', async () => {
  const key = await importGsPassKey('ab'.repeat(32));
  const sig = await sealGsRec(key, read());
  assert.match(sig, /^[0-9a-f]{64}$/);
  assert.deepEqual(await openGsRec(key, read(), sig, NOW), { ci: CI, s: 'acct-one', n: '0123456789abcdef', at: NOW });
  assert.equal(await openGsRec(null, read(), sig, NOW), null, 'no key opens nothing');
  assert.equal(await openGsRec(await importGsPassKey('cd'.repeat(32)), read(), sig, NOW), null, 'another key');
  assert.equal(await openGsRec(key, read(), sig.toUpperCase(), NOW), null, 'a seal not in its form');
  assert.equal(await openGsRec(key, read(), undefined, NOW), null);
  for (const field of [{ ci: 'r0123456789abcdef0002' }, { s: 'acct-two' }, { seat: 'fedcba9876543210' }, { at: NOW - 1 }])
    assert.equal(await openGsRec(key, read(field), sig, NOW), null, `a seal over other fields: ${Object.keys(field)[0]}`);
  const short = read({ seat: '0123' });
  assert.equal(await openGsRec(key, short, await sealGsRec(key, short), NOW), null, 'a good seal over a seat that is none');
});

test('gs rec: a read past GS_REC_STALE_MS either way opens to nothing, and a time ahead is held to the relay', async () => {
  const key = await importGsPassKey('ab'.repeat(32));
  const sig = await sealGsRec(key, read());
  assert.equal(await openGsRec(key, read(), sig, NOW + GS_REC_STALE_MS + 1), null, 'too old');
  assert.equal(await openGsRec(key, read(), sig, NOW - GS_REC_STALE_MS - 1), null, 'too far ahead');
  assert.equal((await openGsRec(key, read(), sig, NOW + GS_REC_STALE_MS))?.at, NOW, 'an old read keeps its time');
  assert.equal((await openGsRec(key, read(), sig, NOW - 5000))?.at, NOW - 5000, 'a read ahead takes the relay time');
});

test('gs rec: the sealed fields are whole', () => {
  assert.equal(gsRecFieldsOk(read()), true);
  for (const bad of [{ ci: 'c1' }, { s: '' }, { s: 'x'.repeat(129) }, { s: 7 }, { seat: '0123' }, { at: 0 }, { at: 1.5 }, { at: '1' }])
    assert.equal(gsRecFieldsOk(read(bad)), false, JSON.stringify(bad));
  assert.equal(gsRecFieldsOk(null), false);
});
