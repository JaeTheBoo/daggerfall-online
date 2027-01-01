// Which of the special gems a character wears work (src/systems/specialGems/workingGems.js), and the choice as a save,
// a wear frame and the game server's sheet hold it (gemPicks.js).
import { beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { wearPicks } from '../../../game-server/src/seatLayer.js';
import { readGsWear } from '../../../src/net/gsWear.js';
import { setSpecialGemWord } from '../../../src/net/specialGemSwitch.js';
import { specialGemsOfType } from '../../../src/net/specialGemLaw.js';
import { unequipItem } from '../../../src/systems/equip.js';
import { setSetsDueling } from '../../../src/systems/sigil/sigilSets.js';
import { heldGemPicks, turnedOff } from '../../../src/systems/specialGems/gemPicks.js';
import {
  chosenGems,
  toggleGem,
  weaponEffects,
  wornGems,
  workingEffects,
} from '../../../src/systems/specialGems/workingGems.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { gemSword, wearGems } from '../../specialGemPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
const effects = (gems) => gems.map((gem) => gem.effect);
const ARMOUR = ['aftershock', 'dustVeil', 'luckyBreak', 'frostNova', 'breakwater'];

test('every worn effect works while its place has room, each once, and a technique is not among them', () => {
  const player = plainPlayer();
  wearGems(player, 'frostbite', 'stormArc', 'whirlwind', 'aftershock', 'soulLantern');
  player.items.push(gemSword('dazzle'));
  assert.deepEqual(effects(wornGems(player)).sort(), ['aftershock', 'frostbite', 'soulLantern', 'stormArc']);
  assert.deepEqual([...workingEffects(player)].sort(), ['aftershock', 'frostbite', 'soulLantern', 'stormArc']);
  assert.deepEqual(wornGems({ ...player, items: [], equip: undefined }), []);
});

test('three of a place work at most, and one turned on takes the place of the one turned on longest ago', () => {
  const player = plainPlayer();
  wearGems(player, ...ARMOUR);
  const first = effects(chosenGems(player));
  assert.equal(first.length, 3);
  const asleep = ARMOUR.filter((effect) => !first.includes(effect));
  assert.equal(toggleGem(player, asleep[0]), true);
  assert.deepEqual(effects(chosenGems(player)), [first[1], first[2], asleep[0]]);
  toggleGem(player, asleep[1]);
  assert.deepEqual(effects(chosenGems(player)), [first[2], asleep[0], asleep[1]]);
});

test('one turned off sleeps although there is room, a waiting one works in its place, and it wakes when pressed again', () => {
  const player = plainPlayer();
  wearGems(player, 'aftershock', 'breakwater');
  toggleGem(player, 'breakwater');
  assert.deepEqual(effects(chosenGems(player)), ['aftershock']);
  assert.deepEqual(player.gemPicks, [turnedOff('breakwater')]);
  toggleGem(player, 'breakwater');
  assert.deepEqual(effects(chosenGems(player)).sort(), ['aftershock', 'breakwater']);

  const crowded = plainPlayer();
  wearGems(crowded, ...ARMOUR);
  const [gone, ...left] = effects(chosenGems(crowded));
  toggleGem(crowded, gone);
  const now = effects(chosenGems(crowded));
  assert.deepEqual([now.length, now.includes(gone), left.every((effect) => now.includes(effect))], [3, false, true]);
});

test('an effect that is not worn cannot be turned on, and the places do not share their room', () => {
  const player = plainPlayer();
  wearGems(player, 'frostbite', 'dazzle', 'stormArc', 'skystone', 'aftershock', 'soulLantern', 'coinDraw', 'pounce');
  assert.equal(toggleGem(player, 'reflect'), false);
  assert.equal(player.gemPicks, undefined);
  const working = effects(chosenGems(player));
  assert.deepEqual(
    [working.filter((effect) => ['soulLantern', 'coinDraw', 'pounce'].includes(effect)).length, working.length],
    [2, 6],
  );
});

test('a weapon answers its own gems alone, and only those that work', () => {
  const player = plainPlayer();
  const [sword] = wearGems(player, 'frostbite', 'dazzle', 'stormArc');
  assert.deepEqual(weaponEffects(player, sword), ['frostbite', 'dazzle', 'stormArc']);
  toggleGem(player, 'dazzle');
  assert.deepEqual(weaponEffects(player, sword), ['frostbite', 'stormArc']);
  assert.deepEqual(weaponEffects(player, gemSword('skystone')), [], 'a blade in the pack holds nothing that works');
  assert.deepEqual(weaponEffects(player, null), []);
  unequipItem(player, sword);
  assert.deepEqual(weaponEffects(player, sword), []);
});

test('a gem whose switch is off, loot rarity off and another player’s stand-in: nothing works', () => {
  const player = plainPlayer();
  wearGems(player, 'frostbite', 'aftershock');
  const frost = specialGemsOfType('weapon').find((gem) => gem.effect === 'frostbite');
  setSpecialGemWord({ closedGems: [frost.id] });
  assert.deepEqual([...workingEffects(player)], ['aftershock']);
  setSpecialGemWord({ closedGems: [] });
  setSetsDueling(true);
  assert.equal(workingEffects(player).size, 0, 'in a duel');
  setSetsDueling(false);
  assert.equal(workingEffects(player).size, 2);
  setPref('lootRarity', false);
  assert.equal(workingEffects(player).size, 0);
  setPref('lootRarity', true);
  assert.equal(workingEffects({ ...player, isPlayer: false, peerProxy: true }).size, 0);
});

test('a choice holds known effects, each once, and the wear frame refuses any other', () => {
  assert.deepEqual(heldGemPicks(['frostbite', '-frostbite', 'whirlwind', 'nothing', 7, '-dazzle']), [
    'frostbite',
    '-dazzle',
  ]);
  assert.deepEqual(heldGemPicks(null), []);
  const frame = { q: 1, worn: [] };
  assert.deepEqual(readGsWear({ ...frame, gp: ['frostbite', '-dazzle'] })?.gemPicks, ['frostbite', '-dazzle']);
  assert.deepEqual(readGsWear(frame)?.gemPicks, []);
  for (const gp of ['frostbite', ['nothing'], ['frostbite', '-frostbite'], [null]])
    assert.equal(readGsWear({ ...frame, gp }), null);
});

test('the game server lays the choice on its own sheet, and its sheet then answers the same effects', () => {
  const page = plainPlayer();
  wearGems(page, ...ARMOUR);
  toggleGem(page, effects(chosenGems(page))[0]);
  const sheet = { ...page, gemPicks: undefined };
  wearPicks(sheet, { picks: [], gemPicks: heldGemPicks(page.gemPicks) });
  assert.deepEqual(effects(chosenGems(sheet)), effects(chosenGems(page)));
});
