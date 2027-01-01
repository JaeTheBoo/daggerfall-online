// The staff page's Settings (server-account/src/staffConfig.js), driven through the real Worker on the node:sqlite
// database every account pin stands on (test/accountDb.mjs), the relay a fake binding that reads each order under the
// service's own key and answers as the hub does, and the box's settings door the real one (infra/realm/settingsDoor.mjs)
// on env files in a folder of its own: every group read by an Admin alone, each system's set checked by its own law and
// written in the audit log, a restart setting saved only on the page's yes, and a Moderator refused each door.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { standService } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { CONFIG_ROUTES, staffConfig } from '../../server-account/src/staffConfig.js';
import { RELAY_SETTING_DOCS, JEWEL_PART_DOCS } from '../../server-account/src/staffSettingDocs.js';
import { RESTART_SETTINGS, RESTART_UNITS, SETTINGS_DOOR_HEADER } from '../../server-account/src/restartSettings.js';
import { SHOWN_SETTINGS, SHOWN_NOTE, UNLISTED_WORDS } from '../../server-account/src/shownSettings.js';
import { createSettingsDoor } from '../../infra/realm/settingsDoor.mjs';
import { JEWEL_PARTS, SPECIAL_GEM_PARTS } from '../../src/net/jewelParts.js';
import { STATUS_METRICS } from '../../server-account/src/staffStatus.js';
import { BUDGET_DEFAULT } from '../../server-account/src/budget.js';
import { PROGRESS_LINE } from '../../server-account/src/progress.js';
import { DEFAULT_DAY_ODDS } from '../../src/world/dungeon/dungeonDayRoll.js';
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

/** The door's key in these tests. */
const DOOR_KEY = 'a'.repeat(64);
/** Secrets the box's files hold in these tests: none may ever be in an answer. */
const BOX_SECRETS = Object.freeze({ identity: 'identity-secret-value', gate: 'gate-secret-value', mystery: 'mystery-secret-value', pass: 'pass-secret-value' });

/**
 * The box's settings door on a folder of env files of its own, bound as the account service binds it: `door` 'ok',
 * 'none' (no binding) or 'down' (it answers nothing). Its restarts are written down, and run only when `settle` is.
 */
function standDoor(service, door) {
  const dir = mkdtempSync(join(tmpdir(), 'dfo-door-'));
  const unitDir = join(dir, 'units');
  mkdirSync(unitDir);
  writeFileSync(join(dir, 'account.env'), `IDENTITY_PRIVATE_KEY=${BOX_SECRETS.identity}\nSETTINGS_DOOR_KEY=${DOOR_KEY}\n`);
  writeFileSync(join(dir, 'relay.env'), `CHAR_HOME=on\nOWN_MODE=page\nGATE_SIGNING_KEY=${BOX_SECRETS.gate}\nMYSTERY_LINE=${BOX_SECRETS.mystery}\n`);
  writeFileSync(join(dir, 'gs.env'), `GS_PORT=8790\nGS_PASS_KEY=${BOX_SECRETS.pass}\n`);
  writeFileSync(join(unitDir, `dfo-beta-${RESTART_UNITS.gs}`), 'Environment=GS_FOES=1\nEnvironment=GS_WORKERS=24\n');
  writeFileSync(join(unitDir, `dfo-beta-${RESTART_UNITS.accounts}`), 'Environment=ACCOUNT_PROCS=2\n');
  const restarted = [];
  const waiting = [];
  const answer = createSettingsDoor({ dir, key: DOOR_KEY, restart: async (unit) => { restarted.push(unit); }, later: (work) => waiting.push(work), log: () => {}, unitDir, appDir: join(dir, 'app'), confDir: join(dir, 'conf') });
  const settle = async () => {
    while (waiting.length) await waiting.shift()();
  };
  if (door === 'none') return { dir, restarted, settle };
  service.env.SETTINGS_DOOR_KEY = DOOR_KEY;
  service.env.SETTINGS_DOOR = {
    fetch: async (request) => {
      if (door === 'down') throw new Error('no door');
      const said = answer({ method: request.method, path: new URL(request.url).pathname, key: request.headers.get(SETTINGS_DOOR_HEADER), body: await request.json() });
      return new Response(JSON.stringify(said.body), { status: said.status, headers: { 'content-type': 'application/json' } });
    },
  };
  return { dir, restarted, settle };
}

/**
 * The Worker with the panel set up (Chief an Admin, Asynian a Moderator, each signed in through the panel's own login),
 * a relay that answers each settings order as its hub would (`relay` 'ok', 'old': a relay that knows no such kind, or
 * 'down'), and the box's settings door (standDoor).
 */
async function stand({ relay = 'ok', door = 'ok' } = {}) {
  const chiefKey = await extensionKey();
  const service = await standService({ DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`, STAFF_METRICS: 'on' });
  const box = standDoor(service, door);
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
  const file = (name) => readFileSync(join(box.dir, name), 'utf8');
  return { ...service, held, orders, database, audits, box, file, admin: (path, body = {}) => staff(path, body, chief.session), asModerator: (path, body = {}) => staff(path, body, moderator.session) };
}

const groupOf = (answer, id) => answer.body.groups.find((group) => group.id === id);

test('an Admin reads every group: the relay\'s settings as its hub holds them, the realm\'s lines, the status limits, and what needs a restart', async () => {
  const service = await stand();
  const read = await service.admin('/v1/staff/config');
  assert.equal(read.status, 200, JSON.stringify(read.body));
  assert.deepEqual(read.body.groups.map((group) => [group.id, group.state]), [['relay', 'ok'], ['realm', 'ok'], ['jewel', 'ok'], ['gems', 'ok'], ['limits', 'ok'], ['restart', 'ok'], ['shown-accounts', 'ok'], ['shown-relay', 'ok'], ['shown-gs', 'ok']]);
  const relay = groupOf(read, 'relay').settings;
  assert.deepEqual(relay.map((setting) => setting.key), [...RELAY_CFG_KEYS], 'every relay setting, in the law\'s order');
  assert.ok(relay.every((setting) => setting.words && setting.values && setting.kind && setting.unset), 'each with its words, its values, its input and what it does unset');
  for (const setting of relay.filter((each) => each.choices)) {
    assert.deepEqual(setting.options.map((option) => option.value), setting.choices, `${setting.key}: what each of its values does`);
    assert.ok(setting.options.every((option) => option.words), setting.key);
  }
  assert.deepEqual(relay.find((setting) => setting.key === 'claims'), { system: 'relay', key: 'claims', ...RELAY_SETTING_DOCS.claims, value: 'log', held: true, fromVar: null, editable: true });
  const gateRole = relay.find((setting) => setting.key === 'gateRole');
  assert.deepEqual([gateRole.value, gateRole.held, gateRole.fromVar], ['111111111111111111', false, '111111111111111111'], 'from its var');
  const realm = groupOf(read, 'realm').settings;
  assert.deepEqual(realm.map((setting) => [setting.key, setting.held]), [['budget', false], ['progress', false], ['dungeons', false]]);
  assert.deepEqual(realm[0].value, BUDGET_DEFAULT);
  assert.deepEqual(realm[1].value, PROGRESS_LINE);
  assert.deepEqual(realm[2].value, DEFAULT_DAY_ODDS, "the dungeons' odds stand at the Bay's own mix");
  assert.deepEqual(groupOf(read, 'limits').settings.map((setting) => setting.key), Object.keys(STATUS_METRICS));
  const restart = groupOf(read, 'restart').settings;
  assert.deepEqual(restart.map((setting) => setting.key), RESTART_SETTINGS.map((setting) => setting.name));
  assert.ok(restart.every((setting) => setting.words && setting.options.length && setting.unset && setting.restart.servers.length), 'each says what it does and which servers its save restarts');
  const metrics = restart.find((setting) => setting.key === 'STAFF_METRICS');
  assert.deepEqual([metrics.value, metrics.held, metrics.editable], ['on', false, true], "the account service's own value, from its config");
  assert.deepEqual(metrics.restart.servers, ['game server', 'relay', 'account service']);
  const home = restart.find((setting) => setting.key === 'CHAR_HOME');
  assert.deepEqual([home.value, home.held, home.restart.servers], ['on', true, ['relay']], "a relay setting read from the box's file");
  assert.deepEqual(restart.filter((setting) => !setting.editable).map((setting) => setting.key), ['DISCORD_LOGIN', 'GS_FOES'], 'locked, each saying why');
  assert.ok(restart.filter((setting) => !setting.editable).every((setting) => /redeploy/.test(setting.locked)));
  const foes = restart.find((setting) => setting.key === 'GS_FOES');
  assert.deepEqual([foes.value, foes.held], ['1', false], "a locked setting shows the deploy's value from the game server's unit");
  assert.equal(service.audits('config-read').length, 1);
});

test('with no settings door bound, or one that does not answer, every restart setting is read only and says why', async () => {
  for (const [door, why] of [['none', /no settings door/], ['down', /did not answer/]]) {
    const service = await stand({ door });
    const restart = groupOf(await service.admin('/v1/staff/config'), 'restart').settings;
    assert.ok(restart.every((setting) => setting.editable === false), door);
    assert.match(restart.find((setting) => setting.key === 'HANDOVER').locked, why, door);
    const set = await service.admin('/v1/staff/config/set', { system: 'restart', key: 'HANDOVER', value: 'log', restart: true });
    assert.deepEqual(set.body, { error: 'config-door' }, door);
  }
});

test("every other setting the servers read is shown with what it does and the value it runs with, a secret only as set or not, and none can be changed", async () => {
  const service = await stand();
  service.env.ANTHROPIC_API_KEY = 'anthropic-secret-value';
  const read = await service.admin('/v1/staff/config');
  const shownGroups = read.body.groups.filter((group) => group.id.startsWith('shown-'));
  assert.ok(shownGroups.every((group) => group.note === SHOWN_NOTE));
  const rows = shownGroups.flatMap((group) => group.settings);
  const described = rows.filter((row) => row.words !== UNLISTED_WORDS);
  assert.deepEqual(described.map((row) => row.key), SHOWN_SETTINGS.map((setting) => setting.name), "each list's settings, in its server's group");
  assert.ok(rows.every((row) => row.system === 'shown' && row.editable === false && row.words && row.where), 'each read only, with what it does and which servers read it');
  const row = (key) => rows.find((each) => each.key === key);
  assert.equal(row('DEVELOPER_HANDLES').value, 'SirMcMobdon', "the account service's own value, from its config");
  assert.equal(row('ACCOUNT_PROCS').value, '2', "the supervisor's, from the box's unit");
  assert.equal(row('GS_WORKERS').value, '24', "the game server's, from its unit");
  assert.equal(row('GS_PORT').value, '8790', "the game server's, from its file");
  assert.equal(row('RELAY_PROCS').value, '', 'nothing on the box sets it');
  assert.deepEqual(['ANTHROPIC_API_KEY', 'IDENTITY_PRIVATE_KEY', 'STRIPE_SECRET_KEY', 'GATE_SIGNING_KEY', 'GS_PASS_KEY', 'GS_GRANT_KEY'].map((key) => [key, row(key).isSet, row(key).value]), [
    ['ANTHROPIC_API_KEY', true, null], ['IDENTITY_PRIVATE_KEY', true, null], ['STRIPE_SECRET_KEY', false, null], ['GATE_SIGNING_KEY', true, null], ['GS_PASS_KEY', true, null], ['GS_GRANT_KEY', false, null],
  ]);
  const mystery = row('MYSTERY_LINE');
  assert.deepEqual([mystery.words, mystery.secret, mystery.value, mystery.where], [UNLISTED_WORDS, true, null, 'relay'], 'a line no list describes is shown, its value hidden');
  assert.equal(shownGroups.find((group) => group.id === 'shown-relay').settings.at(-1).key, 'MYSTERY_LINE');
  const said = JSON.stringify(read.body);
  for (const secret of [...Object.values(BOX_SECRETS), 'anthropic-secret-value', service.env.IDENTITY_PRIVATE_KEY, DOOR_KEY]) assert.equal(said.includes(secret), false, 'no secret leaves the service');

  const relayFile = service.file('relay.env');
  for (const body of [{ system: 'shown', key: 'RELAY_PROCS', value: '4' }, { system: 'shown', key: 'GATE_SIGNING_KEY', value: 'x', restart: true }, { system: 'restart', key: 'RELAY_PROCS', value: '4', restart: true }]) {
    const set = await service.admin('/v1/staff/config/set', body);
    assert.deepEqual(set.body, { error: body.system === 'shown' ? 'config-locked' : 'config-key' }, JSON.stringify(body));
  }
  assert.equal(service.file('relay.env'), relayFile, 'no file is written');
  await service.box.settle();
  assert.deepEqual(service.box.restarted, [], 'nothing restarts');
  assert.deepEqual(service.audits('config-set').map((audit) => [audit.detail.system, audit.detail.error, audit.outcome]), [['shown', 'config-locked', 'failed'], ['shown', 'config-locked', 'failed'], ['restart', 'config-key', 'failed']]);
});

test("with no settings door, the relay's and the game server's shown values cannot be read, and the account service's own still are", async () => {
  const service = await stand({ door: 'none' });
  const groups = (await service.admin('/v1/staff/config')).body.groups;
  assert.deepEqual(groups.filter((group) => group.id.startsWith('shown-')).map((group) => [group.id, group.state]), [['shown-accounts', 'ok'], ['shown-relay', 'unread'], ['shown-gs', 'unread']]);
  const rows = groups.flatMap((group) => group.settings).filter((row) => row.system === 'shown');
  const row = (key) => rows.find((each) => each.key === key);
  assert.deepEqual([row('DEVELOPER_HANDLES').value, row('IDENTITY_PRIVATE_KEY').isSet], ['SirMcMobdon', true], 'its own config');
  assert.deepEqual([row('ACCOUNT_PROCS').value, row('GS_WORKERS').value, row('GATE_SIGNING_KEY').isSet], [null, null, null], 'only the box could say');
  assert.equal(rows.some((each) => each.key === 'MYSTERY_LINE'), false);
});

test("a restart setting is saved only on the page's yes: the door writes each of its files, then restarts the servers that read it, and the save is audited with what stood before", async () => {
  const service = await stand();
  const unasked = await service.admin('/v1/staff/config/set', { system: 'restart', key: 'HANDOVER', value: 'log' });
  assert.deepEqual([unasked.status, unasked.body], [400, { error: 'config-restart' }], 'no yes, no restart');
  assert.doesNotMatch(service.file('relay.env'), /HANDOVER/);
  const set = await service.admin('/v1/staff/config/set', { system: 'restart', key: 'HANDOVER', value: 'log', restart: true });
  assert.deepEqual([set.status, set.body], [200, { ok: true, system: 'restart', key: 'HANDOVER', value: 'log', restarting: ['relay', 'accounts'] }]);
  assert.equal(service.file('relay.env'), `CHAR_HOME=on\nOWN_MODE=page\nGATE_SIGNING_KEY=${BOX_SECRETS.gate}\nMYSTERY_LINE=${BOX_SECRETS.mystery}\nHANDOVER=log\n`, 'every other line kept');
  assert.equal(service.file('account.env'), `IDENTITY_PRIVATE_KEY=${BOX_SECRETS.identity}\nSETTINGS_DOOR_KEY=${DOOR_KEY}\nHANDOVER=log\n`, "both sides' files");
  const busy = await service.admin('/v1/staff/config/set', { system: 'restart', key: 'GS_REACH', value: 'dungeons', restart: true });
  assert.deepEqual(busy.body, { error: 'config-busy' }, 'one restart at a time');
  assert.deepEqual(service.box.restarted, [], 'the restart waits for the answer');
  const during = groupOf(await service.admin('/v1/staff/config'), 'restart');
  assert.equal(during.state, 'restarting', 'the page waits for this to clear');
  assert.ok(during.settings.every((setting) => !setting.editable));
  await service.box.settle();
  assert.equal(groupOf(await service.admin('/v1/staff/config'), 'restart').state, 'ok');
  assert.deepEqual(service.box.restarted, ['dfo-beta-relay.target', 'dfo-beta-accounts.service']);
  const back = await service.admin('/v1/staff/config/set', { system: 'restart', key: 'HANDOVER', value: null, restart: true });
  assert.equal(back.body.ok, true, "null hands it back to the deploy's word");
  assert.doesNotMatch(service.file('relay.env') + service.file('account.env'), /HANDOVER/);
  await service.box.settle();
  const refused = await service.admin('/v1/staff/config/set', { system: 'restart', key: 'GS_VITALS', value: 'sometimes', restart: true });
  assert.deepEqual([refused.body.ok, refused.body.refused], [false, 'GS_VITALS is one of measure, enforce, all']);
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'restart', key: 'DISCORD_LOGIN', value: 'on', restart: true })).body, { error: 'config-locked' });
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'restart', key: 'NOT_A_SETTING', value: 'on', restart: true })).body, { error: 'config-key' });
  assert.doesNotMatch(service.file('gs.env'), /GS_VITALS/);
  const rows = service.audits('config-set');
  assert.deepEqual(
    rows.map((row) => [row.detail.key, row.detail.was, row.detail.value, row.detail.error, row.outcome]),
    [
      ['HANDOVER', undefined, undefined, 'config-restart', 'failed'],
      ['HANDOVER', null, 'log', undefined, 'ok'],
      ['GS_REACH', null, 'dungeons', undefined, 'ok'],
      ['HANDOVER', 'log', null, undefined, 'ok'],
      ['GS_VITALS', undefined, undefined, 'config-value', 'failed'],
      ['DISCORD_LOGIN', undefined, undefined, 'config-locked', 'failed'],
      ['NOT_A_SETTING', undefined, undefined, 'config-key', 'failed'],
    ],
    'each save written before the door is asked, each refusal written too',
  );
  assert.deepEqual(rows[1].detail.restart, ['relay', 'accounts']);
  assert.deepEqual(service.audits('config-set-unsaid').map((row) => [row.detail.key, row.detail.error, row.outcome]), [['GS_REACH', 'config-busy', 'failed']], "the door's refusal, a second row");
});

test('a signed order never saves a setting that restarts the servers, and the refusal is written down', async () => {
  const rows = [];
  const audit = (act, target, detail, how) => ({ run: async () => rows.push({ act, detail, outcome: how?.outcome ?? 'ok' }) });
  const who = { player: { id: 'p1', handle: 'Chief' }, role: 'admin', via: 'order' };
  const answer = await staffConfig({ db: null, nowS: 1, subtle: null }, {}, '/v1/staff/config/set', { system: 'restart', key: 'HANDOVER', value: 'on', restart: true }, who, audit);
  assert.deepEqual(answer, { error: 'config-order' });
  assert.deepEqual(rows, [{ act: 'config-set', detail: { system: 'restart', key: 'HANDOVER', error: 'config-order' }, outcome: 'failed' }]);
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
  assert.deepEqual(
    rows.map((row) => [row.detail.key, row.detail.error, row.outcome]),
    [['stockLaw', undefined, 'ok'], ['moves', undefined, 'ok'], ['claims', undefined, 'ok'], ['notASetting', 'config-key', 'failed'], ['stockLaw', 'config-value', 'failed']],
    'each save written before the relay is asked, each refusal written too',
  );
  const unsaid = service.audits('config-set-unsaid');
  assert.deepEqual(unsaid.map((row) => [row.detail.key, row.detail.error, row.outcome]), [['moves', 'config-value', 'failed']]);
  assert.match(unsaid[0].detail.refused, /^moves is/);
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
  assert.deepEqual(rows.map((entry) => [entry.detail.key, entry.outcome]), [['budget', 'ok'], ['budget', 'failed'], ['progress', 'ok'], ['wages', 'failed']], 'a setting no group names is written down too');
  assert.equal(rows[0].detail.was, null, 'nothing stood before');
});

test("the dungeons' odds are a realm line too: saved by their own law, read back, and a kind with no types refused", async () => {
  const service = await stand();
  const odds = { ...DEFAULT_DAY_ODDS, kinds: { 4: 0, 7: 1, 10: 0, 12: 0 }, sizes: { small: 0, medium: 1, full: 0 }, eliteShare: 0.5 };
  const set = await service.admin('/v1/staff/config/set', { system: 'realm', key: 'dungeons', value: odds });
  assert.equal(set.status, 200, JSON.stringify(set.body));
  assert.deepEqual(set.body.value, odds);
  const shown = groupOf(await service.admin('/v1/staff/config'), 'realm').settings.find((setting) => setting.key === 'dungeons');
  assert.deepEqual([shown.held, shown.by, shown.value], [true, 'SirMcMobdon', odds]);
  const typeless = { ...odds, dungeonTypes: { 4: DEFAULT_DAY_ODDS.dungeonTypes[4] } };
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'realm', key: 'dungeons', value: typeless })).body, { error: 'config-value' });
  assert.deepEqual(service.audits('config-set').map((entry) => [entry.detail.key, entry.outcome]), [['dungeons', 'ok'], ['dungeons', 'failed']]);
});

test('the Jewelcrafting switches: each part stands at its first setting until an Admin changes it, and a change is read back and audited', async () => {
  const service = await stand();
  const switches = async () => groupOf(await service.admin('/v1/staff/config'), 'jewel').settings;
  const first = await switches();
  assert.deepEqual(first.map((setting) => [setting.key, setting.value, setting.held]), Object.entries(JEWEL_PARTS).map(([part, value]) => [part, value, false]));
  assert.deepEqual(Object.keys(JEWEL_PART_DOCS), Object.keys(JEWEL_PARTS), 'each says what it does');
  assert.ok(first.every((setting) => setting.words && setting.values && setting.unset && setting.options.every((option) => option.words)));

  const set = (key, value) => service.admin('/v1/staff/config/set', { system: 'jewel', key, value });
  assert.deepEqual((await set('sockets', 'dev')).body, { ok: true, system: 'jewel', key: 'sockets', value: 'dev' });
  assert.deepEqual((await set('enemyGems', '50')).body, { ok: true, system: 'jewel', key: 'enemyGems', value: 50 }, 'a share typed as digits is kept as a number');
  assert.equal((await set('sockets', 'off')).body.ok, true);
  for (const [key, value] of [['sockets', 'maybe'], ['sockets', null], ['enemyGems', '101'], ['enemyGems', 'on']]) {
    assert.deepEqual((await set(key, value)).body, { error: 'config-value' }, `${key}: ${value}`);
  }
  assert.deepEqual((await set('rerolls', 'off')).body, { error: 'config-key' });
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'realm', key: 'sockets', value: 'off' })).body, { error: 'config-key' }, 'a switch is no realm line');

  const after = await switches();
  const sockets = after.find((setting) => setting.key === 'sockets');
  assert.deepEqual([sockets.value, sockets.held, sockets.by], ['off', true, 'SirMcMobdon']);
  assert.equal(after.find((setting) => setting.key === 'enemyGems').value, 50);
  assert.deepEqual(after.filter((setting) => setting.held).map((setting) => setting.key), ['enemyGems', 'sockets'], 'the others stand as they were');
  const saved = service.audits('config-set').filter((entry) => entry.outcome === 'ok').map((entry) => entry.detail);
  assert.deepEqual(saved.at(-1), { system: 'jewel', key: 'sockets', was: '"dev"', value: 'off' });
});

test('the special gems: a switch each, named with what it gives, saved and read back as the other switches are', async () => {
  const service = await stand();
  const switches = async () => groupOf(await service.admin('/v1/staff/config'), 'gems').settings;
  const first = await switches();
  assert.equal(first.length, 76);
  assert.deepEqual(first.map((setting) => [setting.key, setting.value]), Object.entries(SPECIAL_GEM_PARTS));
  assert.ok(first.every((setting) => setting.values && setting.unset && setting.options.length === 3));
  assert.match(first.find((setting) => setting.key === 'gem:fire-opal').words, /^Fire Opal: Ember Burst\. Rare, weapon\.$/);
  for (const [value, answer] of [['off', { ok: true, system: 'jewel', key: 'gem:fire-opal', value: 'off' }], ['half', { error: 'config-value' }]])
    assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'jewel', key: 'gem:fire-opal', value })).body, answer);
  assert.deepEqual((await service.admin('/v1/staff/config/set', { system: 'jewel', key: 'gem:ruby', value: 'off' })).body, { error: 'config-key' });
  assert.deepEqual((await switches()).filter((setting) => setting.held).map((setting) => [setting.key, setting.value]), [['gem:fire-opal', 'off']]);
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

test('a Moderator is refused every settings door, and nothing reaches the relay or the box', async () => {
  const service = await stand();
  const before = ['account.env', 'relay.env', 'gs.env'].map(service.file).join('');
  const bodies = [
    { system: 'relay', key: 'claims', value: 'on' },
    { system: 'restart', key: 'HANDOVER', value: 'on', restart: true },
    { system: 'realm', key: 'budget', value: BUDGET_DEFAULT },
    { system: 'limits', key: 'load.rps', value: { amber: 1, red: 2 } },
  ];
  for (const route of CONFIG_ROUTES) {
    for (const body of bodies) {
      const refused = await service.asModerator(route, body);
      assert.deepEqual([refused.status, refused.body], [403, { error: 'staff-admin' }], `${route} ${body.system}`);
    }
  }
  await service.box.settle();
  assert.equal(service.orders.length, 0);
  assert.equal(service.held.claims, 'log');
  assert.equal(['account.env', 'relay.env', 'gs.env'].map(service.file).join(''), before, "the box's files as they were");
  assert.deepEqual(service.box.restarted, []);
  assert.equal(service.database.prepare('SELECT COUNT(*) AS n FROM realm_config').get().n, 0);
  assert.equal(service.audits('refused').length, CONFIG_ROUTES.length * bodies.length, 'each refusal written down');
});
