// The Staff Panel's catalogue against the service: every staff route is a tool once, each tool is well formed, and
// the role it names is the role the service asks.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standStaff } from '../staffRig.mjs';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { STAFF_AUDIT_PAGE } from '../../server-account/src/staff.js';
import { CLAUDE_PAGE } from '../../server-account/src/staffClaude.js';
import { STAFF_TOOLS, TOOL_GROUPS } from '../../staff/app/panelCatalogue.js';
import { NOT_TOOLS, mayUse, toolOf, toolLink, fieldValue } from '../../staff/app/panelTools.js';

const TYPES = ['id', 'string', 'int', 'bool', 'enum', 'object', 'array', 'text'];
/** The doors a list of handles opens, whatever the role (server-account/src/claudeStaff.js CLAUDE_ORDER_HANDLES). */
const BY_HANDLE = ['/v1/staff/claude/decide', '/v1/staff/claude/digest', '/v1/staff/order-key/add'];

test('PANEL-CATALOGUE every staff route of the service is a tool, once', () => {
  const paths = STAFF_TOOLS.map((tool) => tool.path);
  assert.deepEqual([...paths].sort(), [...STAFF_ROUTES].sort(), 'a route the service gained is owed a tool in staff/app/panelCatalogue.js');
  assert.equal(new Set(paths).size, paths.length);
  for (const path of NOT_TOOLS) assert.ok(STAFF_ROUTES.has(path), path);
});

test('PANEL-CATALOGUE each tool is well formed', () => {
  const groups = TOOL_GROUPS.map(([group]) => group);
  assert.equal(new Set(groups).size, groups.length);
  for (const tool of STAFF_TOOLS) {
    assert.ok(groups.includes(tool.group), `${tool.path}: group ${tool.group}`);
    assert.ok(['mod', 'admin', 'owner'].includes(tool.role), tool.path);
    assert.ok(['read', 'act'].includes(tool.kind), tool.path);
    assert.ok(tool.title && tool.title.split(' ').length <= 6, `${tool.path}: a short title`);
    assert.ok(tool.what.split(' ').length <= 18, `${tool.path}: one plain sentence`);
    assert.ok(!tool.danger || tool.kind === 'act', `${tool.path}: only an act asks twice`);
    const names = tool.body.map((field) => field.name);
    assert.equal(new Set(names).size, names.length, `${tool.path}: a field once`);
    for (const field of tool.body) {
      assert.ok(TYPES.includes(field.type), `${tool.path}.${field.name}: ${field.type}`);
      assert.equal(field.type === 'enum', Array.isArray(field.enum), `${tool.path}.${field.name}: an enum lists its values`);
    }
    for (const name of tool.oneOf ?? []) assert.ok(names.includes(name), `${tool.path}: oneOf ${name}`);
    assert.ok(tool.paging === undefined || ['from/next', 'before/next', 'before/id'].includes(tool.paging), `${tool.path}: paging ${tool.paging}`);
    assert.equal(tool.paging === 'before/id', Number.isInteger(tool.page), `${tool.path}: a list paged by its last id says how many rows fill a page`);
  }
  for (const [group] of TOOL_GROUPS) assert.ok(STAFF_TOOLS.some((tool) => tool.group === group), `${group} has a tool`);
});

test('PANEL-CATALOGUE an act a player reads or that cannot be undone asks twice, and a list with no next page is paged by its last id', () => {
  // each of these is one press from words on a player's screen, a closed case, or a key that signs orders
  for (const path of ['/v1/staff/notice', '/v1/staff/dismiss', '/v1/staff/message', '/v1/staff/chat-send', '/v1/staff/order-key/add']) {
    assert.equal(toolOf(path).danger, true, `${path} asks for a second press`);
  }
  assert.deepEqual([toolOf('/v1/staff/audit').paging, toolOf('/v1/staff/audit').page], ['before/id', STAFF_AUDIT_PAGE]);
  assert.deepEqual([toolOf('/v1/staff/claude/list').paging, toolOf('/v1/staff/claude/list').page], ['before/id', CLAUDE_PAGE]);
  for (const path of ['/v1/staff/audit', '/v1/staff/claude/list']) assert.ok(toolOf(path).body.some((field) => field.name === 'before' && field.type === 'int'), `${path} takes the id it pages by`);
});

test('PANEL-CATALOGUE the role a tool names is the role the service asks', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  for (const tool of STAFF_TOOLS) {
    if (NOT_TOOLS.includes(tool.path) || BY_HANDLE.includes(tool.path)) continue;
    const said = (await stood.staff(tool.path, {}, stood.asy.session)).body?.error ?? 'ok';
    const asked = said === 'staff-admin' ? 'admin' : said === 'staff-owner' ? 'owner' : 'mod';
    assert.equal(asked, tool.role, `${tool.path}: a Moderator's ask was answered ${said}`);
  }
  for (const path of BY_HANDLE) assert.equal(toolOf(path).role, 'mod', `${path} is opened by a list of handles, said in its notes`);
});

test('PANEL-CATALOGUE a session sees the tools of its role, and a field is read as its type', () => {
  const moderator = { role: 'moderator', owner: false };
  const admin = { role: 'admin', owner: false };
  const owner = { role: 'admin', owner: true };
  assert.equal(mayUse(toolOf('/v1/staff/cases'), moderator), true);
  assert.equal(mayUse(toolOf('/v1/staff/players'), moderator), false);
  assert.equal(mayUse(toolOf('/v1/staff/players'), admin), true);
  assert.equal(mayUse(toolOf('/v1/staff/team'), admin), false);
  assert.equal(mayUse(toolOf('/v1/staff/team'), owner), true);
  assert.equal(mayUse(toolOf('/v1/staff/cases'), null), false);
  assert.equal(toolOf('/v1/staff/nope'), null);
  assert.equal(toolLink('/v1/staff/notes', { target: 'abc' }), '#/tool/v1/staff/notes?target=abc');

  assert.deepEqual(fieldValue({ name: 'minutes', type: 'int', required: true }, '30'), { value: 30 });
  assert.deepEqual(fieldValue({ name: 'minutes', type: 'int', required: true }, ''), { error: 'minutes is needed.' });
  assert.deepEqual(fieldValue({ name: 'minutes', type: 'int' }, 'x'), { error: 'minutes is a number.' });
  assert.deepEqual(fieldValue({ name: 'from', type: 'int' }, ''), { skip: true });
  assert.deepEqual(fieldValue({ name: 'target', type: 'id' }, 'short'), { error: 'target is an account id, 24 characters.' });
  assert.deepEqual(fieldValue({ name: 'target', type: 'id' }, 'a'.repeat(24)), { value: 'a'.repeat(24) });
  assert.deepEqual(fieldValue({ name: 'on', type: 'bool' }, true), { value: true });
  assert.deepEqual(fieldValue({ name: 'on', type: 'bool' }, false), { skip: true });
  assert.deepEqual(fieldValue({ name: 'on', type: 'bool', required: true }, false), { value: false });
  // an optional switch has three states: left out, true and false
  assert.deepEqual([fieldValue({ name: 'on', type: 'bool' }, ''), fieldValue({ name: 'on', type: 'bool' }, 'true'), fieldValue({ name: 'on', type: 'bool' }, 'false')], [{ skip: true }, { value: true }, { value: false }]);
  // a choice is sent as the catalogue lists it: a number where its values are numbers
  const flag = toolOf('/v1/staff/fix/repair').body.find((field) => field.name === 'flag');
  assert.deepEqual([fieldValue(flag, '16'), fieldValue(flag, ' 64 ')], [{ value: 16 }, { value: 64 }]);
  assert.deepEqual(fieldValue(toolOf('/v1/staff/home').body[0], '5'), { value: 5 });
  assert.deepEqual(fieldValue({ name: 'sort', type: 'enum', enum: ['urgent', 'newest'] }, 'newest'), { value: 'newest' });
  assert.deepEqual(fieldValue({ name: 'sort', type: 'enum', enum: ['urgent', 'newest'] }, ''), { skip: true });
  assert.deepEqual(fieldValue({ name: 'ev', type: 'object' }, '{"a":1}'), { value: { a: 1 } });
  assert.deepEqual(fieldValue({ name: 'ev', type: 'object' }, '{bad'), { error: 'ev is JSON.' });
  assert.deepEqual(fieldValue({ name: 'reason', type: 'text' }, '  spam  '), { value: 'spam' });
});
