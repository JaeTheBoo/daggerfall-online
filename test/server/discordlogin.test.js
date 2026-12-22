// Sign-in through Discord (server-account/src/discordLogin.js), on the real service over a stand-in Discord: off, the
// service is as it was; on, Discord is the only way in, a role decides who gets in, and Discord's word goes stale.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { DISCORD_TOKEN, DISCORD_API, DISCORD_AUTHORIZE, DISCORD_FRESH_S, DISCORD_LOGIN_LIFE_S, discordLoginOf, handlesFrom } from '../../server-account/src/discordLogin.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { realmAccountToml, realmDiscordVars, REALM_DISCORD, BETA_DISCORD_REDIRECT, SIGN_IN_MODES } from '../../infra/realm/realmConfigs.mjs';
import { varsOf } from '../../infra/accounts/node/settings.mjs';
import { isDeveloper, discordAdmin } from '../../server-account/src/titles.js';
import { storedSession } from '../../src/net/accountClient.js';
import { collectReturn, finishAt, returnOf } from '../../src/net/discordReturn.js';

const GUILD = '900000000000000001';
const QA = '900000000000000011';
const STAFF = '900000000000000012';
const OTHER = '900000000000000099';
const ON = Object.freeze({
  DISCORD_LOGIN: 'only',
  DISCORD_CLIENT_ID: '900000000000000002',
  DISCORD_CLIENT_SECRET: 'a-client-secret-of-the-test',
  DISCORD_LOGIN_GUILD: GUILD,
  DISCORD_LOGIN_ROLES: `${QA}, ${STAFF}`,
  DISCORD_LOGIN_REDIRECT: 'https://accounts.invalid/v1/auth/discord/callback',
  DISCORD_LOGIN_PAGE: 'https://game.invalid/discord/',
});

/** The stand-in Discord: a code is a person; `down` makes it refuse. Every call it was asked is kept. */
const discord = {
  people: /** @type {Record<string, any>} */ ({}),
  down: false,
  asked: /** @type {string[]} */ ([]),
  /** the proof's hash that went out with the newest link followed as each code, and the secret each exchange carried */
  sent: /** @type {Record<string, string | null>} */ ({}),
  secrets: /** @type {(string | null)[]} */ ([]),
};
const followedAs = (/** @type {string} */ code, /** @type {string} */ link) => {
  discord.sent[code] = new URL(link).searchParams.get('code_challenge');
};
const realFetch = globalThis.fetch;
globalThis.fetch = async (u, init) => {
  const url = String(u);
  discord.asked.push(url);
  if (discord.down) return new Response('no', { status: 500 });
  if (url === DISCORD_TOKEN) {
    const form = new URLSearchParams(String(init?.body ?? ''));
    discord.secrets.push(form.get('client_secret'));
    assert.equal(form.get('redirect_uri'), ON.DISCORD_LOGIN_REDIRECT);
    // Discord spends a code only for the word whose hash went out with its link
    const code = form.get('code') ?? '';
    const proved = !!discord.sent[code] && discord.sent[code] === (await hashed(form.get('code_verifier') ?? ''));
    return proved && discord.people[code] ? Response.json({ access_token: `token-of-${code}` }) : new Response('{}', { status: 400 });
  }
  const who = discord.people[String(init?.headers?.authorization ?? '').replace('Bearer token-of-', '')];
  if (!who) return new Response('{}', { status: 401 });
  if (url === `${DISCORD_API}/users/@me`) return Response.json({ id: who.id, username: who.username, global_name: who.name });
  if (url === `${DISCORD_API}/users/@me/guilds/${GUILD}/member`) {
    const member = { user: { id: who.id, username: who.username, global_name: who.name }, nick: null, roles: who.roles, pending: who.pending === true };
    return who.roles ? Response.json(member) : new Response('{}', { status: 404 });
  }
  throw new Error(`the stand-in Discord was asked ${url}`);
};
after(() => {
  globalThis.fetch = realFetch;
});

/** The config where any member of the server gets in, with no role list. */
const ANY_MEMBER = Object.freeze({ ...ON, DISCORD_LOGIN_ROLES: '', DISCORD_LOGIN_ANY_MEMBER: 'on' });

const b64url = (/** @type {Uint8Array} */ b) => Buffer.from(b).toString('base64url');
const hashed = async (/** @type {string} */ word) => b64url(new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(word))));
const page = async (/** @type {Response} */ res) => ({ status: res.status, text: await res.text() });
/** Where Discord's way back sends the browser on: the status, the address, and the pass it carries. @param {Response} res */
const sentOn = (res) => {
  const location = res.headers.get('location') ?? '';
  const said = new URL(location || 'https://none.invalid/').hash ? returnOf(new URL(location).hash) : null;
  return { status: res.status, location, pass: said?.pass ?? null };
};

/** One sign-in as a page makes it: started, Discord's way back followed as `code`, collected with the pass it sent on. */
async function signIn(/** @type {any} */ S, /** @type {string} */ code, { ticked = false, query = '' } = {}) {
  const verifier = b64url(globalThis.crypto.getRandomValues(new Uint8Array(32)));
  const started = await S.call('/v1/auth/discord/start', { challenge: await hashed(verifier), back: 'page', ...(ticked ? ACCEPTED : {}) });
  assert.equal(started.status, 200);
  const { state, url } = started.body;
  followedAs(code, url);
  const back = sentOn(await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${state}&${query || `code=${code}`}`));
  const finished = await S.call('/v1/auth/discord/finish', { state, verifier, label: 'test', ...(back.pass ? { pass: back.pass } : {}) });
  return { state, verifier, url, back, finished };
}
const account = (/** @type {any} */ S, /** @type {string} */ secret) => S.fetch('https://accounts.invalid/v1/account', { headers: { authorization: `Bearer ${secret}` } });

test('off, the service is as it was, and says so to a page that asks', async () => {
  const S = await standService();
  assert.equal(discordLoginOf(S.env), null);
  assert.deepEqual(await (await S.fetch('https://accounts.invalid/v1/auth/discord/start')).json(), { on: false, only: false });
  assert.equal((await S.call('/v1/auth/discord/start', { challenge: 'x'.repeat(43) })).status, 404);
  assert.equal((await S.call('/v1/auth/guest', { ...ACCEPTED })).status, 200);
});

test('on, with a setting missing, the realm is closed, not open', async () => {
  const S = await standService({ ...ON, DISCORD_LOGIN_ROLES: '' });
  assert.equal(discordLoginOf(S.env)?.ready, false);
  assert.deepEqual([(await S.call('/v1/auth/guest', { ...ACCEPTED })).status, (await S.call('/v1/auth/guest', { ...ACCEPTED })).body.error], [403, 'discord-only']);
  const unset = await S.call('/v1/auth/discord/start', { challenge: 'x'.repeat(43) });
  assert.deepEqual([unset.status, unset.body], [503, { error: 'server' }]);
});

test('on, no guest, password or recovery code gets in, and an account from before acts in nothing but signing out', async () => {
  const S = await standService();
  const old = await S.registered('Oldhand');
  Object.assign(S.env, ON);
  assert.deepEqual(await (await S.fetch('https://accounts.invalid/v1/auth/discord/start')).json(), { on: true, only: true });
  for (const [path, body] of [['/v1/auth/guest', { ...ACCEPTED }], ['/v1/auth/login', { handle: 'Oldhand', password: 'a good long one' }], ['/v1/auth/recover', { handle: 'Oldhand', code: 'x', password: 'another long one' }]]) {
    const r = await S.call(path, body);
    assert.deepEqual([r.status, r.body.error], [403, 'discord-only'], path);
  }
  const mint = await S.call('/v1/auth/token', {}, old.secret);
  assert.deepEqual([mint.status, mint.body.error], [403, 'discord-only']);
  assert.equal((await account(S, old.secret)).status, 403);
  assert.equal((await S.call('/v1/auth/logout', {}, old.secret)).status, 200);
});

test('a member with a role signs in: a new account once the documents are ticked, the same account after', async () => {
  const S = await standService(ON);
  discord.people.mack = { id: '800000000000000001', username: 'mack', name: 'Mack', roles: [OTHER, QA] };
  const first = await signIn(S, 'mack');
  const link = new URL(first.url);
  assert.equal(`${link.origin}${link.pathname}`, DISCORD_AUTHORIZE);
  assert.deepEqual([link.searchParams.get('client_id'), link.searchParams.get('redirect_uri'), link.searchParams.get('scope'), link.searchParams.get('state')], [ON.DISCORD_CLIENT_ID, ON.DISCORD_LOGIN_REDIRECT, 'identify guilds.members.read', first.state]);
  assert.deepEqual([link.searchParams.get('code_challenge_method'), link.searchParams.get('code_challenge')?.length], ['S256', 43]);
  assert.equal(discord.secrets.at(-1), ON.DISCORD_CLIENT_SECRET, 'an application with a secret sends it');
  assert.equal(first.back.status, 303);
  assert.ok(first.back.location.startsWith(`${ON.DISCORD_LOGIN_PAGE}#`), "the browser is sent on to the game's return page");
  assert.match(first.back.pass ?? '', /^[\w-]{32}$/, 'with a one-time pass in the fragment');
  assert.deepEqual([first.finished.status, first.finished.body.error], [403, 'discord-terms'], 'no account is made for a player who ticked nothing');
  assert.equal(S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, 0);

  const made = await signIn(S, 'mack', { ticked: true });
  assert.equal(made.finished.status, 200);
  const { id, secret, name, kind } = made.finished.body;
  assert.deepEqual([name, kind], ['Mack', 'linked'], 'named after its Discord name');
  assert.equal((await account(S, secret)).status, 200);
  assert.equal((await S.call('/v1/auth/token', {}, secret)).status, 200, 'and it is minted a token');
  assert.equal((await S.call('/v1/auth/discord/finish', { state: made.state, verifier: made.verifier, pass: made.back.pass })).status, 404, 'a sign-in is collected once');

  const again = await signIn(S, 'mack');
  assert.deepEqual([again.finished.status, again.finished.body.id], [200, id], 'the same Discord account is the same game account, ticks or none');
  assert.notEqual(again.finished.body.secret, secret);

  discord.people.mack2 = { id: '800000000000000002', username: 'mack', name: 'Mack', roles: [STAFF] };
  const other = await signIn(S, 'mack2', { ticked: true });
  assert.match(other.finished.body.name, /^Mack\d\d$/, 'a name taken is tried with digits');
  const kept = JSON.stringify([S.env.DB._raw.prepare('SELECT * FROM discord_signins').all(), S.env.DB._raw.prepare('SELECT * FROM discord_logins').all()]);
  assert.ok(!kept.includes('token-of-') && !kept.includes(ON.DISCORD_CLIENT_SECRET), "Discord's token is never kept");
});

test('beside the other ways in, Discord signs anyone in to an ordinary account, and no role is asked', async () => {
  const S = await standService({ ...ON, DISCORD_LOGIN: 'on', DISCORD_LOGIN_GUILD: '', DISCORD_LOGIN_ROLES: '' });
  assert.deepEqual(await (await S.fetch('https://accounts.invalid/v1/auth/discord/start')).json(), { on: true, only: false });
  const guest = await S.call('/v1/auth/guest', { ...ACCEPTED });
  assert.equal(guest.status, 200, 'the other ways in stay open');
  assert.equal((await account(S, guest.body.secret)).status, 200, 'and an account with no Discord behind it acts');
  discord.people.liv = { id: '800000000000000008', username: 'liv', name: 'Liv', roles: null };
  discord.asked.length = 0;
  const r = await signIn(S, 'liv', { ticked: true });
  assert.equal(new URL(r.url).searchParams.get('scope'), 'identify');
  assert.deepEqual([r.finished.status, r.finished.body.name, r.finished.body.kind], [200, 'Liv', 'linked']);
  assert.ok(!discord.asked.some((u) => u.includes('/guilds/')), 'no server is asked about');
  S.env.DB._raw.prepare('UPDATE discord_signins SET checked_at = 0').run();
  assert.equal((await account(S, r.finished.body.secret)).status, 200, 'and nothing goes stale');
});

test('a public application has no secret: Discord spends the code for the proof alone, and a code without it opens nothing', async () => {
  const S = await standService({ ...ON, DISCORD_CLIENT_SECRET: '' });
  assert.equal(discordLoginOf(S.env)?.ready, true);
  discord.people.pat = { id: '800000000000000010', username: 'pat', name: 'Pat', roles: [STAFF] };
  const r = await signIn(S, 'pat', { ticked: true });
  assert.deepEqual([r.finished.status, r.finished.body.name, discord.secrets.at(-1)], [200, 'Pat', null]);
  // a code that reaches the door under another sign-in's state is not the one that sign-in's proof was sent for
  const verifier = b64url(new Uint8Array(32).fill(9));
  const { state } = (await S.call('/v1/auth/discord/start', { challenge: await hashed(verifier), back: 'page' })).body;
  const stolen = sentOn(await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${state}&code=pat`));
  assert.equal(stolen.status, 303);
  assert.equal((await S.call('/v1/auth/discord/finish', { state, verifier, pass: stolen.pass })).body.error, 'discord-down');
});

test('the page that began a sign-in is the only one that collects it', async () => {
  const S = await standService(ON);
  discord.people.ann = { id: '800000000000000003', username: 'ann', name: 'Ann', roles: [QA] };
  const verifier = b64url(new Uint8Array(32).fill(7));
  const { state, url } = (await S.call('/v1/auth/discord/start', { challenge: await hashed(verifier), back: 'page', ...ACCEPTED })).body;
  followedAs('ann', url);
  assert.deepEqual((await S.call('/v1/auth/discord/finish', { state, verifier })).body, { pending: true });
  const { pass } = sentOn(await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${state}&code=ann`));
  const thief = await S.call('/v1/auth/discord/finish', { state, verifier: b64url(new Uint8Array(32).fill(8)), pass });
  assert.deepEqual([thief.status, thief.body.error], [404, 'discord-state'], 'the state and the pass alone open nothing');
  assert.equal((await page(await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${state}&code=ann`))).status, 400, 'Discord is followed back once');
  assert.equal((await S.call('/v1/auth/discord/finish', { state, verifier, pass })).status, 200);
});

/** A request from the network address `ip`, as Caddy names it to the service. */
const from = (/** @type {any} */ S, /** @type {string} */ ip, /** @type {string} */ path, /** @type {any} */ body = undefined) =>
  S.fetch(`https://accounts.invalid${path}`, body === undefined ? { headers: { 'cf-connecting-ip': ip } } : { method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': ip }, body: JSON.stringify(body) });
const ELSEWHERE_IP = '203.0.113.9';

test("a sign-in that names no way back is refused at its start: only a web page in the player's own browser could collect it", async () => {
  const S = await standService(ON);
  const word = b64url(new Uint8Array(32).fill(4));
  for (const back of [undefined, null, '', 'nowhere']) {
    const begun = await from(S, ELSEWHERE_IP, '/v1/auth/discord/start', { challenge: await hashed(word), ...(back === undefined ? {} : { back }), ...ACCEPTED });
    assert.deepEqual([begun.status, await begun.json()], [400, { error: 'body' }], String(back));
  }
  assert.equal(S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_logins').get().n, 0, 'nothing was begun');
});

test("a sign-in whose way back the config no longer names is collected by nobody, and Discord's code is never spent", async () => {
  const S = await standService(ON);
  discord.people.ivy = { id: '800000000000000033', username: 'ivy', name: 'Ivy', roles: [QA] };
  const word = b64url(new Uint8Array(32).fill(6));
  const begun = (await S.call('/v1/auth/discord/start', { challenge: await hashed(word), back: 'page', ...ACCEPTED })).body;
  followedAs('ivy', begun.url);
  S.env.DISCORD_LOGIN_PAGE = 'https://game.invalid/elsewhere/';
  const page = await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${begun.state}&code=ivy`);
  assert.equal(page.status, 400, 'the sign-in ran out');
  assert.equal(page.headers.get('location'), null, 'the browser is sent nowhere');
  assert.equal(S.env.DB._raw.prepare('SELECT outcome FROM discord_logins WHERE state = ?').get(begun.state).outcome, null, "Discord's word was never asked");
});

test('a link one player began and another followed signs in nobody: the pass goes only to the browser Discord sent back', async () => {
  const S = await standService(ON);
  discord.people.vic = { id: '800000000000000031', username: 'vic', name: 'Vic', roles: [QA] };
  const victim = await signIn(S, 'vic', { ticked: true });
  assert.equal(victim.finished.status, 200, 'the player has signed in before');
  const sessions = () => S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions WHERE player_id = ?').get(victim.finished.body.id).n;
  const before = sessions();

  // the one who begins holds the word, sends the link, and the player follows it: Discord asks nothing of them again
  const word = b64url(new Uint8Array(32).fill(5));
  const begun = (await S.call('/v1/auth/discord/start', { challenge: await hashed(word), back: 'page' })).body;
  followedAs('vic', begun.url);
  const followed = sentOn(await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${begun.state}&code=vic`));
  assert.ok(followed.location.startsWith(ON.DISCORD_LOGIN_PAGE), "the pass goes to the player's own browser");
  for (const pass of [undefined, 'x'.repeat(32), b64url(new Uint8Array(24).fill(1))]) {
    const asked = await S.call('/v1/auth/discord/finish', { state: begun.state, verifier: word, ...(pass ? { pass } : {}) });
    assert.deepEqual([asked.status, asked.body.error], [404, 'discord-state'], 'the word without the pass opens nothing');
  }
  // the player's return page has the pass but never began this sign-in, so it asks nothing
  const kept = new Map();
  const storage = /** @type {any} */ ({ getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => kept.set(k, v), removeItem: (k) => kept.delete(k) });
  let asked = 0;
  const said = await collectReturn({ storage, hash: new URL(followed.location).hash, nowMs: Date.now(), finish: async () => { asked++; return { ok: false }; } });
  assert.deepEqual([said.said, asked], ['elsewhere', 0]);
  assert.equal(sessions(), before, 'no session was opened for the player');
});

test("the desktop app names its loopback address, and Discord's way back goes there with the pass in the query; any other address is refused", async () => {
  const S = await standService(ON);
  discord.people.app = { id: '800000000000000032', username: 'app', name: 'App', roles: [QA] };
  const word = b64url(new Uint8Array(32).fill(6));
  for (const back of ['https://evil.invalid/discord', ON.DISCORD_LOGIN_PAGE, 'http://10.0.0.2:5000/discord', 'http://127.0.0.1:5000/other', 'http://localhost:5000/discord']) {
    assert.equal((await S.call('/v1/auth/discord/start', { challenge: await hashed(word), back })).status, 400, back);
  }
  const begun = (await S.call('/v1/auth/discord/start', { challenge: await hashed(word), back: 'http://127.0.0.1:48123/discord', ...ACCEPTED })).body;
  followedAs('app', begun.url);
  const res = await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${begun.state}&code=app`);
  const location = new URL(res.headers.get('location') ?? '');
  assert.deepEqual([res.status, `${location.origin}${location.pathname}`, location.searchParams.get('state')], [303, 'http://127.0.0.1:48123/discord', begun.state]);
  const finished = await S.call('/v1/auth/discord/finish', { state: begun.state, verifier: word, pass: location.searchParams.get('pass') });
  assert.equal(finished.body.name, 'App');
});

test('no role, not a member, a refusal on Discord, and Discord down: each is told, and none gets in', async () => {
  const S = await standService(ON);
  discord.people.norole = { id: '800000000000000004', username: 'n', name: 'Norole', roles: [OTHER] };
  discord.people.stranger = { id: '800000000000000005', username: 's', name: 'Stranger', roles: null };
  const cases = [
    ['norole', {}, 'discord-role'],
    ['stranger', {}, 'discord-member'],
    ['norole', { query: 'error=access_denied' }, 'discord-declined'],
    ['nobody', {}, 'discord-down'],
  ];
  for (const [code, o, error] of cases) {
    const r = await signIn(S, /** @type {string} */ (code), { ticked: true, .../** @type {any} */ (o) });
    assert.equal(r.back.status, 303, String(error));
    assert.ok(r.back.location.startsWith(ON.DISCORD_LOGIN_PAGE), 'the return page says how it went');
    assert.deepEqual([r.finished.status, r.finished.body.error], [403, error]);
  }
  discord.down = true;
  const down = await signIn(S, 'norole', { ticked: true });
  discord.down = false;
  assert.deepEqual([down.back.status, down.finished.body.error], [303, 'discord-down']);
  assert.equal(S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, 0, 'no account was made');
});

test('open to every member: a member with no role signs in, and one still in screening or off the server is refused', async () => {
  const S = await standService(ANY_MEMBER);
  assert.equal(discordLoginOf(S.env)?.ready, true, 'no role list is needed');
  discord.people.plain = { id: '800000000000000031', username: 'plain', name: 'Plain', roles: [] };
  discord.people.screened = { id: '800000000000000032', username: 'screened', name: 'Screened', roles: [], pending: true };
  discord.people.outsider = { id: '800000000000000033', username: 'outsider', name: 'Outsider', roles: null };
  const made = await signIn(S, 'plain', { ticked: true });
  assert.deepEqual([made.finished.status, made.finished.body.name], [200, 'Plain']);
  assert.equal((await account(S, made.finished.body.secret)).status, 200);
  for (const code of ['screened', 'outsider']) {
    const refused = await signIn(S, code, { ticked: true });
    assert.deepEqual([refused.finished.status, refused.finished.body.error], [403, 'discord-member'], code);
  }
  assert.equal(S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, 1, 'only the member was made an account');
  // past the server's screening, the same Discord account gets in
  discord.people.screened.pending = false;
  assert.equal((await signIn(S, 'screened', { ticked: true })).finished.status, 200);
});

test('the setting opens a realm with no role list only where it is on and Discord is the one way in', () => {
  const noRoles = { ...ON, DISCORD_LOGIN_ROLES: '' };
  assert.deepEqual([discordLoginOf(ANY_MEMBER)?.ready, discordLoginOf(ANY_MEMBER)?.anyMember], [true, true]);
  for (const word of [undefined, '', 'off', 'yes', 'ON']) {
    const settings = discordLoginOf({ ...noRoles, DISCORD_LOGIN_ANY_MEMBER: word });
    assert.deepEqual([settings?.ready, settings?.anyMember], [false, false], String(word));
  }
  assert.deepEqual([discordLoginOf(ON)?.ready, discordLoginOf(ON)?.anyMember], [true, false], 'a role list alone is as it was');
  assert.equal(discordLoginOf({ ...ANY_MEMBER, DISCORD_LOGIN: 'on' })?.anyMember, false, 'beside the other ways in, no role is asked anyway');
  assert.equal(discordLoginOf({ ...ANY_MEMBER, DISCORD_LOGIN_GUILD: '' })?.ready, false, 'a server is still needed');
});

test('open to every member, a role list is not asked, and only an admins\' role makes an admin', async () => {
  const ADMIN = '900000000000000013';
  const S = await standService({ ...ANY_MEMBER, DISCORD_LOGIN_ROLES: QA, DISCORD_ADMIN_ROLES: ADMIN });
  const row = (/** @type {string} */ id) => S.env.DB._raw.prepare('SELECT * FROM players WHERE id = ?').get(id);
  discord.people.una = { id: '800000000000000034', username: 'una', name: 'Una', roles: [OTHER] };
  discord.people.ari = { id: '800000000000000035', username: 'ari', name: 'Ari', roles: [ADMIN] };
  const una = (await signIn(S, 'una', { ticked: true })).finished;
  const ari = (await signIn(S, 'ari', { ticked: true })).finished;
  assert.deepEqual([una.status, ari.status], [200, 200], 'a member outside the role list gets in');
  assert.deepEqual([row(una.body.id).discord_admin, isDeveloper(row(una.body.id), S.env)], [0, false]);
  assert.deepEqual([row(ari.body.id).discord_admin, isDeveloper(row(ari.body.id), S.env)], [1, true]);
});

test("Discord's word goes stale: the account is sent to ask again, and a role taken away keeps it out", async () => {
  const S = await standService(ON);
  discord.people.joe = { id: '800000000000000006', username: 'joe', name: 'Joe', roles: [QA] };
  const { finished } = await signIn(S, 'joe', { ticked: true });
  const { id, secret } = finished.body;
  S.env.DB._raw.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(DISCORD_FRESH_S + 60, id);
  const stale = await account(S, secret);
  assert.deepEqual([stale.status, (await stale.json()).error], [403, 'discord-again']);
  assert.equal((await S.call('/v1/auth/logout', {}, secret)).status, 200, 'it may still sign out');
  discord.people.joe.roles = [OTHER];
  assert.equal((await signIn(S, 'joe')).finished.body.error, 'discord-role');
  discord.people.joe.roles = [QA];
  const back = await signIn(S, 'joe');
  assert.deepEqual([back.finished.status, back.finished.body.id], [200, id]);
  assert.equal((await account(S, back.finished.body.secret)).status, 200);
});

test('a banned account is told its ban, and opened no session', async () => {
  const S = await standService(ON);
  discord.people.bad = { id: '800000000000000007', username: 'bad', name: 'Badone', roles: [QA] };
  const { finished } = await signIn(S, 'bad', { ticked: true });
  S.env.DB._raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(T0 * 2, 'cheating', finished.body.id);
  const r = await signIn(S, 'bad');
  assert.deepEqual([r.finished.status, r.finished.body.error], [403, 'banned']);
  assert.equal(S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions WHERE player_id = ?').get(finished.body.id).n, 1);
});

/** The game's card on the service: its storage, its flow, and `ask()`, which lets the card ask once whether Discord has answered. */
function cardOn(/** @type {any} */ S) {
  const kept = new Map();
  const storage = { getItem: (/** @type {string} */ k) => kept.get(k) ?? null, setItem: (/** @type {string} */ k, /** @type {string} */ v) => kept.set(k, v), removeItem: (/** @type {string} */ k) => kept.delete(k) };
  /** @type {(() => void)[]} */
  const waits = [];
  const flow = AccountFlow({ io: { fetch: (/** @type {any} */ u, /** @type {any} */ i) => S.fetch(u, i), base: 'https://accounts.invalid' }, storage, wait: () => new Promise((done) => waits.push(() => done(undefined))) });
  const until = async (/** @type {() => boolean} */ so) => {
    // bounded by time, not by turns: WebCrypto works off the loop, and a busy machine needs more turns than a quiet one
    const end = Date.now() + 10_000;
    while (!so() && Date.now() < end) await new Promise((r) => setImmediate(r));
    assert.ok(so(), 'the card got there');
  };
  /** Discord's way back followed as `code`, and the game's return page on this same device collecting it. */
  const followed = async (/** @type {string} */ code) => {
    followedAs(code, flow.discordLink);
    const res = await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${new URL(flow.discordLink).searchParams.get('state')}&code=${code}`);
    const hash = new URL(res.headers.get('location') ?? 'https://none.invalid/').hash;
    return collectReturn({ storage: /** @type {any} */ (storage), hash, nowMs: Date.now(), finish: (body) => finishAt((u, i) => S.fetch(u, i), 'https://accounts.invalid', body) });
  };
  return { flow, storage, until, followed, ask: () => waits.shift()?.(), waits };
}

test("the game's card: one press goes to Discord, and a Discord account new here is asked for its boxes once Discord has answered", async () => {
  const S = await standService(ON);
  discord.people.eve = { id: '800000000000000009', username: 'eve', name: 'Eve', roles: [QA] };
  const { flow, storage, until, followed, ask, waits } = cardOn(S);
  await flow.start();
  assert.equal(flow.stage, 'out', 'the card is up before the service is asked anything');
  flow.learnWays();
  await until(() => flow.discord.only);
  assert.equal(await flow.discordSignIn(), true, 'no box is asked before Discord');
  assert.equal(flow.stage, 'discord');
  assert.ok(flow.discordLink.startsWith(`${DISCORD_AUTHORIZE}?`));
  const returned = await followed('eve');
  assert.equal(returned.said, 'create', 'the return page sends the player back to the game to make the account');
  ask();
  await until(() => flow.stage === 'discordNew');
  assert.equal(flow.error, '');
  assert.ok(flow.discordHeld?.pass, 'the sign-in the service holds, for the boxes');
  assert.equal(S.env.DB._raw.prepare("SELECT COUNT(*) AS n FROM discord_signins WHERE name = 'Eve'").get().n, 0, 'nothing made yet');
  assert.equal(await flow.submit(), false, 'nothing is made without the boxes');
  flow.agree('terms', true);
  flow.agree('privacy', true);
  assert.equal(await flow.submit(), true, 'Create account with Discord, with no second visit to Discord');
  assert.equal(flow.stage, 'in');
  assert.deepEqual([flow.account.handle, flow.account.kind, flow.account.recoveryLeft], ['Eve', 'linked', null]);
  assert.deepEqual(flow.discordCard, { only: true, linked: true, name: 'Eve', canUnlink: false }, "the profile's Discord row");
  assert.equal(typeof storedSession(storage)?.secret, 'string');
  const kept = S.env.DB._raw.prepare('SELECT terms_version, privacy_version FROM players WHERE handle = ?').get('Eve');
  assert.deepEqual([kept.terms_version, kept.privacy_version], [ACCEPTED.terms, ACCEPTED.privacy], 'and the account keeps what was ticked');

  // signed in again, an account Discord already stands behind asks nothing
  await flow.signOut(false);
  assert.equal(await flow.discordSignIn(), true);
  await followed('eve');
  ask();
  await until(() => flow.stage === 'in');
  assert.equal(flow.account.handle, 'Eve');

  // Discord's word gone stale: the card's next read signs it out and offers Discord again
  S.env.DB._raw.prepare('UPDATE discord_signins SET checked_at = 0').run();
  await flow.start();
  assert.equal(flow.stage, 'out');
  assert.match(flow.error, /Discord again/);
  assert.equal(storedSession(storage), null);

  // a player who backs out is not asked after
  assert.equal(await flow.discordSignIn(), true);
  flow.go('out');
  const before = S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_logins').get().n;
  ask();
  await new Promise((r) => setImmediate(r));
  assert.deepEqual([flow.stage, waits.length, S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_logins').get().n], ['out', 0, before]);
});

test("the beta's config names Discord as its only way in once an application is named, and not before", () => {
  assert.deepEqual(realmDiscordVars({ clientId: '', guild: '', betaEntryRoles: [] }), []);
  const named = realmDiscordVars({ clientId: ON.DISCORD_CLIENT_ID, guild: GUILD, betaEntryRoles: [QA, STAFF] });
  const vars = varsOf(['[vars]', ...named].join('\n'));
  // the beta's own config carries the lines of the application it names, and nothing of Discord's while it names none
  const beta = varsOf(realmAccountToml('[vars]\nX = "1"\n'));
  assert.equal(beta.DISCORD_LOGIN, REALM_DISCORD.clientId ? 'only' : undefined);
  assert.equal(beta.X, '1');
  assert.equal(vars.DISCORD_LOGIN_REDIRECT, BETA_DISCORD_REDIRECT);
  const cfg = discordLoginOf(vars);
  assert.deepEqual([cfg?.only, cfg?.ready, cfg?.roles], [true, true, [QA, STAFF]]);
  // for a load test's hours a guest may sign in beside Discord: said by name, and nothing else is a mode
  assert.deepEqual(SIGN_IN_MODES, ['only', 'on']);
  const beside = discordLoginOf(varsOf(['[vars]', ...realmDiscordVars({ clientId: ON.DISCORD_CLIENT_ID, guild: GUILD, betaEntryRoles: [QA, STAFF] }, 'on')].join('\n')));
  assert.deepEqual([beside?.only, beside?.ready, beside?.roles], [false, true, [QA, STAFF]]);
  assert.equal(varsOf(realmAccountToml('[vars]\nX = "1"\n', { signIn: 'on' })).DISCORD_LOGIN, REALM_DISCORD.clientId ? 'on' : undefined);
  for (const bad of ['off', '', 'ONLY', 'none']) assert.throws(() => realmAccountToml('[vars]\n', { signIn: bad }), /DISCORD_LOGIN is only or on, not/, bad);
});

test('a new Discord account\'s sign-in is held for its boxes: its own pass and word finish it with them, once, within its life', async () => {
  const S = await standService(ON);
  discord.people.ned = { id: '800000000000000011', username: 'ned', name: 'Ned', roles: [QA] };
  const { started, pass, finish } = await heldSignIn(S, 'ned');
  assert.deepEqual(Object.values(await finish({})), [403, { error: 'discord-terms' }], 'asked for the boxes');
  assert.deepEqual(Object.values(await finish({})), [403, { error: 'discord-terms' }], 'and asked again: the sign-in is kept');
  assert.deepEqual(Object.values(await finish({ pass: `${pass.slice(1)}A`, ...ACCEPTED })), [404, { error: 'discord-state' }], 'never with another pass');
  assert.deepEqual(Object.values(await finish({ verifier: freshVerifierOf(), ...ACCEPTED })), [404, { error: 'discord-state' }], 'nor another word');
  assert.deepEqual(Object.values(await finish({ terms: '2000-01-01', privacy: '2000-01-01' })), [403, { error: 'terms-stale' }], 'old documents are said so');
  const made = await finish({ ...ACCEPTED });
  assert.equal(made.status, 200, JSON.stringify(made.body));
  assert.equal(typeof made.body.secret, 'string');
  assert.deepEqual(Object.values(await finish({ ...ACCEPTED })), [404, { error: 'discord-state' }], 'once');
  assert.equal(S.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_signins WHERE discord_id = ?').get('800000000000000011').n, 1);

  // a held sign-in runs out with the sign-in's own life
  discord.people.old = { id: '800000000000000012', username: 'old', name: 'Old', roles: [QA] };
  const late = await heldSignIn(S, 'old');
  assert.equal((await late.finish({})).body.error, 'discord-terms');
  S.env.DB._raw.prepare('UPDATE discord_logins SET created_at = created_at - ? WHERE state = ?').run(DISCORD_LOGIN_LIFE_S + 1, late.started.state);
  assert.deepEqual(Object.values(await late.finish({ ...ACCEPTED })), [404, { error: 'discord-state' }]);
  assert.ok(started.state);
});

/** A sign-in begun with no boxes ticked and answered by Discord for `code`: its state, pass and a finish that sends more. */
async function heldSignIn(/** @type {any} */ S, /** @type {string} */ code) {
  const verifier = freshVerifierOf();
  const challenge = Buffer.from(await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier))).toString('base64url');
  const started = (await S.call('/v1/auth/discord/start', { challenge, back: 'page' })).body;
  discord.sent[code] = new URL(started.url).searchParams.get('code_challenge') ?? '';
  const back = await S.fetch(`https://accounts.invalid/v1/auth/discord/callback?state=${started.state}&code=${code}`);
  const pass = new URLSearchParams(new URL(back.headers.get('location') ?? 'https://none.invalid/').hash.slice(1)).get('pass') ?? '';
  const finish = (/** @type {any} */ more) => S.call('/v1/auth/discord/finish', { state: started.state, verifier, pass, ...more });
  return { started, pass, finish };
}
const freshVerifierOf = () => Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(32))).toString('base64url');

test('a Discord name becomes a username the game takes, or Tester', () => {
  const rand = (/** @type {Uint8Array} */ b) => b.fill(5);
  assert.deepEqual(handlesFrom('Mack', rand), ['Mack', 'Mack05', 'Mack05', 'Mack05', 'Mack05']);
  assert.equal(handlesFrom('★ Sir Mc-Mobdon ★', rand)[0], 'SirMcMobdon');
  assert.equal(handlesFrom('42', rand)[0], 'Tester');
  assert.equal(handlesFrom('日本語', rand)[0], 'Tester');
  assert.ok(handlesFrom('a'.repeat(60), rand)[0].length <= 24);
});

test("where the config names Discord's admin roles, an account that holds one is a developer, by Discord's word at its last sign-in", async () => {
  const ADMIN = '900000000000000013';
  const S = await standService({ ...ON, DISCORD_LOGIN_ROLES: `${QA}, ${STAFF}, ${ADMIN}`, DISCORD_ADMIN_ROLES: ADMIN });
  const row = (/** @type {string} */ id) => S.env.DB._raw.prepare('SELECT * FROM players WHERE id = ?').get(id);
  assert.deepEqual(discordLoginOf(S.env)?.admins, [ADMIN]);
  // an admin of the Discord server signs in: the account is a developer, with the developer's title and glyph
  discord.people.ada = { id: '800000000000000021', username: 'ada', name: 'Ada', roles: [OTHER, ADMIN] };
  const made = await signIn(S, 'ada', { ticked: true });
  assert.equal(made.finished.status, 200);
  const ada = made.finished.body.id;
  assert.deepEqual([row(ada).discord_admin, discordAdmin(row(ada), S.env), isDeveloper(row(ada), S.env)], [1, true, true]);
  const me = await (await account(S, made.finished.body.secret)).json();
  assert.ok(JSON.stringify(me).includes('developer'), 'the account is told it holds the developer title');
  // a tester with no admin role is no developer
  discord.people.tom = { id: '800000000000000022', username: 'tom', name: 'Tom', roles: [QA] };
  const tom = (await signIn(S, 'tom', { ticked: true })).finished.body.id;
  assert.deepEqual([row(tom).discord_admin, isDeveloper(row(tom), S.env)], [0, false]);
  // the role taken away on Discord: the next sign-in takes the developer away
  discord.people.ada.roles = [QA];
  assert.equal((await signIn(S, 'ada')).finished.status, 200);
  assert.deepEqual([row(ada).discord_admin, isDeveloper(row(ada), S.env)], [0, false]);
  // and given back, it is back
  discord.people.ada.roles = [ADMIN];
  await signIn(S, 'ada');
  assert.equal(isDeveloper(row(ada), S.env), true);
  // a config that names no admin role reads the account's column as nothing: live names its developers by handle alone
  assert.equal(isDeveloper(row(ada), { ...S.env, DISCORD_ADMIN_ROLES: '' }), false);
  assert.equal(isDeveloper(row(ada), { ...S.env, DISCORD_ADMIN_ROLES: undefined }), false);
  assert.deepEqual(discordLoginOf({ ...ON, DISCORD_ADMIN_ROLES: 'not-a-role, 12' })?.admins, []);
});

test("the beta's config names Project Lead and Lead Developer as the roles whose holders are admins, among the roles that get in", () => {
  const projectLead = '1565712600707375134';
  const leadDeveloper = '1567392274487189655';
  const aedra = '1347304895283200081';
  assert.deepEqual(REALM_DISCORD.admins, [projectLead, leadDeveloper]);
  assert.ok(REALM_DISCORD.admins.every((role) => REALM_DISCORD.betaEntryRoles.includes(role)), 'an admin is one who gets in');
  assert.ok(REALM_DISCORD.betaEntryRoles.includes(aedra) && !REALM_DISCORD.admins.includes(aedra), 'Aedra gets in, with no admin powers');
  const vars = varsOf(['[vars]', ...realmDiscordVars()].join('\n'));
  assert.equal(vars.DISCORD_ADMIN_ROLES, REALM_DISCORD.admins.join(','));
  assert.deepEqual(discordLoginOf(vars)?.admins, [...REALM_DISCORD.admins]);
  // a Discord application with no admins named writes no such line
  assert.equal(realmDiscordVars({ clientId: ON.DISCORD_CLIENT_ID, guild: GUILD, betaEntryRoles: [QA] }).some((l) => l.startsWith('DISCORD_ADMIN_ROLES')), false);
});

test('signed in through Discord, a player takes an account that has a password, and the account they leave closes', async () => {
  const S = await standService();
  const old = await S.registered('Livehand');
  await S.registered('Otherhand');
  const tied = await S.registered('Tiedhand');
  Object.assign(S.env, ON);
  discord.people.taker = { id: '800000000000000041', username: 'taker', name: 'Taker', roles: [QA] };
  const fresh = (await signIn(S, 'taker', { ticked: true })).finished.body;
  const claim = (/** @type {any} */ body, /** @type {string} */ secret) => S.call('/v1/account/claim', body, secret);

  for (const body of [{ handle: 'Livehand', password: 'not the one at all' }, { handle: 'Nobodyhere', password: 'a good long one' }, { handle: 'Taker', password: 'a good long one' }]) {
    const r = await claim(body, fresh.secret);
    assert.deepEqual([r.status, r.body.error], [401, 'bad-login'], `${body.handle}: a wrong password, a name nobody holds and an account with no password are one answer`);
  }
  assert.equal((await claim({ handle: 'Livehand', password: 'a good long one' }, old.secret)).status, 403, 'an account no Discord account stands behind takes nothing');

  const took = await claim({ handle: 'Livehand', password: 'a good long one', label: 'test' }, fresh.secret);
  assert.deepEqual([took.status, took.body.id, took.body.name], [200, old.id, 'Livehand']);
  assert.equal((await account(S, took.body.secret)).status, 200, 'the account taken acts on its new session');
  assert.equal((await account(S, fresh.secret)).status, 401, 'the account left is signed out');
  assert.equal((await account(S, old.secret)).status, 401, 'and so is every session the account taken had');
  const again = await signIn(S, 'taker');
  assert.deepEqual([again.finished.status, again.finished.body.id], [200, old.id], 'Discord opens the account taken from then on');

  discord.people.second = { id: '800000000000000042', username: 'second', name: 'Second', roles: [QA] };
  const second = (await signIn(S, 'second', { ticked: true })).finished.body;
  const linked = await claim({ handle: 'Otherhand', password: 'a good long one' }, again.finished.body.secret);
  assert.deepEqual([linked.status, linked.body.error], [409, 'claim-linked'], 'a linked account links no other: the Discord sign-in stays tied to it');
  const taken = await claim({ handle: 'Livehand', password: 'a good long one' }, second.secret);
  assert.deepEqual([taken.status, taken.body.error], [409, 'claim-taken'], 'another Discord account cannot take it');
  assert.equal(S.env.DB._raw.prepare('SELECT player FROM discord_signins WHERE discord_id = ?').get('800000000000000042').player, second.id);

  // live tied an account to a Discord account: that Discord account links it, and no other
  S.env.DB._raw.prepare('INSERT INTO discord_links (discord_id, player_id, linked_at) VALUES (?, ?, ?)').run('800000000000000044', tied.id, T0);
  const wrong = await claim({ handle: 'Tiedhand', password: 'not the one at all' }, second.secret);
  assert.deepEqual([wrong.status, wrong.body.error], [401, 'bad-login'], 'a wrong password hears nothing of the tie');
  const other = await claim({ handle: 'Tiedhand', password: 'a good long one' }, second.secret);
  assert.deepEqual([other.status, other.body.error], [409, 'claim-taken'], 'another Discord account cannot link an account live tied');
  discord.people.owner = { id: '800000000000000044', username: 'owner', name: 'Owner', roles: [QA] };
  const owner = (await signIn(S, 'owner', { ticked: true })).finished.body;
  const own = await claim({ handle: 'Tiedhand', password: 'a good long one' }, owner.secret);
  assert.deepEqual([own.status, own.body.id], [200, tied.id], 'the Discord account live tied links it');
});

test('with Discord sign-in off, there is no account to take', async () => {
  const S = await standService();
  const g = await S.guest();
  const r = await S.call('/v1/account/claim', { handle: 'Anyone', password: 'a good long one' }, g.secret);
  assert.deepEqual([r.status, r.body.error], [404, 'not-found']);
});

test("the game's card: signed in through Discord, a player uses a live account by its name and password", async () => {
  const S = await standService();
  await S.registered('Cardhand');
  Object.assign(S.env, ON);
  discord.people.cara = { id: '800000000000000043', username: 'cara', name: 'Cara', roles: [QA] };
  const { flow, storage, until, followed, ask } = cardOn(S);
  await flow.start();
  flow.learnWays();
  await until(() => flow.discord.only);
  assert.equal(await flow.discordSignIn(), true);
  await followed('cara');
  ask();
  await until(() => flow.stage === 'discordNew');
  flow.agree('terms', true);
  flow.agree('privacy', true);
  assert.equal(await flow.submit(), true);
  assert.equal(flow.account.handle, 'Cara');

  flow.go('claim');
  flow.set('handle', 'Cardhand');
  flow.set('password', 'not the one at all');
  assert.equal(await flow.submit(), false);
  assert.equal(flow.stage, 'claim', 'a wrong password stays on the card, and says so');
  assert.ok(flow.error);
  flow.set('password', 'a good long one');
  assert.equal(await flow.submit(), true);
  assert.deepEqual([flow.stage, flow.account.handle, flow.note], ['in', 'Cardhand', 'Your live account is linked. Discord signs you in to it from now on.']);
  assert.equal((await account(S, storedSession(storage).secret)).status, 200, 'the session kept is the account taken');
});
