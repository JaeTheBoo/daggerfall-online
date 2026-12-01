// The one-box beta's settings door (infra/beta/settingsDoor.mjs): it hears nothing without the account service's key,
// reads each setting from its first file, writes a value into every file that holds the setting and keeps every other
// line, refuses what the law refuses and a box missing a file, and restarts only after it answered, one save at a time.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { createSettingsDoor, envWithValue, envValueOf } from '../../infra/beta/settingsDoor.mjs';
import { RESTART_SETTINGS, RESTART_UNITS } from '../../server-account/src/restartSettings.js';

const KEY = 'k'.repeat(64);

function standDoor() {
  const dir = mkdtempSync(join(tmpdir(), 'dfo-settings-door-'));
  writeFileSync(join(dir, 'account.env'), `VAULT_KEY=v\nSETTINGS_DOOR_KEY=${KEY}\nSTAFF_METRICS=on\n`);
  writeFileSync(join(dir, 'relay.env'), '# the relay\nCHAR_HOME=on\nSTAFF_METRICS=on\n');
  writeFileSync(join(dir, 'gs.env'), 'GS_PORT=8790\nSTAFF_METRICS=on\n');
  const restarted = [];
  const waiting = [];
  const answer = createSettingsDoor({ dir, key: KEY, restart: async (unit) => { restarted.push(unit); }, later: (work) => waiting.push(work), log: () => {} });
  const ask = (path, body = {}, key = KEY, method = 'POST') => answer({ method, path, key, body });
  const settle = async () => {
    while (waiting.length) await waiting.shift()();
  };
  return { dir, restarted, ask, settle, file: (name) => readFileSync(join(dir, name), 'utf8'), drop: () => rmSync(dir, { recursive: true, force: true }) };
}

test('an env file line is set in place of its old ones, or taken out, and every other line stays', () => {
  assert.equal(envWithValue('A=1\nB=2\nA=3\n', 'A', 'x'), 'B=2\nA=x\n');
  assert.equal(envWithValue('A=1\nB=2\n', 'A', null), 'B=2\n');
  assert.equal(envWithValue('', 'A', 'x'), 'A=x\n');
  assert.equal(envWithValue('AB=1\n# A=2\n', 'A', 'x'), 'AB=1\n# A=2\nA=x\n', 'another name and a comment are kept');
  assert.equal(envValueOf('A=1\nA="two"\n', 'A'), 'two', 'the last line, one pair of quotes off');
  assert.equal(envValueOf('# A=1\nAB=2\n', 'A'), null);
});

test('the door hears nothing without the key, and only a POST to its two paths', () => {
  const door = standDoor();
  assert.equal(door.ask('/look', {}, 'wrong').status, 404);
  assert.equal(door.ask('/look', {}, null).status, 404);
  assert.equal(door.ask('/look', {}, KEY, 'GET').status, 404);
  assert.equal(door.ask('/other').status, 404);
  assert.equal(createSettingsDoor({ dir: door.dir, key: '', restart: async () => {} })({ method: 'POST', path: '/look', key: '', body: {} }).status, 404, 'no key set: nothing is');
  door.drop();
});

test("a look reads each setting from its first file, and a save writes every file that holds it, then restarts the servers that read it once answered", async () => {
  const door = standDoor();
  const look = door.ask('/look');
  assert.equal(look.status, 200);
  assert.deepEqual(Object.keys(look.body.values), RESTART_SETTINGS.map((setting) => setting.name));
  assert.deepEqual([look.body.values.STAFF_METRICS, look.body.values.CHAR_HOME, look.body.values.GS_VITALS], ['on', 'on', null]);
  const set = door.ask('/set', { name: 'STAFF_METRICS', value: 'off', by: 'Chief' });
  assert.deepEqual([set.status, set.body], [200, { ok: true, name: 'STAFF_METRICS', value: 'off', restarting: ['gs', 'relay', 'accounts'] }]);
  assert.equal(door.file('account.env'), `VAULT_KEY=v\nSETTINGS_DOOR_KEY=${KEY}\nSTAFF_METRICS=off\n`);
  assert.equal(door.file('relay.env'), '# the relay\nCHAR_HOME=on\nSTAFF_METRICS=off\n');
  assert.equal(door.file('gs.env'), 'GS_PORT=8790\nSTAFF_METRICS=off\n');
  assert.deepEqual(door.restarted, [], 'nothing restarts before the answer is out');
  assert.equal(door.ask('/look').body.restarting, true, 'a look says the restarts still run');
  assert.equal(door.ask('/set', { name: 'GS_VITALS', value: 'all' }).body.error, 'config-busy');
  await door.settle();
  assert.deepEqual(door.restarted, [`dfo-beta-${RESTART_UNITS.gs}`, `dfo-beta-${RESTART_UNITS.relay}`, `dfo-beta-${RESTART_UNITS.accounts}`], 'the account service, which asked, last');
  assert.equal(door.ask('/look').body.restarting, false);
  assert.equal(door.ask('/set', { name: 'GS_VITALS', value: 'all' }).status, 200, 'free again once the restarts are done');
  door.drop();
});

test('a write that fails changes none of the files a setting lives in, leaves nothing beside them, and restarts nothing', async () => {
  const door = standDoor();
  const before = ['account.env', 'relay.env', 'gs.env'].map(door.file);
  // the game server's staged copy cannot be opened, after the account service's and the relay's were written
  mkdirSync(join(door.dir, 'gs.env.door'));
  const set = door.ask('/set', { name: 'STAFF_METRICS', value: 'off' });
  assert.deepEqual([set.status, set.body], [500, { ok: false, error: 'config-door' }]);
  assert.deepEqual(['account.env', 'relay.env', 'gs.env'].map(door.file), before, 'all or none');
  assert.equal(existsSync(join(door.dir, 'account.env.door')) || existsSync(join(door.dir, 'relay.env.door')), false, 'no staged copy left');
  await door.settle();
  assert.deepEqual(door.restarted, []);
  assert.equal(door.ask('/look').body.restarting, false, 'free for the next save');
  door.drop();
});

test('the door refuses what the law refuses, a locked setting, and a box missing a file it would write', () => {
  const door = standDoor();
  assert.deepEqual(door.ask('/set', { name: 'NOPE', value: 'on' }).body, { ok: false, error: 'config-key' });
  assert.equal(door.ask('/set', { name: 'GS_REACH', value: 'everywhere' }).body.error, 'config-value');
  assert.equal(door.ask('/set', { name: 'GS_REACH', value: 'bay\nGS_PORT=1' }).body.error, 'config-value', 'never a second line');
  assert.equal(door.ask('/set', { name: 'DISCORD_LOGIN', value: 'on' }).body.error, 'config-value', 'locked');
  assert.equal(door.ask('/set', { name: 'REGION_SHARDS', value: '0,99' }).body.error, 'config-value', 'past the Bay');
  rmSync(join(door.dir, 'gs.env'));
  assert.deepEqual(door.ask('/set', { name: 'GS_REACH', value: 'dungeons' }).body, { ok: false, error: 'config-door' });
  assert.equal(existsSync(join(door.dir, 'gs.env')), false, 'no file started');
  assert.doesNotMatch(door.file('relay.env'), /GS_REACH/, 'nor the other written');
  assert.deepEqual(door.restarted, []);
  door.drop();
});

test("the door restarts its realm's own units, the beta's where none is named", async () => {
  for (const [unitPrefix, expected] of [[undefined, 'dfo-beta'], ['dfo-live', 'dfo-live']]) {
    const dir = mkdtempSync(join(tmpdir(), 'door-realm-'));
    try {
      writeFileSync(join(dir, 'account.env'), `SETTINGS_DOOR_KEY=${KEY}\n`);
      writeFileSync(join(dir, 'relay.env'), '');
      writeFileSync(join(dir, 'gs.env'), '');
      const restarted = [];
      const waiting = [];
      const answer = createSettingsDoor({ dir, key: KEY, unitPrefix, restart: async (unit) => { restarted.push(unit); }, later: (work) => waiting.push(work), log: () => {} });
      assert.equal(answer({ method: 'POST', path: '/set', key: KEY, body: { name: 'STAFF_METRICS', value: 'on' } }).status, 200);
      while (waiting.length) await waiting.shift()();
      assert.deepEqual(restarted, [`${expected}-gs.service`, `${expected}-relay.target`, `${expected}-accounts.service`]);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }
});
