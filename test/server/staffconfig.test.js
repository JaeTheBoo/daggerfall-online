// The staff page's Settings (server-account/src/staffConfig.js), driven through the real Worker on the node:sqlite
// database every account pin stands on (test/accountDb.mjs), the relay a fake binding that reads each order under the
// service's own key and answers as the hub does: every group read by an Admin alone, each system's set checked by its
// own law and written in the audit log, the relay's refusal handed back in its words, and a Moderator refused each door.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { CONFIG_ROUTES, RELAY_SETTING_DOCS, FIXED_SETTINGS } from '../../server-account/src/staffConfig.js';
import { STATUS_METRICS } from '../../server-account/src/staffStatus.js';
import { BUDGET_DEFAULT } from '../../server-account/src/budget.js';
import { PROGRESS_LINE } from '../../server-account/src/progress.js';
import { verifyOrder } from '../../src/net/identityToken.js';
import { RELAY_CFG_KEYS } from '../../src/net/relayCfg.js';
import { SAFE_LAW_PATH } from '../../src/net/wire.js';

const { subtle } = globalThis.crypto;
const encoder = new TextEncoder();
const nowSeconds = () => Math.floor(Date.now() / 1000);
const PASSWORD = 'a good long one';
const base64url = (bytes) => Buffer.from(bytes).toString('base64url');

async function extensionKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = base64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (what, handle, ts = Math.max(nowSeconds(), last + 1)) => {
    last = Math.max(last, ts);
    const signature = await subtle.sign({ name: 'Ed25519' }, pair.privateKey, encoder.encode(staffWords(what, handle.toLowerCase(), ts)));
    return { pub, ts, sig: base64url(new Uint8Array(signature)) };
  };
  return { pub, proof };
}

/**
 * The Worker with the panel set up (Chief an Admin, Asynian a Moderator, each signed in through the panel's own login),
 * and a relay that answers each settings order as its hub would: `relay` 'ok', 'old' (a relay that knows no such
 * kind) or 'down'.
 */
async function stand({ relay = 'ok' } = {}) {
  const chiefKey = await extensionKey();
  const service = await standService({ DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`, STAFF_METRICS: 'on' });
  const held = { claims: 'log' };
  const orders = [];
  service.env.RELAY_LAW_URL = `https://relay.invalid${SAFE_LAW_PATH}`;
  service.env.RELAY = {
    fetch: async (request) => {
      if (relay === 'down') throw new Error('no relay');
      const order = (await request.json()).order;
      const answer = (body, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
      if (relay === 'old') return answer({ error: 'bad law' }, 403);
      const read = await verifyOrder(order, service.identityPublic, { subtle, nowS: nowSeconds(), kind: 'rcfg' });
      if (!read.ok) return answer({ error: 'bad law' }, 403);
      orders.push(read.claims);
      if (read.claims.rw === 'look') return answer({ ok: true, settings: Object.fromEntries(RELAY_CFG_KEYS.map((k) => [k, { held: held[k] ?? null, fromVar: k === 'gateRole' ? '111111111111111111' : null }])) });
      if (read.claims.rk === 'moves' && read.claims.rv === 'sideways') return answer({ ok: false, error: 'not taken', why: 'refused', k: 'moves', refusal: 'moves is log, on, off - log counts, on puts the body back too' }, 409);
      if (read.claims.rv === null) delete held[read.claims.rk];
      else held[read.claims.rk] = read.claims.rv;
      return answer({ ok: true, k: read.claims.rk, v: read.claims.rv ?? '' });
    },
  };
  const staff = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.12', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  for (const handle of ['SirMcMobdon', 'Asynian']) await service.registered(handle);
  const chief = (await staff('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const invite = await staff('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const moderatorKey = await extensionKey();
  const moderator = (await staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) })).body;
  assert.ok(chief.session && moderator.session && moderator.role === 'moderator');
  const database = service.env.DB._raw;
  const audits = (act) => database.prepare('SELECT detail, outcome FROM staff_audit WHERE act = ? ORDER BY id').all(act).map((row) => ({ detail: JSON.parse(row.detail ?? 'null'), outcome: row.outcome }));
  return { ...service, held, orders, database, audits, admin: (path, body = {}) => staff(path, body, chief.session), asModerator: (path, body = {}) => staff(path, body, moderator.session) };
}

const groupOf = (answer, id) => answer.body.groups.find((group) => group.id === id);

test('an Admin reads every group: the relay\'s settings as its hub holds them, the realm\'s lines, the status limits, and what needs a restart', async () => {
  const service = await stand();
  const read = await service.admin('/v1/staff/config');
  assert.equal(read.status, 200, JSON.stringify(read.body));
  assert.deepEqual(read.body.groups.map((group) => [group.id, group.state]), [['relay', 'ok'], ['realm', 'ok'], ['limits', 'ok'], ['fixed', 'ok']]);
  const relay = groupOf(read, 'relay').settings;
  assert.deepEqual(relay.map((setting) => setting.key), [...RELAY_CFG_KEYS], 'every relay setting, in the law\'s order');
  assert.ok(relay.every((setting) => setting.words && setting.values && setting.kind), 'each with its words, its values and its input');
  assert.deepEqual(relay.find((setting) => setting.key === 'claims'), { system: 'relay', key: 'claims', ...RELAY_SETTING_DOCS.claims, value: 'log', held: true, fromVar: null, editable: true });
  const gateRole = relay.find((setting) => setting.key === 'gateRole');
  assert.deepEqual([gateRole.value, gateRole.held, gateRole.fromVar], ['111111111111111111', false, '111111111111111111'], 'from its var');
  const realm = groupOf(read, 'realm').settings;
  assert.deepEqual(realm.map((setting) => [setting.key, setting.held]), [['budget', false], ['progress', false]]);
  assert.deepEqual(realm[0].value, BUDGET_DEFAULT);
  assert.deepEqual(realm[1].value, PROGRESS_LINE);
  assert.deepEqual(groupOf(read, 'limits').settings.map((setting) => setting.key), Object.keys(STATUS_METRICS));
  const fixed = groupOf(read, 'fixed').settings;
  assert.deepEqual(fixed.map((setting) => setting.key), FIXED_SETTINGS.map((setting) => setting.name));
  assert.ok(fixed.every((setting) => setting.editable === false && /restart/.test(setting.words)));
  assert.equal(fixed.find((setting) => setting.key === 'STAFF_METRICS').value, 'on', "an account var is read; a relay's is its own");
  assert.equal(fixed.find((setting) => setting.key === 'CHAR_HOME').value, null);
  assert.equal(service.audits('config-read').length, 1);
});

test('a relay a version behind, or none at all, leaves its group unreadable and the rest as they are', async () => {
  for (const [relay, state] of [['old', 'old'], ['down', 'missing']]) {
    const service = await stand({ relay });
    const read = await service.admin('/v1/staff/config');
    assert.equal(read.status, 200);
    const group = groupOf(read, 'relay');
    assert.equal(group.state, state, relay);
    assert.ok(group.settings.every((setting) => setting.editable === false && setting.value === ''), 'nothing to read or set');
    assert.equal(groupOf(read, 'realm').state, 'ok');
  }
});

test("a relay setting set by an Admin goes to the hub as a signed order, its refusal comes back in the relay's words, and each is audited", async () => {
  const service = await stand();
  const set = await service.admin('/v1/staff/config/set', { system: 'relay', key: 'stockLaw', value: 'sales,buys' });
  assert.deepEqual([set.status, set.body], [200, { ok: true, system: 'relay', key: 'stockLaw', value: 'sales,buys' }]);
  assert.equal(service.held.stockLaw, 'sales,buys');
  const order = service.orders.at(-1);
  assert.deepEqual([order.rw, order.rk, order.rv], ['set', 'stockLaw', 'sales,buys']);
  const refused = await service.admin('/v1/staff/config/set', { system: 'relay', key: 'moves', value: 'sideways' });
  assert.deepEqual([refused.status, refused.body.ok], [200, false]);
  assert.match(refused.body.refused, /^moves is log, on, off/);
  const back = await service.admin('/v1/staff/config/set', { system: 'relay', key: 'claims', value: null });
  assert.deepEqual([back.body.ok, back.body.value, 'claims' in service.held], [true, '', false], 'null hands it back to its var');
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'relay', key: 'notASetting', value: 'on' })).body, { error: 'config-key' });
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'relay', key: 'stockLaw', value: 'x'.repeat(600) })).body, { error: 'config-value' }, 'past what the order can carry');
  const rows = service.audits('config-set');
  assert.deepEqual(rows.map((row) => [row.detail.key, row.outcome]), [['stockLaw', 'ok'], ['moves', 'failed'], ['claims', 'ok']]);
  assert.match(rows[1].detail.refused, /^moves is/);
});

test('the realm\'s lines are set by their own law, through the setter the developers\' doors share, and audited with what stood before', async () => {
  const service = await stand();
  const budget = { enforce: true, bands: [{ upTo: 20, rate: 3000, cap: 30000 }, { upTo: 99, rate: 9000, cap: 90000 }] };
  const set = await service.admin('/v1/staff/config/set', { system: 'realm', key: 'budget', value: budget });
  assert.equal(set.status, 200, JSON.stringify(set.body));
  assert.deepEqual(set.body.value, budget);
  const row = service.database.prepare("SELECT value, by FROM realm_config WHERE key = 'budget'").get();
  assert.deepEqual([JSON.parse(row.value), row.by], [budget, 'SirMcMobdon']);
  const read = await service.admin('/v1/staff/config');
  const shown = groupOf(read, 'realm').settings[0];
  assert.deepEqual([shown.held, shown.by, shown.value], [true, 'SirMcMobdon', budget]);
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'realm', key: 'budget', value: { enforce: 'yes', bands: [] } })).body, { error: 'config-value' });
  const progress = await service.admin('/v1/staff/config/set', { system: 'realm', key: 'progress', value: { ...PROGRESS_LINE, enforce: true } });
  assert.equal(progress.body.ok, true, JSON.stringify(progress.body));
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'realm', key: 'wages', value: {} })).body, { error: 'config-key' });
  const rows = service.audits('config-set');
  assert.deepEqual(rows.map((entry) => [entry.detail.key, entry.outcome]), [['budget', 'ok'], ['budget', 'failed'], ['progress', 'ok']]);
  assert.equal(rows[0].detail.was, null, 'nothing stood before');
});

test("a status limit is set through the status page's own setter, checked and audited there", async () => {
  const service = await stand();
  const set = await service.admin('/v1/staff/config/set', { system: 'limits', key: 'load.rps', value: { amber: 100, red: 300 } });
  assert.deepEqual([set.status, set.body], [200, { ok: true, system: 'limits', key: 'load.rps', value: { amber: 100, red: 300 } }]);
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'limits', key: 'load.rps', value: { amber: 500, red: 300 } })).body, { error: 'config-value' }, 'amber past red');
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'limits', key: 'load.everything', value: { amber: 1, red: 2 } })).body, { error: 'config-key' });
  const read = await service.admin('/v1/staff/config');
  const shown = groupOf(read, 'limits').settings.find((setting) => setting.key === 'load.rps');
  assert.deepEqual([shown.value, shown.held, shown.by], [{ amber: 100, red: 300 }, true, 'SirMcMobdon']);
  assert.equal(service.audits('limit-set').length, 2, "the limits' own audit row, the refusal's too");
});

test('a Moderator is refused every settings door, and nothing reaches the relay', async () => {
  const service = await stand();
  for (const route of CONFIG_ROUTES) {
    const refused = await service.asModerator(route, { system: 'relay', key: 'claims', value: 'on' });
    assert.deepEqual([refused.status, refused.body], [403, { error: 'staff-admin' }], route);
  }
  assert.equal(service.orders.length, 0);
  assert.equal(service.held.claims, 'log');
});
