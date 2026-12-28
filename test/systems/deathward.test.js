// @ts-check
// A strong foe on a ground made for strong characters takes no instant death (systems/eliteFoes.js refusesInstantDeath):
// one of Cyrodiil's tiers, or of a dungeon with skulls. A common creature there, and a strong one anywhere else, still
// dies of one. Each foe is stood by the real rule of its ground, and nothing else of a player's attack is touched.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { refusesInstantDeath } from '../../src/systems/eliteFoes.js';
import { applyWildFoe, TIER_GROUND, WILD_RINGS } from '../../src/systems/wild/wildZone.js';
import { standInDungeon } from '../../src/systems/dungeon/dungeonFoeStand.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL } from '../../src/characters/farFoes.js';
import { foeRankOf, HIGH_FOE_LEVEL, STRONG_FOE_LEVEL } from '../../src/characters/foeRank.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { RoomFoes } from '../../game-server/src/foes.js';

const { Knight, Thief, Wraith, Vampire, AncientLich, Rat, Orc, Giant } = MOBILE_TYPES;
const STRONG_KINDS = Object.freeze({ Knight, Thief, Wraith, Vampire, AncientLich });
const COMMON_KINDS = Object.freeze({ Rat, Orc, Giant });
/** A Disintegrate's blow, as every damage door names it. */
const INSTANT_DEATH = Object.freeze({ kind: 'spell', whole: true });
const CRYPT = Object.freeze({ mapTableData: { dungeonType: DUNGEON_TYPES.Crypt } });

const foeOf = (/** @type {number} */ mobileType) => ({ mobileType, level: 20, maxHealth: 500, health: 500, damageScale: 1 });
/** A foe of a tiered ground, as its owner stands it, or as the puppet another player's page stands. */
function tierFoe(/** @type {number} */ mobileType, { ground = TIER_GROUND.cyrodiil, ring = 1, own = true } = {}) {
  const foe = foeOf(mobileType);
  applyWildFoe(foe, { own, ring, ground });
  return foe;
}
/** A foe of a dungeon of far grade `grade`, for a player of `level`. */
function dungeonFoe(/** @type {number} */ mobileType, { grade = 1, level = FAR_FOES_FULL_LEVEL, record = {} } = {}) {
  const foe = foeOf(mobileType);
  standInDungeon(foe, { mobileType, ...record }, CRYPT, grade, level);
  return foe;
}

test('a strong kind is a class foe or a creature of level 13 or more, and a high-end one of level 19 or more', () => {
  assert.deepEqual([STRONG_FOE_LEVEL, HIGH_FOE_LEVEL], [13, 19]);
  for (const [name, type] of Object.entries(STRONG_KINDS)) assert.ok(foeRankOf(type) > 0, name);
  for (const [name, type] of Object.entries(COMMON_KINDS)) assert.equal(foeRankOf(type), 0, name);
  assert.ok(ENEMY_BASICS[Giant].level < STRONG_FOE_LEVEL, 'a plain giant is a common creature');
});

test('a strong foe of any of Cyrodiil\'s tiers takes no instant death, on its owner\'s page and on a puppet\'s', () => {
  for (let ring = 1; ring <= WILD_RINGS; ring++) {
    for (const own of [true, false]) {
      for (const [name, type] of Object.entries(STRONG_KINDS))
        assert.equal(refusesInstantDeath(tierFoe(type, { ring, own }), INSTANT_DEATH), true, `${name}, tier ${ring}, own ${own}`);
      for (const [name, type] of Object.entries(COMMON_KINDS))
        assert.equal(refusesInstantDeath(tierFoe(type, { ring, own }), INSTANT_DEATH), false, `${name}, tier ${ring}, still dies`);
    }
  }
});

test('the open sea\'s foes still die of one', () => {
  for (const [name, type] of Object.entries({ ...STRONG_KINDS, ...COMMON_KINDS }))
    assert.equal(refusesInstantDeath(tierFoe(type, { ground: TIER_GROUND.sea, ring: WILD_RINGS }), INSTANT_DEATH), false, name);
});

test('a strong foe of a dungeon with skulls takes no instant death, at one skull as at three and from the first level', () => {
  for (const level of [FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL, 60]) {
    for (let grade = 1; grade <= FAR_GRADE_MAX; grade++) {
      for (const [name, type] of Object.entries(STRONG_KINDS))
        assert.equal(refusesInstantDeath(dungeonFoe(type, { grade, level }), INSTANT_DEATH), true, `${name}, ${grade} skulls, level ${level}`);
      for (const [name, type] of Object.entries(COMMON_KINDS))
        assert.equal(refusesInstantDeath(dungeonFoe(type, { grade, level }), INSTANT_DEATH), false, `${name} still dies`);
    }
  }
});

test('near a city, under the first level, and for an ally or a foe of a named level, a strong foe still dies of one', () => {
  const cases = {
    'near a city': dungeonFoe(Vampire, { grade: 0 }),
    'under the first level': dungeonFoe(Vampire, { level: FAR_FOES_FROM_LEVEL - 1 }),
    'an ally': dungeonFoe(Vampire, { record: { allied: true } }),
    'a named level': dungeonFoe(Vampire, { record: { level: 12 } }),
    'in the open world': foeOf(Vampire),
  };
  for (const [name, foe] of Object.entries(cases)) assert.equal(refusesInstantDeath(foe, INSTANT_DEATH), false, name);
});

test('only an instant death is refused: a spell\'s damage and a weapon\'s whole strike still land on such a foe', () => {
  for (const foe of [tierFoe(Knight), dungeonFoe(Vampire)]) {
    assert.equal(refusesInstantDeath(foe, { kind: 'spell', whole: false }), false);
    assert.equal(refusesInstantDeath(foe, { kind: 'melee', whole: true }), false);
    assert.equal(refusesInstantDeath(foe, null), false);
  }
});

test('the game server lands no instant death on a strong foe of a tier or of a dungeon with skulls', () => {
  const room = {
    _landBlow: () => {
      throw new Error('reached the blow');
    },
  };
  const land = (/** @type {any} */ entity) => RoomFoes.prototype._land.call(/** @type {any} */ (room), { entity, dead: false }, null, 500, 0, INSTANT_DEATH);
  assert.equal(land(tierFoe(Knight)), 0);
  assert.equal(land(dungeonFoe(Vampire)), 0);
  assert.throws(() => land(tierFoe(Rat)), /reached the blow/);
  assert.throws(() => land(foeOf(Vampire)), /reached the blow/);
});
