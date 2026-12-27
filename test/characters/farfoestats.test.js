// What makes a strong foe tougher in a dungeon far from a city (characters/farFoeStats.js): its row for its kind, how it
// grows with the grade and the level, how it meets a champion's or an elite's own raise, and the fewest hits.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FAR_STATS, farStatsOf, hitTaken, MARKED_HITS, SLOW_WEAPON_HITS, wearFarStats } from '../../src/characters/farFoeStats.js';
import { EXPANSION_FOES, FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL, foeRankOf } from '../../src/characters/farFoes.js';
import { rollableFoes } from '../../src/characters/foeKin.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { ITEM_GROUPS } from '../../src/characters/equipRules.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { casterDamageScaled } from '../../src/systems/effects.js';
import { foeMarkStrength } from '../../src/systems/foeStrength.js';
import { wearDungeonMarks } from '../../src/systems/dungeon/foeMarks.js';
import { limitsBlowsAt, standInDungeon } from '../../src/systems/dungeon/dungeonFoeStand.js';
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
const weapon = (templateIndex) => ({ group: ITEM_GROUPS.Weapons, templateIndex });

test('every strong foe a dungeon can roll has a row, and no common one', () => {
  const rollable = [...rollableFoes({ underground: true })];
  const strong = rollable.filter((type) => foeRankOf(type) > 0);
  assert.ok(strong.length >= 50, `${strong.length} strong kinds`);
  assert.deepEqual(strong.filter((type) => !FAR_STATS[type]), []);
  assert.deepEqual(Object.keys(FAR_STATS).map(Number).filter((type) => foeRankOf(type) === 0), []);
  for (const type of [...Object.keys(FAR_STATS), ...Object.values(EXPANSION_FOES)]) assert.ok(ENEMY_BASICS[type], `${type} is a foe of this machine`);
  for (const [type, { hits, health, blows }] of Object.entries(FAR_STATS)) assert.ok(hits >= 5 && hits <= 8 && health >= 1 && health <= 1.5 && blows >= 1 && blows <= 2.5, type);
});

test('the raise is whole at the farthest grade and the full level, and grows evenly to it', () => {
  assert.deepEqual(farStatsOf(Mummy, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL), { hits: 8, health: 1.25, blows: 2.5 });
  assert.deepEqual(farStatsOf(Mummy, FAR_GRADE_MAX, 60), { hits: 8, health: 1.25, blows: 2.5 });
  const [one, two] = [1, 2].map((grade) => farStatsOf(Vampire, grade, FAR_FOES_FULL_LEVEL));
  near(one.hits, 3);
  near(two.hits, 5);
  near(one.health, 1 + 0.25 / 3);
  near(farStatsOf(Vampire, FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL).hits, 1 + 6 / 11, 'an eleventh of it at the first level');
});

test('nothing changes near a city, under the first level, or for a common creature', () => {
  assert.equal(farStatsOf(Vampire, 0, 60), null);
  assert.equal(farStatsOf(Vampire, FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL - 1), null);
  assert.equal(farStatsOf(Rat, FAR_GRADE_MAX, 60), null);
  const orc = farFoe(Orc);
  assert.deepEqual(orc, plainFoe(Orc));
  assert.equal(hitTaken(orc, 5000, { kind: 'melee' }), 5000, 'a common foe still falls to one hit');
});

test('a plain foe stands at its row, at full health, and teaches what it taught', () => {
  const mummy = farFoe(Mummy);
  assert.deepEqual([mummy.maxHealth, mummy.health, mummy.damageScale, mummy.fewestHits], [1250, 1250, 2.5, 8]);
  assert.equal(foeMarkStrength(mummy), 1, 'the raise is no mark');
  assert.equal(mummy.maxHealth / mummy.healthMult, 1000, 'and its poise reads its kind\'s own health');
});

test('a champion\'s or an elite\'s own raise counts toward the row: the larger of the two stands, never both', () => {
  for (const record of [{ champion: 0 }, { eliteFoe: true, eliteSeed: 7 }, { elite: true }, { elite: true, eliteFoe: true, eliteSeed: 7 }]) {
    const marked = plainFoe(Mummy);
    wearDungeonMarks(marked, record);
    const foe = farFoe(Mummy, record);
    const said = JSON.stringify(record);
    assert.equal(foe.maxHealth, Math.max(marked.maxHealth, 1250), said);
    near(foe.damageScale, Math.max(marked.damageScale, 2.5), said);
    assert.ok(marked.maxHealth > 1250, `${said}: this mark's health is past the row`);
  }
  // the player's own layer is no mark: it stands over the row whole
  const scaling = { skillGain: 0, healthMult: 2, heroHealth: 2, damageMult: 3, challengeLevels: 0 };
  const scaled = plainFoe(Mummy);
  applyProgressionScaling(scaled, scaling);
  wearFarStats(scaled, Mummy, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL);
  assert.deepEqual([scaled.maxHealth, scaled.damageScale], [2500, 7.5]);
});

test('no fewer hits than its row fell a strong foe, and half as many again fell a champion or an elite', () => {
  const hitsToFell = (foe, hit) => {
    let [health, hits] = [foe.maxHealth, 0];
    while (health > 0) [health, hits] = [health - hitTaken(foe, 1e6, hit), hits + 1];
    return hits;
  };
  assert.equal(hitsToFell(farFoe(Vampire), { kind: 'melee' }), 7);
  assert.equal(hitsToFell(farFoe(Vampire), { kind: 'spell' }), 7);
  assert.equal(hitsToFell(farFoe(Vampire, {}, { grade: 1 }), { kind: 'melee' }), 3);
  assert.equal(hitsToFell(farFoe(Mummy, { champion: 0 }), { kind: 'melee' }), 8 * MARKED_HITS);
  assert.equal(hitsToFell(farFoe(Lich, { eliteFoe: true, eliteSeed: 7 }), { kind: 'melee' }), 6 * MARKED_HITS);
  assert.equal(hitTaken(farFoe(Vampire), 12, { kind: 'melee' }), 12, 'a hit under the limit lands whole');
});

test('a hit with a bow or a two-handed weapon counts as two', () => {
  const foe = farFoe(Mummy);
  const plain = hitTaken(foe, 1e6, { kind: 'melee', weapon: weapon(WEAPONS.Longsword) });
  assert.equal(plain, Math.ceil(1250 / 8));
  for (const slow of [{ kind: 'arrow', weapon: weapon(WEAPONS.Long_Bow) }, { kind: 'arrow' }, { kind: 'melee', weapon: weapon(WEAPONS.Claymore) }, { kind: 'melee', weapon: weapon(WEAPONS.Staff) }])
    assert.equal(hitTaken(foe, 1e6, slow), Math.ceil((1250 * SLOW_WEAPON_HITS) / 8), JSON.stringify(slow));
  for (const quick of [{ kind: 'melee' }, { kind: 'melee', weapon: weapon(WEAPONS.Dagger) }, { kind: 'spell', weapon: weapon(WEAPONS.Claymore) }])
    assert.equal(hitTaken(foe, 1e6, quick), plain, JSON.stringify(quick));
});

test('a kill that is no blow, and a fall, are not limited', () => {
  const foe = farFoe(Vampire);
  assert.equal(hitTaken(foe, 1e6, { kind: 'spell', whole: true }), 1e6);
  assert.equal(hitTaken(foe, 1e6, { kind: 'melee', blow: false }), 1e6);
  assert.equal(hitTaken(null, 9), 9);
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
  assert.deepEqual([stoodOf({}).fewestHits, stoodOf({}).blowsLimited], [7, true]);
  for (const record of [{ level: 12 }, { allied: true }, { ally: true }]) assert.deepEqual([stoodOf(record).fewestHits, stoodOf(record).maxHealth], [undefined, 1000], JSON.stringify(record));
  assert.equal(stoodOf({}, { farGrade: 0 }).blowsLimited, true, 'near a city its hits are limited all the same');
  assert.deepEqual(stoodOf({}, { location: { ...CRYPT, building: true } }), plainFoe(Vampire), 'and in a place that is no dungeon nothing is');
});

test('a dungeon limits its foes\' hits: a building, a hall of Cyrodiil, the arena\'s sand and a level made for a gate do not', () => {
  assert.equal(limitsBlowsAt(CRYPT), true);
  assert.equal(limitsBlowsAt({ ...CRYPT, building: true }), false);
  assert.equal(limitsBlowsAt({ field: true, mapTableData: {} }), false);
  assert.equal(limitsBlowsAt({ ...CRYPT, wildHall: { ring: 4, key: '1,2' } }), false);
  const madeAt = (locationId) => ({ ...CRYPT, dungeon: { recordElement: { header: { locationId } } } });
  assert.equal(limitsBlowsAt(madeAt(1234)), true);
  assert.equal(limitsBlowsAt({ ...madeAt(ARENA_FLOOR_LOCATION_ID), arenaFloor: 'pit' }), false);
  assert.equal(limitsBlowsAt({ ...madeAt(EG_HALL_LOCATION_ID), egBreach: 'a', egCircle: 1 }), false);
  assert.equal(limitsBlowsAt(null), false);
});
