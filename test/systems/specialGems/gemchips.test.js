// What a player reads of their own special gems at work: the tiles of the status row (src/systems/specialGems/gemChips.js,
// src/ui/enhanced/gemStatusTile.js) and what Coin Draw says of the gold it brought (src/scenes/specialGemHost.js).
import '../../modsOff.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import '../../../src/scenes/specialGemHost.js';
import { lootHudChips } from '../../../src/systems/loot/lootPowers.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';
import { effectSentence, gemEffectName } from '../../../src/systems/specialGems/effectWords.js';
import { gemHudChips, noteGemMoment } from '../../../src/systems/specialGems/gemChips.js';
import { showGem } from '../../../src/systems/specialGems/gemStage.js';
import { gemStateOf } from '../../../src/systems/specialGems/gemState.js';
import { gemTileLine, gemTileShade } from '../../../src/ui/enhanced/gemStatusTile.js';
import { statusTiles } from '../../../src/ui/hud/hudStatus.js';
import { statusTip } from '../../../src/ui/hud/statusTips.js';
import { SPECIAL_GEM_RINGS } from '../../../src/ui/socketWells.js';
import { endGemScene, gemScene } from '../../gemScene.mjs';
import { gemOfEffect } from '../../specialGemPieces.mjs';

afterEach(endGemScene);

/** What each tile says, by its effect. @param {any} player */
const said = (player) =>
  Object.fromEntries(gemHudChips(player).map(({ key, text }) => [key.slice('gem:'.length), text]));

test('an effect with a count or a time has a tile while it has one', () => {
  const { player, clock, wait } = gemScene(['staticCharge', 'giantForm', 'constellation', 'dustVeil', 'wayfinder']);
  assert.deepEqual(said(player), { wayfinder: '+10%' });
  const state = gemStateOf(player);
  state.charges = 3;
  state.giant.until = clock.now + 7.4;
  state.stars = { count: 2, until: clock.now + 5 };
  state.dustUntil = clock.now + 2;
  state.foughtAt = clock.now;
  assert.deepEqual(Object.keys(said(player)).sort(), ['constellation', 'dustVeil', 'giantForm', 'staticCharge']);
  assert.equal(said(player).giantForm, '8s');
  assert.equal(said(player).dustVeil, '2s');
  assert.match(said(player).staticCharge, /^3\/\d+$/);
  assert.match(said(player).constellation, /^2\/\d+$/);
  wait(20);
  assert.deepEqual(Object.keys(said(player)).sort(), ['staticCharge', 'wayfinder']);
});

test('an effect with no look of its own has its tile for three seconds after it went off', () => {
  const { player, wait } = gemScene(['luckyBreak', 'reflect', 'twoMoons']);
  noteGemMoment('luckyBreak');
  noteGemMoment('reflect');
  noteGemMoment('twoMoons');
  assert.deepEqual(said(player), { luckyBreak: '' }, 'the others are seen, or only add to a blow');
  wait(2.9);
  assert.deepEqual(said(player), { luckyBreak: '' });
  wait(0.2);
  assert.deepEqual(said(player), {});
});

test('a gem that sleeps, and another player’s, has no tile', () => {
  const { player, clock } = gemScene(['overflow']);
  gemStateOf(player).overflow = 12.2;
  assert.deepEqual(said(player), { overflow: '13' });
  assert.deepEqual(gemHudChips({ ...player, peer: true }), []);
  const other = gemScene(['reflect']).player;
  gemStateOf(other).giant.until = clock.now + 5;
  assert.deepEqual(said(other), {});
});

test('the tile wears its gem’s rarity, names the effect and tells what it does', () => {
  const { player } = gemScene(['staticCharge']);
  gemStateOf(player).charges = 1;
  const chip = lootHudChips(player).find(({ key }) => key === 'gem:staticCharge');
  assert.ok(chip, 'it stands with the other powers');
  const [tile] = statusTiles({ powers: [chip] });
  const gem = gemOfEffect('staticCharge');
  assert.equal(tile.gem, gem);
  assert.equal(gemTileShade(tile.gem), SPECIAL_GEM_RINGS[gem.rarity]);
  const tip = statusTip(tile, player, { setLine: gemTileLine });
  assert.equal(tip.title, gemEffectName('staticCharge'));
  assert.equal(tip.meta, 'Special gem');
  assert.equal(gemTileLine(gem), effectSentence('staticCharge'));
});

test('Coin Draw says what gold it brought, as a pile that is picked up does', () => {
  const lines = [];
  const looks = [];
  // the page's own means, which a test's scene stands in for elsewhere
  setPlayerDoor({ say: (line) => lines.push(line), gemFx: (effect, show) => looks.push({ effect, ...show }) });
  showGem('coinDraw', { at: [1, 0, 1], count: 42 });
  assert.equal(looks[0]?.effect, 'coinDraw');
  assert.deepEqual(lines, ['+42 Gold']);
});
