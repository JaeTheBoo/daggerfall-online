// What a line's points pay (systems/loot/lineWorth.js): thorns as a share of the hit, wellspring at half its points, a
// slayer line doubled against the rarer kinds of foe, and worn resistance past the saving throw's use of it as a cut in
// what lands. The points a piece keeps, their bands and their judges do not move.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import {
  THORNS_SHARE,
  THORNS_SHARE_MOST,
  WELLSPRING_MOST,
  RESIST_SAVE_POINTS,
  RESIST_PAST_MOST,
  thornsShare,
  wellspringShare,
  slayerShare,
  resistPastCut,
  lineWorth,
  worthText,
  pointsForWorth,
} from '../../src/systems/loot/lineWorth.js';
import { AFFIX_RANGES, SLAYER_FOES, RESIST_CAP, affixLabel, lineComparison, AFFIX_KINDS } from '../../src/systems/loot/lootRarity.js';
import { marketAffixLines, marketAffixLine, pointsAsked } from '../../src/net/marketAffixLaw.js';
import { mintAetheric, AETHERIC_RECORDS } from '../../src/systems/aetheric.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { computeEntityMods, entityResistMod, entityResistPast } from '../../src/systems/entityMods.js';
import { savingChance, savingThrow, ELEMENTS, EFFECT_FLAGS } from '../../src/systems/spellcast.js';
import { pvpWardKept } from '../../src/combat/pvpGuard.js';
import { resistanceRows } from '../../src/ui/statsCard.js';

const on = () => { _resetForTests(); setPref('lootRarity', true); };
const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
const player = () => ({ isPlayer: true, items: [], stats: { ...STATS }, skills: new Array(35).fill(30), level: 5, career: {}, activeEffects: [] });
const piece = (group, templateIndex, affixes) => ({ ...mintCondition({ group, templateIndex, material: 0, name: 'Piece', flags: 0 }), rarity: 'rare', affixes, isIdentified: true });
const wear = (entity, ...pieces) => {
  for (const worn of pieces) {
    entity.items.push(worn);
    equipItem(entity, worn);
  }
  return entity;
};
const fire = (value) => ({ id: 'resist', param: 'fire', value });
/** A player whose rings, amulets and bracelets wear `points` of fire resistance each. */
const fireproofed = (...points) => wear(player(), ...points.map((value, i) => piece('Jewellery', [135, 135, 133, 133][i], [fire(value)])));

test('line worth: a thorns line gives back 10 to 20% of a hit on a Magic piece, 20 to 35 on a Rare and 35 to 50 on a Legendary', () => {
  const band = (tier) => AFFIX_RANGES.thorns[tier].map(thornsShare);
  assert.deepEqual([band('magic'), band('rare'), band('legendary')], [[10, 20], [20, 35], [35, 50]]);
  for (let points = 1; points < THORNS_SHARE.length; points++) assert.ok(THORNS_SHARE[points] > THORNS_SHARE[points - 1], `${points} points pay more than ${points - 1}`);
  assert.deepEqual([thornsShare(0), thornsShare(99), thornsShare(-3)], [0, 50, 0], 'never past the table');
  assert.equal(THORNS_SHARE_MOST, 100, 'all of them together: the hit itself');
});

test('line worth: a wellspring point pays half a per cent, and a kill never more than five', () => {
  assert.deepEqual(['magic', 'rare', 'legendary'].map((tier) => AFFIX_RANGES.wellspring[tier].map(wellspringShare)), [[1, 2], [2, 3.5], [3.5, 5]]);
  assert.equal(WELLSPRING_MOST, 5);
});

test('line worth: a slayer line pays double against the undead, Daedra and animals, and its points against humanoids', () => {
  assert.deepEqual(SLAYER_FOES.map((kind) => slayerShare(kind, 20)), [40, 40, 20, 40]);
  assert.equal(affixLabel({ id: 'slayer', param: 'animal', value: 30 }), affixLabel({ id: 'slayer', param: 'humanoid', value: 30 }).replace('30', '60').replace('humanoids', 'animals'));
});

test('line worth: every other kind pays its points, so its card reads as it did', () => {
  for (const id of Object.keys(AFFIX_KINDS).filter((kind) => !['thorns', 'wellspring', 'slayer', 'holdFast', 'brawn'].includes(kind)))
    assert.equal(lineWorth(id, null, 7), 7, id);
  assert.equal(lineWorth('holdFast', null, 3), 1.5, 'half a per cent a point');
  assert.deepEqual([1, 2, 3].map((points) => lineWorth('brawn', null, points)), [20, 12, 8], 'the Strength a per cent more asks for');
  assert.equal(worthText('focus', null, '7 to 10'), '7 to 10');
  assert.equal(worthText('thorns', null, '6 to 10'), '35 to 50', 'a band in words reads as worth');
  assert.equal(worthText('wellspring', null, '7-10'), '3.5-5');
});

test('line worth: the market lists a line by its name and asks for the points that pay what the player typed', () => {
  const names = marketAffixLines().map((line) => line.name);
  assert.ok(names.includes('Thorns') && names.includes('Magicka on a kill') && names.includes('Damage vs the undead'), names.join(', '));
  assert.ok(names.every((name) => !/\d|%$/.test(name)), 'no number is left in a name');
  assert.ok(names.every((name) => name.length <= 40) && names.includes('Blood Oath') && names.includes('Hold Fast'), 'a name, never a whole tooltip');
  const asked = (key, worth) => pointsAsked(marketAffixLine(key), worth);
  assert.deepEqual([asked('thorns', 35), asked('thorns', 36), asked('thorns', 1), asked('thorns', 99)], [6, 7, 1, 10]);
  assert.deepEqual([asked('slayer:undead', 40), asked('slayer:humanoid', 20), asked('wellspring', 4), asked('stat:luck', 9)], [20, 20, 8, 9]);
  assert.equal(pointsForWorth('focus', null, 5, 10), 5);
});

test('line worth: worn resistance past the saving throw’s use of it cuts what lands, one per cent for five points, twenty at most', () => {
  on();
  assert.equal(RESIST_SAVE_POINTS, RESIST_CAP);
  assert.deepEqual([0, 45, 50, 70, 145, 400].map(resistPastCut), [0, 0, 1, 5, RESIST_PAST_MOST, RESIST_PAST_MOST]);
  const past = (entity) => [entityResistMod(entity, ['fire']), entityResistPast(entity, ['fire'])];
  assert.deepEqual(past(fireproofed(25)), [25, 0], 'under the limit: the save alone');
  assert.deepEqual(past(fireproofed(25, 25, 20)), [45, 5], '70 worn: 45 to the save, 25 to the cut');
  assert.equal(entityResistPast(fireproofed(25, 25, 20), ['frost']), 0, 'its own element alone');
  const crown = mintAetheric(AETHERIC_RECORDS.find((record) => record.affixes?.some((line) => line.id === 'resist' && line.param === 'fire')));
  const own = crown.affixes.find((line) => line.param === 'fire').value;
  assert.deepEqual(past(wear(fireproofed(25, 25), crown)), [45, resistPastCut(50 + own)], 'an Aetheric piece’s own counts with them');
  setPref('lootRarity', false);
  const off = fireproofed(25, 25, 20);
  computeEntityMods(off);
  assert.deepEqual(past(off), [0, 0], 'off: nothing folds');
});

test('line worth: the cut comes off a spell that lands, in the throw, in a duel’s ward and on the Stats page', () => {
  on();
  const plain = fireproofed(25, 20), past = fireproofed(25, 25, 25, 25);
  const chance = (entity) => savingChance(ELEMENTS.Fire, EFFECT_FLAGS.Fire, entity);
  assert.deepEqual([chance(plain).chance, chance(plain).scale, chance(plain).past], [chance(past).chance, 1, 0], 'the same save');
  assert.deepEqual([chance(past).scale, chance(past).past], [0.89, 11], '55 past it: 11% off');
  const lands = (entity) => savingThrow(ELEMENTS.Fire, EFFECT_FLAGS.Fire, entity, 0, () => 0.999);
  assert.deepEqual([lands(plain), lands(past)], [100, 89]);
  assert.ok(pvpWardKept(past)[ELEMENTS.Fire] <= pvpWardKept(plain)[ELEMENTS.Fire]);
  const row = (entity) => resistanceRows(entity).find(({ label }) => label === 'Fire');
  assert.deepEqual([row(plain).past, row(past).past, row(past).weak], [0, 11, false]);
  assert.match(readFileSync(new URL('../../src/ui/statsCard.js', import.meta.url), 'utf8'), /r\.past\s*\? `\. \$\{t\('stats\.resistPast'/, 'and its row says so');
});

test('line worth: the card compares two lines by what they pay', () => {
  on();
  const cuirass = (affixes) => piece('Armor', 102, affixes);
  const worn = cuirass([{ id: 'thorns', value: 6 }]);
  const held = cuirass([{ id: 'thorns', value: 10 }]);
  const entity = wear(player(), worn);
  const [row] = lineComparison(entity, held, [worn]).rows;
  assert.deepEqual([row.text, row.delta], ['50% of each hit returned as thorns', 15]);
  const sword = (value) => Object.assign(createWeapon(120, 1), { rarity: 'rare', affixes: [{ id: 'slayer', param: 'undead', value }], isIdentified: true });
  const mine = sword(20);
  assert.equal(lineComparison(wear(player(), mine), sword(12), [mine]).rows[0].delta, -16, 'a slayer line at its doubled worth');
});
