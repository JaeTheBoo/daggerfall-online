// A dungeon stood for a group (src/systems/party/groupStand.js): how strong a foe stands for one, how many players its
// blow is weighed for, and the sizes a character keeps by dungeon and day.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fightersWeighed, GROUP_PLACES_MAX, keepGroupSize, keptGroupSize, standForGroup } from '../../../src/systems/party/groupStand.js';
import { noteFighter, partyToughness } from '../../../src/systems/party/partyScale.js';
import { foeMarks } from '../../../src/systems/foeStrength.js';
import { PARTY_MAX } from '../../../src/net/wire.js';

const foe = (more = {}) => ({ maxHealth: 200, health: 200, ...more });
const CRYPT = 'dungeon:m12345678';

test('a foe stands at the health a fight of that many weighs it at, and teaches what it taught alone', () => {
  const entity = foe({ healthMult: 1.5 });
  const alone = foeMarks(entity);
  assert.equal(standForGroup(entity, 4), true);
  assert.deepEqual([entity.maxHealth, entity.health, entity.groupSize], [200 * partyToughness(4), 200 * partyToughness(4), 4]);
  assert.equal(entity.healthMult, 1.5 * partyToughness(4));
  assert.deepEqual(foeMarks(entity), alone);
});

test('it rises from the size it stands for, keeps the share of its health, and never goes down', () => {
  const entity = foe({ health: 50 });
  standForGroup(entity, 2);
  assert.deepEqual([entity.maxHealth, entity.health], [300, 75]);
  standForGroup(entity, 3);
  assert.deepEqual([entity.maxHealth, entity.health], [400, 100]);
  for (const size of [3, 2, 1, 0, undefined]) assert.equal(standForGroup(entity, size), false);
  assert.equal(entity.maxHealth, 400);
  standForGroup(entity, 99);
  assert.equal(entity.groupSize, PARTY_MAX, 'no group is larger than a party');
});

test('a dead foe stays dead, and one all but dead stays alive', () => {
  const dead = foe({ health: 0 });
  standForGroup(dead, 4);
  assert.equal(dead.health, 0);
  const spent = foe({ health: 0.4 });
  standForGroup(spent, 2);
  assert.equal(spent.health, 1);
});

test('a foe no single hit fells needs more hits of a group', () => {
  const strong = foe({ fewestHits: 6 });
  standForGroup(strong, 3);
  assert.equal(strong.fewestHits, 12);
  const common = foe();
  standForGroup(common, 3);
  assert.equal(common.fewestHits, undefined);
});

test('a blow is weighed for the players in the fight, and for no fewer than the group the foe stands for', () => {
  const plain = { entity: foe() };
  assert.equal(fightersWeighed(plain, 1000), 1);
  for (const who of ['ann', 'ben', 'cat']) noteFighter(plain, who, 1000);
  assert.equal(fightersWeighed(plain, 1000), 3);
  standForGroup(plain.entity, 2);
  assert.equal(fightersWeighed(plain, 1000), 3);
  standForGroup(plain.entity, 5);
  assert.equal(fightersWeighed(plain, 1000), 5);
});

test('a character keeps one size for a dungeon and day, and the days before go', () => {
  assert.equal(keptGroupSize(undefined, CRYPT, 7), 1);
  const sizes = keepGroupSize(undefined, CRYPT, 7, 4);
  assert.deepEqual(sizes, { [CRYPT]: [7, 4] });
  assert.deepEqual([keptGroupSize(sizes, CRYPT, 7), keptGroupSize(sizes, CRYPT, 8), keptGroupSize(sizes, 'dungeon:m2', 7)], [4, 1, 1]);
  assert.deepEqual(keepGroupSize(sizes, 'dungeon:m2', 7, 2), { [CRYPT]: [7, 4], 'dungeon:m2': [7, 2] });
  assert.deepEqual(keepGroupSize(sizes, 'dungeon:m2', 8, 2), { 'dungeon:m2': [8, 2] });
  assert.deepEqual(sizes, { [CRYPT]: [7, 4] }, 'the record handed in is left alone');
  assert.equal(keptGroupSize({ [CRYPT]: 'nonsense' }, CRYPT, 7), 1);
});

test('the sizes kept are bounded, the oldest first to go', () => {
  let sizes = {};
  for (let i = 0; i <= GROUP_PLACES_MAX; i++) sizes = keepGroupSize(sizes, `dungeon:m${i + 1}`, 7, 2);
  assert.equal(Object.keys(sizes).length, GROUP_PLACES_MAX);
  assert.equal(keptGroupSize(sizes, 'dungeon:m1', 7), 1);
  assert.equal(keptGroupSize(sizes, `dungeon:m${GROUP_PLACES_MAX + 1}`, 7), 2);
});
