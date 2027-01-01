// The wounds a hit leaves on an enemy (src/systems/loot/foeWounds.js, damageWounds.js): what each pays and when, a new one
// on top of an old one, an arrow's poison that jumps from the dead, and the arrow that explodes.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { _resetWoundsForTests, payWounds, woundStrike } from '../../../src/systems/loot/damageWounds.js';
import { FoeWounds, WOUND_BEAT_MS } from '../../../src/systems/loot/foeWounds.js';
import { setPlayerDoor, takeOwed } from '../../../src/systems/playerDoor.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

const LONG_BOW = 130;
const BROADSWORD = 120;
/** The careers' words for an element: nothing of it, or half. */
const POISON = 4;
let clock = 0;
const foeAt = (x, entity = {}) => ({
  dead: false,
  ai: { feet: [x, 0, 0], isHostile: true, detected: true },
  entity: { career: {}, basics: {}, health: 500, maxHealth: 500, ...entity },
});
/** The scene with `foes` in it, and every harm the player did them. */
function scene(foes) {
  const harms = [];
  setPlayerDoor({
    foes: () => foes.filter((foe) => !foe.gone),
    feet: () => [0, 0, 0],
    castOnPlayer() {},
    hurtFoe: (foe, points, word) => harms.push([foes.indexOf(foe), points, word]),
  });
  return harms;
}
/** A player who wears one piece for each affix. */
function wearer(...lines) {
  const player = plainPlayer();
  wearSupport(player, ...lines.map((line) => [line]));
  computeEntityMods(player);
  return player;
}
const weapon = (template, ...affixes) =>
  Object.assign(
    createWeapon(template, 1, () => 0.5),
    { rarity: 'rare', isIdentified: true, affixes },
  );
/** Lets `seconds` pass, a tenth of a second a frame. */
function pass(seconds) {
  for (let frame = 0; frame < seconds * 10; frame++) {
    clock += 100;
    payWounds();
  }
}
const never = () => 0.999;
const always = () => 0;

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  clock = 5000;
  _resetWoundsForTests(() => clock);
});
afterEach(() => {
  setPlayerDoor(null);
  _resetWoundsForTests();
  _resetForTests();
});

test('Venom Strike hurts again as poison, a point a second, and the whole of it in six', () => {
  const foe = foeAt(1);
  const harms = scene([foe]);
  woundStrike(wearer(affix('venomStrike', 15)), foe.entity, 40, weapon(BROADSWORD), null, never);
  assert.deepEqual(harms, [], 'nothing with the hit itself');
  pass(0.9);
  assert.deepEqual(harms, []);
  pass(5.2);
  assert.deepEqual(harms, Array(6).fill([0, 1, 'Venom Strike']));
  pass(5);
  assert.equal(harms.length, 6, 'and it is over');
});

test('a new wound adds what the last had left, and its time starts again', () => {
  const book = new FoeWounds();
  const foe = foeAt(1);
  const door = { foes: () => [foe] };
  const paid = [];
  const pay = (nowMs) => book.pay(door, nowMs, (_foe, points) => paid.push([nowMs, points]));
  book.lay(foe, 'openWound', 50, 0);
  for (let at = WOUND_BEAT_MS; at <= 2000; at += WOUND_BEAT_MS) pay(at);
  book.lay(foe, 'openWound', 20, 2000);
  for (let at = 3000; at <= 9000; at += WOUND_BEAT_MS) pay(at);
  assert.deepEqual(paid, [
    [1000, 10],
    [2000, 10],
    [3000, 10],
    [4000, 10],
    [5000, 10],
    [6000, 10],
    [7000, 10],
  ]);
  assert.equal(book.size, 0);
});

test('Virulence raises the poison, a resistance halves it, and an immune enemy takes none', () => {
  const total = (career, ...lines) => {
    _resetWoundsForTests(() => clock);
    const foe = foeAt(1, { career });
    const harms = scene([foe]);
    woundStrike(wearer(affix('venomStrike', 10), ...lines), foe.entity, 200, weapon(BROADSWORD), null, never);
    pass(7);
    return harms.reduce((sum, [, points]) => sum + points, 0);
  };
  assert.equal(total({}), 20);
  assert.equal(total({}, affix('elementPower', 15, 'poison')), 23);
  assert.equal(total({ resistanceFlags: POISON }), 10);
  assert.equal(total({ immunityFlags: POISON }), 0);
});

test('Open Wound bleeds after a hit from behind alone, and never an enemy without blood', () => {
  const total = (info, basics = {}) => {
    _resetWoundsForTests(() => clock);
    const foe = foeAt(1, { basics });
    const harms = scene([foe]);
    woundStrike(wearer(affix('openWound', 20)), foe.entity, 100, weapon(BROADSWORD), info, never);
    pass(6);
    return harms.reduce((sum, [, points]) => sum + points, 0);
  };
  assert.equal(total({ behind: true }), 20);
  assert.equal(total({ behind: false }), 0);
  assert.equal(total({ behind: true }, { bloodIndex: 2 }), 0);
  assert.equal(total({ behind: true, landing: { times: 2.5 } }), 50, 'of the hit as the technique landed it');
});

test('Poison Arrows poison by their chance, for 60% of the hit, and a sword that names them never does', () => {
  const total = (held, rolls) => {
    _resetWoundsForTests(() => clock);
    const foe = foeAt(1);
    const harms = scene([foe]);
    woundStrike(wearer(), foe.entity, 100, held, null, rolls);
    pass(7);
    return harms.reduce((sum, [, points]) => sum + points, 0);
  };
  const bow = weapon(LONG_BOW, affix('poisonArrows', 25));
  assert.equal(total(bow, always), 60);
  assert.equal(
    total(bow, () => 0.249),
    60,
  );
  assert.equal(
    total(bow, () => 0.25),
    0,
  );
  assert.equal(total(weapon(BROADSWORD, affix('poisonArrows', 25)), always), 0);
});

test('an arrow’s poison jumps from the dead to the nearest enemy it can harm, and never grows', () => {
  const [struck, immune, resists, far] = [
    foeAt(0),
    foeAt(1, { career: { immunityFlags: POISON } }),
    foeAt(3, { career: { resistanceFlags: POISON } }),
    foeAt(5),
  ];
  const harms = scene([struck, immune, resists, far]);
  const player = wearer(affix('venomStrike', 10));
  woundStrike(player, struck.entity, 100, weapon(LONG_BOW, affix('poisonArrows', 25)), null, always);
  struck.dead = true;
  pass(7);
  assert.ok(
    harms.every(([index, , word]) => index === 2 && word === 'Poison Arrows'),
    'one enemy, by the arrow’s poison alone',
  );
  assert.equal(
    harms.reduce((sum, [, points]) => sum + points, 0),
    30,
    'half, for its resistance',
  );
  resists.dead = true;
  pass(7);
  assert.equal(harms.filter(([index]) => index === 3).length, 0, 'a poison that ran out has nothing to pass on');
});

test('an enemy no longer in the scene is forgotten with its wounds', () => {
  const foe = foeAt(1);
  const harms = scene([foe]);
  woundStrike(wearer(affix('venomStrike', 15)), foe.entity, 400, weapon(BROADSWORD), null, never);
  foe.gone = true;
  pass(1);
  foe.gone = false;
  pass(7);
  assert.deepEqual(harms, []);
});

test('Blast Arrows burn the enemies around the target, never the target, as far as their value reaches', () => {
  const blast = (value, info = null, ...lines) => {
    const foes = [foeAt(0), foeAt(1.9), foeAt(2.4), foeAt(2.9), foeAt(3.5)];
    const harms = scene(foes);
    woundStrike(wearer(...lines), foes[0].entity, 100, weapon(LONG_BOW, affix('blastArrows', value)), info, never);
    return harms.map(([index, points, word]) => [index, points, word]);
  };
  assert.deepEqual(blast(10), [[1, 10, 'Blast Arrows']]);
  assert.deepEqual(
    blast(15).map(([index]) => index),
    [1, 2],
  );
  assert.deepEqual(
    blast(20).map(([index]) => index),
    [1, 2, 3],
  );
  assert.deepEqual(blast(10, null, affix('elementPower', 15, 'fire')), [[1, 12, 'Blast Arrows']]);
  assert.deepEqual(
    blast(20, { landing: { times: 1, later: true } }),
    [],
    'a Piercing Shot explodes once, on the first',
  );
});

test('an enemy that no scene holds takes its wounds whole, owed to the hit', () => {
  scene([]);
  const body = { career: {}, basics: {} };
  woundStrike(
    wearer(affix('venomStrike', 10), affix('openWound', 20)),
    body,
    100,
    weapon(BROADSWORD),
    { behind: true },
    never,
  );
  assert.equal(takeOwed(body), 30);
});
