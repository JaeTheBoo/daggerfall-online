// What a Thorned foe pays back to the player who strikes it (src/systems/foeThorns.js): at most a share of the player's
// health in any one second, from every such foe together, and never the last point.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FOE_THORNS_SHARE_A_SECOND, foeThornsLimit, foeThornsLanding, landFoeThorns } from '../../src/systems/foeThorns.js';
import { bossStrikeAt, giveBossTraits, THORN_SHARE } from '../../src/systems/bossTraits.js';
import { applyChampion, championIndex, championStrike } from '../../src/systems/champions.js';
import { hurtPlayer, registerPlayerDamageMod, registerPlayerDeathSave } from '../../src/characters/playerEntity.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { hitPointsPerLevelUp, rollMaxHealthLevel1 } from '../../src/systems/chargen.js';
import { HP_MAX } from '../../src/systems/customClass.js';
import { LEVEL_CAP } from '../../src/systems/levelCap.js';
import { HIT_CAP_X, dpsRef } from '../../src/net/gate/gateBrain.js';

const playerOf = (maxHealth, health = maxHealth) => ({ isPlayer: true, level: 30, health, maxHealth, activeEffects: [], stats: {} });
const thornedFoe = () => {
  const foe = { maxHealth: 5000, health: 5000 };
  giveBossTraits(foe, ['thorned']);
  return foe;
};
/** What `amount` paid back at `nowMs` lands on `striker`. */
const landed = (striker, amount, nowMs, foe = thornedFoe()) => {
  let total = 0;
  landFoeThorns(foe, amount, (allowed) => { total += allowed; }, { striker, nowMs });
  return total;
};

test('foe thorns: one great blow pays back at most the share of the player’s health', () => {
  assert.equal(FOE_THORNS_SHARE_A_SECOND, 0.05);
  const player = playerOf(400);
  assert.equal(foeThornsLimit(player), 20);
  assert.equal(landed(player, 1600, 0), 20, 'an 8,000 blow’s fifth');
  assert.equal(landed(playerOf(400), 7, 0), 7, 'a small payback is untouched');
  assert.equal(foeThornsLimit(playerOf(12)), 1, 'a low level still feels it');
});

test('foe thorns: quick blows and several foes share one limit, which opens again as each payback passes a second', () => {
  const player = playerOf(400);
  assert.deepEqual([0, 250, 500, 750].map((at) => landed(player, 8, at)), [8, 8, 4, 0], 'four foes in one second');
  assert.equal(landed(player, 50, 999), 0);
  assert.equal(landed(player, 50, 1000), 8, 'the first payback is a second past, so its 8 is free again');
  assert.equal(landed(player, 50, 1250), 8);
  assert.equal(landed(player, 50, 9000), 20, 'and after a rest the whole of it');
  assert.equal(landed(playerOf(400), 50, 9000), 20, 'another player’s limit is their own');
});

test('foe thorns: an elite’s trait and a champion’s spend the same limit, on the player of the running scene', (t) => {
  const player = playerOf(1000);
  setPlayerDoor({ player: () => player });
  t.after(() => setPlayerDoor(null));
  assert.equal(bossStrikeAt(thornedFoe(), 200, 'melee', null, null, false, (n) => hurtPlayer(player, n)), 200, 'the foe still takes the blow whole');
  assert.equal(player.health, 1000 - 200 * THORN_SHARE);
  const champion = { level: 10, health: 5000, maxHealth: 5000, stats: { speed: 50 }, isClass: false, mobileType: 7 };
  applyChampion(champion, championIndex('thorned'));
  championStrike(player, champion, 7000);
  assert.equal(player.health, 950, 'the champion has only the 10 the elite left of the 50');
  bossStrikeAt(thornedFoe(), 9000, 'arrow', null, null, false, (n) => hurtPlayer(player, n));
  assert.equal(player.health, 950);
});

test('foe thorns: they never take the last point, whatever raises them on the way, and spend no death save', (t) => {
  let saves = 0;
  registerPlayerDamageMod('test-price', (_entity, damage) => damage * 3);
  registerPlayerDeathSave('test-save', () => { saves++; return true; });
  t.after(() => {
    registerPlayerDamageMod('test-price', null);
    registerPlayerDeathSave('test-save', null);
  });
  const player = playerOf(400, 12);
  const strikeBack = (nowMs) => landFoeThorns(thornedFoe(), 500, (n) => hurtPlayer(player, n), { striker: player, nowMs });
  strikeBack(0);
  assert.equal(player.health, 1);
  strikeBack(5000);
  assert.deepEqual([player.health, saves], [1, 0], 'at the last point nothing more is taken');
  hurtPlayer(player, 5);
  assert.equal(saves, 1, 'any other hurt asks the save as before');
});

test('foe thorns: the foe is named while its thorns land, and no longer', () => {
  const foe = thornedFoe();
  const seen = [];
  landFoeThorns(foe, 5, () => seen.push(foeThornsLanding() === foe), { striker: playerOf(400), nowMs: 0 });
  assert.throws(() => landFoeThorns(foe, 5, () => { throw new Error('the host failed'); }, { striker: playerOf(400), nowMs: 0 }));
  assert.deepEqual([seen, foeThornsLanding()], [[true], null]);
});

test('foe thorns: a relay lord never pays back more than its own share of what the relay lets a blow land', () => {
  // The page rolls a blow whole and the relay caps it, so a payback counted on the rolled blow could pass what the lord
  // can lose. The limit is under that at every level, for the hardiest class there is with half again from its gear.
  const hardiest = { hitPointsPerLevel: HP_MAX };
  const mostFromPowers = 1.5;
  let health = rollMaxHealthLevel1(hardiest);
  for (let level = 1; level <= LEVEL_CAP; level++) {
    if (level > 1) health += hitPointsPerLevelUp(hardiest, 100, () => 0.999);
    const limit = foeThornsLimit({ maxHealth: health * mostFromPowers });
    assert.ok(limit <= THORN_SHARE * HIT_CAP_X * dpsRef(level), `level ${level}: ${limit}`);
  }
});
