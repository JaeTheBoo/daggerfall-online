// The special gems a character wears, on the pack window's figure (src/ui/gemStrip.js): a row a place with its count, a
// tile a gem, and a press that turns one on or off.
import { byClass } from '../chargenDom.mjs';
import { beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { _resetForTests, setPref } from '../../src/systems/uiPrefs.js';
import { workingEffects } from '../../src/systems/specialGems/workingGems.js';
import { withGemTiles } from '../../src/ui/gemStrip.js';
import { SPECIAL_GEM_RINGS } from '../../src/ui/socketWells.js';
import { wearGems } from '../specialGemPieces.mjs';
import { plainPlayer } from '../tradeoffPieces.mjs';

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
const tilesOf = (strip) => byClass(strip, 'gemtile');
const headsOf = (strip) => byClass(strip, 'tradeoff-head').map((head) => head.textContent);

test('no gem worn leaves the strip as it is, and a technique shows no tile', () => {
  const player = plainPlayer();
  const how = { onToggled: () => {} };
  assert.equal(withGemTiles(player, null, how), null);
  wearGems(player, 'whirlwind');
  const sets = document.createElement('div');
  assert.equal(withGemTiles(player, sets, how), sets);
  assert.equal(sets.children.length, 0);
});

test('each place says how many of its gems work, and each tile its effect, its ring and what it does', () => {
  const player = plainPlayer();
  wearGems(player, 'frostbite', 'aftershock', 'dustVeil', 'luckyBreak', 'reflect', 'restlessDead');
  const pictures = [];
  const strip = withGemTiles(player, null, {
    picture: (id) => (pictures.push(id), document.createElement('canvas')),
    onToggled: () => {},
  });
  assert.deepEqual(headsOf(strip), [
    'Weapon gems: 1 of 3 work',
    'Armor gems: 3 of 3 work',
    'Accessory gems: 1 of 2 work',
  ]);
  assert.deepEqual(
    tilesOf(strip).map((tile) => tile.getAttribute('aria-pressed')),
    ['true', 'true', 'true', 'true', 'false', 'true'],
  );
  const [frost, , , , mirror] = tilesOf(strip);
  assert.equal(frost.textContent, 'Frostbite');
  assert.match(frost.title, /^Each hit slows the enemy .* Press to turn it off\.$/);
  assert.match(mirror.title, /Press to turn it on\.$/);
  assert.equal(mirror.style['--ring'], SPECIAL_GEM_RINGS.veryRare);
  assert.deepEqual([pictures.length, pictures[0]], [6, 'blue-topaz']);
});

test('a press turns a gem off, another turns it on again, and the pack is told each time', () => {
  const player = plainPlayer();
  wearGems(player, 'frostbite');
  let told = 0;
  let stopped = 0;
  const press = () =>
    tilesOf(withGemTiles(player, null, { onToggled: () => told++ }))[0].onclick({ stopPropagation: () => stopped++ });
  press();
  assert.deepEqual([workingEffects(player).size, told], [0, 1]);
  press();
  assert.deepEqual([[...workingEffects(player)], told, stopped], [['frostbite'], 2, 2]);
});
