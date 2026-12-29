// The doors one server opens for another prove who knocks by a signature over the body, so each reads a body before it
// knows the sender. An upload in chunks announces no length: each door takes no more of it than the most it allows
// (src/net/bodyUpTo.js), refuses it, and wakes nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { gsKinDoor } from '../../server/src/gsKin.js';
import { gsEvDoor, gsRecDoor, _resetHomeKey } from '../../server/src/characterHome.js';
import { storeDoor, STORE_LOAD_PATH, STORE_SAVE_PATH, STORE_BODY_MAX } from '../../infra/accounts/node/storeDoor.mjs';
import { GS_KIN_PATH, GS_KIN_MAX_BYTES } from '../../src/net/gsKinLaw.js';
import { GS_EV_PATH, GS_EV_MAX_BYTES } from '../../src/net/gsEvLaw.js';
import { GS_REC_PATH, GS_REC_MAX_BYTES } from '../../src/net/realm/charHome.js';
import { chunkedPost, CHUNK_BYTES } from '../chunkedBody.mjs';

const RELAY = 'https://relay.invalid';

/** The relay's env with every key its doors ask for; a room or a home woken fails the test. */
async function relayEnv() {
  const pair = /** @type {CryptoKeyPair} */ (await crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  const publicKey = Buffer.from(await crypto.subtle.exportKey('raw', pair.publicKey)).toString('base64url');
  const woken = { idFromName: (/** @type {string} */ name) => name, get: () => assert.fail('a stranger woke an object') };
  return { CHAR_HOME: 'on', VAULT_KEY: 'k'.repeat(32), CHARACTERS: woken, ROOMS: woken, GS_PASS_KEY: 'ab'.repeat(32), GS_GRANT_PUBLIC_KEY: publicKey, GS_GRANT_AUDIENCE: 'beta' };
}

test('upload doors: each of the relay’s takes no more of an endless upload than its most, and answers 413', async () => {
  const env = await relayEnv();
  _resetHomeKey();
  for (const [name, door, path, most] of /** @type {const} */ ([
    ['the partners’ ask', gsKinDoor, GS_KIN_PATH, GS_KIN_MAX_BYTES],
    ['the events', gsEvDoor, GS_EV_PATH, GS_EV_MAX_BYTES],
    ['a record’s read', gsRecDoor, GS_REC_PATH, GS_REC_MAX_BYTES],
  ])) {
    const { request, stats } = chunkedPost(`${RELAY}${path}`, Infinity);
    assert.equal((await door(request, env)).status, 413, name);
    assert.ok(stats.pulled > 0 && stats.pulled <= most + CHUNK_BYTES, `${name}: took ${stats.pulled} bytes, its most is ${most}`);
    assert.equal(stats.letGo, true, name);
    // one within the most is read, and refused for its missing seal alone
    const small = chunkedPost(`${RELAY}${path}`, 1000);
    assert.ok([400, 401, 403].includes((await door(small.request, env)).status), name);
  }
});

test('upload doors: the characters’ store takes no more than its most, and never asks whose an upload past it is', async () => {
  for (const path of [STORE_LOAD_PATH, STORE_SAVE_PATH]) {
    let asked = 0;
    const at = { raw: null, objects: '.', allowed: async () => (asked++, false) };
    const { request, stats } = chunkedPost(`https://accounts.invalid${path}`, Infinity);
    assert.equal((await storeDoor(at, request))?.status, 404, path);
    assert.ok(stats.pulled <= STORE_BODY_MAX + CHUNK_BYTES, `took ${stats.pulled} bytes`);
    assert.deepEqual([stats.letGo, asked], [true, 0], path);
    assert.equal((await storeDoor(at, chunkedPost(`https://accounts.invalid${path}`, 1000).request))?.status, 404);
    assert.equal(asked, 1, 'one within it is asked for');
  }
});
