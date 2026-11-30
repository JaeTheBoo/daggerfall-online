// The staff page's Settings tab: its view models (staff/app/settingsModel.js) and its made-up answers
// (staff/app/settingsMock.js), so each setting is drawn with the right input, a typed value is read as its law reads
// it before Save, and Save is offered only for a change that can be sent.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  INPUT_OF_KIND, groupStateWords, heldWords, valueWords, draftOf, valueFromDraft, draftChanged, saveable, savedWords, tipLines,
} from '../../staff/app/settingsModel.js';
import { createSettingsMock } from '../../staff/app/settingsMock.js';

const relaySwitch = { system: 'relay', key: 'egDrain', kind: 'switch', choices: ['on', 'off'], value: 'off', held: false, fromVar: 'off', editable: true, words: 'Shuts the road.', values: 'on or off' };
const relayText = { system: 'relay', key: 'gateRole', kind: 'text', value: '111111111111111111', held: true, fromVar: null, editable: true };
const relayJson = { system: 'relay', key: 'bossBody', kind: 'json', value: '{"enforce":true}', held: true, editable: true };
const budget = { system: 'realm', key: 'budget', kind: 'json', value: { enforce: false, bands: [] }, held: false, editable: true };
const limit = { system: 'limits', key: 'load.rps', kind: 'limit', value: { amber: 100, red: null }, held: true, by: 'Chief', editable: true };
const fixed = { system: 'fixed', key: 'CHAR_HOME', kind: 'fixed', value: null, where: 'relay', editable: false };

test('each kind draws its own input, and each row says where its value comes from', () => {
  assert.deepEqual([relaySwitch, relayText, relayJson, limit, fixed].map((setting) => INPUT_OF_KIND[setting.kind]), ['select', 'text', 'json', 'limit', 'none']);
  assert.equal(heldWords(relaySwitch), 'from its var');
  assert.equal(heldWords(relayText), 'set on the relay');
  assert.equal(heldWords({ ...relayText, held: false, fromVar: null }), 'unset');
  assert.equal(heldWords(budget), 'the first setting');
  assert.equal(heldWords(limit), 'set by Chief');
  assert.equal(heldWords({ ...limit, held: false, by: null }), 'no limit');
  assert.equal(heldWords(fixed), "in the relay's own config");
  assert.equal(valueWords(limit), 'amber 100, red -');
  assert.equal(valueWords({ ...relayText, value: '' }), 'unset');
  assert.deepEqual(tipLines(relaySwitch), ['Shuts the road.', 'Valid: on or off']);
  assert.equal(groupStateWords({ state: 'old' }), 'The relay is a version behind and cannot read these settings yet.');
  assert.equal(groupStateWords({ state: 'ok' }), '');
});

test('a draft is read as its setting reads it, and Save waits for a change that can be sent', () => {
  assert.equal(draftOf(relayJson), '{\n  "enforce": true\n}', 'a line of JSON spread over lines');
  assert.deepEqual(draftOf(limit), { amber: '100', red: '' });
  assert.equal(saveable(relaySwitch, 'off'), false, 'no change');
  assert.equal(saveable(relaySwitch, 'on'), true);
  assert.deepEqual(valueFromDraft(relaySwitch, 'maybe'), { ok: false, why: 'Pick one of on, off.' });
  assert.deepEqual(valueFromDraft(relayText, '  222222222222222222 '), { ok: true, value: '222222222222222222' });
  assert.equal(valueFromDraft(relayText, '   ').ok, false);
  assert.deepEqual(valueFromDraft(relayJson, '{ "enforce": false }'), { ok: true, value: '{"enforce":false}' }, "a relay setting's JSON travels as words");
  assert.deepEqual(valueFromDraft(budget, '{"enforce":true,"bands":[]}'), { ok: true, value: { enforce: true, bands: [] } }, "the realm's lines travel as JSON");
  assert.deepEqual(valueFromDraft(budget, '{oops'), { ok: false, why: 'This is not JSON.' });
  assert.equal(valueFromDraft(budget, '[1, 2]').ok, false, 'an object, never a list');
  assert.equal(draftChanged(relayJson, '{"enforce": true}'), false, 'the same JSON however spaced');
  assert.deepEqual(valueFromDraft(limit, { amber: '50', red: '' }), { ok: true, value: { amber: 50, red: null } });
  assert.deepEqual(valueFromDraft(limit, { amber: '500', red: '300' }), { ok: false, why: 'Amber must be no higher than red.' });
  assert.deepEqual(valueFromDraft(limit, { amber: '-3', red: '' }), { ok: false, why: 'A limit is a number, 0 or more.' });
  assert.equal(saveable(limit, { amber: '100', red: '' }), false);
  assert.equal(saveable(limit, { amber: '100', red: '200' }), true);
  assert.equal(saveable(fixed, 'on'), false, 'read at start: never saved here');
});

test("the status line after Save: the relay's refusal in its words, a setting back to its var, or saved", () => {
  assert.deepEqual(savedWords(relayText, { ok: true, data: { ok: false, refused: "gateRole is a Discord role's id" } }), { words: "gateRole is a Discord role's id", warn: true });
  assert.deepEqual(savedWords(relayText, { ok: true, data: { ok: true, value: '' } }), { words: 'gateRole is back to its var.', warn: false });
  assert.deepEqual(savedWords(relaySwitch, { ok: true, data: { ok: true, value: 'on' } }), { words: 'egDrain is saved.', warn: false });
  assert.deepEqual(savedWords(limit, { ok: true, data: { ok: true } }), { words: 'load.rps: the new limits stand.', warn: false });
  assert.equal(savedWords(relaySwitch, { ok: false, error: 'staff-admin' }), null, 'a refusal of the route is the refusal words');
});

test('the made-up answers: every group, a save kept for the page, and a role refused in the relay\'s words', () => {
  const mock = createSettingsMock();
  const read = mock.answer('/v1/staff/config');
  assert.deepEqual(read.data.groups.map((group) => group.id), ['relay', 'realm', 'limits', 'fixed']);
  assert.ok(read.data.groups.flatMap((group) => group.settings).every((setting) => setting.words));
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'relay', key: 'egDrain', value: 'on' }).data.ok, true);
  const after = mock.answer('/v1/staff/config').data.groups[0].settings.find((setting) => setting.key === 'egDrain');
  assert.deepEqual([after.value, after.held], ['on', true]);
  assert.match(mock.answer('/v1/staff/config/set', { system: 'relay', key: 'gateRole', value: 'Officers' }).data.refused, /Discord role's id/);
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'fixed', key: 'CHAR_HOME', value: 'on' }).error, 'config-key');
});
