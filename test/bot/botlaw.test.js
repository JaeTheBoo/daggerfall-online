import { test } from 'node:test';
import assert from 'node:assert/strict';

import { LEVELS, PERM, atLeast, basePermissions, levelOf, missing } from '../../src/bot/botAccessLaw.js';
import { defaults, referencedIds, validate } from '../../src/bot/botConfigLaw.js';
import { BOT_MODULES, moduleOf } from '../../src/bot/botModules.js';

const G = '900000000000000001';
const guild = (roles) => ({ id: G, owner_id: '1000000000000000001', roles });

test('access: the owner holds everything; Administrator holds everything', () => {
  const g = guild([{ id: G, permissions: '0' }, { id: 'admin', permissions: String(PERM.ADMINISTRATOR) }]);
  assert.equal(basePermissions(g, { user_id: '1000000000000000001', roles: [] }), PERM.ALL);
  assert.equal(basePermissions(g, { user_id: '2', roles: ['admin'] }), PERM.ALL);
});

test('access: levels follow Discord permissions', () => {
  const g = guild([
    { id: G, permissions: String(PERM.VIEW_CHANNEL) },
    { id: 'mgr', permissions: String(PERM.MANAGE_GUILD) },
    { id: 'mod', permissions: String(PERM.MODERATE_MEMBERS) },
    { id: 'audit', permissions: String(PERM.VIEW_AUDIT_LOG) },
  ]);
  assert.equal(levelOf(g, { user_id: '1000000000000000001', roles: [] }), 'owner');
  assert.equal(levelOf(g, { user_id: '2', roles: ['mgr'] }), 'manager');
  assert.equal(levelOf(g, { user_id: '2', roles: ['mod'] }), 'moderator');
  assert.equal(levelOf(g, { user_id: '2', roles: ['audit'] }), 'viewer');
  assert.equal(levelOf(g, { user_id: '2', roles: [] }), 'none');
  assert.equal(levelOf(g, { user_id: '3', roles: [] }, { owners: ['3'] }), 'owner');
});

test('access: a grant raises a member to manager at most, and only with the role', () => {
  const g = guild([{ id: G, permissions: '0' }]);
  const grants = [
    { role: 'helpers', level: 'moderator' },
    { role: 'helpers', level: 'owner' },
    { role: 'leads', level: 'manager' },
  ];
  assert.equal(levelOf(g, { user_id: '2', roles: ['helpers'] }, { grants }), 'moderator');
  assert.equal(levelOf(g, { user_id: '2', roles: ['leads'] }, { grants }), 'manager');
  assert.equal(levelOf(g, { user_id: '2', roles: [] }, { grants }), 'none');
});

test('access: levels are ordered and missing bits are named', () => {
  assert.deepEqual(LEVELS, ['none', 'viewer', 'moderator', 'manager', 'owner']);
  assert.ok(atLeast('owner', 'manager'));
  assert.ok(!atLeast('moderator', 'manager'));
  assert.deepEqual(missing(PERM.SEND_MESSAGES, PERM.SEND_MESSAGES | PERM.EMBED_LINKS), ['EMBED_LINKS']);
});

const schema = {
  on: { type: 'bool', label: 'On', default: false },
  n: { type: 'int', label: 'N', min: 1, max: 10, default: 5 },
  word: { type: 'text', label: 'Word', max: 5, default: '', pattern: '[a-z]+' },
  ch: { type: 'channel', label: 'Channel', default: '' },
  kind: { type: 'enum', label: 'Kind', default: 'a', values: [{ value: 'a', label: 'A' }, { value: 'b', label: 'B' }] },
  list: { type: 'list', label: 'List', max: 2, default: [], of: { type: 'role', label: 'Role', default: '' } },
  group: { type: 'group', label: 'Group', fields: { inner: { type: 'bool', label: 'Inner', default: true } } },
};

test('config: missing fields take their defaults and unknown keys are dropped', () => {
  const r = validate(schema, { on: true, stray: 1 });
  assert.equal(r.ok, true);
  assert.deepEqual(r.value, { ...defaults(schema), on: true });
});

test('config: each field type refuses the wrong shape, with the path', () => {
  const r = validate(schema, {
    on: 'yes',
    n: 11,
    word: 'ABC',
    ch: 'general',
    kind: 'c',
    list: ['900000000000000020', '900000000000000021', '900000000000000022'],
    group: { inner: 1 },
  });
  assert.equal(r.ok, false);
  assert.deepEqual(r.errors.map((e) => e.path).sort(), ['ch', 'group.inner', 'kind', 'list', 'n', 'on', 'word']);
});

test('config: a list checks each entry; ids found are reported', () => {
  const r = validate(schema, { ch: '900000000000000030', list: ['900000000000000020', 'x'] });
  assert.equal(r.ok, false);
  assert.equal(r.errors[0].path, 'list[1]');
  const ok = validate(schema, { ch: '900000000000000030', list: ['900000000000000020'] });
  assert.deepEqual(referencedIds(schema, ok.value), { channels: ['900000000000000030'], roles: ['900000000000000020'] });
});

test('modules: each module has a unique id, valid defaults, and levels that exist', () => {
  const ids = BOT_MODULES.map((m) => m.id);
  assert.equal(new Set(ids).size, ids.length);
  for (const m of BOT_MODULES) {
    assert.match(m.id, /^[a-z0-9-]{1,32}$/);
    assert.ok(LEVELS.includes(m.view) && LEVELS.includes(m.edit), m.id);
    assert.ok(atLeast(m.edit, m.view), `${m.id}: who may edit may also view`);
    assert.equal(validate(m.schema, defaults(m.schema)).ok, true, `${m.id}: its defaults pass its own schema`);
  }
  assert.equal(moduleOf('core')?.alwaysOn, true);
});
