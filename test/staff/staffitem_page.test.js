// The staff page's Create Item tab: its view models (staff/app/itemModel.js) against the service's own item list and
// minting (server-account/src/staffGive.js), and its made-up answers (staff/app/itemMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  GIVE_REASON_WORDS, GIVE_NOTE_MAX, GIVE_NUMBER_MAX, NO_SETTING, SUGGESTIONS_MAX, itemRefusalWords, findingWords, distinctGroups,
  itemMatches, itemLine, characterSuggestion, fieldsFor, enchantChoices, enchantOf, hasSettings, settingWords, enchantRowsLeft,
  chosenCost, giveBody, bodyPrint, previewView, giveFault, giveDoneWords,
} from '../../staff/app/itemModel.js';
import { itemMockData } from '../../staff/app/itemMock.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { giveCatalogue, mintGift, GIVE_REASONS } from '../../server-account/src/staffGive.js';
import { NOTE_MAX } from '../../server-account/src/review.js';
import { GOLD_INT_MAX } from '../../src/systems/item/itemLaw.js';
import { PARAM_NONE } from '../../src/systems/enchantmentCatalogue.js';

const catalogue = giveCatalogue();
const byName = (name) => catalogue.items.find((item) => item.name === name);
const character = { id: 'r00000000000000000002', name: 'Sela the Quick', dead: false };
/** A form as the tab keeps it, with what a test names over it. */
const formOf = (more = {}) => ({ character, template: null, group: null, material: null, count: 1, gold: null, enchants: [], ...more });

test('the tab speaks the service\'s own reasons and bounds', () => {
  assert.deepEqual(Object.keys(GIVE_REASON_WORDS).sort(), [...GIVE_REASONS].sort());
  assert.deepEqual(catalogue.reasons, GIVE_REASONS);
  assert.equal(GIVE_NOTE_MAX, NOTE_MAX);
  assert.equal(GIVE_NUMBER_MAX, GOLD_INT_MAX);
  assert.equal(NO_SETTING, PARAM_NONE);
});

test('an item name finds the names that start with it first, then the names that hold it', () => {
  const items = [
    { i: 1, name: 'Broadsword', groups: ['Weapons'] },
    { i: 2, name: 'Longsword', groups: ['Weapons'] },
    { i: 3, name: 'Sword of Ages', groups: ['Weapons'] },
    { i: 4, name: 'Shortsword', groups: ['Weapons'] },
  ];
  assert.deepEqual(itemMatches(items, 'sword').map((item) => item.i), [3, 1, 2, 4]);
  assert.deepEqual(itemMatches(items, '  LONG ').map((item) => item.i), [2]);
  assert.deepEqual(itemMatches(items, ''), []);
  assert.equal(itemMatches(catalogue.items, 'a').length, SUGGESTIONS_MAX);
  assert.ok(itemMatches(catalogue.items, 'longsw').some((item) => item.name === 'Longsword'));
});

test('a template of several groups names each group once', () => {
  assert.deepEqual(distinctGroups({ groups: ['Books', 'Books', 'Books'] }), ['Books']);
  assert.deepEqual(itemLine(byName('Ruby')), { title: 'Ruby', facts: distinctGroups(byName('Ruby')).join(', ') });
});

test('a dead character is shown in the suggestions and never picked', () => {
  const row = { id: 'r1', name: 'Talis', level: 30, race: 'High Elf', className: 'Spellsword', dead: true, account: { id: 'a1', name: 'Talis' } };
  const suggestion = characterSuggestion(row);
  assert.equal(suggestion.dead, true);
  assert.equal(suggestion.name, 'Talis');
  assert.match(suggestion.facts, /account Talis/);
  assert.equal(characterSuggestion({ ...row, dead: false }).dead, false);
  assert.deepEqual(giveBody(catalogue, formOf({ character: { ...character, dead: true }, template: byName('Longsword').i })), { fault: 'That character is dead.' });
});

test('the fields follow the item: a material for gear, a count for a stack, a group for two groups, gold for a letter', () => {
  const sword = fieldsFor(catalogue, formOf({ template: byName('Longsword').i }));
  assert.equal(sword.group, 'Weapons');
  assert.deepEqual(sword.materials, catalogue.materials.Weapons);
  assert.equal(sword.count, false);
  assert.equal(sword.groups, null);
  const cuirass = fieldsFor(catalogue, formOf({ template: byName('Cuirass').i }));
  assert.deepEqual(cuirass.materials, catalogue.materials.Armor);
  assert.equal(fieldsFor(catalogue, formOf({ template: byName('Arrow').i })).count, true);
  const ruby = fieldsFor(catalogue, formOf({ template: byName('Ruby').i, group: 'Deeds' }));
  assert.deepEqual(ruby.groups, distinctGroups(byName('Ruby')));
  assert.equal(ruby.group, 'Deeds');
  assert.equal(fieldsFor(catalogue, formOf({ template: byName('Ruby').i, group: 'Nowhere' })).group, distinctGroups(byName('Ruby'))[0]);
  const letter = fieldsFor(catalogue, formOf({ template: catalogue.letter }));
  assert.equal(letter.gold, true);
  assert.deepEqual(fieldsFor(catalogue, formOf()), { group: null, groups: null, materials: null, count: false, gold: false });
});

test('a row picks among the powers or the negative effects, and a weapon\'s own only on a weapon', () => {
  const powers = enchantChoices(catalogue, { side: false, group: 'Armor' });
  const negatives = enchantChoices(catalogue, { side: true, group: 'Weapons' });
  assert.ok(powers.length && powers.every((enchant) => !enchant.side && !enchant.weaponOnly));
  assert.ok(negatives.length && negatives.every((enchant) => enchant.side));
  assert.ok(negatives.some((enchant) => enchant.weaponOnly), 'a weapon shows its own negative effects');
  assert.ok(enchantChoices(catalogue, { side: false, group: 'Weapons' }).some((enchant) => enchant.key === 'CastWhenStrikes'));
  assert.ok(!powers.some((enchant) => enchant.key === 'CastWhenStrikes'));
  assert.equal(hasSettings(enchantOf(catalogue, 'FeatherWeight')), false);
  assert.equal(hasSettings(enchantOf(catalogue, 'GoodRepWith')), true);
  assert.equal(settingWords([0, 'Commoners', 1000]), 'Commoners (cost 1000)');
  assert.equal(settingWords([-1, '', -100]), 'cost -100');
  assert.equal(enchantRowsLeft(catalogue, formOf({ enchants: [{}, {}] })), catalogue.enchantMax - 2);
  assert.equal(enchantRowsLeft(catalogue, formOf({ enchants: Array(catalogue.enchantMax + 3).fill({}) })), 0);
  assert.equal(chosenCost(catalogue, [{ key: 'GoodRepWith', param: 0 }, { key: 'ExtraWeight', param: -1 }]), 1000 - 100);
});

test('the body the service is sent, and the faults that keep Preview shut', () => {
  assert.deepEqual(giveBody(catalogue, formOf({ character: null })), { fault: 'Pick a character.' });
  assert.deepEqual(giveBody(catalogue, formOf()), { fault: 'Pick an item.' });
  const sword = byName('Longsword').i;
  assert.deepEqual(giveBody(catalogue, formOf({ template: sword, material: 7 })), { body: { id: character.id, template: sword, material: 7 } });
  // a material the kind does not take is the kind's first
  assert.equal(giveBody(catalogue, formOf({ template: sword, material: 999 })).body.material, catalogue.materials.Weapons[0][0]);
  assert.deepEqual(giveBody(catalogue, formOf({ template: byName('Arrow').i, count: 0 })), { fault: 'Give a count of 1 or more.' });
  assert.equal(giveBody(catalogue, formOf({ template: byName('Arrow').i, count: 40 })).body.count, 40);
  assert.deepEqual(giveBody(catalogue, formOf({ template: catalogue.letter, gold: Number.NaN })), { fault: 'Give the letter a gold value of 1 or more.' });
  assert.equal(giveBody(catalogue, formOf({ template: catalogue.letter, gold: 5000 })).body.gold, 5000);
  assert.equal(giveBody(catalogue, formOf({ template: byName('Ruby').i, group: 'Deeds' })).body.group, 'Deeds');
  assert.deepEqual(giveBody(catalogue, formOf({ template: sword, enchants: [{ side: false, key: null, param: null }] })), { fault: 'Pick an enchantment in each row, or take the row away.' });
  assert.deepEqual(giveBody(catalogue, formOf({ template: byName('Cuirass').i, enchants: [{ side: false, key: 'CastWhenStrikes', param: 50 }] })), { fault: 'Cast When Strikes is for weapons alone.' });
  assert.deepEqual(giveBody(catalogue, formOf({ template: sword, enchants: [{ side: true, key: 'ItemDeteriorates', param: 99 }] })), { fault: 'Pick a setting for Item Deteriorates.' });
  const tooMany = Array.from({ length: catalogue.enchantMax + 1 }, () => ({ side: false, key: 'FeatherWeight', param: -1 }));
  assert.deepEqual(giveBody(catalogue, formOf({ template: sword, enchants: tooMany })), { fault: `At most ${catalogue.enchantMax} enchantments.` });
  assert.deepEqual(giveBody(catalogue, formOf({ template: sword, enchants: [{ side: false, key: 'GoodRepWith', param: 1 }, { side: true, key: 'ExtraWeight', param: -1 }] })).body.enchant, [
    { key: 'GoodRepWith', param: 1 },
    { key: 'ExtraWeight', param: -1 },
  ]);
});

test('every body the form makes is one the service mints', () => {
  const forms = [
    formOf({ template: byName('Longsword').i, material: 9, enchants: [{ side: false, key: 'CastWhenStrikes', param: 50 }, { side: true, key: 'LowDamageVs', param: 0 }] }),
    formOf({ template: byName('Cuirass').i, material: 519, enchants: [{ side: false, key: 'FeatherWeight', param: -1 }, { side: true, key: 'ItemDeteriorates', param: 1 }] }),
    formOf({ template: byName('Arrow').i, count: 25 }),
    formOf({ template: byName('Ruby').i, group: distinctGroups(byName('Ruby'))[1] }),
    formOf({ template: catalogue.letter, gold: 2500 }),
  ];
  for (const form of forms) {
    const made = giveBody(catalogue, form);
    assert.ok('body' in made, JSON.stringify(made));
    const { id: _characterId, ...spec } = made.body;
    const minted = mintGift(spec);
    assert.ok(!('error' in minted), `${JSON.stringify(made.body)} -> ${JSON.stringify(minted)}`);
  }
});

test('a preview says what the piece is, and a piece the law finds cannot be given', () => {
  const lawful = previewView({ piece: { name: 'Ebony Longsword' }, findings: [], cost: 1620, power: 2000, worth: 4200, playing: true });
  assert.equal(lawful.name, 'Ebony Longsword');
  assert.equal(lawful.lawful, true);
  assert.ok(lawful.lines.some((line) => /1,620 of the 2,000/.test(line)));
  assert.ok(lawful.lines.some((line) => /title screen/.test(line)));
  const found = previewView({ piece: {}, findings: ['enchantments', 'odd-code'], cost: 0, power: 0, worth: 10 });
  assert.equal(found.lawful, false);
  assert.equal(found.name, 'A nameless piece');
  assert.deepEqual(found.findings, [findingWords('enchantments'), 'The item law found: odd-code.']);
  assert.equal(found.lines.length, 1, 'no cost line for a piece with no enchantments');
});

test('Give opens only for the preview of the form as it stands, a lawful piece, a reason and a note', () => {
  const preview = { seq: 12, findings: [] };
  const print = bodyPrint({ id: 'r1', template: 120 });
  const state = { preview, previewPrint: print, formPrint: print, reason: 'testing', note: 'checking the tab', reasons: GIVE_REASONS };
  assert.equal(giveFault(state), null);
  assert.equal(giveFault({ ...state, preview: null }), 'Preview the item first.');
  assert.match(giveFault({ ...state, formPrint: bodyPrint({ id: 'r1', template: 121 }) }), /Preview again/);
  assert.match(giveFault({ ...state, preview: { seq: 12, findings: ['stack'] } }), /cannot be given/);
  assert.equal(giveFault({ ...state, reason: '' }), 'Pick a reason.');
  assert.equal(giveFault({ ...state, note: '   ' }), 'Write a note.');
  assert.equal(bodyPrint(null), '');
});

test('the words a gift and a refusal say', () => {
  assert.equal(giveDoneWords({ piece: { name: 'Ebony Longsword' }, live: false }, 'Sela'), 'Gave Ebony Longsword to Sela.');
  assert.match(giveDoneWords({ piece: { name: 'Ebony Longsword' }, live: true }, 'Sela'), /title screen/);
  assert.match(itemRefusalWords('staff-item-unlawful'), /item law/);
  assert.match(itemRefusalWords('discord-again'), /Discord/);
  assert.equal(itemRefusalWords('staff-admin'), 'Only an Admin can do this.');
  assert.equal(itemRefusalWords('something-new'), 'The service refused: something-new.');
});

test('the made-up item list and gifts answer in the service\'s shapes', () => {
  const made = itemMockData('/v1/staff/item/catalogue', {}, 0);
  assert.ok(made.items.length && made.enchants.length && made.reasons.length);
  for (const enchant of made.enchants) {
    const real = enchantOf(catalogue, enchant.key);
    assert.ok(real, `${enchant.key} is a real enchantment`);
    assert.equal(enchant.side, real.side);
    assert.equal(enchant.weaponOnly, real.weaponOnly);
  }
  const form = formOf({ template: 120, material: 7, enchants: [{ side: false, key: 'CastWhenStrikes', param: 50 }] });
  const preview = itemMockData('/v1/staff/item/give', giveBody(made, form).body, 0);
  assert.equal(preview.piece.name, 'Ebony Longsword');
  assert.deepEqual(preview.findings, []);
  assert.equal(typeof preview.seq, 'number');
  const heavy = formOf({ template: 120, material: 7, enchants: [{ side: false, key: 'CastWhenStrikes', param: 50 }, { side: false, key: 'GoodRepWith', param: 0 }] });
  assert.deepEqual(itemMockData('/v1/staff/item/give', giveBody(made, heavy).body, 0).findings, ['enchantments']);
  const given = actionsMockAnswer('/v1/staff/item/give', { ...giveBody(made, form).body, confirm: true, reason: 'testing', note: 'n', seq: 12 });
  assert.equal(given.ok, true);
  assert.equal(given.data.ok, true);
  assert.equal(itemMockData('/v1/staff/characters', {}, 0), null);
});
