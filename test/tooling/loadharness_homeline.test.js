// A load bot's home waits in the sign-in line for its token as the page's does (src/systems/realmHome.js
// mintHomeTokenInLine), so a fleet past the line's burst still boots every home instead of failing its setup on `queue`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as harness from '../../tools/loadHarness.mjs';
import { CHAR_HOME_PREFIX } from '../../src/net/realm/charHome.js';
import { _resetBusyForTests } from '../../src/net/accountClient.js';

const ID = `r${'a'.repeat(20)}`;
const b64url = (/** @type {unknown} */ o) => Buffer.from(JSON.stringify(o)).toString('base64url');
const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

test("home line: homeSessionOf's mint stands in the line before the hello", async () => {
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
  try {
    await assert.rejects(harness.homeSessionOf({ io, id: ID, relayUrl: 'wss://relay.invalid', WS }), /no home \(offline\)/);
  } finally {
    _resetBusyForTests();
  }
  assert.deepEqual(asked, Array(2).fill(`${harness.LOAD_SERVICE}/v1/auth/token`));
  assert.deepEqual(opened, [`wss://relay.invalid${CHAR_HOME_PREFIX}${ID}`]);
  assert.ok(Date.now() - started >= 1000, "it waited the line's least wait before asking again");
});

test("home line: a bot's token waits in line as long as the page's would", async () => {
  // Told the line's longest wait ten times, which is the page's whole bound, then let in.
  let asks = 0;
  const fetch = async () => (++asks <= 10 ? json({ error: 'queue', position: 3, wait: 30_000 }, 503) : json({ token: `h.${b64url({ rc: 0, ri: ID })}.s` }));
  /** @type {number[]} */
  const waits = [];
  const later = (/** @type {() => void} */ fn, /** @type {number} */ ms) => { waits.push(ms); setImmediate(fn); return () => {}; };
  const opened = [];
  class WS {
    constructor(/** @type {string} */ url) {
      opened.push(url);
      throw new Error('no relay here');
    }
  }
  try {
    await assert.rejects(harness.homeSessionOf({ io: { fetch, base: harness.LOAD_SERVICE }, id: ID, relayUrl: 'wss://relay.invalid', WS, later }), /no home \(offline\)/);
  } finally {
    _resetBusyForTests();
  }
  assert.equal(asks, 11);
  assert.deepEqual(waits, Array(10).fill(30_000));
  assert.equal(opened.length, 1, 'the hello came after the line let the token through');
});
