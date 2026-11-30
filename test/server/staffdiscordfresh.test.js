// A staff member's Discord role read again within STAFF_DISCORD_FRESH_S (server-account/src/staff.js
// staffDiscordRefusal), on the real service over a stand-in Discord: a staff session whose word is older asks Discord
// with the kept refresh token, a role still held plays on, and a role taken away is refused on that same request. The
// staff page's game door asks the same before it opens, and signing out everywhere ends the staff sessions too.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { DISCORD_TOKEN, DISCORD_API } from '../../server-account/src/discordLogin.js';
import { STAFF_DISCORD_FRESH_S, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';

const GUILD = '900000000000000001';
const QA = '900000000000000011';
const ADMIN = '900000000000000013';
const BASE = 'https://accounts.invalid';
const ON = Object.freeze({
  DISCORD_LOGIN: 'only',
  DISCORD_CLIENT_ID: '900000000000000002',
  DISCORD_CLIENT_SECRET: 'a-client-secret-of-the-test',
  DISCORD_LOGIN_GUILD: GUILD,
  DISCORD_LOGIN_ROLES: `${QA}, ${ADMIN}`,
  DISCORD_ADMIN_ROLES: ADMIN,
  DISCORD_LOGIN_REDIRECT: `${BASE}/v1/auth/discord/callback`,
  DISCORD_LOGIN_PAGE: 'https://game.invalid/discord/',
  STAFF_GAME_DOOR: 'on',
});

/** The stand-in Discord: a code is a person, and a refresh token is spent at its use. `refreshes` counts the renewals. */
const discord = { people: /** @type {Record<string, any>} */ ({}), live: new Map(), access: new Map(), sent: /** @type {Record<string, string>} */ ({}), refreshes: 0, n: 0 };
const grant = (/** @type {string} */ code) => {
  const n = ++discord.n;
  discord.access.set(`acc-${n}`, code);
  discord.live.set(`ref-${n}`, code);
  return Response.json({ access_token: `acc-${n}`, refresh_token: `ref-${n}`, token_type: 'Bearer', expires_in: 604800 });
};
const b64url = (/** @type {Uint8Array} */ bytes) => Buffer.from(bytes).toString('base64url');
const hashed = async (/** @type {string} */ word) => b64url(new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(word))));
const realFetch = globalThis.fetch;
globalThis.fetch = async (u, init) => {
  const url = String(u);
  if (url === DISCORD_TOKEN) {
    const form = new URLSearchParams(String(init?.body ?? ''));
    if (form.get('grant_type') === 'refresh_token') {
      discord.refreshes++;
      const code = discord.live.get(form.get('refresh_token') ?? '');
      if (!code) return Response.json({ error: 'invalid_grant' }, { status: 400 });
      discord.live.delete(form.get('refresh_token'));
      return grant(code);
    }
    const code = form.get('code') ?? '';
    const proved = discord.sent[code] === (await hashed(form.get('code_verifier') ?? ''));
    return proved && discord.people[code] ? grant(code) : new Response('{}', { status: 400 });
  }
  const who = discord.people[discord.access.get(String(init?.headers?.authorization ?? '').replace('Bearer ', '')) ?? ''];
  if (!who) return new Response('{}', { status: 401 });
  if (url === `${DISCORD_API}/users/@me`) return Response.json({ id: who.id, username: who.username, global_name: who.name });
  if (url === `${DISCORD_API}/users/@me/guilds/${GUILD}/member`) return Response.json({ user: { id: who.id, username: who.username, global_name: who.name }, nick: null, roles: who.roles });
  throw new Error(`the stand-in Discord was asked ${url}`);
};
after(() => {
  globalThis.fetch = realFetch;
});

/** One Discord sign-in as the game's page makes it, and the service with its staff page's doors. */
async function stand(/** @type {string} */ code, /** @type {string[]} */ roles) {
  const S = await standService(ON);
  discord.people[code] = { id: `80000000000000${String(discord.n + 1000).padStart(4, '0')}`, username: code, name: code, roles };
  const verifier = b64url(globalThis.crypto.getRandomValues(new Uint8Array(32)));
  const { state, url } = (await S.call('/v1/auth/discord/start', { challenge: await hashed(verifier), back: 'page', ...ACCEPTED })).body;
  discord.sent[code] = new URL(url).searchParams.get('code_challenge') ?? '';
  const res = await S.fetch(`${BASE}/v1/auth/discord/callback?state=${state}&code=${code}`);
  const pass = new URLSearchParams(new URL(res.headers.get('location') ?? '').hash.slice(1)).get('pass');
  const signedIn = (await S.call('/v1/auth/discord/finish', { state, verifier, label: 'test', pass })).body;
  const database = S.env.DB._raw;
  const staff = async (/** @type {string} */ path, /** @type {string} */ session) => {
    const response = await S.fetch(`${BASE}${path}`, { method: 'POST', headers: { 'content-type': 'application/json', [STAFF_SESSION_HEADER]: session }, body: '{}' });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  /** Discord's word on this account, made older than a staff door holds it. */
  const age = () => database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(STAFF_DISCORD_FRESH_S + 60, signedIn.id);
  const staffRows = () => database.prepare('SELECT COUNT(*) AS n FROM staff_sessions WHERE player_id = ?').get(signedIn.id).n;
  return { S, person: discord.people[code], signedIn, staff, age, staffRows, door: () => S.call('/v1/staff/game-door', {}, signedIn.secret) };
}

test('a staff session asks Discord again past STAFF_DISCORD_FRESH_S: a role still held plays on, one taken away is refused on that request', async () => {
  const t = await stand('ada', [QA, ADMIN]);
  const opened = await t.door();
  assert.equal(opened.status, 200, JSON.stringify(opened.body));
  const session = opened.body.session;
  const before = discord.refreshes;
  assert.equal((await t.staff('/v1/staff/me', session)).status, 200);
  assert.equal(discord.refreshes, before, 'a fresh word asks Discord nothing');
  t.age();
  assert.equal((await t.staff('/v1/staff/me', session)).status, 200, 'the role still held');
  assert.equal(discord.refreshes, before + 1, 'Discord asked again with the kept token');
  t.person.roles = [QA];
  t.age();
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', session)), [401, { error: 'staff-session' }], 'refused on the request that learned it');
  assert.equal(t.S.env.DB._raw.prepare('SELECT discord_admin FROM players WHERE id = ?').get(t.signedIn.id).discord_admin, 0);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', session)), [401, { error: 'staff-session' }], 'and every one after');
});

test("the game door asks Discord again before it opens, where the game's own word of the day still stands", async () => {
  const t = await stand('bea', [QA, ADMIN]);
  t.person.roles = [QA];
  t.age();
  const refused = await t.door();
  assert.equal(refused.body.error, 'staff-login', 'an Aedra no more');
  assert.equal(t.staffRows(), 0, 'no staff session opened');
  assert.equal((await t.S.call('/v1/auth/token', {}, t.signedIn.secret)).status, 200, 'the game itself plays on');
});

test('signing out everywhere ends the staff sessions the account holds too', async () => {
  const t = await stand('cal', [QA, ADMIN]);
  const { session } = (await t.door()).body;
  assert.equal(t.staffRows(), 1);
  const out = await t.S.call('/v1/auth/logout', { all: true }, t.signedIn.secret);
  assert.equal(out.status, 200, JSON.stringify(out.body));
  assert.equal(t.staffRows(), 0);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', session)), [401, { error: 'staff-session' }]);
});
