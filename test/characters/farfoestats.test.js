// What makes a strong foe tougher in a dungeon far from a city (characters/farFoeStats.js): its row for its kind, how it
// grows with the grade and the level, and how it meets a champion's or an elite's own raise.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FAR_HEALTH, FAR_STATS, farStatsOf, wearFarStats } from '../../src/characters/farFoeStats.js';
import { EXPANSION_FOES, FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL } from '../../src/characters/farFoes.js';
import { rollableFoes } from '../../src/characters/foeKin.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { casterDamageScaled } from '../../src/systems/effects.js';
import { foeMarkStrength } from '../../src/systems/foeStrength.js';
import { wearDungeonMarks } from '../../src/systems/dungeon/foeMarks.js';
import { raisesFoesAt, standInDungeon } from '../../src/systems/dungeon/dungeonFoeStand.js';
import { foeRankOf } from '../../src/characters/foeRank.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { ARENA_FLOOR_LOCATION_ID } from '../../src/world/arena/arenaFloor.js';
import { EG_HALL_LOCATION_ID } from '../../src/world/eliteGates/egHall.js';
import { installRoomMods } from '../../game-server/src/mods.js';

installRoomMods();

const { Mummy, Vampire, Rat, Orc, Lich, Daedroth } = MOBILE_TYPES;
/** A dungeon of no other kind than its type. */
const CRYPT = Object.freeze({ mapTableData: { dungeonType: DUNGEON_TYPES.Crypt } });
/** A plain foe of kind `mobileType` with `maxHealth` health. */
const plainFoe = (mobileType, maxHealth = 1000) => ({ mobileType, level: 20, maxHealth, health: maxHealth, stats: { speed: 50 } });
/** A foe with the marks of `record`, stood at the farthest grade for a player of the full level. */
function farFoe(mobileType, record = {}, { grade = FAR_GRADE_MAX, level = FAR_FOES_FULL_LEVEL } = {}) {
  const foe = plainFoe(mobileType);
  wearDungeonMarks(foe, record);
  wearFarStats(foe, mobileType, grade, level);
  return foe;
}
const near = (actual, expected, what) => assert.ok(Math.abs(actual - expected) < 1e-9, `${what ?? ''} ${actual} is not ${expected}`);

test('every strong foe a dungeon can roll has a row, and no common one', () => {
  const rollable = [...rollableFoes({ underground: true })];
  const strong = rollable.filter((type) => foeRankOf(type) > 0);
  assert.ok(strong.length >= 50, `${strong.length} strong kinds`);
  assert.deepEqual(strong.filter((type) => !FAR_STATS[type]), []);
  assert.deepEqual(Object.keys(FAR_STATS).map(Number).filter((type) => foeRankOf(type) === 0), []);
  for (const type of [...Object.keys(FAR_STATS), ...Object.values(EXPANSION_FOES)]) assert.ok(ENEMY_BASICS[type], `${type} is a foe of this machine`);
  for (const [type, { health, blows }] of Object.entries(FAR_STATS)) assert.ok(health >= 1 && health <= 1.5 && blows >= 1 && blows <= 2.5, type);
});

test('the raise is whole at the farthest grade and the full level, and grows evenly to it', () => {
  assert.deepEqual(farStatsOf(Mummy, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL), { health: 1.25, blows: 2.5 });
  assert.deepEqual(farStatsOf(Mummy, FAR_GRADE_MAX, 60), { health: 1.25, blows: 2.5 });
  const [one, two] = [1, 2].map((grade) => farStatsOf(Vampire, grade, FAR_FOES_FULL_LEVEL));
  near(one.health, 1 + 0.25 / 3);
  near(two.health, 1 + (0.25 * 2) / 3);
  near(farStatsOf(Mummy, FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL).blows, 1 + 1.5 / 11, 'an eleventh of it at the first level');
});

test('nothing changes near a city, under the first level, or for a common creature', () => {
  assert.equal(farStatsOf(Vampire, 0, 60), null);
  assert.equal(farStatsOf(Vampire, FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL - 1), null);
  assert.equal(farStatsOf(Rat, FAR_GRADE_MAX, 60), null);
  assert.deepEqual(farFoe(Orc), plainFoe(Orc));
});

test('a plain foe stands at its row, at full health, and teaches what it taught', () => {
  const mummy = farFoe(Mummy);
  assert.deepEqual([mummy.maxHealth, mummy.health, mummy.damageScale], [2500, 2500, 2.5]);
  assert.equal(foeMarkStrength(mummy), 1, 'the raise is no mark');
  assert.equal(mummy.maxHealth / mummy.healthMult, 1000, 'and its poise reads its kind\'s own health');
});

test('a champion\'s or an elite\'s own raise counts toward the row: the larger of the two stands, never both', () => {
  for (const record of [{ champion: 0 }, { eliteFoe: true, eliteSeed: 7 }, { elite: true }, { elite: true, eliteFoe: true, eliteSeed: 7 }]) {
    const marked = plainFoe(Mummy);
    wearDungeonMarks(marked, record);
    const foe = farFoe(Mummy, record);
    const said = JSON.stringify(record);
    assert.equal(foe.maxHealth, Math.max(marked.maxHealth, 1250) * FAR_HEALTH, said);
    near(foe.damageScale, Math.max(marked.damageScale, 2.5), said);
    assert.ok(marked.maxHealth > 1250, `${said}: this mark's health is past the row`);
  }
  // the player's own layer is no mark: it stands over the row whole
  const scaling = { skillGain: 0, healthMult: 2, heroHealth: 2, damageMult: 3, challengeLevels: 0 };
  const scaled = plainFoe(Mummy);
  applyProgressionScaling(scaled, scaling);
  wearFarStats(scaled, Mummy, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL);
  assert.deepEqual([scaled.maxHealth, scaled.damageScale], [5000, 7.5]);
});

test('its health is doubled at the full level over its row, at every grade, and the double grows with the level', () => {
  const healthAt = (type, grade, level) => farFoe(type, {}, { grade, level }).maxHealth;
  // the Mage's row raises no health, so what stands is the double alone
  for (const grade of [1, 2, FAR_GRADE_MAX]) assert.equal(healthAt(MOBILE_TYPES.Mage, grade, FAR_FOES_FULL_LEVEL), 1000 * FAR_HEALTH, `grade ${grade}`);
  assert.equal(healthAt(MOBILE_TYPES.Mage, FAR_GRADE_MAX, 60), 1000 * FAR_HEALTH, 'no more past the full level');
  assert.equal(healthAt(MOBILE_TYPES.Mage, FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL), 1091, 'an eleventh of it at the first level');
  assert.equal(healthAt(MOBILE_TYPES.Mage, FAR_GRADE_MAX, 25), 1545, 'six elevenths at level 25');
  assert.equal(healthAt(MOBILE_TYPES.Mage, FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL - 1), 1000);
});

test('its spells are as strong as they were: only its blows grow', () => {
  const player = { isPlayer: true, level: 30, maxHealth: 5000 };
  const casterOf = (record) => {
    const plain = plainFoe(Daedroth);
    wearDungeonMarks(plain, record);
    const far = plainFoe(Mummy);
    wearDungeonMarks(far, record);
    wearFarStats(far, Mummy, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL);
    return [plain, far];
  };
  for (const record of [{}, { champion: 0 }, { elite: true }]) {
    const [plain, far] = casterOf(record);
    assert.ok(far.damageScale > (plain.damageScale ?? 1), 'its blows are harder');
    for (const target of [player, plainFoe(Orc)]) assert.equal(casterDamageScaled(100, far, target), casterDamageScaled(100, plain, target), JSON.stringify(record));
  }
});

test('a dungeon stands its foes so, but not an ally, nor one whose record names its level', () => {
  const stoodOf = (record, { location = CRYPT, farGrade = FAR_GRADE_MAX } = {}) => {
    const foe = plainFoe(Vampire);
    standInDungeon(foe, { mobileType: Vampire, ...record }, location, farGrade, FAR_FOES_FULL_LEVEL);
    return foe;
  };
  assert.equal(stoodOf({}).maxHealth, 2500);
  for (const record of [{ level: 12 }, { allied: true }, { ally: true }]) assert.deepEqual(stoodOf(record), plainFoe(Vampire), JSON.stringify(record));
  assert.deepEqual(stoodOf({}, { farGrade: 0 }), plainFoe(Vampire), 'near a city nothing is raised');
  assert.deepEqual(stoodOf({}, { location: { ...CRYPT, building: true } }), plainFoe(Vampire), 'nor in a place that is no dungeon');
});

test('a dungeon\'s distance raises its foes: not a building\'s, a hall\'s of Cyrodiil, the arena\'s or those of a level made for a gate', () => {
  assert.equal(raisesFoesAt(CRYPT), true);
  assert.equal(raisesFoesAt({ ...CRYPT, building: true }), false);
  assert.equal(raisesFoesAt({ field: true, mapTableData: {} }), false);
  assert.equal(raisesFoesAt({ ...CRYPT, wildHall: { ring: 4, key: '1,2' } }), false);
  const madeAt = (locationId) => ({ ...CRYPT, dungeon: { recordElement: { header: { locationId } } } });
  assert.equal(raisesFoesAt(madeAt(1234)), true);
  assert.equal(raisesFoesAt({ ...madeAt(ARENA_FLOOR_LOCATION_ID), arenaFloor: 'pit' }), false);
  assert.equal(raisesFoesAt({ ...madeAt(EG_HALL_LOCATION_ID), egBreach: 'a', egCircle: 1 }), false);
  assert.equal(raisesFoesAt(null), false);
});
