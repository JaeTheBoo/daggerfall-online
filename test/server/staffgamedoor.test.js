// The staff page's game door (server-account/src/staffGameDoor.js) and the struck list (server-account/src/staffCases.js
// /v1/staff/struck), driven through the real Worker on the node:sqlite database every account pin stands on
// (test/accountDb.mjs): the door shut unless STAFF_GAME_DOOR is on, a listed account's game sign-in turned into an
// ordinary staff session, every other account refused, the door's key row no key for the extension's sign-in, a
// forgotten key staying shut, a name off the list off at its next request, and the struck list's rows, order and pages.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { CASES_PAGE } from '../../server-account/src/staffCases.js';
import { STAFF_ROUTES, ROUTES } from '../../server-account/src/service.js';
import {
  STAFF_GAME_DOOR_PATH,
  GAME_DOOR_KEY_LABEL,
  gameDoorKeyOf,
  gameDoorOpen,
} from '../../server-account/src/staffGameDoor.js';
import { STRIKE_WINDOW_S, LADDER_BAN_AT } from '../../src/net/safety/safetyLaw.js';
import { betaAccountToml } from '../../infra/beta/betaConfigs.mjs';
import { readFileSync } from 'node:fs';

const PASSWORD = 'a good long one';
const nowSeconds = () => Math.floor(Date.now() / 1000);

/** The Worker with the door open: Chief and Second Admins, Asynian a Moderator, Plain on no list. */
async function stand(extra = {}) {
  const service = await standService({
    STAFF_GAME_DOOR: 'on',
    DEVELOPER_HANDLES: 'Chief,Second',
    MODERATOR_HANDLES: 'Asynian',
    ...extra,
  });
  const staff = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: {
        'content-type': 'application/json',
        'cf-connecting-ip': '203.0.113.7',
        ...(token ? { [STAFF_SESSION_HEADER]: token } : {}),
      },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const door = (secret) => service.call(STAFF_GAME_DOOR_PATH, {}, secret);
  const chief = await service.registered('Chief');
  const second = await service.registered('Second');
  const moderator = await service.registered('Asynian');
  const plain = await service.registered('Plain');
  const database = service.env.DB._raw;
  return { ...service, staff, door, chief, second, moderator, plain, database };
}

test('the game door is shut unless STAFF_GAME_DOOR is on, and shut it is as unknown as any other path', async () => {
  for (const word of [undefined, '', 'off', 'yes', 'only']) {
    const service = await standService({ DEVELOPER_HANDLES: 'Chief', ...(word === undefined ? {} : { STAFF_GAME_DOOR: word }) });
    const chief = await service.registered('Chief');
    const answer = await service.call(STAFF_GAME_DOOR_PATH, {}, chief.secret);
    assert.deepEqual([answer.status, answer.body], [404, { error: 'not-found' }], `STAFF_GAME_DOOR=${word}`);
    assert.equal(gameDoorOpen({ STAFF_GAME_DOOR: word }), false);
  }
  assert.equal(gameDoorOpen({ STAFF_GAME_DOOR: ' On ' }), true);
  assert.ok(!ROUTES.has(STAFF_GAME_DOOR_PATH) && !STAFF_ROUTES.has(STAFF_GAME_DOOR_PATH), 'a path only while it is open, answered inside the ladder');
});

test("open, the door turns an Admin's game sign-in into an ordinary staff session, and refuses every other", async () => {
  const service = await stand();
  assert.deepEqual([(await service.door(null)).status, (await service.door(null)).body], [401, { error: 'auth' }], 'no game session');
  const plainAnswer = await service.door(service.plain.secret);
  assert.deepEqual([plainAnswer.status, plainAnswer.body], [401, { error: 'staff-login' }], 'an account no list names');
  const asGet = await service.fetch(`https://accounts.invalid${STAFF_GAME_DOOR_PATH}`, { headers: { authorization: `Bearer ${service.chief.secret}` } });
  assert.equal(asGet.status, 405);

  const opened = await service.door(service.chief.secret);
  assert.equal(opened.status, 200, JSON.stringify(opened.body));
  assert.equal(opened.body.role, 'admin');
  assert.equal(opened.body.handle, 'Chief');
  assert.equal(opened.body.owner, false);
  assert.ok(typeof opened.body.session === 'string' && opened.body.session !== service.chief.secret, 'a staff token, never the game one');
  const me = await service.staff('/v1/staff/me', {}, opened.body.session);
  assert.deepEqual([me.status, me.body.role, me.body.keyId], [200, 'admin', opened.body.keyId]);
  const gameSecretAsStaff = await service.staff('/v1/staff/me', {}, service.chief.secret);
  assert.deepEqual([gameSecretAsStaff.status, gameSecretAsStaff.body], [401, { error: 'staff-session' }], 'a game secret opens no staff door');

  const moderatorOpened = await service.door(service.moderator.secret);
  assert.deepEqual([moderatorOpened.status, moderatorOpened.body], [403, { error: 'staff-admin' }], 'a Moderator is no Aedra: the door opens for Admins alone');

  const again = await service.door(service.chief.secret);
  assert.equal(again.status, 200);
  assert.notEqual(again.body.session, opened.body.session);
  assert.equal(again.body.keyId, opened.body.keyId, 'one key row an account and handle');
  const keyRows = service.database.prepare('SELECT pub, label, cfg, revoked_at FROM staff_keys WHERE player_id = ?').all(service.chief.id).map((row) => ({ ...row }));
  assert.deepEqual(keyRows, [{ pub: gameDoorKeyOf(service.chief.id, 'chief'), label: GAME_DOOR_KEY_LABEL, cfg: 0, revoked_at: null }]);
  const logins = service.database.prepare("SELECT detail, role FROM staff_audit WHERE act = 'login' ORDER BY id").all().map((row) => ({ ...row }));
  assert.equal(logins.length, 2);
  assert.ok(logins.every((row) => JSON.parse(row.detail).door === 'game'), 'each written down as the game door');

  // the key row's word is no Ed25519 key: the extension's sign-in finds it and refuses it
  const extensionLogin = await service.staff('/v1/staff/login', {
    handle: 'Chief',
    password: PASSWORD,
    pub: gameDoorKeyOf(service.chief.id, 'chief'),
    ts: nowSeconds(),
    sig: 'A'.repeat(86),
  });
  assert.deepEqual([extensionLogin.status, extensionLogin.body], [401, { error: 'staff-login' }]);
});

test('a forgotten door key stays shut, an Admin made a Moderator is off at the next request, and a ban is refused first', async () => {
  const service = await stand();
  const opened = (await service.door(service.chief.secret)).body;
  const forgotten = await service.staff('/v1/staff/key/forget', { id: opened.keyId }, opened.session);
  assert.deepEqual([forgotten.status, forgotten.body], [200, { ok: true, id: opened.keyId }]);
  assert.equal((await service.staff('/v1/staff/me', {}, opened.session)).status, 401, 'its sessions went with it');
  const after = await service.door(service.chief.secret);
  assert.deepEqual([after.status, after.body], [401, { error: 'staff-login' }], 'the door does not make the key again');

  // a Moderator keeps a staff role, but a session the game door opened is an Admin's alone, asked on every request
  const secondSession = (await service.door(service.second.secret)).body.session;
  assert.equal((await service.staff('/v1/staff/me', {}, secondSession)).status, 200);
  service.env.DEVELOPER_HANDLES = 'Chief';
  service.env.MODERATOR_HANDLES = 'Asynian,Second';
  const demoted = await service.staff('/v1/staff/me', {}, secondSession);
  assert.deepEqual([demoted.status, demoted.body], [401, { error: 'staff-session' }]);
  assert.deepEqual((await service.door(service.second.secret)).body, { error: 'staff-admin' });
  service.env.MODERATOR_HANDLES = 'Asynian';
  assert.deepEqual((await service.door(service.second.secret)).body, { error: 'staff-login' }, 'off every list');

  service.env.DEVELOPER_HANDLES = 'Chief,Second';
  service.database.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowSeconds() + 3600, service.second.id);
  assert.equal((await service.door(service.second.secret)).status, 403, 'the ladder answers a banned account before any door');
});

test('the struck list: every account with a strike standing, struck most lately first, the voided and the lapsed left out, paged', async () => {
  const service = await stand();
  const session = (await service.door(service.chief.secret)).body.session;
  const now = nowSeconds();
  let made = 0;
  const account = (handle) => {
    const id = `ps${String(++made).padStart(6, '0')}`;
    service.database
      .prepare('INSERT INTO players (id, guest_name, handle, handle_lc, created_at, last_seen) VALUES (?, ?, ?, ?, 1, 1)')
      .run(id, `Guest ${made}`, handle, handle.toLowerCase());
    return id;
  };
  const act = (target, kind, at, voidAt = null) =>
    service.database
      .prepare('INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at, void_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)')
      .run(target, kind, kind === 'ban' ? now + 86_400 : now + 600, 'test', 'staff', 'Staff', at, voidAt);

  const twice = account('Twice');
  act(twice, 'mute', now - 100);
  act(twice, 'ban', now - 50);
  service.database.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(now + 86_400, twice);
  const once = account('Once');
  act(once, 'mute', now - 200);
  const voided = account('Voided');
  act(voided, 'mute', now - 30, now - 10);
  const lapsed = account('Lapsed');
  act(lapsed, 'mute', now - STRIKE_WINDOW_S - 60);
  const dismissed = account('Dismissed');
  act(dismissed, 'dismiss', now - 20);

  const first = await service.staff('/v1/staff/struck', {}, session);
  assert.equal(first.status, 200, JSON.stringify(first.body));
  assert.deepEqual(
    first.body.players.map((row) => [row.name, row.strikes, row.lastKind]),
    [['Twice', 2, 'ban'], ['Once', 1, 'mute']],
  );
  assert.equal(first.body.players[0].bannedUntil, now + 86_400);
  assert.equal(first.body.players[0].next, 2 >= LADDER_BAN_AT ? 'ban' : 'mute');
  assert.equal(first.body.next, null);

  for (let index = 0; index < CASES_PAGE + 5; index++) act(account(`Many${index}`), 'mute', now - 1000 - index);
  const seen = [];
  let from = null;
  for (let page = 0; page < 5; page++) {
    const answer = await service.staff('/v1/staff/struck', from ? { from } : {}, session);
    assert.equal(answer.status, 200);
    seen.push(...answer.body.players);
    from = answer.body.next;
    if (!from) break;
  }
  assert.equal(seen.length, CASES_PAGE + 7, 'every struck account once');
  assert.equal(new Set(seen.map((row) => row.id)).size, seen.length);
  assert.ok(seen.every((row, index) => index === 0 || seen[index - 1].lastAt >= row.lastAt), 'struck most lately first');
  assert.equal(service.database.prepare("SELECT COUNT(*) AS n FROM staff_audit WHERE act = 'struck-read'").get().n, 1, 'one audit row in ten minutes');
});

test("the beta's account config opens the door, and live's config never names it", () => {
  const liveToml = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  assert.ok(!/^STAFF_GAME_DOOR\s*=/m.test(liveToml), 'live sets no game door');
  assert.match(betaAccountToml(liveToml), /^STAFF_GAME_DOOR = "on"$/m);
  const liveWithDoor = liveToml.replace(/^\[vars\]$/m, '[vars]\nSTAFF_GAME_DOOR = "on"');
  assert.throws(() => betaAccountToml(liveWithDoor), /STAFF_GAME_DOOR/, 'a live config naming it stops the beta stack');
});
