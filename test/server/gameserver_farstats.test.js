// A strong foe far from a city on the game server (game-server/src/foes.js _build, _landBlow; seatVitals.js harm;
// seatMagic.js land): its roster stands at the rows its page's build wears, a hit takes no more than its share of one,
// and no hit of a dungeon's foe takes more than its limit from a seat.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room as walledRoom, caster } from './spellRoom.mjs';
import { bayDungeonOf, spawnPastTheBayOf } from './farRooms.mjs';
import { RoomFoes } from '../../game-server/src/foes.js';
import { BALANCE_LINE, noteSeatDied } from '../../game-server/src/balanceLog.js';
import { farStatsOf, MARKED_HITS } from '../../src/characters/farFoeStats.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL, foeRankOf } from '../../src/characters/farFoes.js';
import { BLOW_LIMIT_SHARE } from '../../src/combat/foeBlowLimit.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { isChampionFoe, isEliteFoe } from '../../src/systems/eliteFoes.js';

const SHOCK = 8;
/** A room of `level` stood for a player of `playerLevel`, and its log lines. */
async function stoodRoom(level, playerLevel) {
  const lines = [];
  const room = new RoomFoes({ level, log: (line) => lines.push(String(line)) });
  await room.stand(playerLevel);
  return { room, balance: () => lines.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length))) };
}
const isMarked = (foe) => isEliteFoe(foe.entity) || isChampionFoe(foe.entity);
/** A seat on its record's sheet that the room counts, at `level` with `health` health. */
function countedSeat(room, level, health = 400) {
  const seat = caster([0, 0, 0], []);
  Object.assign(seat, { level, sheetFrom: 'record' });
  Object.assign(seat.sheet, { level, maxHealth: health, health });
  return { seat, count: room.vitals.ledger(seat, room.nowMs) };
}

/** What holds of the foes of a dungeon at the farthest grade, whichever ground it stands on. */
async function standsAtTheRows(level) {
  for (const playerLevel of [FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL]) {
    const { room } = await stoodRoom(level, playerLevel);
    const strong = room.foes.filter((foe) => foeRankOf(foe.t) > 0);
    assert.ok(strong.length > 0);
    for (const foe of strong) assert.equal(foe.entity.fewestHits, farStatsOf(foe.t, FAR_GRADE_MAX, playerLevel).hits * (isMarked(foe) ? MARKED_HITS : 1), `a ${foe.t}`);
    for (const foe of room.foes) {
      assert.equal(foe.entity.blowsLimited, true);
      assert.equal(foe.entity.health, foe.entity.maxHealth);
      if (foeRankOf(foe.t) === 0) assert.equal(foe.entity.fewestHits, undefined, `a common ${foe.t}`);
    }
  }
}

test('far from a city in the Bay each strong foe stands at its row, its marked ones at more hits, and no other foe does', { skip }, async () => {
  await standsAtTheRows(bayDungeonOf(FAR_GRADE_MAX));
});

test('far past the Bay the same holds of a spawned dungeon', { skip }, async () => {
  await standsAtTheRows(await spawnPastTheBayOf(FAR_GRADE_MAX));
});

test('under the first level and near a city no foe is tougher, and its hits are limited all the same', { skip }, async () => {
  for (const [grade, playerLevel] of [[FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL - 1], [0, FAR_FOES_FULL_LEVEL]]) {
    const { room } = await stoodRoom(bayDungeonOf(grade), playerLevel);
    assert.ok(room.foes.every((foe) => foe.entity.fewestHits === undefined && foe.entity.blowsLimited === true), `grade ${grade} at ${playerLevel}`);
  }
});

test('one hit takes its share of a strong foe and no more, the log says what it lost, and a fall is no hit', { skip }, async () => {
  const { room, balance } = await stoodRoom(bayDungeonOf(FAR_GRADE_MAX), FAR_FOES_FULL_LEVEL);
  const foe = room.foes.find((each) => foeRankOf(each.t) > 0 && !isMarked(each));
  const { maxHealth, fewestHits } = foe.entity;
  const { seat } = countedSeat(room, FAR_FOES_FULL_LEVEL);
  const share = Math.ceil(maxHealth / fewestHits);
  assert.equal(room._land(foe, seat, 1e6, 1000, { kind: 'melee', weapon: null }), share);
  assert.equal(foe.entity.health, maxHealth - share);
  assert.equal(room._land(foe, seat, 1e6, 1100, { kind: 'spell', weapon: null }), share, 'a spell\'s hit too');
  assert.equal(room._land(foe, null, 1e6, 1200, { kind: 'melee', weapon: null }), 1e6, 'a fall, nobody\'s blow');
  assert.equal(foe.dead, true);
  const kill = balance().find((line) => line.kind === 'kill');
  assert.equal(kill.foe.fewestHits, Math.round(fewestHits * 100) / 100);
  assert.equal(kill.taken.find((tally) => tally.how === 'melee').steps.fewestHits, share - 1e6);
});

test('a foe called to a rest far from a city stands as the others do', { skip }, async () => {
  const { room } = await stoodRoom(bayDungeonOf(FAR_GRADE_MAX), FAR_FOES_FULL_LEVEL);
  const strong = room.foes.find((foe) => foeRankOf(foe.t) > 0);
  const called = await room._build({ mobileType: strong.t, gender: 'unspecified', x: 0, y: 0, z: 0, encounter: true }, FAR_FOES_FULL_LEVEL);
  assert.equal(called.entity.fewestHits, farStatsOf(strong.t, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL).hits);
});

test('no blow of a dungeon\'s foe takes more than its limit from a strong seat, and the seat\'s death says it', { skip }, async () => {
  const { room, balance } = await stoodRoom(bayDungeonOf(0), FAR_FOES_FULL_LEVEL);
  const foe = room.foes[0];
  foe.entity.damageScale = 1;
  const { seat, count } = countedSeat(room, FAR_FOES_FROM_LEVEL);
  room.vitals.harm(seat, foe, 1000, 0, { k: 'melee' });
  assert.equal(count.hp, 400 - 400 * BLOW_LIMIT_SHARE);
  room.vitals.harm(seat, foe, 1000, 0, { k: 'arrow' });
  assert.equal(count.hp, 400 - 2 * 400 * BLOW_LIMIT_SHARE, 'an arrow too');
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 400 }, 0);
  const death = balance().find((line) => line.kind === 'death');
  assert.deepEqual(death.blows.map((blow) => [blow.steps.blowLimit, blow.steps.foeScale]), Array(2).fill([400 * BLOW_LIMIT_SHARE - 1000, undefined]));
  const friend = countedSeat(room, FAR_FOES_FROM_LEVEL - 1);
  room.vitals.harm(friend.seat, foe, 1000, 0, { k: 'melee' });
  assert.equal(friend.count.hp, 400 - 400 * BLOW_LIMIT_SHARE, 'a weak friend in a dungeon stood for a strong player is held by it too');
  const { room: weakRoom } = await stoodRoom(bayDungeonOf(0), FAR_FOES_FROM_LEVEL - 1);
  weakRoom.foes[0].entity.damageScale = 1;
  const weak = countedSeat(weakRoom, FAR_FOES_FROM_LEVEL - 1);
  weakRoom.vitals.harm(weak.seat, weakRoom.foes[0], 1000, 0, { k: 'melee' });
  assert.equal(weak.count.hp, 1, 'under the level only a full count is spared');
});

test('a foe\'s spell the server lands takes no more either, and its frame says what it took', { skip }, async () => {
  const { foes, used: [foe], book } = await walledRoom([[1.2, 0, 0]]);
  foes.spells.landsOnSeats();
  foes.nowMs = 1000;
  foe.entity.damageScale = 100;
  foes.rolls = () => 0.99;
  const { seat, count } = countedSeat(foes, FAR_FOES_FROM_LEVEL);
  foes.spells._harm(seat, foe, book.get(SHOCK));
  assert.equal(seat.sent.at(-1).dmg, 400 * BLOW_LIMIT_SHARE);
  assert.equal(count.hp, 400 - 400 * BLOW_LIMIT_SHARE);
});
