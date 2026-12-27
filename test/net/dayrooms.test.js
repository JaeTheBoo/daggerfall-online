// A rerolled dungeon's day in its room key (src/net/instanceRoom.js dungeonDayTag, src/net/online.js roomKeyFor): each
// day's layout is a room of its own, `.d<day>` after the size and curated tags and before an instance's. The relay
// admits it as a world room and gives it to the game server for a dungeon drawn again each day alone
// (server/src/gsDungeons.js). What a page keeps of a place is kept per day too: the held map, the remains, the door's
// site and a party ping's place.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonDayTag, dungeonRoomDayOf, instanceRoomOf, instancePlaceOf, dungeonBaseWhole } from '../../src/net/instanceRoom.js';
import { isWorldRoom } from '../../src/net/wire.js';
import { isRerollingId } from '../../src/net/madeDungeonIds.js';
import { gsDungeonRoom, gsWholeRoom, gsInstanceRoom, gsRunsLayout } from '../../server/src/gsDungeons.js';
import { rolledDayOf } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { worldLaneMapId, SPAWN_WORLD_LANE } from '../../src/world/worldWide/worldLanes.js';
import { automapKeyOf } from '../../src/systems/automap/automap.js';
import { pingPlace, placeOk } from '../../src/systems/party/partyPing.js';
import { remainsWholeAt } from '../../src/systems/instancePlaces.js';
import { dungeonSite } from '../../src/scenes/instanceDoor.js';

const LAIR_ID = lairPlaceId(4242);
const SPAWN_ID = worldLaneMapId(SPAWN_WORLD_LANE, 1500, 40);
/** Privateer's Hold: a MAPS.BSA dungeon, never drawn again. */
const BAY_ID = 187853213;
const DAY = 20437;
const INSTANCE = Object.freeze({ owner: 'a1'.repeat(8), epoch: 'b2'.repeat(4) });
const GS_ENV = Object.freeze({ GAME_SERVER_FOES: 'wss://gs.example.test' });
const LAIR_ROLL = Object.freeze({ kind: 0, dungeonType: 4, size: 'medium', richness: 'normal', layoutSeed: 7, nameSeed: 9 });

/** A lair past the Bay as its page holds it: laid from `dayRoll` (`{ day, roll }`), or the map id's own layout. */
const lairLocation = (dayRoll = null) => ({
  name: 'The Ruins of Aldmoor',
  regionIndex: 40,
  mapTableData: { mapId: LAIR_ID },
  country: { dungeon: true, cell: 4242, ...(dayRoll ? { dayRoll } : {}) },
});

test('day rooms: the tag is a day after 1 January 1970 below a million, and nothing else', () => {
  assert.deepEqual([1, DAY, 999_999].map(dungeonDayTag), ['.d1', `.d${DAY}`, '.d999999']);
  for (const bad of [0, -1, 1.5, 1_000_000, null, undefined, String(DAY), Number.NaN]) assert.equal(dungeonDayTag(bad), '', String(bad));
});

test("day rooms: a day's room is the dungeon's room with its day after the size and the curated block, an instance's tag after both", () => {
  const key = (fields) => roomKeyFor({ mode: 'dungeon', mapId: LAIR_ID, ...fields });
  assert.equal(key({ size: 'full', day: DAY }), `dungeon:m${LAIR_ID}.d${DAY}`);
  assert.equal(key({ size: 'medium', day: DAY }), `dungeon:m${LAIR_ID}.m.d${DAY}`);
  assert.equal(key({ size: 'small' }), `dungeon:m${LAIR_ID}.s`, 'no day: the map id layout, as before');
  assert.equal(key({ size: 'full', day: DAY, instance: INSTANCE }), `dungeon:m${LAIR_ID}.d${DAY}.i${INSTANCE.owner}.${INSTANCE.epoch}`);
  assert.equal(roomKeyFor({ mode: 'dungeon', mapId: 0, regionIndex: 3, locationName: 'Aldmoor', day: DAY }), 'dungeon:3.Aldmoor', 'a place with no map id has no day');
  for (const [room, day] of [[key({ size: 'medium', day: DAY }), DAY], [key({ size: 'full', day: DAY, instance: INSTANCE }), DAY], [key({ size: 'medium' }), null], ['interior:m5.7', null], [null, null]])
    assert.equal(dungeonRoomDayOf(room), day, String(room));
});

test("day rooms: a day's room is its place's (the day is no layout tag), and the relay admits it in its tags' order alone", () => {
  assert.equal(instancePlaceOf(`dungeon:m${LAIR_ID}.m.d${DAY}`), `dungeon:m${LAIR_ID}`);
  assert.equal(dungeonBaseWhole(`dungeon:m${LAIR_ID}.d${DAY}`), true, 'a whole day room is the dungeon whole');
  assert.equal(dungeonBaseWhole(`dungeon:m${LAIR_ID}.m.d${DAY}`), false);
  for (const room of [`dungeon:m${LAIR_ID}.d${DAY}`, `dungeon:m${LAIR_ID}.s.d${DAY}`, `dungeon:m${LAIR_ID}.m.c4.d${DAY}`, instanceRoomOf(`dungeon:m${LAIR_ID}.m.d${DAY}`, INSTANCE)])
    assert.equal(isWorldRoom(room), true, room);
  for (const room of [`dungeon:m${LAIR_ID}.d0`, `dungeon:m${LAIR_ID}.d01`, `dungeon:m${LAIR_ID}.d1000000`, `dungeon:m${LAIR_ID}.d${DAY}.m`, `dungeon:m${LAIR_ID}.d${DAY}.c4`])
    assert.equal(isWorldRoom(room), false, room);
});

test("day rooms: the relay gives the game server a day's room of a dungeon drawn again each day, never a Bay dungeon's", () => {
  assert.deepEqual([LAIR_ID, SPAWN_ID, BAY_ID].map(isRerollingId), [true, true, false]);
  for (const room of [`dungeon:m${LAIR_ID}.d${DAY}`, `dungeon:m${LAIR_ID}.m.d${DAY}`, `dungeon:m${SPAWN_ID}.s.d${DAY}`]) {
    assert.equal(gsDungeonRoom(room), true, room);
    assert.equal(gsRunsLayout(GS_ENV, room), true, room);
    assert.equal(gsRunsLayout(GS_ENV, instanceRoomOf(room, INSTANCE)), true, `an instance of ${room}`);
  }
  for (const room of [`dungeon:m${BAY_ID}.d${DAY}`, `dungeon:m${BAY_ID}.m.d${DAY}`]) {
    assert.equal(gsDungeonRoom(room), false, room);
    assert.equal(gsRunsLayout({ ...GS_ENV, GS_REACH: 'all' }, room), false, room);
  }
  assert.deepEqual([gsWholeRoom(`dungeon:m${LAIR_ID}.d${DAY}`), gsWholeRoom(`dungeon:m${BAY_ID}.d${DAY}`), gsWholeRoom(`dungeon:m${BAY_ID}`)], [true, false, true]);
  assert.equal(gsInstanceRoom(instanceRoomOf(`dungeon:m${LAIR_ID}.d${DAY}`, INSTANCE)), true);
  assert.equal(gsInstanceRoom(`dungeon:m${BAY_ID}.d${DAY}.i${INSTANCE.owner}.${INSTANCE.epoch}`), false);
});

test("day rooms: a lair's day is the one its roll was laid for, and a day with no roll (the map id's own layout) is none", () => {
  assert.equal(rolledDayOf(lairLocation({ day: DAY, roll: LAIR_ROLL })), DAY);
  assert.equal(rolledDayOf(lairLocation({ day: DAY, roll: null })), null);
  assert.equal(rolledDayOf(lairLocation()), null);
  assert.equal(rolledDayOf(lairLocation({ day: 0, roll: LAIR_ROLL })), null);
  assert.equal(rolledDayOf(null), null);
});

test("day rooms: the held map, the door's site and a ping's place are each day's own; the map id's layout keeps its old ones", () => {
  const rolled = lairLocation({ day: DAY, roll: LAIR_ROLL });
  assert.ok(automapKeyOf(rolled).endsWith(`#${LAIR_ID}@${DAY}`), automapKeyOf(rolled));
  assert.ok(automapKeyOf(lairLocation()).endsWith(`#${LAIR_ID}`), 'the map id layout: its map as before');
  assert.equal(automapKeyOf(lairLocation({ day: DAY, roll: null })), automapKeyOf(lairLocation()));
  assert.notEqual(automapKeyOf(lairLocation({ day: DAY + 1, roll: LAIR_ROLL })), automapKeyOf(rolled), 'the next day: another map');
  const spawn = { name: 'Elite Ruins (1500,40)', regionIndex: 62, spawned: true, mapTableData: { mapId: SPAWN_ID } };
  const spawnRoll = { elite: true, size: 'small', richness: 'rich', layoutSeed: 3 };
  assert.equal(automapKeyOf({ ...spawn, dayRoll: { day: DAY, roll: spawnRoll } }), `62/Elite Ruins (1500,40)@${DAY}`, 'a spawn of the day: its own map');
  assert.equal(automapKeyOf({ ...spawn, dayRoll: { day: DAY, roll: null } }), '62/Elite Ruins (1500,40)', 'a spawn on its map id: its map as before');
  assert.equal(dungeonSite(rolled).day, DAY);
  assert.equal(dungeonSite(lairLocation()).day, null);
  const ping = pingPlace('dungeon', { kind: 'dungeon', mapId: LAIR_ID, size: 'full', day: DAY });
  assert.equal(ping.k, `d:${LAIR_ID}.full.d${DAY}`);
  assert.equal(placeOk(ping.k), true, 'a place the relay passes');
  assert.equal(pingPlace('dungeon', { kind: 'dungeon', mapId: LAIR_ID, size: 'full', day: null }).k, `d:${LAIR_ID}.full`);
});

test("day rooms: remains stand in the day's layout they fell in alone", () => {
  const row = (dayRoll) => ({ place: { mapId: LAIR_ID, dungeon: { size: 'full', ...(dayRoll === undefined ? {} : { dayRoll }) } } });
  const site = (day) => ({ mapId: LAIR_ID, relaid: true, day });
  const rows = [row({ day: DAY, roll: LAIR_ROLL }), row({ day: DAY + 1, roll: LAIR_ROLL }), row(undefined), row({ day: DAY, roll: null })];
  assert.deepEqual(remainsWholeAt(rows, site(DAY)), [rows[0]]);
  assert.deepEqual(remainsWholeAt(rows, site(DAY + 1)), [rows[1]]);
  assert.deepEqual(remainsWholeAt(rows, site(null)), [rows[2], rows[3]], 'a row from before days, and the map id layout');
});
