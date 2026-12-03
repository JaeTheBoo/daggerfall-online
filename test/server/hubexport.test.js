// The hub's export door for the live move: a GET from the box's address alone, to the hub, and the hub's keys a page
// at a time in order, each value tagged as the box's import reads it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { hubExportDoor, hubExportPage, encodeStored, HUB_EXPORT_INTERNAL, HUB_EXPORT_PAGE } from '../../server/src/hubExport.js';

const env = { HUB_EXPORT_FROM: '15.204.182.87' };

test('the door answers the box alone, with a GET, and asks the hub for the page after the key it is given', async () => {
  /** @type {string[]} */
  const asked = [];
  const rooms = {
    idFromName: (/** @type {string} */ name) => `id:${name}`,
    get: (/** @type {string} */ id) => ({ fetch: async (/** @type {Request} */ request) => { asked.push(`${id} ${request.url}`); return new Response('{}'); } }),
  };
  const ask = (/** @type {Record<string, string>} */ headers, method = 'GET', theEnv = env) =>
    hubExportDoor(new Request('https://relay.example/v1/hub/export?after=acct%3Ab', { method, headers }), theEnv, rooms, 'chat:world');
  assert.equal((await ask({ 'cf-connecting-ip': '15.204.182.87' })).status, 200);
  assert.deepEqual(asked, [`id:chat:world https://relay.internal${HUB_EXPORT_INTERNAL}?after=acct%3Ab`]);
  for (const [headers, method, theEnv] of [[{ 'cf-connecting-ip': '1.2.3.4' }, 'GET', env], [{}, 'GET', env], [{ 'cf-connecting-ip': '15.204.182.87' }, 'POST', env], [{ 'cf-connecting-ip': '15.204.182.87' }, 'GET', {}]]) {
    assert.equal((await ask(/** @type {any} */ (headers), /** @type {string} */ (method), /** @type {any} */ (theEnv))).status, 404, JSON.stringify([headers, method, theEnv]));
  }
  assert.equal(asked.length, 1, 'nothing else reached the hub');
});

test("the hub's keys a page at a time, after the key named, each value tagged; the last page names no next", async () => {
  const kept = new Map(Array.from({ length: HUB_EXPORT_PAGE + 3 }, (_, i) => [`k${String(i).padStart(4, '0')}`, new Map([['i', i]])]));
  const storage = {
    list: async (/** @type {{ startAfter?: string, limit: number }} */ { startAfter = '', limit }) =>
      new Map([...kept].filter(([key]) => key > startAfter).slice(0, limit)),
  };
  const page = async (/** @type {string} */ after) => (await hubExportPage(storage, new Request(`https://relay.internal${HUB_EXPORT_INTERNAL}?after=${after}`))).json();
  const first = await page('');
  assert.equal(first.entries.length, HUB_EXPORT_PAGE);
  assert.deepEqual(first.entries[0], ['k0000', encodeStored(new Map([['i', 0]]))]);
  assert.equal(first.next, `k${String(HUB_EXPORT_PAGE - 1).padStart(4, '0')}`);
  const second = await page(first.next);
  assert.deepEqual(second.entries.map((/** @type {any[]} */ e) => e[0]), ['k0500', 'k0501', 'k0502']);
  assert.equal(second.next, null);
});

test('the relay wires the door before any room, and its hub answers the page', () => {
  const relay = readFileSync(new URL('../../server/src/index.js', import.meta.url), 'utf8');
  assert.ok(relay.indexOf('if (url.pathname === HUB_EXPORT_PATH)') < relay.indexOf('const key = roomOf(url.pathname);'));
  assert.match(relay, /if \(path === HUB_EXPORT_INTERNAL\) return hubExportPage\(this\.state\.storage, request\);/);
  assert.match(readFileSync(new URL('../../server/wrangler.toml', import.meta.url), 'utf8'), /^HUB_EXPORT_FROM = "15\.204\.182\.87"$/m);
});
