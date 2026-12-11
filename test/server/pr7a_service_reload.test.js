// An ask around a character's home (server-account/src/realm.js leaseRefusal): while a home holds a realm character, an
// act that names a lease the home did not lend comes from a page playing a record the home has moved on from, and is
// told 'reload'. An act under the home's lent lease passes, and a tab's lease that another tab replaced is still
// 'lease'. Driven through the real Worker over the real migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { leaseRefusal } from '../../server-account/src/realm.js';
import { standService } from '../accountDb.mjs';
import { freshSave, realmJoinAt, realmAt } from '../realmSeat.mjs';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH, VAULT_COMMIT_PATH } from '../../src/net/realm/vaultWire.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-pins';
const none = { items: [], gold: 0 };
const coin = { items: [], gold: 10 };

/** Aldric played in a tab, then checked out by his home: `tab` the lease his page held, `out` the home's checkout. */
async function stood() {
  _resetVaultKey();
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  S.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  const vault = async (path, body) => {
    const res = await worker.fetch(
      new Request(`https://accounts.invalid${path}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY },
        body: JSON.stringify(body),
      }),
      S.env,
    );
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const a = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', level: 9, goldPieces: 1_000_000 }) });
  const tab = a.at();
  const tok = (await S.call('/v1/auth/token', { character: a.character, home: true }, a.secret)).body.token;
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok, id: a.character })).body;
  assert.ok(out?.lease && out.lease !== tab.lease, 'the home holds him under its own lease');
  const lent = () => ({ ...realmAt(S.env, a.character), lease: out.lease });
  const stale = () => ({ ...realmAt(S.env, a.character), lease: tab.lease });
  return { S, a, vault, out, lent, stale };
}

test('reload: one word for the lease a home did not lend, and the old word where no home holds it', () => {
  assert.deepEqual(leaseRefusal({ lease: 'a'.repeat(32), lease_home: 1 }), { error: 'reload' });
  assert.deepEqual(leaseRefusal({ lease: 'a'.repeat(32), lease_home: 0 }), { error: 'lease' });
  assert.deepEqual(leaseRefusal({ lease: null, lease_home: 1 }), { error: 'lease' }, 'a home that let go holds nothing');
  assert.deepEqual(leaseRefusal(null), { error: 'lease' });
});

test('reload: a trade half around the home is told to reload, and its lent half waits', async () => {
  const { S, a, lent, stale } = await stood();
  const half = (at, sid) => S.call('/v1/realm/trade', { ...at, sid, give: coin, get: none, pick: [] }, a.secret);
  const around = await half(stale(), 'aroundhome1');
  assert.deepEqual([around.status, around.body.error], [409, 'reload']);
  assert.deepEqual((await half(lent(), 'lenthalf01')).body, { state: 'waiting' }, 'the home\'s lent lease passes');
});

test('reload: a fee-bearing act asked first (a home bought) is told to reload, and its lent ask lands', async () => {
  const { S, a, lent, stale } = await stood();
  const claim = (realm, buildingKey) =>
    S.call('/v1/homes/claim', { layout: null, mapId: 7, buildingKey, region: 17, price: 5000, character: a.character, realm }, a.secret);
  const around = await claim(stale(), 300);
  assert.deepEqual([around.status, around.body.error], [409, 'reload']);
  const bought = await claim(lent(), 300);
  assert.equal(bought.status, 200, JSON.stringify(bought.body));
});

test('reload: a gold act on the record itself (a sea bounty posted) is told to reload', async () => {
  const { S, a, stale } = await stood();
  const post = await S.call('/v1/sea/bounty/post', { character: a.character, realm: stale(), region: 19, target: 'r' + '0'.repeat(20), gold: 500, rid: 'rid-around-01' }, a.secret);
  assert.deepEqual([post.status, post.body.error], [409, 'reload']);
});

test('reload: a route with its own refusal list (the sky taken back) says reload with the same conflict', async () => {
  const { S, a, stale } = await stood();
  const respec = await S.call('/v1/firmament/respec', { character: a.character, rid: 'respec-around-1', realm: stale() }, a.secret);
  assert.deepEqual([respec.status, respec.body.error], [409, 'reload']);
});

test('reload: a tab whose lease another tab took is still told the lease is gone, and the vault\'s fence is still stale', async () => {
  const { S, a, vault, out } = await stood();
  const joined = await realmJoinAt(S.env, a.secret, a.character);
  const half = await S.call('/v1/realm/trade', { ...joined, lease: out.lease, sid: 'tabtook001', give: coin, get: none, pick: [] }, a.secret);
  assert.deepEqual([half.status, half.body.error], [409, 'lease'], 'a tab holds him, not a home');
  const commit = await vault(VAULT_COMMIT_PATH, {
    entries: [{ player: out.player, id: out.id, lease: out.lease, epoch: out.epoch, seq: joined.seq + 1, save: JSON.stringify(freshSave({ name: 'Aldric' })) }],
  });
  assert.equal(commit.body.results[0].error, 'stale', 'the home\'s commit after the tab took him');
});
