// The arena's undercroft as the game server builds it (game-server/src/madeDungeons.js undercroftAt): its id, which
// the relay leaves to the server (src/net/madeDungeonIds.js); its record, its stair's under Daggerfall city's; the
// page's foe list by index, its hall's chained beasts and the deep cellars' own foes (world/arena/arenaUndercroft.js
// undercroftFoes); a chained beast that hunts nobody, wakes nobody and is held at 1; no rest in the hall's reach; and
// the training pit's healers, whose heal after a practice bout the server's count pays.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { UNDERCROFT_ID, madeDungeonId, madeDungeonWhole } from '../../src/net/madeDungeonIds.js';
import { undercroftLocation, UNDERCROFT_MAP_ID, ARENA_REGION, ARENA_LOCATION } from '../../src/world/arena/arenaCity.js';
import { undercroftPopulation, undercroftFoes, undercroftHallNear, inPitRing, UNDERCROFT_BEASTS, PIT_RING_R, PIT_RING_SLACK_M } from '../../src/world/arena/arenaUndercroft.js';
import { gsDungeonRoom, gsRunsLayout, gsWholeRoom } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { stoodAsPage } from './pageLayout.mjs';
import { markDungeonChampions } from '../../src/systems/champions.js';
import { encounterTable } from '../../src/characters/encounterTableDoor.js';
import { SPAWNER_ARMS, RESTING_DISTANCE } from '../../src/systems/encounters.js';
import { loadGameFiles, dungeonLevel, bayLocationOf } from '../../game-server/src/levels.js';
import { madeDungeonOf } from '../../game-server/src/madeDungeons.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { stockSheet } from '../../game-server/src/character.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const REACH = Object.freeze({ bay: { GAME_SERVER_FOES: 'wss://gs.example.test' }, all: { GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' } });
const ROOM = `dungeon:m${UNDERCROFT_MAP_ID}`;
let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
const city = () => game().maps.getLocation(ARENA_REGION, ARENA_LOCATION);
/** The layout's records of a built level, as the page's build and the server's foes collect them. */
const recordsOf = (level, location = level.location) => collectDungeonEnemies(
  level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ })),
  { ...dungeonPlace(location), dungeonType: location.mapTableData.dungeonType, playerLevel: 10, alternate: false });
/** The page's own list over a built level: the hall's population over the layout's records. */
const pageList = (level, location = level.location) => stoodAsPage(undercroftFoes(undercroftPopulation(level.dungeon.blocks), recordsOf(level, location)), location, 10);
const placeOf = (e) => [e.x, e.y, e.z, e.mobileType, e.reaction, e.arenaChained ?? null];
const seatAt = (pos, rid = 'seat0001') => ({ rid, account: `acct-${rid}`, level: 5, sheet: null, shadow: { anchored: true, motor: { pos: [...pos], height: 1.8 } } });

async function stood() {
  const level = dungeonLevel(game(), ROOM);
  const foes = new RoomFoes({ level });
  await foes.stand(10);
  return { level, foes };
}

test('undercroft: its id is the undercroft\'s own, made by the port and laid whole, and its one room is the server\'s', () => {
  assert.equal(UNDERCROFT_ID, UNDERCROFT_MAP_ID, 'the relay\'s id is the arena\'s');
  assert.deepEqual([madeDungeonId(UNDERCROFT_ID), madeDungeonWhole(UNDERCROFT_ID)], [true, true]);
  // the room its stair's page enters: the dungeon whole, which never shrinks
  const loc = undercroftLocation({ regionIndex: ARENA_REGION, locationIndex: ARENA_LOCATION, mapTableData: {} });
  assert.equal(roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, { online: true })) }), ROOM);
  assert.deepEqual([gsDungeonRoom(ROOM), gsWholeRoom(ROOM), gsRunsLayout(REACH.bay, ROOM), gsRunsLayout({}, ROOM)], [true, true, true, false]);
  for (const key of [`${ROOM}.m`, `${ROOM}.s`, `${ROOM}.c2`, `${ROOM}.m.c2`]) assert.equal(gsDungeonRoom(key), false, key);
});

test('undercroft: the shared list is the hall\'s chained beasts, passive and numbered, then the layout\'s foes at the deep markers alone', () => {
  const hall = { beasts: [{ x: 1, y: 2, z: 3, mobileType: 4 }, { x: 5, y: 6, z: 7, mobileType: 5 }], deep: [{ x: 9, y: 0, z: 9 }] };
  const layout = [{ x: 9, y: 0, z: 9, mobileType: 12 }, { x: 1, y: 2, z: 3, mobileType: 13 }];
  const list = undercroftFoes(hall, layout);
  assert.deepEqual(list.map(placeOf), [[1, 2, 3, 4, 'passive', 0], [5, 6, 7, 5, 'passive', 1], [9, 0, 9, 12, undefined, null]]);
  assert.deepEqual(list.map((e) => e.loadID), [0x55430100, 0x55430101, undefined], 'the beasts\' load ids clear of a marker\'s');
  assert.equal(list[2], layout[0], 'a deep foe is the layout\'s own record');
});

test('undercroft: the server\'s undercroft is its stair\'s record, built whole, and it stands the page\'s list by index', { skip, timeout: 300_000 }, async () => {
  assert.equal(bayLocationOf(game().maps, UNDERCROFT_ID), null, 'MAPS.BSA has no row on the id');
  assert.deepEqual(madeDungeonOf(game(), UNDERCROFT_ID), undercroftLocation(city()), 'its stair\'s record under Daggerfall city');
  for (const reach of ['bay', 'all']) assert.equal(dungeonLevel(game(), ROOM, undefined, { reach })?.roomKey, ROOM, reach);
  for (const key of [`${ROOM}.m`, `${ROOM}.s`]) assert.equal(dungeonLevel(game(), key), null, key);
  const { level, foes } = await stood();
  const page = pageList(level);
  assert.deepEqual(foes.foes.map((f) => placeOf(f.src)), page.map(placeOf), 'the page\'s list, by index');
  const hall = undercroftPopulation(level.dungeon.blocks);
  assert.deepEqual(foes.hall, hall, 'the room keeps its hall');
  // the beast tier's chained beasts first, passive and chained; then the keep's own foes, all past the hall's reach
  const beasts = foes.foes.slice(0, UNDERCROFT_BEASTS.length);
  assert.deepEqual(beasts.map((f) => [f.t, f.chained, f.ai.isHostile]), UNDERCROFT_BEASTS.map((t) => [t, true, false]));
  const deep = foes.foes.slice(UNDERCROFT_BEASTS.length);
  assert.ok(deep.length > 100 && deep.every((f) => !f.chained && !undercroftHallNear(hall, [f.src.x, f.src.y, f.src.z])), `${deep.length} deep foes`);
  // no champion among them, though the same records would hold some in any other dungeon
  assert.ok(foes.foes.every((f) => foes.loot.markOf(f).champion === null), 'no champion');
  const other = asOnlinePage(() => markDungeonChampions(page.map((e) => ({ ...e })), foes.place.locationId));
  assert.ok(other > 0, `the same records elsewhere: ${other} champions`);
  // the Imperial City's arena shares the room: its city's region and climate change no foe
  const imperial = undercroftLocation({ ...city(), regionIndex: 26, regionName: 'Imperial City', politic: 154, climate: { ...city().climate, worldClimate: 226 } });
  assert.deepEqual(pageList(level, imperial).map(placeOf), page.map(placeOf), 'under either city');
});

test('undercroft: a chained beast hunts nobody, wakes nobody and is held at 1 by the yield floor, with no death and no body', { skip, timeout: 300_000 }, async () => {
  const { foes } = await stood();
  const beast = foes.foes.find((f) => f.chained);
  const seat = seatAt(beast.ai.feet);
  const players = new Map([[seat.rid, seat]]);
  for (let t = 1; t <= 40; t++) foes.step(t * 50, players);
  assert.deepEqual([beast.target, beast.ai.moving, beast.a], [null, false, 0], 'a seat beside it: no hunt, no swing');
  const before = foes.foes.filter((f) => !f.ai.isHostile).length;
  for (let n = 0; n < 3; n++) foes._land(beast, seat, beast.entity.maxHealth + 50, 3000 + n);
  assert.deepEqual([beast.entity.health, beast.dead, beast.ai.isHostile, beast.by], [1, false, false, null], 'held at 1, still chained');
  assert.equal(foes.foes.filter((f) => !f.ai.isHostile).length, before, 'and the room did not wake');
  assert.equal(foes.loot.boxes.has(`corpse:${beast.i}`), false, 'no body to loot');
  beast.ai.isHostile = true;
  assert.deepEqual([foes._record(beast, 3500, true).pc, foes._record(beast, 3500, true).g], [1, ''], 'woken, it stands down on every page');
  // a blow short of the floor lands as any blow does
  const other = foes.foes.filter((f) => f.chained)[1];
  const hp = other.entity.health;
  foes._land(other, seat, 0.5, 4000);
  assert.equal(other.entity.health, hp - 0.5);
  // the floor holds only a blow that would kill: one that leaves a fraction leaves it, as its page's door does
  other.entity.health = 1.5;
  foes._land(other, seat, 1, 4100);
  assert.equal(other.entity.health, 0.5);
  // a deep foe is a keep's: struck, it falls
  const deep = foes.foes.find((f) => !f.chained);
  foes._land(deep, seat, deep.entity.maxHealth + 50, 5000);
  assert.equal(deep.dead, true, 'a deep foe dies');
});

test('undercroft: the server stands no rest\'s encounter in the hall\'s reach, where its page asks for none', { skip, timeout: 300_000 }, async () => {
  const { level, foes } = await stood();
  const arm = SPAWNER_ARMS.dungeonRest;
  const t = encounterTable(level.location.mapTableData.dungeonType, dungeonPlace(level.location))[0];
  const askAt = (feet) => ({ t, lo: arm.minDistance, hi: arm.maxDistance, v: arm.lineOfSightCheck, f: [...feet], y: 0, s: null });
  const pit = foes.hall.pit;
  assert.equal(foes.ask(seatAt(pit, 'seat0001'), askAt(pit), 1000).refused, "in the fighters' hall");
  const far = foes.foes.find((f) => !f.chained).ai.feet;
  assert.equal(undercroftHallNear(foes.hall, far), false);
  assert.notEqual(foes.ask(seatAt(far, 'seat0002'), askAt(far), 1000).refused, "in the fighters' hall", 'a deep cellar is a keep\'s');
});

test('undercroft: the healers\' heal in the training pit\'s ring is paid, and nowhere else, nor near a foe or after a blow', () => {
  const pit = [10, 0, 20];
  const hostile = { dead: false, ai: { isHostile: true, feet: [200, 0, 200] } };
  const chained = { dead: false, chained: true, ai: { isHostile: true, feet: [11, 0, 20] } };
  const room = { log: () => {}, key: ROOM, nowMs: 0, foes: [hostile, chained], rest: new Map(), bodies: [], hall: { pit } };
  const vitals = new RoomVitals(room, { mode: 'enforce' });
  const vit = (n, w, h) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [] });
  const cut = (seat) => seat.sent.filter((f) => f.t === 'vit' && f.c > 0).length;
  /** A seat beaten to half by its page's own bout, then healed whole by the healers, at `feet`. */
  const bout = (feet, at = 0, harm = false) => {
    const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100 });
    const seat = { account: `a${at}`, ci: 'r1', name: 'a', rid: `r${at}`, sheet, sheetFrom: 'record', level: 5, sent: [], send: (f) => seat.sent.push(f), shadow: { anchored: true, motor: { pos: [...feet] } } };
    vitals.join(seat, { vt: true, signed: 5 }, at);
    vitals.report(seat, vit(1, 0, 50), at + 100);
    seat.vitals.credit = 0;
    const w = harm ? vitals.harm(seat, { entity: {} }, 1, at + 150) : 0;
    vitals.report(seat, vit(2, w, 100), at + 200);
    return cut(seat);
  };
  assert.equal(inPitRing(room.hall, [10 + PIT_RING_R + PIT_RING_SLACK_M - 0.1, 0, 20]), true, 'the ring, with a step\'s slack');
  assert.equal(bout([12, 0, 21]), 0, 'in the ring: the healers\' heal is paid, a chained beast beside it');
  assert.equal(bout([10 + PIT_RING_R + PIT_RING_SLACK_M + 1, 0, 20], 1000), 1, 'past the ring: cut');
  assert.equal(bout([12, 0, 21], 2000, true), 1, 'a blow of the server\'s since the last report: cut');
  hostile.ai.feet = [12 + RESTING_DISTANCE / 2, 0, 21];
  assert.equal(bout([12, 0, 21], 3000), 1, 'a foe near: cut');
  room.hall = null;
  hostile.ai.feet = [200, 0, 200];
  assert.equal(bout([12, 0, 21], 4000), 1, 'no hall in the room: cut');
});
