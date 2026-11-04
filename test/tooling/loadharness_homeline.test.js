// A load bot's home mints its token through the sign-in line (tools/loadHarness.mjs homeMintThroughLine), so a fleet
// past the line's burst still boots every home instead of failing its setup on `queue`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as harness from '../../tools/loadHarness.mjs';
import { CHAR_HOME_PREFIX } from '../../src/net/realm/charHome.js';

const QUEUE = Object.freeze({ ok: false, error: 'queue', position: 3, wait: 2500, status: 503 });
const ID = `r${'a'.repeat(20)}`;
const b64url = (/** @type {unknown} */ o) => Buffer.from(JSON.stringify(o)).toString('base64url');
const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

test('home line: told queue, the mint waits the told wait, asks again with the same character, and hands back the token', async () => {
  const asked = [];
  const waited = [];
  let left = 2;
  const mint = async (/** @type {any} */ io, /** @type {string} */ id) => {
    asked.push([io, id]);
    return left-- > 0 ? QUEUE : { ok: true, data: { token: 't' } };
  };
  const io = { n: 1 };
  const r = await harness.homeMintThroughLine({ mint, wait: async (ms) => void waited.push(ms) })(io, ID);
  assert.deepEqual(r, { ok: true, data: { token: 't' } });
  assert.deepEqual(asked, Array(3).fill([io, ID]));
  assert.equal(waited.length, 2);
  for (const ms of waited) assert.ok(ms >= QUEUE.wait && ms <= QUEUE.wait * 1.1, `waited ${ms} for a told ${QUEUE.wait}`);
});

test('home line: a line that never lets it in is asked LINE_ASKS_MAX times, and any other word comes back at once', async () => {
  let n = 0;
  const never = async () => {
    if (++n > 2 * harness.LINE_ASKS_MAX) throw new Error('asked without bound');
    return QUEUE;
  };
  const last = await harness.homeMintThroughLine({ mint: never, wait: async () => {} })({}, ID);
  assert.equal(last.error, 'queue');
  assert.equal(n, harness.LINE_ASKS_MAX);

  for (const word of ['banned', 'auth', 'offline', 'no-realm-character']) {
    let asks = 0;
    const waited = [];
    const mint = async () => {
      asks++;
      return { ok: false, error: word };
    };
    const r = await harness.homeMintThroughLine({ mint, wait: async (ms) => void waited.push(ms) })({}, ID);
    assert.equal(r.error, word);
    assert.equal(asks, 1, `${word} is asked once`);
    assert.deepEqual(waited, [], `${word} waits for nothing`);
  }
});

test("home line: homeSessionOf's own mint stands in the line before the hello", async () => {
  // The account service tells the first mint its place, then mints a token that names the character at rest.
  const asked = [];
  const fetch = async (/** @type {any} */ url) => {
    asked.push(String(url));
    if (asked.length === 1) return json({ error: 'queue', position: 1, wait: 0 }, 503);
    return json({ token: `h.${b64url({ rc: 0, ri: ID })}.s` });
  };
  const opened = [];
  class WS {
    constructor(/** @type {string} */ url) {
      opened.push(url);
      throw new Error('no relay here');
    }
  }
  const io = { fetch, base: harness.LOAD_SERVICE };
  const started = Date.now();
  await assert.rejects(harness.homeSessionOf({ io, id: ID, relayUrl: 'wss://relay.invalid', WS }), /no home \(offline\)/);
  assert.deepEqual(asked, Array(2).fill(`${harness.LOAD_SERVICE}/v1/auth/token`));
  assert.deepEqual(opened, [`wss://relay.invalid${CHAR_HOME_PREFIX}${ID}`]);
  assert.ok(Date.now() - started >= 1000, "it waited the line's least wait before asking again");
});
