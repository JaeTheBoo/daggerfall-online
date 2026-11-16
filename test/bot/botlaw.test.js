import { test } from 'node:test';
import assert from 'node:assert/strict';

import { LEVELS, PERM, ROLE_REFUSALS, atLeast, basePermissions, levelOf, missing, roleRefusal } from '../../src/bot/botAccessLaw.js';
import { channelsWithin, defaults, referencedIds, roleSpots, salvage, validate } from '../../src/bot/botConfigLaw.js';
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
  assert.deepEqual(referencedIds(schema, ok.value), { channels: ['900000000000000030'], roles: ['900000000000000020'], emojis: [] });
});

test('config: a role is placed by the setting that names it, a named entry by its name', () => {
  const menus = moduleOf('rolemenus');
  const value = { menus: [{ name: 'staff', options: [{ role: '900000000000000020' }] }, { name: 'colours', options: [{ role: '900000000000000021' }] }] };
  assert.deepEqual(roleSpots({ menus: menus.schema.menus }, value), ['menus[name:staff].options[].role=900000000000000020', 'menus[name:colours].options[].role=900000000000000021']);
  assert.deepEqual(roleSpots(moduleOf('levels').schema, { noXpRoles: ['900000000000000020'], rewards: [{ level: 1, role: '900000000000000020' }] }), ['noXpRoles[]=900000000000000020', 'rewards[level:1].role=900000000000000020'], 'a reward is where its level is, so moving it lower is new');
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

test('access law: naming a role is held to Discord\'s rule - Manage Roles and below the highest role; the owner is held only to a givable role', () => {
  const guild = {
    id: 'g',
    owner_id: 'owner',
    roles: [
      { id: 'g', permissions: '0', position: 0, managed: false },
      { id: 'low', permissions: '0', position: 1, managed: false },
      { id: 'roler', permissions: String(PERM.MANAGE_ROLES), position: 3, managed: false },
      { id: 'admin', permissions: String(PERM.ADMINISTRATOR), position: 5, managed: false },
      { id: 'high', permissions: '0', position: 6, managed: false },
      { id: 'app', permissions: '0', position: 2, managed: true },
    ],
  };
  const roler = { user_id: 'r', roles: ['roler'] };
  assert.equal(roleRefusal(guild, roler, ['low']), null);
  assert.deepEqual(roleRefusal(guild, roler, ['low', 'roler']), { role: 'roler', why: 'above' }, 'not their own highest either');
  assert.deepEqual(roleRefusal(guild, { user_id: 'a', roles: ['admin'] }, ['high']), { role: 'high', why: 'above' }, 'an administrator is held to rank too');
  assert.deepEqual(roleRefusal(guild, { user_id: 'm', roles: ['low'] }, ['low']), { role: 'low', why: 'permission' }, 'no Manage Roles');
  assert.equal(roleRefusal(guild, { user_id: 'owner', roles: [] }, ['high']), null, 'the server\'s owner');
  assert.equal(roleRefusal(guild, { user_id: 'x', roles: [] }, ['high'], { owner: true }), null, 'the bot\'s owners');
  assert.deepEqual(roleRefusal(guild, { user_id: 'owner', roles: [] }, ['app']), { role: 'app', why: 'managed' });
  assert.deepEqual(roleRefusal(guild, { user_id: 'owner', roles: [] }, ['g']), { role: 'g', why: 'managed' }, '@everyone is no role to give');
  assert.deepEqual(roleRefusal(guild, roler, ['gone']), { role: 'gone', why: 'missing' });
  assert.equal(roleRefusal(guild, { user_id: 'm', roles: [] }, []), null, 'naming no role asks nothing');
  for (const why of ['missing', 'managed', 'permission', 'above']) assert.ok(ROLE_REFUSALS[why]);
});

test('config law: a saved config read under a tighter schema keeps all it can - cut, brought inside, or defaulted field by field', () => {
  const schema = {
    on: { type: 'bool', label: 'On', default: false },
    count: { type: 'int', label: 'Count', min: 1, max: 10, default: 3 },
    words: { type: 'text', label: 'Words', max: 5, default: '' },
    roles: { type: 'list', label: 'Roles', max: 2, default: [], of: { type: 'role', label: 'Role', default: '' } },
    channel: { type: 'channel', label: 'Channel', default: '' },
  };
  const saved = { on: true, count: 50, words: 'too many words', roles: ['900000000000000001', '900000000000000002', '900000000000000003'], channel: 'not-an-id', gone: 1 };
  assert.equal(validate(schema, saved).ok, false, 'a save is still refused');
  assert.deepEqual(salvage(schema, saved), { on: true, count: 10, words: 'too m', roles: ['900000000000000001', '900000000000000002'], channel: '' });
  assert.deepEqual(salvage(schema, 'junk'), defaults(schema));
});

test('config law: a config keeps only the server\'s own channels - a field emptied, a list\'s entry dropped, in groups too', () => {
  const schema = {
    log: { type: 'channel', label: 'Log', default: '' },
    quiet: { type: 'list', label: 'Quiet', max: 5, default: [], of: { type: 'channel', label: 'Channel', default: '' } },
    items: { type: 'list', label: 'Items', max: 5, default: [], of: { type: 'group', label: 'Item', fields: { channel: { type: 'channel', label: 'Channel', default: '' }, name: { type: 'text', label: 'Name', max: 10, default: '' } } } },
    on: { type: 'bool', label: 'On', default: true },
  };
  const own = '900000000000000001';
  const theirs = '800000000000000001';
  const kept = channelsWithin(schema, { log: theirs, quiet: [own, theirs], items: [{ channel: theirs, name: 'a' }, { channel: own, name: 'b' }], on: true }, new Set([own]));
  assert.deepEqual(kept, { log: '', quiet: [own], items: [{ channel: '', name: 'a' }, { channel: own, name: 'b' }], on: true });
});
