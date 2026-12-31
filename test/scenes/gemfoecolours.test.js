// The colour of an enemy that a special gem holds (src/scenes/gemFoeColours.js): it wears the strongest hold's, and gets
// its own back when the hold ends, when it falls and when the scene goes.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { createGemFoeColours } from '../../src/scenes/gemFoeColours.js';
import { holdFoe, slowFoe, stoneFoe } from '../../src/systems/specialGems/foeHolds.js';
import { endGemScene, gemFoe, gemScene } from '../gemScene.mjs';

afterEach(endGemScene);

const OWN = Object.freeze([1, 0.5, 0.5]);
/** A scene of enemies whose flats have a wash of their own, and what turned to stone or back. @param {number} count */
function colours(count = 1) {
  const foes = Array.from({ length: count }, (_, i) => Object.assign(gemFoe(i), { batch: { tint: OWN, dye: 0 } }));
  const { wait } = gemScene([], { foes });
  const turned = [];
  const host = createGemFoeColours({ foes: () => foes, turnsToStone: (foe) => turned.push(foe) });
  return { foes, wait, turned, host, look: () => host.step(1) };
}

test('a held enemy wears the hold’s colour, and its own again when it ends', () => {
  const { foes, wait, look } = colours();
  const [{ entity, batch }] = foes;
  look();
  assert.equal(batch.tint, OWN);
  slowFoe(entity, 'frostbite', 3);
  look();
  const rime = batch.tint;
  assert.notEqual(rime, OWN);
  holdFoe(entity, 'frozen', 1);
  look();
  assert.notEqual(batch.tint, rime, 'ice hides the rime');
  assert.equal(batch.dye, 1);
  wait(1.5);
  look();
  assert.equal(batch.tint, rime);
  wait(3);
  look();
  assert.equal(batch.tint, OWN);
  assert.equal(batch.dye, 0);
});

test('an enemy is shown once as it turns to stone, and once as it turns back', () => {
  const { foes, wait, turned, look } = colours();
  stoneFoe(foes[0].entity, 3);
  look();
  look();
  assert.deepEqual(turned, [foes[0]]);
  wait(4);
  look();
  look();
  assert.equal(turned.length, 2);
});

test('one that leaves the scene, and every one when the scene goes, gets its own colours back', () => {
  const { foes, host, look } = colours(2);
  const [first, second] = foes;
  for (const { entity } of [first, second]) holdFoe(entity, 'frozen', 60);
  look();
  foes.shift();
  look();
  assert.equal(first.batch.tint, OWN);
  assert.notEqual(second.batch.tint, OWN);
  host.clear();
  assert.equal(second.batch.tint, OWN);
});

test('the enemies are looked at as often as the effects’ pictures change, not on every frame', () => {
  let looks = 0;
  const host = createGemFoeColours({ foes: () => (looks++, []), turnsToStone: () => {} });
  for (let i = 0; i < 60; i++) host.step(1 / 60);
  assert.ok(looks >= 10 && looks <= 12, `${looks} looks`);
});
