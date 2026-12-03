// The Staff Panel where Discord signs players in (server-account/src/staff.js). Its password doors are shut there,
// whatever is right (passwordDoorsShut), so a moderator copied from live with `staff_mod`, a password and a key opens
// nothing. A session from before holds only a Discord role, and is refused once that word goes stale, though it may
// still sign out. An order runs for Discord's admin role alone and asks Discord's word each time (staffOrder.js).
// Beside the password the doors are shut as well. Where Discord signs nobody in, the panel signs in as it always has.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { orderWords } from '../../server-account/src/staffOrder.js';
import { DISCORD_FRESH_S } from '../../server-account/src/discordLogin.js';

const { subtle } = globalThis.crypto;
const encoder = new TextEncoder();
const PASSWORD = 'a good long one';
const nowS = () => Math.floor(Date.now() / 1000);
const base64url = (bytes) => Buffer.from(bytes).toString('base64url');
/** The beta's sign-in, as realmConfigs.mjs writes it: Discord is the only way in. */
const DISCORD_ONLY = Object.freeze({
  DISCORD_LOGIN: 'only',
  DISCORD_CLIENT_ID: '900000000000000002',
  DISCORD_LOGIN_GUILD: '900000000000000001',
  DISCORD_LOGIN_ROLES: '900000000000000011',
  DISCORD_LOGIN_REDIRECT: 'https://accounts.invalid/v1/auth/discord/callback',
  DISCORD_ADMIN_ROLES: '900000000000000013',
});

/** An Ed25519 pair, as an extension or an order's signer makes one; `publicKey` is the half the service is shown. */
async function keyPair() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = base64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let lastSecond = 0;
  /** An extension's signed words for a sign-in or an enrolment, a fresh second each time. */
  const proof = async (what, handle) => {
    const second = Math.max(nowS(), lastSecond + 1);
    lastSecond = second;
    const signature = await subtle.sign({ name: 'Ed25519' }, pair.privateKey, encoder.encode(staffWords(what, handle.toLowerCase(), second)));
    return { pub: publicKey, ts: second, sig: base64url(new Uint8Array(signature)) };
  };
  return { pair, publicKey, proof };
}

/**
 * The service with an owner, SirMcMobdon, whose role and extension key the handle lists name, and Asynian, a moderator
 * only by the `staff_mod` column, as live's data brings one. Both registered with a password, and neither with a
 * Discord account behind it yet. While the lists still count, the owner signs in and invites Asynian, as on live
 * before Discord became the only way in. `discordOnly()` makes Discord the only way in from then on.
 */
async function stand() {
  const ownerKey = await keyPair();
  const service = await standService({
    DEVELOPER_HANDLES: 'SirMcMobdon', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${ownerKey.publicKey}`, CLAUDE_ORDER_HANDLES: 'SirMcMobdon',
  });
  const owner = await service.registered('SirMcMobdon');
  const moderator = await service.registered('Asynian');
  const database = service.env.DB._raw;
  database.prepare('UPDATE players SET staff_mod = 1 WHERE id = ?').run(moderator.id);
  /** A staff door, as the panel asks it. */
  const staff = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.7', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const login = async (handle, key) => staff('/v1/staff/login', { handle, password: PASSWORD, ...(await key.proof('login', handle)) });
  const ownerSession = (await login('SirMcMobdon', ownerKey)).body.session;
  const invite = await staff('/v1/staff/invite', { handle: 'Asynian' }, ownerSession);
  assert.equal(invite.status, 200, JSON.stringify(invite.body));
  const discordOnly = () => Object.assign(service.env, DISCORD_ONLY);
  const moderatorKey = await keyPair();
  /** Asynian's extension enrols its key with the owner's invite. */
  const enrol = async () => staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) });
  /** A Discord account behind `playerId`, its role last read `ageS` ago, with no refresh token to renew it by. */
  const linkDiscord = (playerId, ageS = 0) => {
    database.prepare('INSERT OR REPLACE INTO discord_signins (player, discord_id, name, checked_at) VALUES (?, ?, ?, ?)')
      .run(playerId, `9000000000000001${database.prepare('SELECT COUNT(*) AS count FROM discord_signins').get().count}`, 'Tester', nowS() - ageS);
  };
  const staleDiscord = (playerId) => database.prepare('UPDATE discord_signins SET checked_at = ? WHERE player = ?').run(nowS() - DISCORD_FRESH_S - 60, playerId);
  /** Discord's word that `playerId` holds the admin role (1) or not (0), as a sign-in writes it. */
  const adminWord = (playerId, held) => database.prepare('UPDATE players SET discord_admin = ? WHERE id = ?').run(held, playerId);
  return { service, database, staff, login, enrol, linkDiscord, staleDiscord, adminWord, discordOnly, owner, moderator, ownerKey, moderatorKey, ownerSession };
}

test('the password and enrolment doors are shut where Discord is the only way in, whatever is right', async () => {
  const t = await stand();
  t.discordOnly();
  assert.deepEqual(Object.values(await t.enrol()), [403, { error: 'discord-only' }], 'a moderator copied from live, no Discord behind it');
  t.linkDiscord(t.moderator.id);
  assert.deepEqual(Object.values(await t.enrol()), [403, { error: 'discord-only' }], 'and with a Discord account behind it');
  assert.equal(t.database.prepare('SELECT COUNT(*) AS count FROM staff_invites').get().count, 1, 'the invite is not spent');
  assert.deepEqual(Object.values(await t.login('Asynian', t.moderatorKey)), [403, { error: 'discord-only' }]);

  // an Admin by Discord's role signs in on the staff site's Discord door, never with a password
  t.linkDiscord(t.owner.id);
  t.adminWord(t.owner.id, 1);
  assert.deepEqual(Object.values(await t.login('SirMcMobdon', t.ownerKey)), [403, { error: 'discord-only' }], 'its key and password right');
  // the shut door answers a wrong password the same, so it tells a stranger nothing
  const wrongPassword = await t.staff('/v1/staff/login', { handle: 'Asynian', password: 'not the password', ...(await t.moderatorKey.proof('login', 'Asynian')) });
  assert.deepEqual(Object.values(wrongPassword), [403, { error: 'discord-only' }]);
});

test('a session from before Discord was the only way in holds only a Discord role, and may still sign out once stale', async () => {
  const t = await stand();
  const enrolled = (await t.enrol()).body.session;
  const signedIn = (await t.login('Asynian', t.moderatorKey)).body.session;
  assert.equal((await t.staff('/v1/staff/me', {}, enrolled)).status, 200, 'live: a Moderator by staff_mod');
  t.discordOnly();
  t.linkDiscord(t.moderator.id);
  t.linkDiscord(t.owner.id);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', {}, enrolled)), [401, { error: 'staff-session' }], 'staff_mod is no role there');
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', {}, t.ownerSession)), [401, { error: 'staff-session' }], 'nor is a place on the lists');
  t.adminWord(t.moderator.id, 1);
  assert.equal((await t.staff('/v1/staff/me', {}, signedIn)).status, 200, "an Admin by Discord's role");
  t.staleDiscord(t.moderator.id);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', {}, signedIn)), [403, { error: 'discord-again' }]);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/players', { query: 'Sir' }, signedIn)), [403, { error: 'discord-again' }]);
  assert.equal((await t.staff('/v1/staff/logout', {}, signedIn)).status, 200, 'signing out stays open');
  assert.equal(t.database.prepare('SELECT COUNT(*) AS count FROM staff_sessions WHERE player_id = ?').get(t.moderator.id).count, 0);
});

test("where Discord is the only way in, an order runs for Discord's admin role alone and asks Discord's word each time", async () => {
  const t = await stand();
  const orderKey = await keyPair();
  assert.equal((await t.staff('/v1/staff/order-key/add', { publicKey: orderKey.publicKey, label: 'project' }, t.ownerSession)).status, 200);
  let lastSecond = 0;
  const order = async (path) => {
    const second = Math.max(nowS(), lastSecond + 1);
    lastSecond = second;
    const words = await orderWords('sirmcmobdon', second, path, {}, subtle);
    const signature = base64url(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, orderKey.pair.privateKey, encoder.encode(words))));
    return t.staff('/v1/staff/order', { handle: 'SirMcMobdon', ts: second, path, body: {}, sig: signature });
  };
  assert.equal((await order('/v1/staff/me')).status, 200, 'where the lists count');
  t.discordOnly();
  assert.deepEqual(Object.values(await order('/v1/staff/me')), [403, { error: 'discord-only' }], 'no Discord account behind the member');
  t.linkDiscord(t.owner.id);
  assert.deepEqual(Object.values(await order('/v1/staff/me')), [401, { error: 'staff-login' }], 'the order list grants nothing there');
  const written = t.database.prepare("SELECT detail FROM staff_audit WHERE act = 'login-refused' ORDER BY at DESC LIMIT 1").get();
  assert.equal(JSON.parse(written.detail).why, 'order-role', 'and it is written down, as a valid signature refused is');
  t.adminWord(t.owner.id, 1);
  assert.equal((await order('/v1/staff/me')).status, 200, "Discord's admin role orders");
  t.staleDiscord(t.owner.id);
  assert.deepEqual(Object.values(await order('/v1/staff/me')), [403, { error: 'discord-again' }], 'a word gone stale refuses the order');
});

test('where Discord signs nobody in, the panel signs in as it always has; beside the password, its password doors are shut', async () => {
  const t = await stand();
  assert.equal((await t.login('SirMcMobdon', t.ownerKey)).status, 200, 'no Discord account needed');
  const alongside = await stand();
  Object.assign(alongside.service.env, DISCORD_ONLY, { DISCORD_LOGIN: 'on' });
  assert.deepEqual(Object.values(await alongside.login('SirMcMobdon', alongside.ownerKey)), [403, { error: 'discord-only' }], 'the owner, its key and password right');
  assert.deepEqual(Object.values(await alongside.enrol()), [403, { error: 'discord-only' }], 'a moderator copied from live with staff_mod');
});
