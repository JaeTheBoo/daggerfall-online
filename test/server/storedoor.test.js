// The link between the game server and the database (src/net/gsStoreLaw.js, infra/accounts/node/storeDoor.mjs,
// game-server/src/live/remoteStore.js and characterHost.js charactersFromEnv): only the game server's signature opens
// the door, a character's rows are as new as its newest save, and the game server holds what it reads in memory.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { settingsOf } from '../../infra/accounts/node/settings.mjs';
import { hostEnv, listen } from '../../infra/accounts/node/host.mjs';
import { prepare } from '../../infra/accounts/node/serve.mjs';
import { STORE_LOAD_PATH, STORE_SAVE_PATH } from '../../infra/accounts/node/storeDoor.mjs';
import { sealGsStore, openGsStore, GS_STORE_SIG_HEADER, GS_STORE_AGE_MAX_MS } from '../../src/net/gsStoreLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { charactersFromEnv } from '../../game-server/src/live/characterHost.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { freshSave } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const dirs = [];
const tmp = () => {
  const d = mkdtempSync(join(tmpdir(), 'dfo-store-'));
  dirs.push(d);
  return d;
};
/** @type {(() => Promise<unknown>)[]} */
const stops = [];
after(async () => {
  for (const stop of stops) await stop();
  for (const d of dirs) rmSync(d, { recursive: true, force: true });
});

/** An Ed25519 pair as the game server and the service keep theirs: the private half PKCS8, the public half raw. */
async function pair() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  return {
    priv: Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64'),
    pub: Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url'),
  };
}

/** The account host on a fresh database, a registered player's realm character in it, and the game server's keys. */
async function stood({ writes = false } = {}) {
  const s = settingsOf({ ACCOUNT_DATA: tmp() });
  prepare(s);
  const identity = await pair();
  const gs = await pair();
  const vars = { ACCOUNT_VERSION: 'test1', ALLOWED_ORIGIN: '*', IDENTITY_PRIVATE_KEY: identity.priv, GS_GRANT_PUBLIC_KEY: gs.pub, GS_GRANT_AUDIENCE: 'beta', ...(writes ? { STORE_WRITES: 'on' } : {}) };
  const host = await listen(hostEnv(s, { vars }), { port: 0 });
  stops.push(() => host.stop());
  const base = `http://127.0.0.1:${host.port}`;
  const call = async (/** @type {string} */ path, /** @type {any} */ o = {}) => {
    const res = await fetch(`${base}${path}`, {
      method: o.method ?? 'POST',
      headers: { 'cf-connecting-ip': '203.0.113.7', ...(o.raw ? {} : { 'content-type': 'application/json' }), ...(o.secret ? { authorization: `Bearer ${o.secret}` } : {}), ...(o.headers ?? {}) },
      body: o.raw ?? JSON.stringify(o.body ?? {}),
    });
    return { status: res.status, json: await res.json().catch(() => null) };
  };
  const guest = await call('/v1/auth/guest', { body: { ...ACCEPTED } });
  const secret = guest.json.secret;
  await call('/v1/auth/register', { secret, body: { handle: 'Linky', password: 'a good long one', ...ACCEPTED } });
  const made = await call('/v1/realm/create', { secret, body: { name: 'Linky' } });
  const { id, lease } = made.json;
  /** The character's next save, as the page checkpoints one. */
  const checkpoint = (/** @type {number} */ seq, /** @type {Record<string, unknown>} */ more = {}) =>
    call(`/v1/realm/${id}/data`, { method: 'PUT', secret, raw: JSON.stringify(freshSave({ name: 'Linky', characterId: id, ...more })), headers: { 'x-realm-lease': lease, 'x-realm-seq': String(seq) } });
  assert.equal((await checkpoint(1)).status, 200);
  const key = await importReceiptKey(gs.priv, { subtle });
  /** A request to the door, signed as the game server signs one (or by `as`, at `at`, for `audience`). */
  const knock = async (/** @type {string} */ path, /** @type {Record<string, unknown>} */ what, { as = key, at = Date.now(), audience = 'beta', sign = true } = {}) => {
    const body = Buffer.from(JSON.stringify({ ...what, at }), 'utf8');
    const sig = sign ? await sealGsStore(body, as, { subtle, audience }) : null;
    const res = await fetch(`${base}${path}`, { method: 'POST', headers: { 'content-type': 'application/json', ...(sig ? { [GS_STORE_SIG_HEADER]: sig } : {}) }, body });
    return { status: res.status, json: await res.json().catch(() => null) };
  };
  return { s, base, id, player: guest.json.id, gs, key, knock, checkpoint };
}

test('the law: a request opens for the key and the realm it was signed for, while it is young', async () => {
  const a = await pair();
  const b = await pair();
  const priv = await importReceiptKey(a.priv, { subtle });
  const pub = await importPublicKeyB64(a.pub, { subtle });
  const body = Buffer.from(JSON.stringify({ id: 'r00000000000000000001', at: 1_000_000 }), 'utf8');
  const sig = await sealGsStore(body, priv, { subtle, audience: 'beta' });
  const open = (/** @type {any} */ o = {}) => openGsStore(o.body ?? body, o.sig ?? sig, o.pub ?? pub, { subtle, nowMs: o.now ?? 1_000_500, audience: o.audience ?? 'beta' });
  assert.deepEqual(await open(), { ok: true, asked: { id: 'r00000000000000000001', at: 1_000_000 } });
  assert.deepEqual(await open({ audience: 'live' }), { error: 'gs-signature' }, 'a request signed for the beta opens nothing on live');
  assert.deepEqual(await open({ body: Buffer.from(JSON.stringify({ id: 'r00000000000000000002', at: 1_000_000 })) }), { error: 'gs-signature' });
  assert.deepEqual(await open({ pub: await importPublicKeyB64(b.pub, { subtle }) }), { error: 'gs-signature' });
  assert.deepEqual(await open({ now: 1_000_000 + GS_STORE_AGE_MAX_MS + 1 }), { error: 'gs-stale' });
  assert.deepEqual(await open({ sig: 'not-a-signature' }), { error: 'gs-signature' });
  assert.deepEqual(await openGsStore(body, sig, null, { subtle, nowMs: 1_000_500, audience: 'beta' }), { error: 'gs-closed' });
  assert.equal(await sealGsStore(body, null, { subtle, audience: 'beta' }), null);
});

test('the door: only the game server opens it, and a character\'s rows are as new as its newest save', async () => {
  const { id, player, knock, checkpoint } = await stood();
  const other = await importReceiptKey((await pair()).priv, { subtle });
  for (const [what, o] of [['unsigned', { sign: false }], ['another key', { as: other }], ['another realm', { audience: 'live' }], ['an old request', { at: Date.now() - GS_STORE_AGE_MAX_MS - 5_000 }]]) {
    const r = await knock(STORE_LOAD_PATH, { id }, /** @type {any} */ (o));
    assert.deepEqual([r.status, r.json], [404, { error: 'not-found' }], `${what}: the door is not there`);
  }
  const first = await knock(STORE_LOAD_PATH, { id });
  assert.equal(first.status, 200);
  const c = first.json.character;
  assert.deepEqual([c.player, c.seq, c.name, c.level, c.gold], [player, 1, 'Linky', 1, 100]);
  assert.ok(c.parts.length > 0 && c.parts.every((/** @type {any} */ p) => typeof p.data === 'string' && p.sum));
  // the page saves again: the next read is that save
  assert.equal((await checkpoint(2, { goldPieces: 90 })).status, 200);
  const next = (await knock(STORE_LOAD_PATH, { id })).json.character;
  assert.deepEqual([next.seq, next.gold], [2, 90]);
  assert.deepEqual([(await knock(STORE_LOAD_PATH, { id: 'r00000000000000000000' })).json, (await knock(STORE_LOAD_PATH, { id: 'nonsense' })).status], [{ error: 'no-character' }, 400]);
  // while the page's saves are the truth, the door takes none
  const refused = await knock(STORE_SAVE_PATH, { id, base: 2, changes: { n: 3, cols: ['Linky', 1, 5] } });
  assert.deepEqual([refused.status, refused.json], [403, { error: 'store-read-only' }]);
  assert.equal((await knock(STORE_LOAD_PATH, { id })).json.character.gold, 90);
});

test('the game server reads who joins into its memory through the door, and a wrong key holds nobody', async () => {
  const { base, id, gs } = await stood();
  const lines = [];
  const env = { GS_CHARACTERS: 'load', GS_STORE_URL: base, GS_GRANT_KEY: gs.priv, GS_GRANT_AUDIENCE: 'beta', GS_FEED_DIR: tmp() };
  const live = /** @type {NonNullable<Awaited<ReturnType<typeof charactersFromEnv>>>} */ (await charactersFromEnv(env, { log: (l) => lines.push(l) }));
  stops.push(() => live.close());
  const c = await live.seat(id);
  assert.deepEqual([c?.name, c?.gold, c?.level, live.get(id) === c], ['Linky', 100, 1, true]);
  assert.equal(await live.seat(id), c, 'a second seat of the character is the same character');
  assert.equal(await live.seat('r00000000000000000000'), null);
  assert.deepEqual(live.stats().held, 1);
  live.unseat(id);
  live.unseat(id);
  assert.equal(live.get(id), c, 'it lingers a while after its last seat leaves');
  assert.equal(await live.unload(id), true);
  assert.equal(live.get(id), null);
  // off, and a key the door does not know
  assert.equal(await charactersFromEnv({ ...env, GS_CHARACTERS: 'off' }, { log: () => {} }), null);
  await assert.rejects(charactersFromEnv({ ...env, GS_CHARACTERS: 'everything' }), /GS_CHARACTERS must be one of/);
  const stranger = /** @type {NonNullable<Awaited<ReturnType<typeof charactersFromEnv>>>} */ (await charactersFromEnv({ ...env, GS_GRANT_KEY: (await pair()).priv, GS_FEED_DIR: tmp() }, { log: (l) => lines.push(l) }));
  stops.push(() => stranger.close());
  assert.equal(await stranger.seat(id), null);
  assert.ok(lines.some((l) => l.includes('could not be read')), 'and it is said');
});

test('where the game server is the one that saves, its changes land through the door and a stale save is refused', async () => {
  const { base, id, gs, knock } = await stood({ writes: true });
  const live = /** @type {NonNullable<Awaited<ReturnType<typeof charactersFromEnv>>>} */ (await charactersFromEnv({ GS_CHARACTERS: 'load', GS_STORE_URL: base, GS_GRANT_KEY: gs.priv, GS_GRANT_AUDIENCE: 'beta', GS_FEED_DIR: tmp() }, { log: () => {} }));
  const c = /** @type {NonNullable<Awaited<ReturnType<typeof live.seat>>>} */ (await live.seat(id));
  c.earn(25);
  c.put('00000000000000aa', { group: 'Weapons', templateIndex: 113, material: 6, stackCount: 1 }, 'pack');
  assert.equal(await live.flush(), 0);
  const back = (await knock(STORE_LOAD_PATH, { id })).json.character;
  assert.deepEqual([back.seq, back.gold, back.items.map((/** @type {any} */ r) => r.uid)], [2, 125, ['00000000000000aa']]);
  const stale = await knock(STORE_SAVE_PATH, { id, base: 1, changes: { n: 2, cols: ['Linky', 1, 9_999] } });
  assert.deepEqual([stale.status, stale.json], [409, { error: 'stale' }]);
  assert.equal((await knock(STORE_SAVE_PATH, { id, base: 2, changes: { n: 2 } })).status, 400, 'a change is one past the one it stands on');
  await live.close();
});
