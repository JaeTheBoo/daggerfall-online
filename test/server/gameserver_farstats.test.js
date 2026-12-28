// A strong foe far from a city on the game server (game-server/src/foes.js _build, _landBlow; seatVitals.js harm;
// seatMagic.js land): its roster stands at the rows its page's build wears, a player's hit lands whole on one, and a
// foe's own hit lands whole on a seat, however much of its health that is.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room as walledRoom, caster } from './spellRoom.mjs';
import { bayDungeonOf, spawnPastTheBayOf } from './farRooms.mjs';
import { RoomFoes } from '../../game-server/src/foes.js';
import { BALANCE_LINE, noteSeatDied } from '../../game-server/src/balanceLog.js';
import { farStatsOf } from '../../src/characters/farFoeStats.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL } from '../../src/characters/farFoes.js';
import { foeRankOf } from '../../src/characters/foeRank.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { isChampionFoe, isEliteFoe, refusesInstantDeath } from '../../src/systems/eliteFoes.js';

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
    for (const foe of strong) {
      const { blows } = farStatsOf(foe.t, FAR_GRADE_MAX, playerLevel);
      // a mark's own blows count toward the row, so a marked foe is raised by what they leave of it
      if (isMarked(foe)) assert.ok(foe.entity.farBlows >= 1 && foe.entity.farBlows <= blows, `a marked ${foe.t}`);
      else assert.equal(foe.entity.farBlows, blows, `a ${foe.t}`);
      assert.equal(refusesInstantDeath(foe.entity, { kind: 'spell', whole: true }), true, `a ${foe.t} takes no instant death`);
    }
    for (const foe of room.foes) {
      assert.equal(foe.entity.health, foe.entity.maxHealth);
      if (foeRankOf(foe.t) === 0) assert.equal(foe.entity.farBlows, undefined, `a common ${foe.t}`);
    }
  }
}

test('far from a city in the Bay each strong foe stands at its row, and no other foe does', { skip }, async () => {
  await standsAtTheRows(bayDungeonOf(FAR_GRADE_MAX));
});

test('far past the Bay the same holds of a spawned dungeon', { skip }, async () => {
  await standsAtTheRows(await spawnPastTheBayOf(FAR_GRADE_MAX));
});

test('under the first level and near a city no foe is tougher', { skip }, async () => {
  for (const [grade, playerLevel] of [[FAR_GRADE_MAX, FAR_FOES_FROM_LEVEL - 1], [0, FAR_FOES_FULL_LEVEL]]) {
    const { room } = await stoodRoom(bayDungeonOf(grade), playerLevel);
    assert.ok(room.foes.every((foe) => foe.entity.farBlows === undefined), `grade ${grade} at ${playerLevel}`);
  }
});

test('a player\'s hit lands whole on a strong foe, however much of its health that is, and the log says no step took from it', { skip }, async () => {
  const { room, balance } = await stoodRoom(bayDungeonOf(FAR_GRADE_MAX), FAR_FOES_FULL_LEVEL);
  const { seat } = countedSeat(room, FAR_FOES_FULL_LEVEL);
  const plain = room.foes.filter((each) => foeRankOf(each.t) > 0 && !isMarked(each));
  const hits = [{ kind: 'melee', weapon: null }, { kind: 'arrow', weapon: null }, { kind: 'spell', weapon: null }];
  for (const [index, how] of hits.entries()) {
    const foe = plain[index];
    const allButOne = foe.entity.maxHealth - 1;
    assert.equal(room._land(foe, seat, allButOne, 1000, how), allButOne, how.kind);
    assert.equal(foe.entity.health, 1, how.kind);
    assert.equal(room._land(foe, seat, 1e6, 1100, how), 1e6, `${how.kind}, past what it has left`);
    assert.equal(foe.dead, true);
  }
  const kills = balance().filter((line) => line.kind === 'kill');
  assert.equal(kills.length, hits.length);
  for (const kill of kills) for (const tally of kill.taken) assert.deepEqual(tally.steps, {}, tally.how);
});

test('a foe called to a rest far from a city stands as the others do', { skip }, async () => {
  const { room } = await stoodRoom(bayDungeonOf(FAR_GRADE_MAX), FAR_FOES_FULL_LEVEL);
  const strong = room.foes.find((foe) => foeRankOf(foe.t) > 0);
  const called = await room._build({ mobileType: strong.t, gender: 'unspecified', x: 0, y: 0, z: 0, encounter: true }, FAR_FOES_FULL_LEVEL);
  assert.equal(called.entity.farBlows, farStatsOf(strong.t, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL).blows);
});

test('a dungeon foe\'s blow and arrow land whole on a strong seat, and its death says no step took from them', { skip }, async () => {
  const { room, balance } = await stoodRoom(bayDungeonOf(0), FAR_FOES_FULL_LEVEL);
  const foe = room.foes[0];
  foe.entity.damageScale = 1;
  const { seat, count } = countedSeat(room, FAR_FOES_FULL_LEVEL);
  room.vitals.harm(seat, foe, 300, 0, { k: 'melee' });
  assert.equal(count.hp, 100, 'three quarters of its health at once');
  room.vitals.harm(seat, foe, 300, 0, { k: 'arrow' });
  assert.ok(count.hp <= 0, 'and an arrow past what was left fells it');
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 400 }, 0);
  const death = balance().find((line) => line.kind === 'death');
  assert.deepEqual(death.blows.map((blow) => [blow.rolled, blow.landed, blow.steps ?? {}]), [[300, 300, {}], [300, 300, {}]]);
});

test('a foe\'s spell the server lands lands whole too, and its frame says what it took', { skip }, async () => {
  const { foes, used: [foe], book } = await walledRoom([[1.2, 0, 0]]);
  foes.spells.landsOnSeats();
  foes.nowMs = 1000;
  foe.entity.damageScale = 100;
  foes.rolls = () => 0.99;
  const { seat, count } = countedSeat(foes, FAR_FOES_FROM_LEVEL);
  foes.spells._harm(seat, foe, book.get(SHOCK));
  assert.ok(seat.sent.at(-1).dmg > 400, 'more than its whole health');
  assert.equal(count.hp, 1, 'and a full count keeps 1');
});
