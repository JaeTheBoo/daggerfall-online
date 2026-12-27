// What a player's armour takes off a breach body's plain blow: half of what it takes off an ordinary hit. The blow lands on
// the struck player's own screen; the relay, which reads no armour, counts the least the best armour could leave.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ATTACKS } from '../../../src/net/gate/gateBrain.js';
import { armouredBlow, countedShare, strikeDamage, BREACH_ARMOUR_PART, BREACH_BLOW_LEAST } from '../../../src/net/gate/gateStrike.js';
import { ordinaryHitKept, breachBlow } from '../../../src/combat/breachArmour.js';
import { pcaaoModules } from '../../../src/combat/pcaao.js';
import { newMods } from '../../../src/systems/entityMods.js';
import { createGateCourt } from '../../../src/scenes/gate/gateCourt.js';
import { GATE_STATE_EMPTY } from '../../../src/net/gate/gateLink.js';
import { courtToDungeon } from '../../../src/world/gate/gateArena.js';
import { mountHitNumbers, unmountHitNumbers } from '../../../src/ui/hitNumbers.js';
import { playerBody, inSuit, LEATHER, DAEDRIC } from '../../armouredBody.mjs';
import { hitNumberDocument } from '../../hitNumberDocument.mjs';

const wearing = (material) => inSuit(playerBody(50), material);

test('a blow behind armour: half of the ordinary cut, never larger than it was told, never under a point', () => {
  assert.equal(BREACH_ARMOUR_PART, 0.5);
  assert.equal(armouredBlow(520, 100), 520, 'nothing worn');
  assert.equal(armouredBlow(500, 40), 350, 'armour that takes 60% of a hit takes 30% of this');
  assert.equal(armouredBlow(520, 0), 260, 'half at the least');
  assert.equal(armouredBlow(520, 130), 520, 'a weak body takes no more than the blow');
  assert.equal(armouredBlow(1, 0), 1);
  assert.equal(armouredBlow(0, 0), 0);
});

test('what of an ordinary hit gets through: the suit, its wear, the body\'s own resistance and the armour points, over the whole body', () => {
  assert.equal(ordinaryHitKept(playerBody(50)), 100);
  assert.equal(ordinaryHitKept(playerBody(100)), 80, 'the body\'s own resistance');
  assert.equal(ordinaryHitKept(wearing(LEATHER)), 88);
  assert.equal(ordinaryHitKept(wearing(DAEDRIC)), 34);
  assert.ok(ordinaryHitKept(inSuit(playerBody(50), DAEDRIC, 100)) > 34, 'a worn-out suit lets more through');
  const pointed = wearing(DAEDRIC);
  pointed._mods = { ...newMods(), armorParts: new Array(7).fill(100) };
  assert.equal(ordinaryHitKept(pointed), 17, '100 armour points on every part halve what is left');
  assert.equal(ordinaryHitKept(wearing(DAEDRIC), pcaaoModules(() => false)), 100, 'the stock formula\'s armour cuts no damage');
  assert.equal(breachBlow(wearing(DAEDRIC), 1000), 670);
});

test('the relay never counts more of a plain blow than any armour lets land; an element\'s share is not armour\'s', () => {
  for (let kept = 0; kept <= 100; kept += 5)
    for (const share of [0.12, 0.45, 0.52, 1])
      assert.ok(armouredBlow(strikeDamage(share, 1000), kept) >= countedShare(share, null) * 1000 - 0.5, `${share} behind ${kept}`);
  assert.equal(countedShare(0.4, null), 0.4 * BREACH_BLOW_LEAST);
  assert.equal(countedShare(1, 'fire'), 1, 'Dagon\'s own is whole');
});

/** What the Warden's attack `key` takes from `me`, landed on a court this test drives; `saved` the saving throw's answer. */
function wardenTakes(key, me, saved = 100) {
  const struck = [], clock = { t: 9000 }, victim = Object.assign(me, { health: 1000, maxHealth: 1000 });
  const attack = { i: 1, a: ATTACKS[key].id, at: 10_000, x: 0, z: 0, yw: 0, tg: [[1, 1]] };
  const state = { ...GATE_STATE_EMPTY, day: 700, boss: 'ruhn', hp: 900, max: 1000, fighters: 3, wrathAt: 10_000_000, atk: attack };
  const court = createGateCourt({
    renderer: null, gl: null, audio: null, link: { state: () => state }, now: () => clock.t, cam: () => courtToDungeon(0, 1.7, 20),
    feet: () => courtToDungeon(1, 0, 1), player: () => victim, save: () => saved, strike: (damage) => struck.push(damage), rng: () => 0.5, send: () => true,
  });
  court.frame();
  clock.t = 10_005;
  court.frame();
  return struck[0];
}

test('the screen says what my armour stopped of the Warden\'s plain blow, and nothing of an element', () => {
  const dom = hitNumberDocument();
  try {
    mountHitNumbers();
    wardenTakes('nova', wearing(DAEDRIC), 50);
    assert.deepEqual(dom.words(), []);
    const landed = wardenTakes('slam', wearing(DAEDRIC));
    assert.deepEqual(dom.words(), [['hitnum hitnum-armour', `Armor stopped ${strikeDamage(ATTACKS.slam.pct, 1000, ATTACKS.slam.base) - landed}`]]);
  } finally {
    unmountHitNumbers();
    delete globalThis.document;
  }
});

test('the Warden\'s plain blows meet my armour; his elements meet my saving throw alone, and Dagon\'s Wrath nothing', () => {
  const bare = wardenTakes('slam', playerBody(50));
  assert.equal(bare, strikeDamage(ATTACKS.slam.pct, 1000, ATTACKS.slam.base), 'no armour, the whole blow');
  assert.equal(wardenTakes('slam', wearing(DAEDRIC)), armouredBlow(bare, 34));
  assert.equal(wardenTakes('nova', wearing(DAEDRIC)), wardenTakes('nova', playerBody(50)), 'an element');
  assert.equal(wardenTakes('wrath', wearing(DAEDRIC), 0), strikeDamage(ATTACKS.wrath.pct, 1000, ATTACKS.wrath.base));
});
