// Discord on the website: an account linked by Discord's own sign-in, a sign-in with that link through a device
// code, the linked member's role, each release's news, and the week's event - with Discord itself a stand-in.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import {
  discordSignInOn, linkedRoleOn, mintState, readState, mintTicket, readTicket, discordCallback, discordLinkFinish, discordLoginFinish, discordUnlink, setLinkedRole, DISCORD_AUTHORIZE, DISCORD_STATE_S, DISCORD_TICKET_S, DISCORD_RESULTS,
} from '../../server-account/src/discordSite.js';
import { siteUrl, discordLinkOn } from '../../server-account/src/siteSwitches.js';
import { discordNewsStep, discordEventsStep, reckoningEvent, newsPost, sweepDiscordEvents, discordNewsOn, discordEventsOn, NEWS_A_STEP, NEWS_TEXT_MAX, NEWS_FRESH_S, EVENT_AHEAD_S } from '../../server-account/src/discordClock.js';
import { DISCORD_APPROVER } from '../../server-account/src/deviceSignIn.js';
import { SITE_ASKS_MAX } from '../../server-account/src/site.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { appealCard, tellAppeals } from '../../server-account/src/appeals.js';
import {
  DISCORD_LINK_PATH, DISCORD_LINK_START_PATH, DISCORD_UNLINK_PATH, DISCORD_CALLBACK_PATH, DISCORD_LOGIN_START_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH, SITE_CONFIG_PATH, DELETE_PATH,
} from '../../src/net/sitePaths.js';
import { eraseStep, ERASE_GRACE_DAYS } from '../../server-account/src/accountErase.js';
import { seatWeekOf, seatWeekStartMs, SEAT_RECKONING_MS } from '../../src/net/townSeatLaw.js';
import { runCron, CRON_SITE } from '../../server-account/src/cron.js';
import { _resetSiteClockForTests } from '../../server-account/src/site.js';

const { subtle } = globalThis.crypto;
const ON = { DISCORD_LINK: 'on', DISCORD_CLIENT_ID: '112233445566778899', DISCORD_CLIENT_SECRET: 'secret', SITE_URL: 'https://site.example' };
const ROLES = { DISCORD_GUILD_ID: '900000000000000001', DISCORD_LINKED_ROLE: '900000000000000002', DISCORD_BOT_TOKEN: 'bot-token' };
const ORIGIN = 'https://accounts.invalid';
const nowS = () => Math.floor(Date.now() / 1000);

/** Discord, standing in: a code names a user, and every call to its API is kept. */
function discordFake(users = {}) {
  const calls = [];
  const fetchFn = async (url, init = {}) => {
    calls.push([init.method ?? 'GET', String(url), init.body ?? null, init.headers ?? {}]);
    if (String(url).endsWith('/oauth2/token')) {
      const code = new URLSearchParams(init.body).get('code');
      return users[code] ? Response.json({ access_token: `at-${code}` }) : new Response('{}', { status: 400 });
    }
    if (String(url).endsWith('/users/@me')) return Response.json(users[init.headers.authorization.slice('Bearer at-'.length)]);
    if (/\/roles\//.test(String(url))) return new Response(null, { status: 204 });
    if (/\/scheduled-events$/.test(String(url))) return Response.json({ id: '555000111' });
    if (/\/messages$/.test(String(url))) return Response.json({ id: '777000111' });
    return new Response('{}', { status: 404 });
  };
  return { calls, fetchFn };
}
const ctxOf = (stood, at = nowS()) => ({ db: stood.env.DB, nowS: at, subtle, rand: (bytes) => globalThis.crypto.getRandomValues(bytes) });
const stateOf = (url) => new URL(url).searchParams.get('state');
/** The ticket in the fragment of the address a browser is sent back to. */
const ticketOf = (back) => back.redirect.split('&ticket=')[1] ?? null;
const playerOf = (stood, who) => stood.env.DB._raw.prepare('SELECT * FROM players WHERE id = ?').get(who.id);
const PASSWORD = 'a good long one';

test('DISCORD off, nothing is offered and no door answers', async () => {
  const stood = await standService();
  const who = await stood.registered('Offline');
  assert.equal(discordLinkOn({}), false);
  assert.equal(discordLinkOn({ ...ON, SITE_URL: 'http://plain.example' }), false, 'the site\'s address is https');
  assert.equal(discordLinkOn({ ...ON, DISCORD_CLIENT_SECRET: '' }), false);
  assert.equal(discordSignInOn({ ...ON, DISCORD_SIGN_IN: 'on' }), false, 'signing in needs the device code too');
  assert.equal(linkedRoleOn({ DISCORD_GUILD_ID: '1' }), false);
  assert.equal(siteUrl({ SITE_URL: 'https://site.example/' }), 'https://site.example');
  assert.deepEqual((await stood.call(DISCORD_LINK_PATH, {}, who.secret)).body, { on: false, signIn: false, linked: null });
  assert.deepEqual(await stood.call(DISCORD_LINK_START_PATH, {}, who.secret), { status: 404, body: { error: 'discord-off' } });
  assert.equal((await stood.call(DISCORD_LOGIN_START_PATH, { code: 'ABCD-EFGH' })).status, 404);
  assert.equal((await stood.fetch(`${ORIGIN}${DISCORD_CALLBACK_PATH}?code=x&state=y`)).status, 404);
  const config = await (await stood.fetch(`${ORIGIN}${SITE_CONFIG_PATH}`)).json();
  assert.deepEqual([config.discord, config.discordSignIn], [false, false]);
});

test('DISCORD a state is the service\'s own, for one trip, for a while', async () => {
  const stood = await standService(ON);
  const ctx = ctxOf(stood, 1_800_000_000);
  const state = await mintState(ctx, stood.env, { kind: 'link', player: 'p1' });
  assert.deepEqual(await readState(ctx, stood.env, state), { kind: 'link', player: 'p1', until: 1_800_000_000 + DISCORD_STATE_S });
  assert.equal(await readState({ ...ctx, nowS: ctx.nowS + DISCORD_STATE_S }, stood.env, state), null, 'lapsed');
  const [said, mark] = state.split('.');
  assert.equal(await readState(ctx, stood.env, `${said}x.${mark}`), null, 'changed');
  assert.equal(await readState(ctx, stood.env, `${said}.${mark}.more`), null);
  assert.equal(await readState(ctx, stood.env, 7), null);
  const other = await standService(ON);
  assert.equal(await readState(ctxOf(other, 1_800_000_000), other.env, state), null, 'another service\'s key');
});

test('DISCORD an account is linked by a trip to Discord and the ticket it comes back with, given its role, and unlinked', async () => {
  const stood = await standService({ ...ON, ...ROLES });
  const who = await stood.registered('Linker');
  assert.deepEqual(await stood.call(DISCORD_LINK_START_PATH, {}, who.secret), { status: 401, body: { error: 'bad-login' } }, 'a link is a way in, so the password is asked');
  const started = (await stood.call(DISCORD_LINK_START_PATH, { password: PASSWORD }, who.secret)).body;
  const url = new URL(started.url);
  assert.equal(`${url.origin}${url.pathname}`, DISCORD_AUTHORIZE);
  assert.deepEqual([url.searchParams.get('client_id'), url.searchParams.get('scope'), url.searchParams.get('redirect_uri')], [ON.DISCORD_CLIENT_ID, 'identify', `${ORIGIN}${DISCORD_CALLBACK_PATH}`]);
  assert.equal(started.url.includes(ON.DISCORD_CLIENT_SECRET), false);

  const discord = discordFake({ good: { id: '424242424242', username: 'linker_d', global_name: 'Linker D' } });
  const ctx = ctxOf(stood);
  const back = await discordCallback(ctx, stood.env, { code: 'good', state: stateOf(started.url) }, ORIGIN, discord.fetchFn);
  assert.match(back.redirect, /^https:\/\/site\.example\/account\/\?discord=linked#overview&ticket=[\w-]+\.[\w-]+$/);
  const token = discord.calls.find(([, at]) => at.endsWith('/oauth2/token'));
  assert.equal(new URLSearchParams(token[2]).get('client_secret'), 'secret');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0, 'the door a browser comes back to links nothing');
  assert.equal(discord.calls.some(([, at]) => at.includes('/roles/')), false, 'and gives no role');

  const linked = await discordLinkFinish(ctx, stood.env, playerOf(stood, who), { ticket: ticketOf(back) }, discord.fetchFn);
  assert.deepEqual([linked.on, linked.linked.name], [true, 'linker_d'], 'the unique username, never the name shown');
  const role = discord.calls.find(([, at]) => at.includes('/roles/'));
  assert.deepEqual([role[0], role[1].endsWith(`/guilds/${ROLES.DISCORD_GUILD_ID}/members/424242424242/roles/${ROLES.DISCORD_LINKED_ROLE}`), role[3].authorization], ['PUT', true, 'Bot bot-token']);
  const link = (await stood.call(DISCORD_LINK_PATH, {}, who.secret)).body;
  assert.deepEqual([link.on, link.linked.name], [true, 'linker_d']);
  assert.deepEqual(Object.keys(stood.env.DB._raw.prepare('SELECT discord_id, discord_name FROM discord_links').get()), ['discord_id', 'discord_name']);
  // unlinked: the link goes, and the role is taken back
  const before = discord.calls.length;
  assert.deepEqual(await discordUnlink(ctx, stood.env, playerOf(stood, who), discord.fetchFn), { unlinked: 1, name: 'Linker' });
  const taken = discord.calls.slice(before).find(([, at]) => at.includes('/roles/'));
  assert.deepEqual([taken?.[0], taken?.[1].endsWith(`/members/424242424242/roles/${ROLES.DISCORD_LINKED_ROLE}`)], ['DELETE', true], 'unlinking takes the role back');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);

  for (const [query, why] of [[{ code: 'good', state: 'x.y' }, 'a state that is not the service\'s'], [{ code: 'nope', state: stateOf(started.url) }, 'a code Discord refuses'], [{ state: stateOf(started.url) }, 'no code']])
    assert.deepEqual(await discordCallback(ctx, stood.env, query, ORIGIN, discord.fetchFn), { redirect: 'https://site.example/account/?discord=failed#overview' }, why);
  for (const word of ['linked', 'failed']) assert.ok(DISCORD_RESULTS.includes(word));
});

test('DISCORD a guest links nothing: a way in left on a guest\'s row would open the account somebody registers on it', async () => {
  const stood = await standService(ON);
  const guest = await stood.guest();
  assert.deepEqual(await stood.call(DISCORD_LINK_START_PATH, {}, guest.secret), { status: 400, body: { error: 'not-registered' } });
  // nor does a ticket made for the row end a link on it
  const ctx = ctxOf(stood);
  const ticket = await mintTicket(ctx, stood.env, { kind: 'link', player: guest.id, discord: '424242424242', name: 'planter' });
  assert.deepEqual(await stood.call(DISCORD_LINK_PATH, { ticket }, guest.secret), { status: 400, body: { error: 'not-registered' } });
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);
  // a row that holds a link by any other means loses it, and its role, when it is registered
  const withRole = await standService({ ...ON, ...ROLES });
  const planted = await withRole.guest();
  withRole.env.DB._raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('555000000000000009', ?, 'planter', 1)").run(planted.id);
  const real = globalThis.fetch;
  const calls = [];
  globalThis.fetch = async (url, init) => {
    calls.push([init.method, String(url)]);
    return new Response(null, { status: 204 });
  };
  try {
    assert.equal((await withRole.call('/v1/auth/register', { handle: 'Victim', password: PASSWORD, ...ACCEPTED }, planted.secret)).status, 200);
  } finally {
    globalThis.fetch = real;
  }
  assert.equal(withRole.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);
  assert.deepEqual(calls.map(([method, url]) => [method, url.endsWith('/members/555000000000000009/roles/900000000000000002')]), [['DELETE', true]]);
});

test('DISCORD the links a removed feature left are gone: only Discord\'s own sign-in makes one', () => {
  // the tables as they stood before this migration, holding rows nobody proved a password for
  const dir = new URL('../../server-account/migrations/', import.meta.url);
  const files = readdirSync(dir).filter((name) => name.endsWith('.sql')).sort();
  const last = files.findIndex((name) => name.startsWith('0231_'));
  assert.ok(last > 0, 'the migration is there');
  const db = new DatabaseSync(':memory:');
  for (const name of files.slice(0, last)) db.exec(readFileSync(new URL(name, dir), 'utf8'));
  db.prepare("INSERT INTO players (id, handle, handle_lc, guest_name, created_at, last_seen) VALUES ('p1', 'Victim', 'victim', 'G', 1, 1)").run();
  db.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at, dm) VALUES ('555000000000000001', 'p1', 'thief', 1, 255)").run();
  db.prepare("INSERT INTO discord_link_codes (code_hash, player_id, made_at, expires_at) VALUES ('h', 'p1', 1, 9999999999)").run();
  db.exec(readFileSync(new URL(files[last], dir), 'utf8'));
  for (const table of ['discord_links', 'discord_link_codes']) assert.equal(db.prepare(`SELECT COUNT(*) AS n FROM ${table}`).get().n, 0, table);
  assert.equal(db.prepare("SELECT handle FROM players WHERE id = 'p1'").get().handle, 'Victim', 'and nothing else of the account');
  const indexed = db.prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND name LIKE 'idx_%' ORDER BY name").all().map((row) => row.name);
  for (const name of ['idx_letters_from', 'idx_blocks_blocked', 'idx_passkey_challenges_player', 'idx_auth_device_codes_player', 'idx_guild_invites_by']) assert.ok(indexed.includes(name), name);
  // each of the erasure's and the recovery's lookups is found by its index, never by a walk of the table
  const plan = (sql) => db.prepare(`EXPLAIN QUERY PLAN ${sql}`).all().map((row) => row.detail).join(' | ');
  for (const sql of [
    "UPDATE letters SET from_name = '' WHERE from_id = 'p1'", "DELETE FROM blocks WHERE player = 'p1'", "DELETE FROM blocks WHERE blocked = 'p1'",
    "DELETE FROM passkey_challenges WHERE player_id = 'p1'", "DELETE FROM auth_device_codes WHERE player_id = 'p1'", "DELETE FROM guild_invites WHERE by_name = 'Victim'",
  ]) {
    assert.match(plan(sql), /USING (COVERING )?INDEX|USING PRIMARY KEY/, sql);
    assert.doesNotMatch(plan(sql), /\bSCAN\b/, sql);
  }
});

test('DISCORD a device code approved through Discord stands on the link: it opens nothing once the account is recovered, unlinked or erased', async (t) => {
  t.mock.method(console, 'error', () => {});
  const stood = await standService({ ...ON, DISCORD_SIGN_IN: 'on', DEVICE_SIGN_IN: 'on', ACCOUNT_DELETE: 'on' });
  const raw = stood.env.DB._raw;
  const discord = discordFake({ thief: { id: '555000000000000001', username: 'thief' } });
  const ctx = ctxOf(stood);
  const guest = await stood.guest();
  const made = (await stood.call('/v1/auth/register', { handle: 'Owner', password: PASSWORD, set: true, ...ACCEPTED }, guest.secret)).body;
  const link = () => raw.prepare("INSERT OR REPLACE INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('555000000000000001', ?, 'thief', 1)").run(guest.id);
  // whoever holds the Discord account arms a code: approved, and the request cut before its session is taken
  const armed = async () => {
    link();
    const device = (await stood.call(DEVICE_START_PATH, { label: 'armed' })).body;
    const started = (await stood.call(DISCORD_LOGIN_START_PATH, { code: device.code })).body;
    const back = await discordCallback(ctx, stood.env, { code: 'thief', state: stateOf(started.url) }, ORIGIN, discord.fetchFn);
    const real = stood.env.DB.prepare.bind(stood.env.DB);
    let cut = true;
    stood.env.DB.prepare = (sql) => {
      if (cut && sql.startsWith('SELECT player_id, approved_by, label, expires_at FROM auth_device_codes')) {
        cut = false;
        throw new Error('the request was cut here');
      }
      return real(sql);
    };
    const died = await stood.call(DEVICE_POLL_PATH, { device: device.device, ticket: ticketOf(back) });
    stood.env.DB.prepare = real;
    assert.equal(died.status, 500);
    assert.deepEqual({ ...raw.prepare('SELECT player_id, approved_by FROM auth_device_codes WHERE player_id IS NOT NULL').get() }, { player_id: guest.id, approved_by: `${DISCORD_APPROVER}555000000000000001` }, 'the row says by what it was approved');
    return device.device;
  };
  const sessions = () => raw.prepare('SELECT COUNT(*) AS n FROM sessions WHERE player_id = ?').get(guest.id).n;

  // unlinked: the code is worth nothing
  const first = await armed();
  assert.equal((await stood.call(DISCORD_UNLINK_PATH, {}, guest.secret)).body.unlinked, 1);
  const before = sessions();
  assert.deepEqual(await stood.call(DEVICE_POLL_PATH, { device: first }), { status: 410, body: { error: 'device-gone' } });
  assert.equal(sessions(), before, 'no session was opened by it');

  // linked to another player meanwhile: the id still names a link, and not this account's
  const second = await armed();
  const other = await stood.registered('Other');
  raw.prepare('UPDATE discord_links SET player_id = ? WHERE discord_id = ?').run(other.id, '555000000000000001');
  assert.equal((await stood.call(DEVICE_POLL_PATH, { device: second })).status, 410);
  raw.prepare('DELETE FROM discord_links').run();

  // recovered: the link, the code and every session go in the recovery's own write
  const third = await armed();
  const back = await stood.call('/v1/auth/recover', { handle: 'Owner', code: made.recoveryCodes[0], password: 'the owner has it back', set: true });
  assert.equal(back.status, 200);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM auth_device_codes WHERE player_id IS NOT NULL').get().n, 0, 'an approved code goes with the old password');
  assert.equal((await stood.call(DEVICE_POLL_PATH, { device: third })).status, 410);
  assert.deepEqual(raw.prepare('SELECT id FROM sessions WHERE player_id = ?').all(guest.id).map((row) => row.id), [back.body.sessionId], 'the owner\'s, and no other');

  // while the link stands, the same code does open: the guard is the link and nothing more
  const fourth = await armed();
  const opened = await stood.call(DEVICE_POLL_PATH, { device: fourth });
  assert.deepEqual([opened.status, opened.body.id], [200, guest.id]);

  // erased: the owner asks for the account to be deleted with a code armed, and its days run out. The link and the
  // code go with the person, and the code opens nothing: no session, on a row that is nobody's now
  const fifth = await armed();
  assert.equal((await stood.call(DELETE_PATH, { password: 'the owner has it back' }, back.body.secret)).status, 200);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM auth_device_codes WHERE player_id = ?').get(guest.id).n, 1, 'the armed code waits out the days');
  assert.equal(await eraseStep({ db: stood.env.DB, nowS: nowS() + ERASE_GRACE_DAYS * 86400 + 1 }, stood.env), 1);
  assert.deepEqual({ ...raw.prepare('SELECT handle, password FROM players WHERE id = ?').get(guest.id) }, { handle: null, password: null }, 'the account is erased');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n + raw.prepare('SELECT COUNT(*) AS n FROM auth_device_codes WHERE player_id IS NOT NULL').get().n, 0);
  assert.deepEqual(await stood.call(DEVICE_POLL_PATH, { device: fifth }), { status: 410, body: { error: 'device-gone' } });
  assert.equal(sessions(), 0, 'and the erased row has no session');
});

test('DISCORD the door a browser comes back to is counted where every isolate sees it', async () => {
  const stood = await standService(ON);
  const raw = stood.env.DB._raw;
  const back = (ip) => stood.fetch(`${ORIGIN}${DISCORD_CALLBACK_PATH}?code=x&state=bad`, { redirect: 'manual', headers: { 'cf-connecting-ip': ip } });
  assert.equal((await back('2001:db8:5:5::1')).status, 302);
  assert.equal((await back('2001:db8:5:5::2')).status, 302);
  assert.deepEqual(raw.prepare("SELECT key, count FROM rate_limits WHERE key LIKE 'ip:%'").all().map((row) => [row.key, row.count]), [['ip:2001:db8:5:5::/64', 2]], 'in the database, by the address\'s block');
  // the database's count refuses, whatever this isolate has seen
  raw.prepare("UPDATE rate_limits SET count = 60 WHERE key = 'ip:2001:db8:5:5::/64'").run();
  assert.equal((await back('2001:db8:5:5::3')).status, 429);
  assert.equal((await back('203.0.113.200')).status, 302, 'another caller is not held');
  assert.ok(SITE_ASKS_MAX > 0);
});

test('DISCORD a link begun by one account and finished at Discord by another person links nothing of theirs', async () => {
  const stood = await standService(ON);
  const taker = await stood.registered('Taker');
  const victim = await stood.registered('Victim');
  const discord = discordFake({ theirs: { id: '777777777777', username: 'victim_d' } });
  const ctx = ctxOf(stood);
  // the taker hands the address of its own trip to the victim, who signs in at Discord
  const started = (await stood.call(DISCORD_LINK_START_PATH, { password: PASSWORD }, taker.secret)).body;
  const back = await discordCallback(ctx, stood.env, { code: 'theirs', state: stateOf(started.url) }, ORIGIN, discord.fetchFn);
  const ticket = ticketOf(back);
  assert.ok(ticket, 'the victim\'s browser is handed the ticket; the taker never sees it');
  assert.deepEqual(await stood.call(DISCORD_LINK_PATH, { ticket }, victim.secret), { status: 400, body: { error: 'discord-failed' } }, 'the victim\'s own session cannot end the taker\'s trip');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);
  // a ticket is not a state, a state not a ticket, and a changed or lapsed ticket is nobody's
  assert.equal(await readTicket(ctx, stood.env, stateOf(started.url)), null);
  assert.equal(await readState(ctx, stood.env, ticket), null);
  assert.equal(await readTicket({ ...ctx, nowS: ctx.nowS + DISCORD_TICKET_S }, stood.env, ticket), null, 'lapsed');
  const [said, mark] = ticket.split('.');
  assert.equal((await stood.call(DISCORD_LINK_PATH, { ticket: `${said}x.${mark}` }, taker.secret)).body.error, 'discord-failed');
  const login = await mintTicket(ctx, stood.env, { kind: 'login', player: taker.id, discord: '777777777777', code: 'ABCDEFGH' });
  assert.equal((await stood.call(DISCORD_LINK_PATH, { ticket: login }, taker.secret)).body.error, 'discord-failed', 'a sign-in\'s ticket links nothing');
  // and the account that began it, on its own browser, is the one it links
  assert.equal((await stood.call(DISCORD_LINK_PATH, { ticket }, taker.secret)).body.linked.name, 'victim_d');
});

test('DISCORD a Discord account another player holds is not taken, and the asker keeps its own link', async () => {
  const stood = await standService(ON);
  const first = await stood.registered('Holder');
  const second = await stood.registered('Asker');
  const discord = discordFake({ one: { id: '111111111111', username: 'one' }, two: { id: '222222222222', username: 'two' }, three: { id: '333333333333', username: 'three' } });
  const ctx = ctxOf(stood);
  const trip = async (who, code) => {
    const back = await discordCallback(ctx, stood.env, { code, state: await mintState(ctx, stood.env, { kind: 'link', player: who.id }) }, ORIGIN, discord.fetchFn);
    return stood.call(DISCORD_LINK_PATH, { ticket: ticketOf(back) }, who.secret);
  };
  assert.equal((await trip(first, 'one')).body.linked.name, 'one');
  assert.equal((await trip(second, 'two')).body.linked.name, 'two');
  assert.deepEqual(await trip(second, 'one'), { status: 409, body: { error: 'discord-taken' } });
  const rows = stood.env.DB._raw.prepare('SELECT discord_id, player_id FROM discord_links ORDER BY discord_id').all();
  assert.deepEqual(rows.map((row) => [row.discord_id, row.player_id]), [['111111111111', first.id], ['222222222222', second.id]]);
  assert.equal((await trip(second, 'three')).body.linked.name, 'three');
  assert.equal(stood.env.DB._raw.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').get(second.id).discord_id, '333333333333', 'linking another Discord account moves the link');
  assert.deepEqual((await stood.call(DISCORD_UNLINK_PATH, {}, second.secret)).body.unlinked, 1);
  assert.deepEqual((await stood.call(DISCORD_UNLINK_PATH, {}, second.secret)).body, { unlinked: 0 });
});

test('DISCORD a linked account signs in with Discord: the trip comes back with a ticket, and the page that began ends it with its secret', async () => {
  const stood = await standService({ ...ON, DISCORD_SIGN_IN: 'on', DEVICE_SIGN_IN: 'on' });
  const who = await stood.registered('Signer');
  stood.env.DB._raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('565656565656', ?, 'signer_d', 1)").run(who.id);
  const discord = discordFake({ mine: { id: '565656565656', username: 'signer_d' }, stranger: { id: '999999999999', username: 'nobody' } });
  const ctx = ctxOf(stood);
  const config = await (await stood.fetch(`${ORIGIN}${SITE_CONFIG_PATH}`)).json();
  assert.deepEqual([config.discord, config.discordSignIn], [true, true]);

  const device = (await stood.call(DEVICE_START_PATH, { label: 'Website' })).body;
  assert.equal((await stood.call(DISCORD_LOGIN_START_PATH, { code: 'nope' })).status, 404);
  const started = (await stood.call(DISCORD_LOGIN_START_PATH, { code: device.code })).body;
  assert.match(started.url, /^https:\/\/discord\.com\/oauth2\/authorize\?/);
  assert.deepEqual(await discordCallback(ctx, stood.env, { code: 'stranger', state: stateOf(started.url) }, ORIGIN, discord.fetchFn), { redirect: 'https://site.example/account/?discord=failed#sign-in' }, 'a Discord account no player linked');
  const back = await discordCallback(ctx, stood.env, { code: 'mine', state: stateOf(started.url) }, ORIGIN, discord.fetchFn);
  assert.match(back.redirect, /^https:\/\/site\.example\/account\/\?discord=signed#sign-in&ticket=[\w-]+\.[\w-]+$/);
  assert.deepEqual((await stood.call(DEVICE_POLL_PATH, { device: device.device })).body, { pending: true }, 'the door a browser comes back to approves nothing');
  const session = (await stood.call(DEVICE_POLL_PATH, { device: device.device, ticket: ticketOf(back) })).body;
  assert.deepEqual([session.id, session.kind], [who.id, 'linked']);
  assert.equal((await stood.call('/v1/auth/session', {}, session.secret)).status, 200);
  assert.deepEqual(await stood.call(DEVICE_POLL_PATH, { device: device.device, ticket: ticketOf(back) }), { status: 400, body: { error: 'discord-failed' } }, 'a ticket opens one session');

  stood.env.DB._raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 3600, who.id);
  const again = (await stood.call(DEVICE_START_PATH, {})).body;
  const next = (await stood.call(DISCORD_LOGIN_START_PATH, { code: again.code })).body;
  assert.match((await discordCallback(ctx, stood.env, { code: 'mine', state: stateOf(next.url) }, ORIGIN, discord.fetchFn)).redirect, /discord=banned#sign-in$/);
  assert.deepEqual((await stood.call(DEVICE_POLL_PATH, { device: again.device })).body, { pending: true }, 'a banned account is handed no ticket');
});

test('DISCORD a sign-in begun by one person and finished at Discord by another opens nothing for the one who began', async () => {
  const stood = await standService({ ...ON, DISCORD_SIGN_IN: 'on', DEVICE_SIGN_IN: 'on' });
  const victim = await stood.registered('Mark');
  stood.env.DB._raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('818181818181', ?, 'mark_d', 1)").run(victim.id);
  const discord = discordFake({ theirs: { id: '818181818181', username: 'mark_d' } });
  const ctx = ctxOf(stood);
  // the taker asks for a device code and the address of a trip for it, and hands that address to the victim
  const taker = (await stood.call(DEVICE_START_PATH, { label: 'Taker' })).body;
  const started = (await stood.call(DISCORD_LOGIN_START_PATH, { code: taker.code })).body;
  const back = await discordCallback(ctx, stood.env, { code: 'theirs', state: stateOf(started.url) }, ORIGIN, discord.fetchFn);
  const ticket = ticketOf(back);
  assert.ok(ticket, 'the victim signed in at Discord, and the victim\'s browser holds the ticket');
  assert.deepEqual((await stood.call(DEVICE_POLL_PATH, { device: taker.device })).body, { pending: true }, 'the taker, who holds the secret and no ticket, is handed nothing');
  // the victim's browser holds a ticket and no secret of that code: with a secret of its own it opens nothing either
  const own = (await stood.call(DEVICE_START_PATH, {})).body;
  assert.deepEqual(await stood.call(DEVICE_POLL_PATH, { device: own.device, ticket }), { status: 400, body: { error: 'discord-failed' } });
  assert.equal((await stood.call(DEVICE_POLL_PATH, { ticket })).body.error, 'discord-failed');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM auth_device_codes WHERE player_id IS NOT NULL').get().n, 0);
  // a link's ticket signs nobody in, and a link that went before the trip ended opens nothing
  const linkTicket = await mintTicket(ctx, stood.env, { kind: 'link', player: victim.id, discord: '818181818181', name: 'mark_d' });
  assert.equal((await stood.call(DEVICE_POLL_PATH, { device: taker.device, ticket: linkTicket })).body.error, 'discord-failed');
  stood.env.DB._raw.prepare('DELETE FROM discord_links WHERE player_id = ?').run(victim.id);
  assert.deepEqual(await discordLoginFinish(ctx, stood.env, { device: taker.device, ticket }), { error: 'discord-failed' });
});

test('DISCORD the service sends the browser back with a redirect, and a member off the server is no failure', async () => {
  const stood = await standService(ON);
  const res = await stood.fetch(`${ORIGIN}${DISCORD_CALLBACK_PATH}?code=x&state=bad`, { redirect: 'manual' });
  assert.equal(res.status, 302);
  assert.equal(res.headers.get('location'), 'https://site.example/account/?discord=failed#overview');
  assert.equal(res.headers.get('cache-control'), 'no-store');
  assert.equal((await stood.fetch(`${ORIGIN}${DISCORD_CALLBACK_PATH}`, { method: 'POST', body: '{}', headers: { 'content-type': 'application/json' } })).status, 405);
  const gone = async () => new Response(null, { status: 404 });
  assert.equal(await setLinkedRole({ ...ROLES }, gone, '1', true), false);
  assert.equal(await setLinkedRole({}, gone, '1', true), false);
});

test('DISCORD each release\'s news is posted once, a few a step', async () => {
  const env = { DISCORD_NEWS: 'on', DISCORD_NEWS_CHANNEL: '800000000000000001', DISCORD_BOT_TOKEN: 'bot-token', SITE_URL: 'https://site.example' };
  const stood = await standService(env);
  const raw = stood.env.DB._raw;
  assert.equal(discordNewsOn(env), true);
  assert.equal(discordNewsOn({ ...env, DISCORD_NEWS: 'off' }), false);
  for (let i = 0; i < NEWS_A_STEP + 1; i++) raw.prepare('INSERT INTO site_news (id, at, update_no, title, notes) VALUES (?, ?, NULL, ?, ?)').run(`v${i}`, 1_800_000_000 + i, `Update ${i}`, `# Notes\n\n- line ${i}`);
  const discord = discordFake();
  const ctx = ctxOf(stood);
  assert.equal(await discordNewsStep(ctx, stood.env, discord.fetchFn), NEWS_A_STEP);
  assert.equal(await discordNewsStep(ctx, stood.env, discord.fetchFn), 1);
  assert.equal(await discordNewsStep(ctx, stood.env, discord.fetchFn), 0);
  assert.equal(discord.calls.length, NEWS_A_STEP + 1);
  const [method, url, body] = discord.calls[0];
  assert.deepEqual([method, url.endsWith('/channels/800000000000000001/messages')], ['POST', true]);
  const post = JSON.parse(body);
  assert.deepEqual([post.embeds[0].title, post.embeds[0].url, post.allowed_mentions.parse.length], ['Update 0', 'https://site.example/news/', 0]);
  const long = newsPost({ title: 'x', notes: 'word '.repeat(1000), at: 1 }, null);
  assert.ok(long.embeds[0].description.length <= NEWS_TEXT_MAX + 4 && long.embeds[0].description.endsWith('...'));

  raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('late', 1800000100, 'Late', 'n')").run();
  assert.equal(await discordNewsStep(ctx, stood.env, async () => new Response('{}', { status: 503 })), 0);
  assert.equal(raw.prepare("SELECT told FROM site_news WHERE id = 'late'").get().told, 0, 'one Discord could not take waits');
  // Discord refuses the bot itself (its token, its leave in the channel, a channel that is not there): no post is at
  // fault, and none is given up
  raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('later', 1800000200, 'Later', 'n')").run();
  for (const status of [401, 403, 404]) {
    let asked = 0;
    const refused = async () => {
      asked += 1;
      return new Response('{}', { status });
    };
    assert.equal(await discordNewsStep(ctx, stood.env, refused), 0);
    assert.equal(asked, 1, `${status}: the step stops at the first`);
    assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_news WHERE told = 0').get().n, 2, `${status}: both still wait`);
  }
  assert.equal(await discordNewsStep(ctx, stood.env, async () => new Response('{}', { status: 400 })), 0);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_news WHERE told = 0').get().n, 0, 'a post Discord refuses for itself is not sent again');
});

test('DISCORD the news switched on late posts the newest release, not every release since the site began', async () => {
  const env = { DISCORD_NEWS: 'on', DISCORD_NEWS_CHANNEL: '800000000000000001', DISCORD_BOT_TOKEN: 'bot-token', SITE_URL: 'https://site.example' };
  const stood = await standService(env);
  const raw = stood.env.DB._raw;
  const at = 1_800_000_000;
  // forty releases written while the switch was off, a day apart; the last one an hour ago
  for (let i = 0; i < 40; i++) raw.prepare('INSERT INTO site_news (id, at, title, notes) VALUES (?, ?, ?, ?)').run(`old${i}`, at - 3600 - i * 86400, `Update ${40 - i}`, 'n');
  const discord = discordFake();
  const ctx = ctxOf(stood, at);
  assert.equal(await discordNewsStep(ctx, stood.env, discord.fetchFn), 2, 'the two inside the window');
  assert.deepEqual(discord.calls.map(([, , body]) => JSON.parse(body).embeds[0].title), ['Update 39', 'Update 40'], 'oldest of them first');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM site_news WHERE told = 0').get().n, 0, 'the rest are marked told, unsent');
  assert.equal(await discordNewsStep({ ...ctx, nowS: at + 3600 }, stood.env, discord.fetchFn), 0);
  assert.equal(discord.calls.length, 2);
  assert.equal(NEWS_FRESH_S, 2 * 86400);
  // off, nothing is marked: the rows wait for whoever turns it on, and the window is asked then
  raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('waits', ?, 'Waits', 'n')").run(at - 10 * 86400);
  assert.equal(await discordNewsStep(ctx, { ...stood.env, DISCORD_NEWS: 'off' }, discord.fetchFn), 0);
  assert.equal(raw.prepare("SELECT told FROM site_news WHERE id = 'waits'").get().told, 0);
});

test('DISCORD while Discord refuses the bot nothing is given up: the step says so once by its switch, and no news is marked told unsent', async (t) => {
  const warned = [];
  t.mock.method(console, 'warn', (...words) => warned.push(words.join(' ')));
  const env = {
    DISCORD_NEWS: 'on', DISCORD_NEWS_CHANNEL: '800000000000000001', DISCORD_EVENTS: 'on', DISCORD_GUILD_ID: '900000000000000001', DISCORD_BOT_TOKEN: 'bot-token-kept-quiet',
    APPEALS: 'on', APPEALS_DISCORD: 'on', DISCORD_MOD_CHANNEL: '800000000000000003',
  };
  const stood = await standService(env);
  const raw = stood.env.DB._raw;
  const at = 1_800_000_000;
  const answers = (...statuses) => {
    const calls = [];
    const fetchFn = async (url) => {
      calls.push(String(url));
      const status = statuses[Math.min(calls.length, statuses.length) - 1];
      return status < 300 ? Response.json({ id: '777000111' }) : new Response('{}', { status });
    };
    return { calls, fetchFn };
  };
  const untold = () => raw.prepare('SELECT id FROM site_news WHERE told = 0 ORDER BY at').all().map((row) => row.id);
  raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('n1', ?, 'One', 'n'), ('n2', ?, 'Two', 'n')").run(at - 60, at - 30);
  // an hour after an hour of refusals: each step asks once, marks nothing, and the log is told once
  for (const status of [403, 401, 404]) {
    const shut = answers(status);
    for (let hour = 0; hour < 5; hour++) assert.equal(await discordNewsStep(ctxOf(stood, at + hour * 3600), stood.env, shut.fetchFn), 0);
    assert.deepEqual([shut.calls.length, untold()], [5, ['n1', 'n2']], String(status));
  }
  const said = warned.filter((line) => line.includes('DISCORD_NEWS'));
  assert.equal(said.length, 1, 'once an isolate');
  assert.match(said[0], /^\[site\] DISCORD_NEWS .*status 403/, 'by the switch held up, with the status');
  assert.equal(warned.some((line) => line.includes('bot-token-kept-quiet') || line.includes('800000000000000001')), false, 'and nothing a setting holds');

  // two days on and still refused: the news is older than the channel is told of, and it is not written off unsent
  const late = at + NEWS_FRESH_S + 120;
  const still = answers(403);
  assert.equal(await discordNewsStep(ctxOf(stood, late), stood.env, still.fetchFn), 0);
  assert.deepEqual(untold(), ['n1', 'n2'], 'nothing is marked told while nobody could hear it');
  // a new release while refused: it waits too, and the refused step ages nothing
  raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('n3', ?, 'Three', 'n'), ('n4', ?, 'Four', 'n')").run(late - 20, late - 10);
  assert.equal(await discordNewsStep(ctxOf(stood, late), stood.env, still.fetchFn), 0);
  assert.deepEqual(untold(), ['n1', 'n2', 'n3', 'n4']);
  // a step whose first post is taken and whose second is refused: the one is told, and still nothing is aged
  const half = answers(200, 403);
  assert.equal(await discordNewsStep(ctxOf(stood, late), stood.env, half.fetchFn), 1);
  assert.deepEqual([half.calls.length, untold()], [2, ['n1', 'n2', 'n4']]);
  // a Discord that cannot be reached is no answer either
  assert.equal(await discordNewsStep(ctxOf(stood, late), stood.env, answers(503).fetchFn), 0);
  assert.deepEqual(untold(), ['n1', 'n2', 'n4']);
  // the bot let back in: the release still fresh is posted, and only then is the older news marked told, unsent
  const open = answers(200);
  assert.equal(await discordNewsStep(ctxOf(stood, late), stood.env, open.fetchFn), 1);
  assert.deepEqual([open.calls.length, untold()], [1, []]);

  // the calendar: a server that is not there keeps no row, and says so once by its own switch
  const week = seatWeekOf(Date.now());
  const starts = Math.floor(seatWeekStartMs(week + 1) / 1000) - Math.floor(SEAT_RECKONING_MS / 1000);
  for (let step = 0; step < 3; step++) assert.equal(await discordEventsStep(ctxOf(stood, starts - 3600), stood.env, answers(404).fetchFn), 0);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM discord_events').get().n, 0);
  assert.equal(warned.filter((line) => line.includes('DISCORD_EVENTS')).length, 1);

  // the moderators' channel: an appeal waits through a refusal and through a channel that is not there
  const who = await stood.registered('Appellant');
  raw.prepare("INSERT INTO appeals (id, player_id, kind, text, created_at) VALUES ('a1', ?, 'ban', 'words words words', ?)").run(who.id, at);
  const told = () => raw.prepare("SELECT told FROM appeals WHERE id = 'a1'").get().told;
  for (const status of [404, 403, 404]) {
    assert.equal(await tellAppeals(ctxOf(stood, at), stood.env, answers(status).fetchFn), 0);
    assert.equal(told(), 0, `${status}: nobody was told, and the appeal is not marked as told`);
  }
  const mods = warned.filter((line) => line.includes('APPEALS_DISCORD'));
  assert.equal(mods.length, 1);
  assert.match(mods[0], /status 404/);
  assert.deepEqual([await tellAppeals(ctxOf(stood, at), stood.env, answers(200).fetchFn), told()], [1, 1], 'the channel put right, it is told');
});

test('DISCORD the week\'s Reckoning is put on the server\'s calendar once', async () => {
  const env = { DISCORD_EVENTS: 'on', DISCORD_GUILD_ID: '900000000000000001', DISCORD_BOT_TOKEN: 'bot-token' };
  const stood = await standService(env);
  assert.equal(discordEventsOn(env), true);
  const week = seatWeekOf(Date.now());
  const turning = Math.floor(seatWeekStartMs(week + 1) / 1000);
  const starts = turning - Math.floor(SEAT_RECKONING_MS / 1000);
  assert.deepEqual(reckoningEvent(starts - 3600), { key: `reckoning:${week}`, starts, ends: turning });
  assert.equal(reckoningEvent(starts + 60).key, `reckoning:${week + 1}`, 'inside a Reckoning, the next week\'s');

  const discord = discordFake();
  const at = starts - 3600;
  assert.equal(await discordEventsStep(ctxOf(stood, starts - EVENT_AHEAD_S - 60), stood.env, discord.fetchFn), 0, 'not yet');
  assert.equal(await discordEventsStep(ctxOf(stood, at), stood.env, discord.fetchFn), 1);
  assert.equal(await discordEventsStep(ctxOf(stood, at + 600), stood.env, discord.fetchFn), 0, 'made once');
  assert.equal(discord.calls.length, 1);
  const sent = JSON.parse(discord.calls[0][2]);
  assert.deepEqual([sent.name, sent.entity_type, sent.privacy_level, sent.scheduled_start_time, sent.scheduled_end_time], ['The Reckoning', 3, 2, new Date(starts * 1000).toISOString(), new Date(turning * 1000).toISOString()]);
  assert.equal(stood.env.DB._raw.prepare('SELECT discord_id FROM discord_events').get().discord_id, '555000111');
  assert.equal(await sweepDiscordEvents(stood.env.DB, starts + 15 * 86400, 10), 1);

  const refused = await standService(env);
  assert.equal(await discordEventsStep(ctxOf(refused, at), refused.env, async () => new Response('{}', { status: 400 })), 0);
  assert.equal(refused.env.DB._raw.prepare('SELECT discord_id FROM discord_events').get().discord_id, null, 'one Discord refused is kept, and not tried again');
  assert.equal(await discordEventsStep(ctxOf(refused, at), refused.env, discord.fetchFn), 0);
  // Discord refuses the bot itself, or the server it was given is not there: nothing is kept, and the event is made
  // once the bot is let in
  const shut = await standService(env);
  for (const status of [401, 403, 404]) assert.equal(await discordEventsStep(ctxOf(shut, at), shut.env, async () => new Response('{}', { status })), 0);
  assert.equal(shut.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_events').get().n, 0);
  assert.equal(await discordEventsStep(ctxOf(shut, at), shut.env, discord.fetchFn), 1);
});

test('DISCORD two steps at once post a release once and make a Reckoning once: each claims before it asks', async () => {
  const env = { DISCORD_NEWS: 'on', DISCORD_NEWS_CHANNEL: '800000000000000001', DISCORD_EVENTS: 'on', DISCORD_GUILD_ID: '900000000000000001', DISCORD_BOT_TOKEN: 'bot-token' };
  const stood = await standService(env);
  stood.env.DB._raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('v1', ?, 'Update', 'n')").run(Math.floor(Date.now() / 1000));
  const both = async (step, ctx) => {
    let second = null;
    let asked = 0;
    // a second step begins while the first waits on Discord
    const slow = async () => {
      asked += 1;
      second ??= step(ctx, stood.env, slow);
      return new Response('{"id":"555000111"}', { status: 200 });
    };
    return [await step(ctx, stood.env, slow), await second, asked];
  };
  assert.deepEqual(await both(discordNewsStep, ctxOf(stood)), [1, 0, 1]);
  const starts = reckoningEvent(Math.floor(Date.now() / 1000)).starts;
  assert.deepEqual(await both(discordEventsStep, ctxOf(stood, starts - 3600)), [1, 0, 1]);
  assert.equal(stood.env.DB._raw.prepare('SELECT discord_id FROM discord_events').get().discord_id, '555000111');
  // a release Discord could not take is given back for the next step
  stood.env.DB._raw.prepare("INSERT INTO site_news (id, at, title, notes) VALUES ('v2', ?, 'Update', 'n')").run(Math.floor(Date.now() / 1000));
  assert.equal(await discordNewsStep(ctxOf(stood), stood.env, async () => new Response('{}', { status: 503 })), 0);
  assert.equal(stood.env.DB._raw.prepare("SELECT told FROM site_news WHERE id = 'v2'").get().told, 0);
});

test('DISCORD the clock asks Discord only in the hour\'s part, and nothing while off', async () => {
  const off = await standService();
  _resetSiteClockForTests();
  assert.equal((await runCron(off.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 0);
  assert.equal(appealCard({ handle: 'A', kind: 'ban', created_at: 1 }, 'https://site.example').embeds[0].url, 'https://site.example/staff/#/appeals');
  assert.equal('url' in appealCard({ handle: 'A', kind: 'ban', created_at: 1 }).embeds[0], false);
});
