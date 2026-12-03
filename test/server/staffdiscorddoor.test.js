// The staff site's own sign-in through Discord (server-account/src/staffDiscordDoor.js, discordLogin.js
// staffDiscordSignIn), on the real Worker over a stand-in Discord (test/discordStandIn.mjs): no path unless Discord is
// the only way in and the staff page is named, the browser sent back to the staff page with a one-time pass that alone
// opens the session, a sign-in each side began taken only by that side, an Admin alone let in, the door's key row no key
// for the extension, a forgotten key staying shut, and the game door's sessions gone.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { DISCORD_DOOR_KEY_LABEL, discordDoorKeyOf } from '../../server-account/src/staffDiscordDoor.js';
import { hashSecret } from '../../server-account/src/accounts.js';
import { realmAccountToml, BETA_STAFF_PAGE } from '../../infra/realm/realmConfigs.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import {
  standInDiscord, gameSignIn, staffSignIn, staffCall, hashed, freshVerifier,
  DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, SERVICE_BASE, STAFF_PAGE,
} from '../discordStandIn.mjs';
import { readFileSync } from 'node:fs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord, person } = stood;
const nowSeconds = () => Math.floor(Date.now() / 1000);
let codes = 0;

/** The service where Discord is the only way in, and a Discord account (`roles`) signed in to the game once. */
async function stand(/** @type {string[]} */ roles = [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE], extra = {}) {
  const service = await standService({ ...DISCORD_ONLY, ...extra });
  const code = `lead${++codes}`;
  const who = person(code, roles);
  const signedIn = await gameSignIn(service, discord, code);
  const database = service.env.DB._raw;
  const handle = signedIn?.id ? database.prepare('SELECT handle FROM players WHERE id = ?').get(signedIn.id)?.handle : null;
  return { service, code, who, signedIn, handle, database, signIn: (how = {}) => staffSignIn(service, discord, code, how) };
}

test("the staff site's sign-in is no path unless Discord signs players in with its roles read, ready, and a staff page of its own named", async () => {
  assert.ok(STAFF_ROUTES.has('/v1/staff/discord/start') && STAFF_ROUTES.has('/v1/staff/discord/finish'));
  const shut = [{ DISCORD_LOGIN: '' }, { DISCORD_LOGIN: 'on', DISCORD_LOGIN_GUILD: '' }, { STAFF_DISCORD_PAGE: '' }, { STAFF_DISCORD_PAGE: 'http://staff.example/staff/' }, { DISCORD_LOGIN_GUILD: '' }, { STAFF_DISCORD_PAGE: DISCORD_ONLY.DISCORD_LOGIN_PAGE }];
  for (const extra of shut) {
    const service = await standService({ ...DISCORD_ONLY, ...extra });
    const begun = await staffCall(service, '/v1/staff/discord/start', { challenge: await hashed(freshVerifier()) });
    assert.deepEqual([begun.status, begun.body], [404, { error: 'not-found' }], JSON.stringify(extra));
  }
  const beside = await standService({ ...DISCORD_ONLY, DISCORD_LOGIN: 'on' });
  assert.equal((await staffCall(beside, '/v1/staff/discord/start', { challenge: await hashed(freshVerifier()) })).status, 200, 'beside the password, a path');
  const service = await standService(DISCORD_ONLY);
  const gameDoor = await service.call('/v1/staff/game-door', {});
  assert.deepEqual([gameDoor.status, gameDoor.body], [404, { error: 'not-found' }], 'the game door is gone');
  assert.deepEqual((await staffCall(service, '/v1/staff/discord/start', { challenge: 'short' })).body, { error: 'body' });
});

test("an Admin's sign-in comes back to the staff page with a pass, and that pass alone opens a staff session", async () => {
  const t = await stand();
  const verifier = freshVerifier();
  const begun = await staffCall(t.service, '/v1/staff/discord/start', { challenge: await hashed(verifier) });
  assert.equal(begun.status, 200, JSON.stringify(begun.body));
  const { state, url } = begun.body;
  assert.equal(new URL(url).searchParams.get('scope')?.includes('guilds.members.read'), true, 'the roles asked of Discord');
  assert.deepEqual((await staffCall(t.service, '/v1/staff/discord/finish', { state, verifier })).body, { pending: true }, 'Discord has not answered');

  discord.sent[t.code] = new URL(url).searchParams.get('code_challenge') ?? '';
  const back = await t.service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${state}&code=${t.code}`);
  assert.equal(back.status, 303);
  const location = new URL(back.headers.get('location') ?? '');
  assert.equal(`${location.origin}${location.pathname}`, STAFF_PAGE, 'back to the staff page, never the game');
  const said = new URLSearchParams(location.hash.slice(1));
  assert.equal(said.get('state'), state);
  const pass = said.get('pass') ?? '';
  assert.ok(pass.length >= 20);

  const finish = (/** @type {any} */ more) => staffCall(t.service, '/v1/staff/discord/finish', { state, verifier, ...more });
  assert.deepEqual(Object.values(await finish({})), [404, { error: 'discord-state' }], 'no pass');
  assert.deepEqual(Object.values(await finish({ pass: `${pass.slice(1)}A` })), [404, { error: 'discord-state' }], 'a wrong pass');
  assert.deepEqual(Object.values(await staffCall(t.service, '/v1/staff/discord/finish', { state, verifier: freshVerifier(), pass })), [404, { error: 'discord-state' }], 'another verifier');
  const opened = await finish({ pass });
  assert.equal(opened.status, 200, JSON.stringify(opened.body));
  assert.deepEqual([opened.body.role, opened.body.handle, typeof opened.body.session], ['admin', t.handle, 'string']);
  assert.notEqual(opened.body.session, t.signedIn.secret, 'a staff token, never the game one');
  assert.deepEqual(Object.values(await finish({ pass })), [404, { error: 'discord-state' }], 'spent once');

  const me = await staffCall(t.service, '/v1/staff/me', {}, opened.body.session);
  assert.deepEqual([me.status, me.body.role, me.body.keyId], [200, 'admin', opened.body.keyId]);
  assert.equal((await staffCall(t.service, '/v1/staff/me', {}, t.signedIn.secret)).status, 401, 'a game secret opens no staff door');

  const again = await t.signIn();
  assert.equal(again.status, 200);
  assert.notEqual(again.body.session, opened.body.session);
  assert.equal(again.body.keyId, opened.body.keyId, 'one key row an account and handle');
  const lc = String(t.handle).toLowerCase();
  const keyRows = t.database.prepare('SELECT pub, label, cfg, revoked_at FROM staff_keys WHERE player_id = ?').all(t.signedIn.id).map((row) => ({ ...row }));
  assert.deepEqual(keyRows, [{ pub: discordDoorKeyOf(t.signedIn.id, lc), label: DISCORD_DOOR_KEY_LABEL, cfg: 0, revoked_at: null }]);
  const logins = t.database.prepare("SELECT detail FROM staff_audit WHERE act = 'login' ORDER BY id").all();
  assert.deepEqual(logins.map((row) => JSON.parse(String(row.detail)).door), ['discord', 'discord']);

  // the key row's word is no Ed25519 key: the extension's sign-in finds it and refuses it
  const extension = await staffCall(t.service, '/v1/staff/login', { handle: t.handle, password: 'a good long one', pub: discordDoorKeyOf(t.signedIn.id, lc), ts: nowSeconds(), sig: 'A'.repeat(86) });
  assert.deepEqual([extension.status, extension.body], [401, { error: 'staff-login' }]);
});

test('a sign-in each side began is taken by that side alone', async () => {
  const t = await stand();
  // the game's own sign-in, finished at the staff door
  const gameVerifier = freshVerifier();
  const game = (await t.service.call('/v1/auth/discord/start', { challenge: await hashed(gameVerifier), back: 'page', ...ACCEPTED })).body;
  discord.sent[t.code] = new URL(game.url).searchParams.get('code_challenge') ?? '';
  const gameBack = new URL((await t.service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${game.state}&code=${t.code}`)).headers.get('location') ?? '');
  assert.equal(gameBack.origin, 'https://game.invalid');
  const gamePass = new URLSearchParams(gameBack.hash.slice(1)).get('pass');
  const atStaff = await staffCall(t.service, '/v1/staff/discord/finish', { state: game.state, verifier: gameVerifier, pass: gamePass });
  assert.deepEqual([atStaff.status, atStaff.body], [404, { error: 'discord-state' }]);
  assert.equal((await t.service.call('/v1/auth/discord/finish', { state: game.state, verifier: gameVerifier, label: 'test', pass: gamePass })).status, 200, 'still the game\'s to take');

  // the staff site's sign-in, finished at the game's door
  const staffVerifier = freshVerifier();
  const begun = (await staffCall(t.service, '/v1/staff/discord/start', { challenge: await hashed(staffVerifier) })).body;
  discord.sent[t.code] = new URL(begun.url).searchParams.get('code_challenge') ?? '';
  const staffBack = new URL((await t.service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${begun.state}&code=${t.code}`)).headers.get('location') ?? '');
  const staffPass = new URLSearchParams(staffBack.hash.slice(1)).get('pass');
  const atGame = await t.service.call('/v1/auth/discord/finish', { state: begun.state, verifier: staffVerifier, label: 'test', pass: staffPass });
  assert.deepEqual([atGame.status, atGame.body], [404, { error: 'discord-state' }], 'no game session from a staff sign-in');
  assert.equal((await staffCall(t.service, '/v1/staff/discord/finish', { state: begun.state, verifier: staffVerifier, pass: staffPass })).status, 200);
});

test('the door lets in an Admin alone: no account is made, and a player, a Moderator, one off the server and a banned Admin are refused', async () => {
  // a Discord account that never signed in to the game
  const service = await standService(DISCORD_ONLY);
  person('stranger', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const players = () => Number(service.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n);
  const before = players();
  const stranger = await staffSignIn(service, discord, 'stranger');
  assert.deepEqual([stranger.status, stranger.body], [401, { error: 'staff-login' }]);
  assert.equal(players(), before, 'the staff door makes no account');

  const player = await stand([DISCORD_PLAYER_ROLE]);
  assert.deepEqual(Object.values(await player.signIn()).slice(0, 2), [401, { error: 'staff-login' }], 'a player on no list');

  const moderator = await stand([DISCORD_PLAYER_ROLE]);
  moderator.database.prepare('UPDATE players SET staff_mod = 1 WHERE id = ?').run(moderator.signedIn.id);
  assert.deepEqual(Object.values(await moderator.signIn()).slice(0, 2), [403, { error: 'staff-admin' }], 'a Moderator is no Admin');
  const refusedRow = moderator.database.prepare("SELECT detail, outcome FROM staff_audit WHERE act = 'login-refused'").get();
  assert.deepEqual([JSON.parse(String(refusedRow?.detail)).why, refusedRow?.outcome], ['discord-door-moderator', 'denied']);
  assert.equal(moderator.database.prepare('SELECT COUNT(*) AS n FROM staff_sessions').get().n, 0);

  const left = await stand();
  left.who.roles = [];
  assert.deepEqual(Object.values(await left.signIn()).slice(0, 2), [403, { error: 'discord-role' }], "Discord's own word");

  const banned = await stand();
  banned.database.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowSeconds() + 3600, banned.signedIn.id);
  assert.deepEqual(Object.values(await banned.signIn()).slice(0, 2), [401, { error: 'staff-login' }]);
});

test('open to every member, the door still lets in an Admin alone, and refuses one who left the server', async () => {
  const anyMember = { DISCORD_LOGIN_ROLES: '', DISCORD_LOGIN_ANY_MEMBER: 'on' };
  const admin = await stand([DISCORD_ADMIN_ROLE], anyMember);
  const opened = await admin.signIn();
  assert.deepEqual([opened.status, opened.body.role], [200, 'admin'], JSON.stringify(opened.body));
  const player = await stand([], anyMember);
  assert.equal(typeof player.signedIn?.id, 'string', 'a member with no role plays the game');
  assert.deepEqual(Object.values(await player.signIn()).slice(0, 2), [401, { error: 'staff-login' }], 'and is no Admin');
  const left = await stand([DISCORD_ADMIN_ROLE], anyMember);
  left.who.left = true;
  assert.deepEqual(Object.values(await left.signIn()).slice(0, 2), [403, { error: 'discord-member' }], "Discord's own word");
});

test("a forgotten door key stays shut, an Admin Discord no longer names is off, and the game door's sessions open nothing", async () => {
  const t = await stand();
  const opened = (await t.signIn()).body;
  const forgotten = await staffCall(t.service, '/v1/staff/key/forget', { id: opened.keyId }, opened.session);
  assert.deepEqual([forgotten.status, forgotten.body], [200, { ok: true, id: opened.keyId }]);
  assert.equal((await staffCall(t.service, '/v1/staff/me', {}, opened.session)).status, 401, 'its sessions went with it');
  assert.deepEqual(Object.values(await t.signIn()).slice(0, 2), [401, { error: 'staff-login' }], 'the door does not make the key again');

  const demoted = await stand();
  const session = (await demoted.signIn()).body.session;
  demoted.who.roles = [DISCORD_PLAYER_ROLE];
  assert.deepEqual(Object.values(await demoted.signIn()).slice(0, 2), [401, { error: 'staff-login' }], 'Discord read anew at each sign-in');
  demoted.database.prepare('UPDATE players SET staff_mod = 1 WHERE id = ?').run(demoted.signedIn.id);
  assert.deepEqual(Object.values(await staffCall(demoted.service, '/v1/staff/me', {}, session)), [401, { error: 'staff-session' }], "a door session is an Admin's alone");

  // a session the game door opened, on the key row it made: refused, and gone
  const retired = await stand();
  const token = 'g'.repeat(43);
  const hash = await hashSecret(token, { subtle: globalThis.crypto.subtle });
  const lc = String(retired.handle).toLowerCase();
  retired.database.prepare("INSERT INTO staff_keys (id, player_id, handle_lc, pub, label, created_at, last_ts, cfg) VALUES ('k-old', ?, ?, ?, 'Game sign-in (staff page)', 1, 0, 0)")
    .run(retired.signedIn.id, lc, `game-door:${retired.signedIn.id}:${lc}`);
  retired.database.prepare("INSERT INTO staff_sessions (token_hash, player_id, key_id, created_at, last_act, expires_at) VALUES (?, ?, 'k-old', ?, ?, ?)")
    .run(hash, retired.signedIn.id, nowSeconds(), nowSeconds(), nowSeconds() + 3600);
  assert.deepEqual(Object.values(await staffCall(retired.service, '/v1/staff/me', {}, token)), [401, { error: 'staff-session' }]);
  assert.equal(retired.database.prepare('SELECT COUNT(*) AS n FROM staff_sessions WHERE token_hash = ?').get(hash).n, 0);
});

test("the beta's account config names the staff site's page, and no game door", () => {
  const liveToml = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  assert.ok(!/^STAFF_DISCORD_PAGE\s*=/m.test(liveToml), 'live names no staff page yet');
  const beta = realmAccountToml(liveToml);
  assert.match(beta, new RegExp(`^STAFF_DISCORD_PAGE = "${BETA_STAFF_PAGE.replace(/[./]/g, '\\$&')}"$`, 'm'));
  assert.equal(new URL(BETA_STAFF_PAGE).hostname, 'staff.beta.daggerfalljs.dev', 'its own host, beside no game page');
  assert.doesNotMatch(beta, /STAFF_GAME_DOOR/);
});
