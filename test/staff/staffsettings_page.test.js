// The staff page's Settings tab: its view models (staff/app/settingsModel.js) and its made-up answers
// (staff/app/settingsMock.js), so each setting is drawn with the right input and the lines that say what each value
// does, a typed value is read as its law reads it before Save, Save is offered only for a change that can be sent, and
// a setting read at start says which servers its save restarts before it is sent.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  INPUT_OF_KIND, groupStateWords, groupStateBad, heldWords, valueWords, draftOf, valueFromDraft, draftChanged, saveable, savedWords, valueLines, valuesLine, restartWarning, restartedWords, serversWords, restartsRunning, backToVarWarning,
} from '../../staff/app/settingsModel.js';
import { createSettingsMock } from '../../staff/app/settingsMock.js';

const relaySwitch = {
  system: 'relay', key: 'egDrain', kind: 'switch', choices: ['on', 'off'], value: 'off', held: false, fromVar: 'off', editable: true, words: 'Closes the road.', values: 'on or off',
  options: [{ value: 'on', words: 'No new breach opens.' }, { value: 'off', words: 'Breaches open.' }], unset: 'The same as off.',
};
const relayText = { system: 'relay', key: 'gateRole', kind: 'text', value: '111111111111111111', held: true, fromVar: null, editable: true };
const relayJson = { system: 'relay', key: 'bossBody', kind: 'json', value: '{"enforce":true}', held: true, editable: true };
const budget = { system: 'realm', key: 'budget', kind: 'json', value: { enforce: false, bands: [] }, held: false, editable: true };
const limit = { system: 'limits', key: 'load.rps', kind: 'limit', value: { amber: 100, red: null }, held: true, by: 'Chief', editable: true };
const reach = {
  system: 'restart', key: 'GS_REACH', kind: 'choice', choices: ['bay', 'dungeons'], value: 'bay', held: true, editable: true,
  options: [{ value: 'bay', words: 'The Bay only.' }, { value: 'dungeons', words: 'Instances too.' }], unset: 'The same as bay.',
  restart: { servers: ['game server', 'relay'], words: 'Every player online is dropped and reconnects.' },
};
const locked = { ...reach, key: 'GS_FOES', held: false, editable: false, locked: 'Only a redeploy changes it.' };

test('each kind draws its own input, and each row says where its value comes from', () => {
  assert.deepEqual([relaySwitch, relayText, relayJson, limit, reach].map((setting) => INPUT_OF_KIND[setting.kind]), ['select', 'text', 'json', 'limit', 'select']);
  assert.equal(heldWords(relaySwitch), 'from its var');
  assert.equal(heldWords(relayText), 'set on the relay');
  assert.equal(heldWords({ ...relayText, held: false, fromVar: null }), 'unset');
  assert.equal(heldWords(budget), 'the first setting');
  assert.equal(heldWords(limit), 'set by Chief');
  assert.equal(heldWords({ ...limit, held: false, by: null }), 'no limit');
  assert.equal(heldWords({ system: 'loot', key: 'loot-rates', kind: 'json', value: null, held: false }), 'unset: nothing is gated');
  assert.equal(heldWords(reach), "set in the box's file, read at start");
  assert.equal(heldWords(locked), "from the deploy's config, read at start");
  assert.equal(valueWords(limit), 'amber 100, red -');
  assert.equal(valueWords({ ...relayText, value: '' }), 'unset');
  assert.equal(groupStateWords({ state: 'old' }), 'The relay is a version behind and cannot read these settings yet.');
  assert.equal(groupStateWords({ state: 'ok' }), '');
  assert.match(groupStateWords({ state: 'restarting' }), /^The servers are restarting/);
  assert.match(groupStateWords({ state: 'unset' }), /^No loot rates are set, so online loot has no level gate/);
  assert.deepEqual(['unset', 'missing', 'ok'].map((state) => groupStateBad({ state })), [true, false, false], 'unset loot rates alone are red');
});

test('under each setting, every value says what it does, the one that stands now marked, then what unset does', () => {
  assert.deepEqual(valueLines(relaySwitch), [
    { value: 'on', words: 'No new breach opens.', current: false },
    { value: 'off', words: 'Breaches open.', current: true },
    { value: 'unset', words: 'The same as off.', current: false },
  ]);
  assert.deepEqual(valueLines({ ...relaySwitch, value: '' }).map((line) => line.current), [false, false, true], 'unset stands');
  assert.deepEqual(valueLines(reach).map((line) => [line.value, line.current]), [['bay', true], ['dungeons', false], ['unset', false]]);
  assert.deepEqual(valueLines({ ...relayText, options: [{ value: 'none', words: 'Nothing.' }], unset: 'No role.' }).map((line) => line.current), [false, false], 'free text marks no line');
  assert.deepEqual(valueLines(relayJson), [], 'none to show');
});

test('a setting read at start says which servers its save restarts and what that does, before it is sent', () => {
  assert.equal(serversWords(reach), 'the game server and the relay');
  assert.equal(serversWords({ restart: { servers: ['game server', 'relay', 'account service'] } }), 'the game server, the relay and the account service');
  assert.equal(restartWarning(reach), 'This will restart the server: the game server and the relay. Every player online is dropped and reconnects. Save and restart?');
  assert.deepEqual(savedWords(reach, { ok: true, data: { ok: true, value: 'dungeons' } }), { words: 'GS_REACH is saved. Restarting the game server and the relay now.', warn: false });
  assert.deepEqual(savedWords(reach, { ok: true, data: { ok: true, value: null } }), { words: "GS_REACH is back to the deploy's word. Restarting the game server and the relay now.", warn: false });
  assert.equal(restartsRunning([{ state: 'ok' }, { state: 'restarting' }]), true, 'the tab waits while the door restarts');
  assert.equal(restartsRunning([{ state: 'ok' }]), false);
  assert.equal(restartedWords(reach), 'GS_REACH is saved, and the game server and the relay restarted.');
  assert.equal(saveable(reach, 'dungeons'), true);
  assert.equal(saveable(locked, 'dungeons'), false, 'locked');
  assert.deepEqual(valueFromDraft(locked, 'dungeons'), { ok: false, why: 'Only a redeploy changes it.' });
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
  assert.deepEqual(read.data.groups.map((group) => group.id), ['relay', 'realm', 'limits', 'restart', 'shown-accounts', 'shown-relay', 'shown-gs']);
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'shown', key: 'RELAY_PROCS', value: '4' }).error, 'config-locked', 'a shown setting is never saved');
  assert.ok(read.data.groups.flatMap((group) => group.settings).every((setting) => setting.words));
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'relay', key: 'egDrain', value: 'on' }).data.ok, true);
  const after = mock.answer('/v1/staff/config').data.groups[0].settings.find((setting) => setting.key === 'egDrain');
  assert.deepEqual([after.value, after.held], ['on', true]);
  assert.match(mock.answer('/v1/staff/config/set', { system: 'relay', key: 'gateRole', value: 'Officers' }).data.refused, /Discord role's id/);
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'restart', key: 'GS_REACH', value: 'dungeons' }).error, 'config-restart', 'no yes, no save');
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'restart', key: 'GS_REACH', value: 'dungeons', restart: true }).data.ok, true);
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'restart', key: 'DISCORD_LOGIN', value: 'on', restart: true }).error, 'config-locked');
  assert.equal(mock.answer('/v1/staff/config/set', { system: 'restart', key: 'NOPE', value: 'on', restart: true }).error, 'config-key');
});

test('a shown setting draws its value as words, a secret only as set or not, and nothing on it can be sent', () => {
  const shownChoice = {
    system: 'shown', key: 'GS_CHARACTERS', kind: 'choice', choices: ['off', 'load'], value: 'load', where: 'game server', editable: false, values: 'off, load',
    options: [{ value: 'off', words: 'Nothing is held.' }, { value: 'load', words: 'Each character is held.' }], unset: 'The same as off.',
  };
  const shownText = { system: 'shown', key: 'RELAY_PROCS', kind: 'text', value: '10', where: 'relay', editable: false, values: 'a whole number from 1.', options: [], unset: 'One process.' };
  const shownSecret = { system: 'shown', key: 'VAULT_KEY', kind: 'text', secret: true, value: null, isSet: true, where: 'relay, account service', editable: false, values: 'A secret. The page shows only whether it is set.', options: [], unset: 'No vault.' };
  assert.equal(heldWords(shownChoice), 'game server, read at start');
  assert.equal(heldWords(shownSecret), 'relay, account service, read at start');
  assert.deepEqual([valueWords(shownChoice), valueWords(shownText), valueWords({ ...shownText, value: '' }), valueWords({ ...shownText, value: null })], ['load', '10', 'unset', 'not readable here']);
  assert.deepEqual([valueWords(shownSecret), valueWords({ ...shownSecret, isSet: false }), valueWords({ ...shownSecret, isSet: null })], ['set (hidden)', 'unset', 'not readable here']);
  assert.deepEqual(valueLines(shownChoice).map((line) => [line.value, line.current]), [['off', false], ['load', true], ['unset', false]]);
  assert.deepEqual(valueLines({ ...shownText, value: '' }).map((line) => [line.value, line.current]), [['unset', true]], 'unset stands');
  assert.deepEqual(valueLines({ ...shownText, value: null }).map((line) => line.current), [false], 'a value not read marks no line');
  assert.deepEqual(valueLines(shownSecret).map((line) => line.current), [false], 'a secret that is set marks no line');
  assert.deepEqual(valueLines({ ...shownSecret, isSet: false }).map((line) => line.current), [true]);
  assert.equal(valuesLine(shownSecret), 'A secret. The page shows only whether it is set.');
  assert.equal(valuesLine(shownText), 'Valid: a whole number from 1.');
  assert.equal(valuesLine(shownChoice), '', 'its words have lines of their own');
  for (const setting of [shownChoice, shownText, shownSecret]) {
    assert.equal(saveable(setting, 'anything'), false, setting.key);
    assert.equal(valueFromDraft(setting, 'anything').ok, false, setting.key);
  }
  assert.match(groupStateWords({ state: 'unread' }), /cannot be read here/);
});

test('handing a relay setting back to its var asks first, and says what the relay runs then', () => {
  assert.equal(backToVarWarning({ key: 'claims', fromVar: 'log' }), "Hand claims back to its var? The relay runs the var's value, log, at once.");
  assert.equal(backToVarWarning({ key: 'gateRole', fromVar: null }), 'Hand gateRole back to its var? The relay runs it unset at once.');
});
