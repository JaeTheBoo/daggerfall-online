// A player's own copy of a dungeon on the game server: its foes rolled for the player and the day, and as strong as the
// largest group that was in it that day (game-server/src/groupStand.js, foes.js, loot.js, seatEvents.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip, game, bayDungeonOf, spawnPastTheBayOf } from './farRooms.mjs';
import { RoomFoes } from '../../game-server/src/foes.js';
import { Room } from '../../game-server/src/rooms.js';
import { RoomGroup } from '../../game-server/src/groupStand.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { BALANCE_LINE } from '../../game-server/src/balanceLog.js';
import { keepRoom } from '../../game-server/src/roomKeep.js';
import { carryIn, carryOut, openSeatEvents } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { farTermsOf, standLayoutFoes } from '../../src/characters/farFoes.js';
import { foeRosterSeed } from '../../src/systems/dungeon/foeRoster.js';
import { CASTLE_MAP_IDS, instanceRoomOf } from '../../src/net/instanceRoom.js';
import { roomBaseLevel } from '../../src/systems/roomLoot.js';
import { partyToughness } from '../../src/systems/party/partyScale.js';
import { keepGroupSize } from '../../src/systems/party/groupStand.js';
import { DUNGEON_DAY_MS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { packedAsPage } from './pageLayout.mjs';

const [ANN, BEN] = [{ owner: '0123456789abcdef', epoch: '01234567' }, { owner: 'fedcba9876543210', epoch: '89abcdef' }];
const CRYPT = 'dungeon:m12345678';
const DAY = 20813;

/** A seat of `account` whose party, by the relay's word, is `kin`, on the carries `groups` it came with. */
function seatOf(account, kin = [], groups = undefined) {
  const seat = { account, name: account, ci: `r${account.padEnd(20, '0')}`, level: 30, sheet: stockSheet(), sheetFrom: 'record' };
  openSeatEvents(seat, () => {}, null);
  seat.events.kin = new Set(kin);
  if (groups) seat.events.carry.groups = groups;
  return seat;
}
const roomOf = (...seats) => new Map(seats.map((seat) => [seat.account, seat]));
const foeOf = (record = {}, more = {}) => ({ src: record, maxSent: true, entity: { maxHealth: 100, health: 100, ...more } });
/** A room's foes with nothing read from the game's files, in the room `roomKey`. */
function plainRoom(roomKey, { foes = [foeOf()], day = DAY } = {}) {
  const lines = [];
  const room = { key: 'dungeon:1', level: { roomKey, dungeon: { blocks: [{}] } }, foes, rest: { byId: new Map() }, rosterDay: day, playerLevel: 30, farGrade: 0, owed: false, log: (line) => lines.push(line) };
  room.group = new RoomGroup(room);
  return { room, group: room.group, balance: () => lines.map((line) => JSON.parse(line.slice(BALANCE_LINE.length))) };
}
const ANNS = instanceRoomOf(CRYPT, ANN);

test('the room stands for the party members in it, each foe with it, and every page is told at once', () => {
  const { room, group, balance } = plainRoom(ANNS);
  const [ann, ben, cat] = [seatOf('ann', ['ben', 'cat', 'dan']), seatOf('ben', ['ann']), seatOf('cat', ['ann'])];
  group.read(roomOf(ann));
  assert.deepEqual([group.size, room.foes[0].entity.maxHealth, room.owed], [1, 100, false], 'a party elsewhere counts for nothing');
  assert.deepEqual(group.words(), {}, 'and a group of one is not said');
  group.read(roomOf(ann, ben, cat));
  assert.equal(group.size, 3);
  assert.deepEqual([room.foes[0].entity.maxHealth, room.foes[0].maxSent, room.owed], [100 * partyToughness(3), false, true]);
  assert.deepEqual(group.words(), { gz: 3 });
  assert.deepEqual(balance().map((line) => [line.kind, line.group, line.level]), [['group', 3, 30]]);
});

test('the room\'s own step reads the party, once a second', () => {
  const { room: foes, group } = plainRoom(ANNS);
  const room = new Room(ANNS);
  room.foes = foes;
  room.stepFoes = () => {};
  room.players = roomOf(seatOf('ann', ['ben']));
  room.step(1000);
  assert.equal(group.size, 1);
  room.players = roomOf(seatOf('ann', ['ben']), seatOf('ben', ['ann']));
  room.step(1050);
  assert.equal(group.size, 1);
  room.step(2000);
  assert.equal(group.size, 2);
});

test('a visitor who shares nobody\'s party counts for nothing, and carries nothing', () => {
  const { group } = plainRoom(ANNS);
  const [ann, ben, staff] = [seatOf('ann', ['ben']), seatOf('ben', ['ann']), seatOf('mod', ['eve'])];
  group.read(roomOf(ann, ben, staff));
  assert.equal(group.size, 2);
  assert.equal(staff.events.carry.groups, undefined);
});

test('the group holds for each of them all day, together or apart, and not for the next day or another dungeon', () => {
  const together = plainRoom(ANNS).group;
  const [ann, ben] = [seatOf('ann', ['ben']), seatOf('ben', ['ann'])];
  together.read(roomOf(ann, ben));
  together.read(roomOf(ann));
  assert.equal(together.size, 2, 'one leaves, and it stays as hard');
  for (const [seat, instance] of [[ann, ANN], [ben, BEN]]) {
    const groups = carryIn(structuredClone(carryOut(seat.events.carry))).groups;
    const alone = (roomKey, day = DAY) => {
      const { group, room } = plainRoom(roomKey, { day });
      group.join(seatOf(seat.account, [], groups));
      return [group.size, room.foes[0].entity.maxHealth];
    };
    assert.deepEqual(alone(instanceRoomOf(CRYPT, instance)), [2, 150], `${seat.account} comes back alone, in a copy of their own`);
    assert.deepEqual(alone(instanceRoomOf(`${CRYPT}.s`, instance)), [2, 150], 'at any layout of it');
    assert.deepEqual(alone(instanceRoomOf(CRYPT, instance), DAY + 1), [1, 100]);
    assert.deepEqual(alone(instanceRoomOf('dungeon:m999', instance)), [1, 100]);
  }
});

test('a character who met it with a larger group brings that size to the next group too', () => {
  const { group } = plainRoom(ANNS);
  const [ann, ben] = [seatOf('ann', ['ben'], keepGroupSize(null, CRYPT, DAY, 5)), seatOf('ben', ['ann'])];
  group.join(ann);
  group.read(roomOf(ann, ben));
  assert.equal(group.size, 5);
  assert.deepEqual(ben.events.carry.groups, { [CRYPT]: [DAY, 5] });
});

test('a room all share, a castle, a building and the open world stand for nobody\'s group', () => {
  const pair = () => roomOf(seatOf('ann', ['ben']), seatOf('ben', ['ann']));
  for (const roomKey of [CRYPT, `dungeon:m${CASTLE_MAP_IDS[0]}.i${ANN.owner}.${ANN.epoch}`]) {
    const { group, room } = plainRoom(roomKey);
    group.read(pair());
    assert.deepEqual([group.size, room.foes[0].entity.maxHealth], [1, 100], roomKey);
  }
  const house = new RoomGroup({ level: { roomKey: instanceRoomOf('interior:m5.7', ANN), dungeon: null } });
  assert.equal(house.place, null);
  assert.deepEqual(house.words(), {});
});

test('an ally, a foe whose record names its level and a staff event\'s boss keep their own strength', () => {
  const foes = [foeOf({ ally: true }), foeOf({ allied: true }), foeOf({}, { team: 'PlayerAlly' }), foeOf({ level: 5 }), foeOf({}, { staffBoss: 'x' }), foeOf()];
  const { group } = plainRoom(ANNS, { foes });
  group.raise(2);
  assert.deepEqual(foes.map((foe) => foe.entity.maxHealth), [100, 100, 100, 100, 100, 150]);
});

// ---- on the game's own files

const at = (day) => () => day * DUNGEON_DAY_MS + 1000;
/** A room of `instance`'s own copy of the dungeon `level` was built for, stood at `playerLevel` on `day`. */
async function stoodCopy(level, instance, { day = DAY, playerLevel = 30, seat = null, kept = null } = {}) {
  const own = dungeonLevel(game(), instanceRoomOf(level.roomKey, instance), undefined, { reach: 'all' });
  const room = new RoomFoes({ level: own, kept });
  room.wallMs = at(day);
  await room.stand(playerLevel, seat);
  return room;
}
const kindsOf = (room) => room.foes.map((foe) => foe.t);

test('each player\'s copy has a roll of its own for the day, the Bay\'s and past it, and a shared room the dungeon\'s own', { skip }, async () => {
  for (const level of [bayDungeonOf(3), await spawnPastTheBayOf(3)]) {
    const ann = kindsOf(await stoodCopy(level, ANN));
    assert.deepEqual(kindsOf(await stoodCopy(level, ANN)), ann, 'the same all day');
    assert.notDeepEqual(kindsOf(await stoodCopy(level, BEN)), ann, 'another player\'s');
    assert.notDeepEqual(kindsOf(await stoodCopy(level, ANN, { day: DAY + 1 })), ann, 'the next day\'s');
    const shared = [DAY, DAY + 1].map(async (day) => {
      const room = new RoomFoes({ level });
      room.wallMs = at(day);
      await room.stand(30);
      return kindsOf(room);
    });
    assert.deepEqual(await shared[0], await shared[1]);
  }
});

test('a copy stands the list its page draws, by the same seed', { skip }, async () => {
  for (const grade of [0, 3]) {
    const level = bayDungeonOf(grade);
    const room = await stoodCopy(level, ANN);
    const { location, dungeon } = room.level;
    const seed = foeRosterSeed(location, { owner: ANN.owner, day: DAY });
    const { dungeonType } = location.mapTableData;
    const blocks = dungeon.blocks.map((block) => ({ markers: block.layout.markers, waterLevel: block.layout.waterLevel, originX: block.originX, originZ: block.originZ }));
    const laid = collectDungeonEnemies(blocks, { ...dungeonPlace(location, seed), dungeonType, playerLevel: 30, alternate: false });
    const page = packedAsPage(standLayoutFoes(laid, { level: 30, terms: farTermsOf(grade, 30), dungeonType, seed }), level, 30, seed);
    assert.deepEqual(
      room.foes.map((foe) => foe.t),
      page.map((record) => record.mobileType),
    );
  }
});

test('a copy kept past midnight stands again as it was, its dead among them', { skip }, async () => {
  const level = bayDungeonOf(3);
  const room = await stoodCopy(level, ANN);
  room._land(room.foes[4], null, 1e9, 1000, { kind: 'melee', weapon: null });
  const kept = structuredClone(keepRoom(room));
  assert.equal(kept.day, DAY);
  const again = await stoodCopy(level, ANN, { day: DAY + 1, kept });
  assert.deepEqual(kindsOf(again), kindsOf(room));
  assert.equal(again.foes[4].dead, true);
  const old = await stoodCopy(level, ANN, { kept: { ...kept, day: undefined, dead: [] } });
  assert.deepEqual([old.rosterDay, old.rosterSeed], [null, old.place.locationId], 'a keep written before the days stands the dungeon\'s own foes');
});

test('a foe built, risen or called while the room stands for a group stands for it, and strikes as hard', { skip }, async () => {
  const level = bayDungeonOf(0);
  const alone = await stoodCopy(level, ANN);
  const seat = seatOf('ann', [], keepGroupSize(null, `dungeon:m${level.location.mapTableData.mapId}`, DAY, 4));
  const room = await stoodCopy(level, ANN, { seat });
  assert.deepEqual(kindsOf(room), kindsOf(alone));
  assert.ok(room.foes.every((foe) => foe.entity.groupSize === 4 && foe.entity.health === foe.entity.maxHealth));
  const called = await room._build({ mobileType: room.foes[0].t, gender: 'unspecified', x: 0, y: 0, z: 0, encounter: true }, 30);
  assert.equal(called.entity.groupSize, 4);
  const frame = room.frame(1000, true);
  assert.equal(frame.gz, 4);
  assert.equal(frame.f[0].k, room.foes[0].entity.maxHealth);
  room.nowMs = 1000;
  const i = 0;
  room._land(room.foes[i], null, 1e9, 1000, { kind: 'melee', weapon: null });
  room._rise(i);
  for (let turn = 0; turn < 200 && room.foes[i].dead; turn++) await new Promise((resolve) => setTimeout(resolve, 5));
  assert.deepEqual([room.foes[i].dead, room.foes[i].entity.groupSize], [false, 4]);
});

test('a copy pays no more than the level its foes stand at, and a shared room by its players', { skip }, async () => {
  const level = bayDungeonOf(3);
  const room = await stoodCopy(level, ANN, { playerLevel: 8 });
  room.loot.players = roomOf(seatOf('ann'), seatOf('ben'));
  assert.equal(room.loot.level(), roomBaseLevel(8));
  const strong = await stoodCopy(level, ANN, { playerLevel: 40 });
  strong.loot.players = roomOf({ ...seatOf('ann'), level: 40 }, { ...seatOf('ben'), level: 8 });
  assert.equal(strong.loot.level(), roomBaseLevel(40, [8]), 'and no more than its players\' own level');
  const shared = new RoomFoes({ level });
  await shared.stand(8);
  shared.loot.players = roomOf(seatOf('ann'));
  assert.equal(shared.loot.level(), roomBaseLevel(30));
});
