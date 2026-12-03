// The game's return page for a Discord sign-in (src/net/discordReturn.js): it reads the state and pass the service sent
// the browser back with, collects the sign-in only where this device began it, leaves the answer for the game page
// that waits, and says how it went. A sign-in this device never began asks the service nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  returnOf, keepPending, takeDone, collectReturn, runDiscordReturn, RETURN_WORDS, DISCORD_PENDING_KEY, DISCORD_DONE_KEY, DISCORD_PENDING_MS,
} from '../../src/net/discordReturn.js';

const STATE = 's'.repeat(32);
const PASS = 'p'.repeat(32);
const HASH = `#state=${STATE}&pass=${PASS}`;
const memory = () => {
  const kept = new Map();
  return { kept, getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)), removeItem: (key) => kept.delete(key) };
};

test('the way back is read from the fragment, both words whole, or not at all', () => {
  assert.deepEqual(returnOf(HASH), { state: STATE, pass: PASS });
  assert.equal(returnOf(`#state=${STATE}`), null);
  assert.equal(returnOf(`#state=${STATE}&pass=short`), null);
  assert.equal(returnOf(''), null);
});

test('a sign-in this device began is collected with its own word and the pass, and the answer left for the game page', async () => {
  const storage = memory();
  keepPending(storage, STATE, 'v'.repeat(43), 1_000);
  /** @type {any[]} */
  const asked = [];
  const said = await collectReturn({ storage, hash: HASH, nowMs: 2_000, finish: async (body) => { asked.push(body); return { ok: true, data: { secret: 'word' } }; } });
  assert.deepEqual(said, { said: 'ok' });
  assert.deepEqual(asked, [{ state: STATE, verifier: 'v'.repeat(43), pass: PASS }]);
  assert.equal(storage.kept.has(DISCORD_PENDING_KEY), false, 'the word is spent');
  assert.equal(takeDone(storage, 'another'.padEnd(32, 'x')), null, "another sign-in's answer is not this one's");
  assert.deepEqual(takeDone(storage, STATE), { ok: true, data: { secret: 'word' } });
  assert.equal(storage.kept.has(DISCORD_DONE_KEY), false, 'taken once');
});

test("a sign-in this device never began, or began too long ago, asks the service nothing; a refusal is left as the service's word", async () => {
  let asked = 0;
  const finish = async () => { asked++; return { ok: false, error: 'discord-role' }; };
  assert.deepEqual(await collectReturn({ storage: memory(), hash: HASH, nowMs: 1, finish }), { said: 'elsewhere' });
  const stale = memory();
  keepPending(stale, STATE, 'v'.repeat(43), 0);
  assert.deepEqual(await collectReturn({ storage: stale, hash: HASH, nowMs: DISCORD_PENDING_MS + 1, finish }), { said: 'elsewhere' });
  const other = memory();
  keepPending(other, 'o'.repeat(32), 'v'.repeat(43), 0);
  assert.deepEqual(await collectReturn({ storage: other, hash: HASH, nowMs: 1, finish }), { said: 'elsewhere' });
  assert.deepEqual(await collectReturn({ storage: memory(), hash: '#nothing', nowMs: 1, finish }), { said: 'bad' });
  assert.equal(asked, 0);
  const mine = memory();
  keepPending(mine, STATE, 'v'.repeat(43), 0);
  assert.deepEqual(await collectReturn({ storage: mine, hash: HASH, nowMs: 1, finish }), { said: 'error' });
  assert.deepEqual(takeDone(mine, STATE), { ok: false, error: 'discord-role' });
});

test('the page takes the fragment off its address before it asks anything, and says how it went', async () => {
  const storage = memory();
  storage.setItem('dagger.account.service', 'https://accounts.invalid');
  keepPending(storage, STATE, 'v'.repeat(43), Date.now());
  const line = { textContent: '' };
  /** @type {string[]} */
  const order = [];
  const location = { hash: HASH, pathname: '/discord/' };
  const history = { replaceState: (_state, _title, path) => { order.push(`replace ${path}`); location.hash = ''; } };
  const fetchFn = async (url, init) => {
    order.push(`ask ${url}`);
    assert.equal(JSON.parse(init.body).pass, PASS);
    return new Response(JSON.stringify({ id: 'a', secret: 'word' }), { status: 200 });
  };
  await runDiscordReturn({ document: /** @type {any} */ ({ getElementById: () => line }), location: /** @type {any} */ (location), history: /** @type {any} */ (history), storage: /** @type {any} */ (storage), fetch: /** @type {any} */ (fetchFn) });
  assert.deepEqual(order, ['replace /discord/', 'ask https://accounts.invalid/v1/auth/discord/finish']);
  assert.equal(line.textContent, RETURN_WORDS.ok());
});

test('a Discord account new here: the page leaves the pass for the game page, which asks for the boxes and makes the account, and says to go back', async () => {
  const storage = memory();
  keepPending(storage, STATE, 'v'.repeat(43), 1_000);
  const said = await collectReturn({ storage, hash: HASH, nowMs: 2_000, finish: async () => ({ ok: false, error: 'discord-terms' }) });
  assert.deepEqual(said, { said: 'create' });
  assert.deepEqual(takeDone(storage, STATE), { ok: false, error: 'discord-terms', pass: PASS }, 'the held sign-in is finished on the game page');
  assert.match(RETURN_WORDS.create(), /go back to the game to create one/i);
  // any other refusal keeps no pass
  keepPending(storage, STATE, 'v'.repeat(43), 1_000);
  await collectReturn({ storage, hash: HASH, nowMs: 2_000, finish: async () => ({ ok: false, error: 'discord-role' }) });
  assert.deepEqual(takeDone(storage, STATE), { ok: false, error: 'discord-role' });
});

test('a link refused because that Discord account is paired with another account says so on the page Discord sent the player back to', async () => {
  const storage = memory();
  keepPending(storage, STATE, 'v'.repeat(43), 1_000);
  const said = await collectReturn({ storage, hash: HASH, nowMs: 2_000, finish: async () => ({ ok: false, error: 'discord-taken' }) });
  assert.deepEqual(said, { said: 'taken' });
  assert.equal(RETURN_WORDS.taken(), 'Discord already paired with account');
  assert.deepEqual(takeDone(storage, STATE), { ok: false, error: 'discord-taken' }, 'and the game card hears the same refusal');
});
