// What the switch for harder enemies adds (net/harderEnemiesSwitch.js): more health a level (heroThreat.js), an elite's
// and a champion's own part of it (harderFoes.js), once and never over a scale of their own, and the level a page's
// packs grow by (packLevel.js). Off, every enemy has what it had.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { applyProgressionScaling, makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { setHarderEnemiesBook } from '../../src/net/harderEnemiesSwitch.js';
import { applyChampion } from '../../src/systems/champions.js';
import { promoteEliteFoe } from '../../src/systems/eliteFoes.js';
import { foeMarkStrength } from '../../src/systems/foeStrength.js';
import { wearMarkedHealth } from '../../src/systems/harderFoes.js';
import { HARDER_THREAT, heroThreat } from '../../src/systems/heroThreat.js';
import { ownPackLevel, packLevelFor } from '../../src/systems/packLevel.js';
import { progressionScaling } from '../../src/systems/skillSoftcap.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import { onlinePage } from '../onlinePage.mjs';

const off = { harderEnemiesOpen: () => false };
const close = (actual, wanted, what) =>
  assert.ok(Math.abs(actual - wanted) < 5e-4, `${what}: ${actual} is not ${wanted}`);
/** A foe's health at `level` over what it has with no hero's threat, marked by `mark` and worn as a build wears it. */
function healthShare(level, mark = null) {
  const stood = (hero) => {
    const entity = makeEnemyEntity(
      24,
      ENEMY_BASICS[24],
      { strength: 50, endurance: 50, agility: 50, attackModifierFlags: 0 },
      12,
      () => 0.5,
    );
    entity.maxHealth = entity.health = 10_000;
    mark?.(entity);
    applyProgressionScaling(entity, progressionScaling(null, 0, 0, 0, hero));
    wearMarkedHealth(entity);
    return entity;
  };
  const [plain, harder] = [stood(null), stood(heroThreat(level))];
  return { share: harder.maxHealth / plain.maxHealth, entity: harder, plain };
}
/** Runs `body` with the switch off. */
function withSwitchOff(body) {
  setHarderEnemiesBook(off);
  try {
    return body();
  } finally {
    setHarderEnemiesBook(null);
  }
}

test('on, each level from 10 to 30 adds 6% health for 4%, and damage and misses are as they were', () => {
  const [on, was] = [heroThreat(30), withSwitchOff(() => heroThreat(30))];
  close(on.health, 1.06 ** 20, 'level 30');
  close(was.health, 1.04 ** 20, 'level 30 with the switch off');
  assert.deepEqual([on.damage, on.missCut], [was.damage, was.missCut]);
  close(heroThreat(20).health / withSwitchOff(() => heroThreat(20).health), 1.21, 'a fifth more at 20');
  close(on.health / was.health, 1.4636, 'and under half more at 30');
  assert.equal(heroThreat(10).health, 1);
  assert.equal(was.harder, 1);
  close(on.harder, on.health / was.health, 'the part the switch adds');
});

test("an elite's and a champion's own part goes from nothing at 10 to a fifth at 20 and two and a half times from 30", () => {
  assert.deepEqual(HARDER_THREAT.marked, [1, 1.2, 2.5]);
  assert.deepEqual(
    [10, 15, 20, 25, 30, 60].map((level) => Math.round(heroThreat(level).marked * 100) / 100),
    [1, 1.1, 1.2, 1.85, 2.5, 2.5],
  );
  const elite = (entity) => promoteEliteFoe(entity, { checkLevel: false });
  close(healthShare(30).share, 1.06 ** 20, 'an ordinary enemy');
  close(healthShare(30, elite).share, 1.06 ** 20 * 2.5, 'an elite');
  close(healthShare(20, (entity) => applyChampion(entity, 0)).share, 1.06 ** 10 * 1.2, 'a champion');
  withSwitchOff(() => close(healthShare(30, elite).share, 1.04 ** 20, 'an elite with the switch off'));
});

test('it is worn once, it answers the player, and an enemy with a scale of its own takes none', () => {
  const { entity, plain } = healthShare(30, (foe) => promoteEliteFoe(foe, { checkLevel: false }));
  const worn = entity.maxHealth;
  wearMarkedHealth(entity);
  assert.equal(entity.maxHealth, worn);
  for (const own of ['revenant', 'raidLeader', 'wildFoe']) {
    const foe = { eliteFoe: true, [own]: {}, maxHealth: 100, health: 100, heroRaise: { worn: 1, marked: 2.5 } };
    wearMarkedHealth(foe);
    assert.equal(foe.maxHealth, 100, own);
  }
  assert.equal(
    foeMarkStrength(entity).toFixed(6),
    foeMarkStrength(plain).toFixed(6),
    'so a marked foe teaches what it taught before',
  );
});

test("packs grow by the party leader's level whoever stands them, by the player's own alone, and not offline or with the switch or the loot ladder off", () => {
  const mate = (acct, cl, online = true) => ({ acct, online, p: { cl } });
  const party = (leader, others) => ({ party: { leader }, others: () => others });
  const me = { level: 28 };
  const levelIn = (social) => onlinePage(() => ownPackLevel(me, social));
  assert.equal(levelIn(null), 28);
  assert.equal(levelIn(party('me', [mate('a', 27)])), 28, "my own party's by mine");
  assert.equal(levelIn(party('a', [mate('a', 26), mate('b', 40)])), 26);
  assert.equal(levelIn(party('a', [mate('a', 26, false)])), 28, 'a leader who is away sets none');
  assert.equal(levelIn({ party: null, others: () => [] }), 28);
  assert.equal(ownPackLevel(me, null), 0, 'offline a pack has the size it had');
  withSwitchOff(() => assert.equal(packLevelFor(28), 0));
  _resetForTests();
  setPref('lootRarity', false);
  assert.equal(packLevelFor(28), 0);
  setPref('lootRarity', true);
});
