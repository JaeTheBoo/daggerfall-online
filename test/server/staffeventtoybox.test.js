// The staff page's toybox op (server-account/src/staffEvents.js `op: 'toybox'`): an Aedra's staff session stages an
// invasion or a dragon attack through the toybox's own staging (devEvents.js stageToyboxEvent), taken by the hub's real
// law; each staging is written down on the session's key; a Moderator's staff session and a request with no session are
// refused before the relay is asked; and the staged event lists and ends as every staff event does.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { takeStaffEventLaw } from '../../server/src/staffEvents.js';
import { SOCIAL_ROOM, SAFE_LAW_PATH } from '../../src/net/wire.js';
import { TOYBOX_EVENT_WAIT_MS } from '../../src/systems/toybox/toyboxLaw.js';
import { standService } from '../accountDb.mjs';
import { DEV_EVENT_ACT } from '../../server-account/src/devEvents.js';
import { EVENT_STATUS } from '../../server-account/src/staffEvents.js';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { STAFF_GAME_DOOR_PATH } from '../../server-account/src/staffGameDoor.js';
import { hashSecret } from '../../server-account/src/accounts.js';

const { subtle } = globalThis.crypto;
const BAY_TOWN = { rg: 17, loc: 0, px: 207, py: 213, nm: 'Daggerfall' };
const PAST_TOWN = { rg: 64, loc: -1000123, px: 1450, py: -220, nm: 'Mournhold' };
const RELAY = 'https://relay.example' + SAFE_LAW_PATH;

/** A hub whose book the account service's orders reach, through the relay's real law. */
function hubRoom() {
  const store = new Map();
  return {
    key: SOCIAL_ROOM,
    env: {},
    state: {
      storage: {
        get: async (key) => structuredClone(store.get(key)),
        put: async (key, value) => {
          store.set(key, structuredClone(value));
        },
        delete: async (key) => store.delete(key),
      },
    },
    _all: () => new Map().entries(),
    _send: () => true,
    _junk: () => {},
  };
}

async function stand() {
  const service = await standService({ STAFF_GAME_DOOR: 'on', DEVELOPER_HANDLES: 'Chief', MODERATOR_HANDLES: 'Asynian', RELAY_LAW_URL: RELAY });
  const hub = hubRoom();
  hub._loadKey = async () => {};
  hub._verifyKey = service.identityPublic;
  const relayDoor = { pushed: 0 };
  const realFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    if (String(url) !== RELAY) return realFetch(url, init);
    relayDoor.pushed++;
    const said = await takeStaffEventLaw(hub, JSON.parse(init.body).order, Date.now());
    return Response.json(said.ok ? said : { ...said, error: 'not taken' }, { status: said.ok ? 200 : 409 });
  };
  const staff = async (path, body, token) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const chief = await service.registered('Chief');
  const moderator = await service.registered('Asynian');
  const database = service.env.DB._raw;
  return { ...service, hub, relayDoor, staff, chief, moderator, database, restore: () => (globalThis.fetch = realFetch) };
}

/** A Moderator's staff session as the panel's own sign-in leaves one: a live key and a session on it. */
async function moderatorSession(service) {
  const token = 'moderator-staff-session-token-0001';
  const now = Math.floor(Date.now() / 1000);
  service.database
    .prepare('INSERT INTO staff_keys (id, player_id, handle_lc, pub, label, created_at, last_ts, cfg) VALUES (?, ?, ?, ?, ?, ?, 0, 0)')
    .run('modkey0001', service.moderator.id, 'asynian', 'A'.repeat(43), 'laptop', now);
  service.database
    .prepare('INSERT INTO staff_sessions (token_hash, player_id, key_id, created_at, last_act, expires_at) VALUES (?, ?, ?, ?, ?, ?)')
    .run(await hashSecret(token, { subtle }), service.moderator.id, 'modkey0001', now, now, now + 3600);
  return token;
}

test("the staff page's toybox op: an Aedra stages an invasion and a dragon attack, written down on the session's key", async () => {
  const service = await stand();
  try {
    const opened = (await service.call(STAFF_GAME_DOOR_PATH, {}, service.chief.secret)).body;
    assert.equal(opened.role, 'admin');
    let answer = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'invasion', city: BAY_TOWN, family: 'orcs' }, opened.session);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    const invasion = answer.body.event;
    assert.deepEqual([invasion.ev.tb, invasion.ev.fm, invasion.ev.go - invasion.ev.at, invasion.state], [1, 3, TOYBOX_EVENT_WAIT_MS, 'live']);
    assert.ok(service.hub._sevBook.some((event) => event.id === invasion.id && event.tb === 1), "the hub's own law took it");
    answer = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'dragon', city: PAST_TOWN }, opened.session);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    assert.deepEqual([answer.body.event.ev.tb, answer.body.event.ev.loc, answer.body.event.ev.mt], [2, PAST_TOWN.loc, [512]]);

    // refusals by name, before the relay is asked
    const pushedBefore = service.relayDoor.pushed;
    answer = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'invasion', city: BAY_TOWN, family: 'gnomes' }, opened.session);
    assert.deepEqual([answer.status, answer.body], [400, { error: 'event-bad-family' }]);
    answer = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'parade', city: BAY_TOWN }, opened.session);
    assert.deepEqual([answer.status, answer.body], [400, { error: 'event-bad-kind' }]);
    assert.equal(service.relayDoor.pushed, pushedBefore);

    const audits = service.database.prepare('SELECT outcome, key_id, role FROM staff_audit WHERE act = ? ORDER BY id').all(DEV_EVENT_ACT).map((row) => ({ ...row }));
    assert.deepEqual(audits.map((row) => row.outcome), ['ok', 'ok', 'failed', 'failed']);
    assert.ok(audits.every((row) => row.key_id === opened.keyId && row.role === 'admin'), "each on the session's own key");

    // listed and ended as every staff event is
    const listed = await service.staff('/v1/staff/events', {}, opened.session);
    assert.deepEqual(listed.body.events.filter((row) => row.live).map((row) => row.ev.tb).sort(), [1, 2]);
    const ended = await service.staff('/v1/staff/event', { op: 'end', id: invasion.id }, opened.session);
    assert.deepEqual([ended.status, ended.body.event.state, ended.body.event.endedBy], [200, 'ended', 'staff']);
    assert.equal(EVENT_STATUS['event-relay-old'], 409, 'an old relay is a word the page hears');
  } finally {
    service.restore();
  }
});

test("a Moderator's staff session and a request with no session are refused the toybox op, and the relay is never asked", async () => {
  const service = await stand();
  try {
    const token = await moderatorSession(service);
    const asModerator = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'dragon', city: BAY_TOWN }, token);
    assert.deepEqual([asModerator.status, asModerator.body], [403, { error: 'staff-admin' }]);
    const asNobody = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'dragon', city: BAY_TOWN }, null);
    assert.deepEqual([asNobody.status, asNobody.body], [401, { error: 'staff-session' }]);
    const asGameSession = await service.staff('/v1/staff/event', { op: 'toybox', kind: 'dragon', city: BAY_TOWN }, service.chief.secret);
    assert.equal(asGameSession.status, 401, "a game secret is no staff session, an Aedra's either");
    assert.equal(service.relayDoor.pushed, 0);
    assert.equal(service.database.prepare('SELECT COUNT(*) AS n FROM staff_events').get().n, 0);
  } finally {
    service.restore();
  }
});
