// The chance table that turns the foes of a dungeon far from a city into stronger ones (characters/farFoes.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  FAR_CHANCES,
  FAR_FOES,
  FAR_FOES_FROM_LEVEL,
  FAR_FOES_FULL_LEVEL,
  farFoeTurner,
  farPoolOf,
  farShareAt,
  farTermsOf,
  farWavePickers,
  standFarFoes,
} from '../../src/characters/farFoes.js';
import { foeRankOf } from '../../src/characters/foeRank.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { ENEMY_BASICS, isClassEnemyId } from '../../src/characters/enemy/enemyBasics.js';
import { expandEliteEnemies, WATER_SPECIES } from '../../src/characters/dungeonEnemies.js';
import { rollableFoes } from '../../src/characters/foeKin.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { CHAMPION_PER_MILLE, markDungeonChampions } from '../../src/systems/champions.js';
import { pickDungeonElites } from '../../src/systems/eliteFoes.js';
import { installRoomMods } from '../../game-server/src/mods.js';
import { seededRng } from '../../src/systems/wind/wind.js';

installRoomMods();

const { DaedraLord, Dreugh, FrostDaedra, Imp, Lich, Rat, Spriggan } = MOBILE_TYPES;
const { Coven, Crypt, NoDungeon } = DUNGEON_TYPES;
const [COMMON, STRONG, HIGH] = [0, 1, 2];
/** Terms that turn every foe into one of the rank a test asks for. */
const ALWAYS_HIGH = Object.freeze({ strong: 0, high: 1, championPerMille: 70, elites: 0 });
const ALWAYS_STRONG = Object.freeze({ strong: 1, high: 0, championPerMille: 70, elites: 0 });
/** Dice that answer `values` in turn, over and over. */
const diceOf = (...values) => {
  let next = 0;
  return () => values[next++ % values.length];
};
/** A rolled foe of kind `mobileType` at `x` on the floor. */
const foeAt = (mobileType, x, more = {}) => ({ x, y: 0, z: 0, mobileType, fixed: false, reaction: 'hostile', gender: 'female', ...more });
const kindsOf = (records) => records.map((record) => record.mobileType);

test('a grade farther out is never the easier, at any level', () => {
  assert.equal(FAR_CHANCES.length, FAR_GRADE_MAX + 1);
  for (const level of [1, 19, 20, 25, 30, 60])
    for (let grade = 1; grade <= FAR_GRADE_MAX; grade++) {
      const [nearer, farther] = [farTermsOf(grade - 1, level), farTermsOf(grade, level)];
      for (const key of Object.keys(nearer)) assert.ok(farther[key] >= nearer[key], `${key} of grade ${grade} at ${level}`);
    }
  const whole = FAR_CHANCES.map(({ high }) => high);
  assert.ok(whole.every((high, grade) => grade === 0 || high > whole[grade - 1]), 'a high-end foe is likelier at each grade');
});

test('nothing changes under the first level, near a city, or in a grade the table has not', () => {
  const near = { strong: 0, high: 0, championPerMille: CHAMPION_PER_MILLE, elites: 0 };
  assert.deepEqual(farTermsOf(FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL - 1), near);
  assert.deepEqual(farTermsOf(0, 60), near);
  assert.deepEqual(farTermsOf(FAR_GRADE_MAX + 1, 60), near);
  assert.equal(farFoeTurner({ terms: near, dungeonType: Coven }), null);
  const room = [foeAt(Rat, 0)];
  assert.equal(standFarFoes(room, { terms: near, dungeonType: Coven, seed: 1 }), room);
});

test('the chances grow by even steps from the first level to the last', () => {
  assert.equal(farShareAt(FAR_FOES_FROM_LEVEL - 1), 0);
  assert.ok(farShareAt(FAR_FOES_FROM_LEVEL) > 0);
  assert.ok(farShareAt(FAR_FOES_FULL_LEVEL - 1) < 1);
  assert.equal(farShareAt(FAR_FOES_FULL_LEVEL), 1);
  assert.equal(farShareAt(100), 1);
  assert.deepEqual(farTermsOf(FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL), { ...FAR_CHANCES[FAR_GRADE_MAX] });
  const half = farTermsOf(FAR_GRADE_MAX, 25);
  assert.ok(half.high > 0 && half.high < FAR_CHANCES[FAR_GRADE_MAX].high);
  assert.ok(Number.isInteger(half.championPerMille) && Number.isInteger(half.elites));
});

test('a creature\'s rank is its own level\'s, and a class foe is strong', () => {
  assert.deepEqual([Rat, Imp, Spriggan].map(foeRankOf), [COMMON, COMMON, COMMON]);
  assert.deepEqual([Lich, DaedraLord].map(foeRankOf), [HIGH, HIGH]);
  assert.equal(foeRankOf(MOBILE_TYPES.Wraith), STRONG);
  assert.equal(foeRankOf(128), STRONG);
});

test('each dungeon type\'s list holds strong and high-end creatures a dungeon can stand, and no other', () => {
  const rollable = rollableFoes({ underground: true });
  for (const [name, dungeonType] of Object.entries(DUNGEON_TYPES)) {
    if (dungeonType === NoDungeon) continue;
    const list = FAR_FOES[dungeonType];
    assert.ok(list?.length, `${name} has a list`);
    for (const id of list) {
      assert.ok(foeRankOf(id) > COMMON, `${name}: ${ENEMY_BASICS[id]?.name ?? id} is strong`);
      assert.ok(rollable.has(id), `${name}: ${id} stands underground`);
      assert.ok(!isClassEnemyId(id) && !WATER_SPECIES.has(id), `${name}: ${id} walks`);
    }
    for (const rank of [STRONG, HIGH]) assert.ok(list.some((id) => foeRankOf(id) === rank), `${name} has rank ${rank}`);
  }
});

test('a foe turned is one of its rank, of its own family or the dungeon type\'s list', () => {
  const pool = farPoolOf(FrostDaedra, HIGH, Crypt);
  assert.ok(pool.includes(DaedraLord), 'the Daedra\'s own family');
  assert.ok(pool.includes(Lich), 'a crypt\'s own');
  assert.ok(pool.every((id) => foeRankOf(id) === HIGH));
  const turn = farFoeTurner({ terms: ALWAYS_HIGH, dungeonType: Crypt });
  for (let pick = 0; pick < 1; pick += 0.05) assert.ok(pool.includes(turn(FrostDaedra, diceOf(0, pick))));
});

test('a foe already of the rank drawn, or past it, keeps its kind', () => {
  const strong = farFoeTurner({ terms: ALWAYS_STRONG, dungeonType: Crypt });
  assert.equal(strong(Lich, diceOf(0.5)), Lich);
  assert.equal(strong(MOBILE_TYPES.Wraith, diceOf(0.5)), MOBILE_TYPES.Wraith);
  const high = farFoeTurner({ terms: ALWAYS_HIGH, dungeonType: Crypt });
  assert.equal(high(Lich, diceOf(0.5)), Lich);
});

test('the first draw is the rank: the high-end share, then the strong one, then none', () => {
  const turn = farFoeTurner({ terms: { strong: 0.3, high: 0.2, championPerMille: 70, elites: 0 }, dungeonType: Crypt });
  const rankAt = (chance) => foeRankOf(turn(Rat, diceOf(chance, 0.5)));
  assert.deepEqual([0, 0.19, 0.2, 0.49, 0.5, 0.99].map(rankAt), [HIGH, HIGH, STRONG, STRONG, COMMON, COMMON]);
});

test('no foe becomes a kind that stands by it: with all of a rank standing it falls to the next', () => {
  const turn = farFoeTurner({ terms: ALWAYS_HIGH, dungeonType: Crypt });
  const high = farPoolOf(Rat, HIGH, Crypt);
  const [spare] = high;
  assert.equal(turn(Rat, diceOf(0, 0.99), new Set(high.filter((id) => id !== spare))), spare);
  assert.equal(foeRankOf(turn(Rat, diceOf(0, 0.5), new Set(high))), STRONG);
  assert.equal(turn(Rat, diceOf(0, 0.5), new Set([...high, ...farPoolOf(Rat, STRONG, Crypt)])), Rat);
});

test('a room of one kind far out becomes a room of many, in its own order and places', () => {
  const room = [0, 2, 4, 6].map((x) => foeAt(Rat, x));
  const before = structuredClone(room);
  const stood = standFarFoes(room, { terms: ALWAYS_HIGH, dungeonType: Crypt, seed: 7 });
  assert.deepEqual(room, before, 'the records handed in stay as they were');
  assert.equal(new Set(kindsOf(stood)).size, 4, `${kindsOf(stood)}`);
  assert.ok(stood.every((record) => foeRankOf(record.mobileType) === HIGH));
  assert.deepEqual(stood.map(({ x, y, z }) => ({ x, y, z })), room.map(({ x, y, z }) => ({ x, y, z })));
  assert.ok(stood.every((record) => record.gender === 'unspecified'), 'a new kind drops the marker\'s gender');
});

test('every machine turns one dungeon alike, and another dungeon its own way', () => {
  const room = Array.from({ length: 30 }, (_, index) => foeAt(Rat, index * 40));
  const options = { terms: farTermsOf(FAR_GRADE_MAX, 30), dungeonType: Crypt, seed: 7 };
  assert.deepEqual(standFarFoes(room, options), standFarFoes(structuredClone(room), options));
  const drawn = new Set(Array.from({ length: 10 }, (_, seed) => String(kindsOf(standFarFoes(room, { ...options, seed })))));
  assert.equal(drawn.size, 10);
});

test('a foe its block\'s maker placed and a passive one keep their kind; an Elite\'s copies of the placed one may turn', () => {
  const options = { terms: ALWAYS_HIGH, dungeonType: Crypt, seed: 7 };
  const kept = [foeAt(Rat, 0, { fixed: true }), foeAt(Rat, 50, { reaction: 'passive' })];
  assert.deepEqual(standFarFoes(kept, options), kept);
  const copies = standFarFoes(expandEliteEnemies([foeAt(Rat, 0, { fixed: true })], { copies: 3 }), options);
  assert.equal(copies[0].mobileType, Rat);
  assert.ok(copies.slice(1).every((record) => foeRankOf(record.mobileType) === HIGH));
});

test('a swimmer turns into a swimmer or stays as it is', () => {
  const pool = [STRONG, HIGH].flatMap((rank) => farPoolOf(Dreugh, rank, Crypt));
  assert.ok(pool.every((id) => WATER_SPECIES.has(id)), `${pool}`);
  for (const kind of kindsOf(standFarFoes([0, 40, 80].map((x) => foeAt(Dreugh, x)), { terms: ALWAYS_HIGH, dungeonType: Crypt, seed: 7 })))
    assert.ok(WATER_SPECIES.has(kind), `${kind}`);
});

test('over many foes the shares are the table\'s', () => {
  const terms = farTermsOf(FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL);
  const many = Array.from({ length: 4000 }, (_, index) => foeAt(Rat, index * 40));
  const ranks = kindsOf(standFarFoes(many, { terms, dungeonType: Crypt, seed: 11 })).map(foeRankOf);
  const shareOf = (rank) => ranks.filter((each) => each === rank).length / ranks.length;
  assert.ok(Math.abs(shareOf(HIGH) - terms.high) < 0.03, `${shareOf(HIGH)}`);
  assert.ok(Math.abs(shareOf(STRONG) - terms.strong) < 0.03, `${shareOf(STRONG)}`);
});

test('a wave\'s pickers turn its first kind and the kin after it, none twice, and only far out', () => {
  const pickers = { pick: () => Rat, kin: () => () => Rat };
  for (let seed = 1; seed <= 60; seed++) {
    const far = farWavePickers(pickers, () => ({ terms: ALWAYS_HIGH, dungeonType: Crypt }), seededRng(seed));
    const lead = far.pick();
    assert.equal(foeRankOf(lead), HIGH);
    const next = far.kin(lead);
    const wave = [lead, next(), next(), next()];
    assert.equal(new Set(wave).size, 4, `${wave} on seed ${seed}`);
  }
  assert.equal(farWavePickers({ ...pickers, pick: () => -1 }, () => ({ terms: ALWAYS_HIGH, dungeonType: Crypt })).pick(), -1, 'a table with no foe gives none');
  const near = farWavePickers(pickers, () => ({ terms: farTermsOf(0, 60), dungeonType: Crypt }));
  assert.equal(near.pick(), Rat);
  assert.equal(near.kin(Rat)(), Rat);
});

test('the marks take the table\'s terms: more champions, and elites past the dungeon\'s own', () => {
  const room = () => Array.from({ length: 1000 }, (_, index) => foeAt(MOBILE_TYPES.Wraith, index * 40));
  const [usual, more] = [room(), room()];
  const count = markDungeonChampions(usual, 5);
  assert.ok(markDungeonChampions(more, 5, 200) > count * 2);
  assert.ok(usual.every((record, index) => record.champion === undefined || more[index].champion === record.champion), 'the usual ones among them');
  const elitesOf = (records) => records.filter((record) => record.eliteFoe).length;
  const [own, past] = [room(), room()];
  pickDungeonElites(own, 5, { elite: true });
  pickDungeonElites(past, 5, { elite: true, extra: 2 });
  assert.equal(elitesOf(past), elitesOf(own) + 2);
});

test('the waves, the page and the server read the one table, offline none of it', () => {
  const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
  assert.match(read('src/scenes/delve/delveHost.js'), /const farGrade = \(\) => \(online\(\) \? dungeonFarGrade\(location\) : 0\);[^]*terms: farTermsOf\(farGrade\(\), lv\(\)\), dungeonType/);
  const page = read('src/scenes/dungeonContext.js');
  assert.match(page, /const _farGrade = _eliteOnline \? dungeonFarGrade\(dfLocation\) : 0;\s*const _farTerms = farTermsOf\(_farGrade, effectiveLevel\(playerEntity\)\);/);
  assert.match(page, /const _lootPlace = lootPlace\(\{[^\n]* farGrade: _farGrade, [^\n]*\}\);/, 'and its loot is rolled at the same grade');
  assert.match(page, /markDungeonChampions\(enemies, _foesSeed, _farTerms\.championPerMille\)/);
  assert.match(page, /pickDungeonElites\(enemies, [^\n]*extra: _farTerms\.elites \}\)/);
});
