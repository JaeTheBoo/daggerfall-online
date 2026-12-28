// @ts-check
// A Disintegrate on a strong foe of a ground made for strong characters works at a share of its chance
// (systems/spell/instantDeath.js): one of Cyrodiil's tiers, or of a dungeon with skulls. A common creature there, and a
// strong one anywhere else, meet the whole chance. A stat drained to zero kills no such foe. Each foe is stood by the
// real rule of its ground, and nothing else of a player's attack is touched.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applySpell } from '../../src/systems/effects.js';
import { isStrongOnHardGround, refusesInstantDeath } from '../../src/systems/eliteFoes.js';
import { killDrainedFoe, spellOnFoe, STRONG_FOE_DEATH_SHARE } from '../../src/systems/spell/instantDeath.js';
import { applyWildFoe, TIER_GROUND, WILD_RINGS } from '../../src/systems/wild/wildZone.js';
import { standInDungeon } from '../../src/systems/dungeon/dungeonFoeStand.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL } from '../../src/characters/farFoes.js';
import { foeRankOf, HIGH_FOE_LEVEL, STRONG_FOE_LEVEL } from '../../src/characters/foeRank.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { RoomSpells } from '../../game-server/src/spells.js';

const { Knight, Thief, Wraith, Vampire, AncientLich, Rat, Orc, Giant } = MOBILE_TYPES;
const STRONG_KINDS = Object.freeze({ Knight, Thief, Wraith, Vampire, AncientLich });
const COMMON_KINDS = Object.freeze({ Rat, Orc, Giant });
const CRYPT = Object.freeze({ mapTableData: { dungeonType: DUNGEON_TYPES.Crypt } });
const CASTER_LEVEL = 30;
const HEALTH = 500;

const foeOf = (/** @type {number} */ mobileType) => ({ mobileType, level: 20, maxHealth: HEALTH, health: HEALTH, damageScale: 1 });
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
/** A Disintegrate effect of a chance that grows by `chanceMod` a level. */
const deathEffect = (chanceBase = 100, chanceMod = 0) => ({ type: 5, subType: 255, chanceBase, chanceMod, chancePerLevel: 1 });
const damageEffect = () => ({
  type: 4, subType: 0, magnitudeBaseLow: 10, magnitudeBaseHigh: 10, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
});
const spellOf = (/** @type {any[]} */ ...effects) => ({ name: 'a spell', element: 4, rangeType: 2, effects });
/** The chance each Disintegrate of a spell has on a foe. */
const chancesOn = (/** @type {any} */ spell, /** @type {any} */ foe) =>
  spellOnFoe(spell, CASTER_LEVEL, foe).effects.filter((/** @type {any} */ e) => e.type === 5).map((/** @type {any} */ e) => e.chanceBase + e.chanceMod * CASTER_LEVEL);
const WEAKENED = 100 * STRONG_FOE_DEATH_SHARE;

test('a strong kind is a class foe or a creature of level 13 or more, and a high-end one of level 19 or more', () => {
  assert.deepEqual([STRONG_FOE_LEVEL, HIGH_FOE_LEVEL], [13, 19]);
  for (const [name, type] of Object.entries(STRONG_KINDS)) assert.ok(foeRankOf(type) > 0, name);
  for (const [name, type] of Object.entries(COMMON_KINDS)) assert.equal(foeRankOf(type), 0, name);
  assert.ok(ENEMY_BASICS[Giant].level < STRONG_FOE_LEVEL, 'a plain giant is a common creature');
});

test('a Disintegrate keeps a quarter of its chance on a strong foe of any of Cyrodiil\'s tiers, on its owner\'s page and on a puppet\'s', () => {
  assert.equal(STRONG_FOE_DEATH_SHARE, 0.25);
  for (let ring = 1; ring <= WILD_RINGS; ring++) {
    for (const own of [true, false]) {
      for (const [name, type] of Object.entries(STRONG_KINDS))
        assert.deepEqual(chancesOn(spellOf(deathEffect()), tierFoe(type, { ring, own })), [WEAKENED], `${name}, tier ${ring}, own ${own}`);
      for (const [name, type] of Object.entries(COMMON_KINDS))
        assert.deepEqual(chancesOn(spellOf(deathEffect()), tierFoe(type, { ring, own })), [100], `${name}, tier ${ring}, whole`);
    }
  }
});

test('the open sea\'s foes meet the whole chance', () => {
  for (const [name, type] of Object.entries({ ...STRONG_KINDS, ...COMMON_KINDS }))
    assert.deepEqual(chancesOn(spellOf(deathEffect()), tierFoe(type, { ground: TIER_GROUND.sea, ring: WILD_RINGS })), [100], name);
});

test('a strong foe of a dungeon with skulls meets the quarter, at one skull as at three and from the first level', () => {
  for (const level of [FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL, 60]) {
    for (let grade = 1; grade <= FAR_GRADE_MAX; grade++) {
      for (const [name, type] of Object.entries(STRONG_KINDS))
        assert.deepEqual(chancesOn(spellOf(deathEffect()), dungeonFoe(type, { grade, level })), [WEAKENED], `${name}, ${grade} skulls, level ${level}`);
      for (const [name, type] of Object.entries(COMMON_KINDS))
        assert.deepEqual(chancesOn(spellOf(deathEffect()), dungeonFoe(type, { grade, level })), [100], `${name}, whole`);
    }
  }
});

test('near a city, under the first level, and for an ally or a foe of a named level, a strong foe meets the whole chance', () => {
  const cases = {
    'near a city': dungeonFoe(Vampire, { grade: 0 }),
    'under the first level': dungeonFoe(Vampire, { level: FAR_FOES_FROM_LEVEL - 1 }),
    'an ally': dungeonFoe(Vampire, { record: { allied: true } }),
    'a named level': dungeonFoe(Vampire, { record: { level: 12 } }),
    'in the open world': foeOf(Vampire),
  };
  const spell = spellOf(deathEffect());
  for (const [name, foe] of Object.entries(cases)) assert.equal(spellOnFoe(spell, CASTER_LEVEL, foe), spell, name);
});

test('the quarter is of the chance at the caster\'s level, and none past 100 counts', () => {
  assert.deepEqual(chancesOn(spellOf(deathEffect(20, 1)), tierFoe(Knight)), [Math.round(50 * STRONG_FOE_DEATH_SHARE)]);
  assert.deepEqual(chancesOn(spellOf(deathEffect(100, 10)), tierFoe(Knight)), [WEAKENED]);
});

test('a spell rolls its best Disintegrate once on such a foe, and keeps its other effects; the spell itself is not changed', () => {
  const damage = damageEffect();
  const spell = spellOf(deathEffect(40), damage, deathEffect(80), deathEffect(80));
  const before = structuredClone(spell);
  assert.deepEqual(chancesOn(spell, tierFoe(Knight)), [80 * STRONG_FOE_DEATH_SHARE]);
  assert.deepEqual(spellOnFoe(spell, CASTER_LEVEL, tierFoe(Knight)).effects.filter((/** @type {any} */ e) => e.type === 4), [damage]);
  assert.deepEqual(chancesOn(spell, tierFoe(Rat)), [40, 80, 80], 'a common creature meets all three');
  assert.deepEqual(spell, before);
  const bolt = spellOf(damage);
  assert.equal(spellOnFoe(bolt, CASTER_LEVEL, tierFoe(Knight)), bolt, 'a spell with none is handed back as it is');
  assert.equal(spellOnFoe(null, CASTER_LEVEL, tierFoe(Knight)), null);
});

test('landed for real, it kills on a roll under the quarter, takes nothing on one over it, and never passes an elite', () => {
  /** What a sure Disintegrate takes from a foe on a chance roll of `roll`, its saving throw failed. */
  const taken = (/** @type {any} */ foe, /** @type {number} */ roll) => {
    const rolls = [roll];
    let harm = 0;
    const hurt = (/** @type {number} */ n, /** @type {any} */ o) => { if (!refusesInstantDeath(foe, { kind: 'spell', whole: o?.whole })) harm += n; };
    applySpell(spellOnFoe(spellOf(deathEffect()), CASTER_LEVEL, foe), CASTER_LEVEL, foe, { hurt }, () => rolls.shift() ?? 0.999);
    return harm;
  };
  for (const foe of [tierFoe(Knight), dungeonFoe(Vampire)]) {
    assert.equal(taken(foe, STRONG_FOE_DEATH_SHARE - 0.02), foe.health, 'a roll under the quarter kills');
    assert.equal(taken(foe, STRONG_FOE_DEATH_SHARE + 0.02), 0, 'a roll over it takes nothing');
  }
  assert.equal(taken(tierFoe(Rat), 0.9), tierFoe(Rat).health, 'a common creature dies of it as before');
  assert.equal(taken({ ...tierFoe(Knight), eliteFoe: true }, 0), 0, 'an elite takes none at any roll');
});

test('a stat drained to zero kills a common creature and no strong foe of a hard ground', () => {
  const drained = (/** @type {any} */ foe) => {
    let harm = 0;
    const entity = { ...foe, stats: { strength: 0 }, activeEffects: [] };
    const killed = killDrainedFoe(entity, { hurt: (/** @type {number} */ n) => { harm += n; } }, 1);
    assert.equal(killed, harm > 0);
    return killed;
  };
  assert.equal(drained(tierFoe(Knight)), false);
  assert.equal(drained(dungeonFoe(Vampire)), false);
  assert.equal(drained(tierFoe(Rat)), true);
  assert.equal(drained(foeOf(Vampire)), true);
});

test('the game server lands a seat\'s Disintegrate on a strong foe at the quarter', () => {
  const land = (/** @type {any} */ entity, /** @type {number} */ roll) => {
    const rolls = [roll];
    let harm = 0;
    const room = { rolls: () => rolls.shift() ?? 0.999, nowMs: 0 };
    const spells = { casters: new Map(), traps: new Map(), room, _sinks: () => ({ hurt: (/** @type {number} */ n) => { harm += n; } }), _acts: () => null, _gain() {}, _hold() {} };
    RoomSpells.prototype._strike.call(/** @type {any} */ (spells), { i: 0, t: entity.mobileType, entity, dead: false, ai: {} }, { sheet: { level: CASTER_LEVEL } }, spellOf(deathEffect()), CASTER_LEVEL);
    return harm;
  };
  assert.ok(isStrongOnHardGround(tierFoe(Knight)));
  assert.equal(land(tierFoe(Knight), STRONG_FOE_DEATH_SHARE + 0.02), 0);
  assert.equal(land(tierFoe(Knight), STRONG_FOE_DEATH_SHARE - 0.02), tierFoe(Knight).health);
  assert.equal(land(tierFoe(Rat), 0.9), tierFoe(Rat).health);
});
