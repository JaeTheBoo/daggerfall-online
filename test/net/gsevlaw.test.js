// The game server's signed events for the homes (src/net/gsEvLaw.js): sealed with the grant key under their own
// version and the environment, opened by the relay's door with the public half.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  sealGsEvs,
  openGsEvs,
  gsEvValid,
  gsEvBatchValid,
  GS_EV_V,
  GS_EV_BATCH_MAX,
  GS_EV_AGE_MAX_MS,
} from '../../src/net/gsEvLaw.js';
import { sealGsGrants } from '../../src/net/gsGrantLaw.js';

const { subtle } = globalThis.crypto;
const CI = 'r0123456789abcdef0123';
const P = '00112233445566ff';
const NOW = 1_800_000_000_000;
const pair = () => subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']);
const evs = () => [
  { s: 1, ci: CI, k: 'loot', gold: 25 },
  { s: 2, ci: CI, k: 'use', u: { 29: 3, 34: 3 } },
  { s: 5, ci: CI, k: 'kill', t: 7, l: 3 },
];

test('gs events: a batch sealed with the grant key opens with its public half', async () => {
  const k = await pair();
  const sealed = await sealGsEvs(evs(), k.privateKey, { subtle, nowMs: NOW, producer: P, audience: 'beta' });
  assert.ok(sealed);
  const r = await openGsEvs(sealed.body, sealed.sig, k.publicKey, { subtle, nowMs: NOW + 5000, audience: 'beta' });
  assert.equal(r.ok, true);
  assert.deepEqual(r.batch, { v: GS_EV_V, at: NOW, p: P, evs: evs() });
});

test('gs events: another environment, another key, a stale batch or a changed body opens nothing', async () => {
  const k = await pair();
  const other = await pair();
  const sealed = await sealGsEvs(evs(), k.privateKey, { subtle, nowMs: NOW, producer: P, audience: 'beta' });
  const open = (body, sig, key, o = {}) => openGsEvs(body, sig, key, { subtle, nowMs: NOW, audience: 'beta', ...o });
  assert.equal((await open(sealed.body, sealed.sig, k.publicKey, { audience: 'live' })).error, 'gs-signature');
  assert.equal((await open(sealed.body, sealed.sig, other.publicKey)).error, 'gs-signature');
  assert.equal((await open(sealed.body, sealed.sig, k.publicKey, { nowMs: NOW + GS_EV_AGE_MAX_MS + 1 })).error, 'gs-stale');
  const changed = new TextEncoder().encode(new TextDecoder().decode(sealed.body).replace('"gold":25', '"gold":95'));
  assert.equal((await open(changed, sealed.sig, k.publicKey)).error, 'gs-signature');
  assert.equal((await open(sealed.body, sealed.sig, null)).error, 'gs-closed');
  assert.equal((await open(sealed.body, 'short', k.publicKey)).error, 'gs-signature');
});

test('gs events: a grant batch signed with the same key does not pass for events', async () => {
  const k = await pair();
  const grant = {
    uid: '0123456789abcdef',
    account: 'a0123456789abcdef0123',
    ci: CI,
    room: 'dungeon:1:2',
    canon: 'box:a1',
    g: 0,
    p: 0,
    bonus: false,
    item: null,
    gold: 30,
    worth: 30,
    at: NOW,
  };
  const g = await sealGsGrants([grant], k.privateKey, { subtle, nowMs: NOW, audience: 'beta' });
  assert.ok(g);
  assert.equal((await openGsEvs(g.body, g.sig, k.publicKey, { subtle, nowMs: NOW, audience: 'beta' })).error, 'gs-signature');
});

test('gs events: a batch\'s sequences rise, its producer is named, and each event is one', async () => {
  const k = await pair();
  const seal = (list, o = {}) => sealGsEvs(list, k.privateKey, { subtle, nowMs: NOW, producer: P, audience: 'beta', ...o });
  assert.equal(await seal([evs()[1], evs()[0]]), null, 'out of order');
  assert.equal(await seal([evs()[0], { ...evs()[1], s: 1 }]), null, 'a sequence twice');
  assert.equal(await seal(evs(), { producer: 'Not-A-Name' }), null);
  assert.equal(await seal([]), null);
  assert.equal(await seal(Array.from({ length: GS_EV_BATCH_MAX + 1 }, (_, i) => ({ s: i + 1, ci: CI, k: 'death' }))), null);
  assert.equal(await seal([{ s: 1, ci: 'nobody', k: 'death' }]), null);
  assert.equal(await seal(evs(), { audience: 'Beta Two' }), null);
  assert.equal(gsEvValid({ s: 0, ci: CI, k: 'death' }), false);
  assert.equal(gsEvValid({ s: 3, ci: CI, k: 'loot', gold: 0 }), false);
  assert.equal(gsEvBatchValid({ v: GS_EV_V, at: NOW, p: P, evs: evs() }), true);
});
