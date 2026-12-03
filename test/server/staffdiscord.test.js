// The Staff Panel where Discord is the only way in (server-account/src/staff.js staffDiscordRefusal). The panel's doors
// take no game session, so each asks Discord's word itself: a password and an extension key open nothing for an account
// no Discord account stands behind, such as a moderator copied from live with `staff_mod` set and a key of their own.
// A member whose word went stale is refused at the next request and may still sign out. A handle list makes no one
// staff there, so neither the listed owner nor an order key the order list allowed opens anything. Where Discord is not
// the only way in, the panel signs in as it always has.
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
 * before Discord became the only way in. `discordOnly` false leaves the sign-in as live has it.
 */
async function stand({ discordOnly = true } = {}) {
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
  if (discordOnly) Object.assign(service.env, DISCORD_ONLY);
  const moderatorKey = await keyPair();
  /** Asynian's extension enrols its key with the owner's invite. */
  const enrol = async () => staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) });
  /** A Discord account behind `playerId`, its role last read `ageS` ago, with no refresh token to renew it by. */
  const linkDiscord = (playerId, ageS = 0) => {
    database.prepare('INSERT OR REPLACE INTO discord_signins (player, discord_id, name, checked_at) VALUES (?, ?, ?, ?)')
      .run(playerId, `9000000000000001${database.prepare('SELECT COUNT(*) AS count FROM discord_signins').get().count}`, 'Tester', nowS() - ageS);
  };
  const staleDiscord = (playerId) => database.prepare('UPDATE discord_signins SET checked_at = ? WHERE player = ?').run(nowS() - DISCORD_FRESH_S - 60, playerId);
  return { service, database, staff, login, enrol, linkDiscord, staleDiscord, owner, moderator, ownerKey, moderatorKey, ownerSession };
}

test('a password and an extension key open no panel for an account with no Discord account behind it', async () => {
  const t = await stand();
  // an invite is not spent by an enrolment Discord refuses, so the moderator can use it once linked
  assert.deepEqual(Object.values(await t.enrol()), [403, { error: 'discord-only' }]);
  assert.equal(t.database.prepare('SELECT COUNT(*) AS count FROM staff_invites').get().count, 1, 'the invite still stands');
  t.linkDiscord(t.moderator.id);
  assert.equal((await t.enrol()).status, 200);

  // the state a moderator copied from live arrives in: staff_mod, a password and a key, and no Discord account
  t.database.prepare('DELETE FROM discord_signins WHERE player = ?').run(t.moderator.id);
  assert.deepEqual(Object.values(await t.login('Asynian', t.moderatorKey)), [403, { error: 'discord-only' }]);

  // the refusal comes only after the password and key are right: a wrong password is the panel's one word, as ever
  const wrongPassword = await t.staff('/v1/staff/login', { handle: 'Asynian', password: 'not the password', ...(await t.moderatorKey.proof('login', 'Asynian')) });
  assert.deepEqual(Object.values(wrongPassword), [401, { error: 'staff-login' }]);
});

test('an owner the handle lists made is no staff member where Discord is the only way in, and holds no session', async () => {
  const t = await stand();
  t.linkDiscord(t.owner.id);
  assert.deepEqual(Object.values(await t.login('SirMcMobdon', t.ownerKey)), [401, { error: 'staff-login' }], 'its key and password right');
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', {}, t.ownerSession)), [401, { error: 'staff-session' }], 'the session it had is gone');
});

test('a session is refused once its member\'s Discord word is stale, and may still sign out', async () => {
  const t = await stand();
  t.linkDiscord(t.moderator.id);
  const { session } = (await t.enrol()).body;
  assert.equal((await t.staff('/v1/staff/me', {}, session)).status, 200);
  t.staleDiscord(t.moderator.id);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', {}, session)), [403, { error: 'discord-again' }]);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/players', { query: 'Sir' }, session)), [403, { error: 'discord-again' }]);
  assert.equal((await t.staff('/v1/staff/logout', {}, session)).status, 200, 'signing out stays open');
  assert.equal(t.database.prepare('SELECT COUNT(*) AS count FROM staff_sessions WHERE player_id = ?').get(t.moderator.id).count, 0);
});

test('an order key the order list allowed runs nothing once Discord is the only way in', async () => {
  const t = await stand({ discordOnly: false });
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
  Object.assign(t.service.env, DISCORD_ONLY);
  t.linkDiscord(t.owner.id);
  assert.deepEqual(Object.values(await order('/v1/staff/me')), [401, { error: 'staff-login' }], 'an order\'s refusal is its one word');
  const written = t.database.prepare("SELECT detail FROM staff_audit WHERE act = 'login-refused' ORDER BY at DESC LIMIT 1").get();
  assert.equal(JSON.parse(written.detail).why, 'order-role', 'and it is written down, as a valid signature refused is');
});

test('where Discord signs nobody in, the panel signs in as it always has; beside the password, a handle list opens it no more than where Discord is the only way in', async () => {
  const t = await stand({ discordOnly: false });
  assert.equal((await t.login('SirMcMobdon', t.ownerKey)).status, 200, 'no Discord account needed');
  const alongside = await stand({ discordOnly: false });
  Object.assign(alongside.service.env, DISCORD_ONLY, { DISCORD_LOGIN: 'on' });
  const refused = await alongside.login('SirMcMobdon', alongside.ownerKey);
  assert.notEqual(refused.status, 200, `Discord beside the password: ${JSON.stringify(refused.body)}`);
});
