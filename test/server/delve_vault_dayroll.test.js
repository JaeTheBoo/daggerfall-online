// @ts-check
// A delve vault holds the pile of the dungeon its receipt's room is laid from, past the Bay too
// (game-server/src/delveVaultRoll.js): a rerolled dungeon's day room on that day's roll, which the judge's main thread
// reads and hands its thread beside the body (vaultDayRoll.js), and a spawn's room on its own roll, worked out there.
// A day room whose roll is not in hand is answered "not yet", so the page asks again. A vault's dungeon leaves the
// thread's other reads alone: its classic buildings keep the types their own blocks give them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { lairPlaceId, lairCellOf } from '../../src/world/tamrielDungeons.js';
import { spawnedMapId, spawnsDungeon, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { ownSpawnEntryOf, OWN_ROLL_DAY } from '../../src/world/dungeon/spawnOfDay.js';
import { rollLairDay, rolledDayOf, DEFAULT_DAY_ODDS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { SPOIL_ROLL_KIND } from '../../src/net/realm/spoilBook.js';
import { JUDGE_KEY_HEADER, JUDGE_PATH } from '../../src/net/realm/actKinds.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { dungeonRoomIdOf, dayRollToRead, roomLaidRoll } from '../../game-server/src/dungeonRoomRoll.js';
import { vaultDayRollWanted, judgedWithDayRoll, NO_DAY_ROLL, VAULT_ASK_BYTES_MAX } from '../../game-server/src/vaultDayRoll.js';
import { vaultLocationOf } from '../../game-server/src/delveVaultRoll.js';
import { spoilRolledBody } from '../../game-server/src/spoilRolls.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { createActJudge } from '../../game-server/src/actJudge.js';
import { loadGameFiles, bayLocationOf, roomDungeonLocation } from '../../game-server/src/levels.js';
import { madeDungeonOf, worldSpawnAt } from '../../game-server/src/madeDungeons.js';
import { lairAt } from '../../game-server/src/pastTheBayLairs.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { CLIMATES } from '../../src/formats/mapsFile.js';
import { setWorldDataDoor, worldDataDoor } from '../../src/formats/worldData/worldDataDoor.js';
import { _resetWorldDataReplacement } from '../../src/formats/worldData/worldDataReplacement.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const JUDGE_KEY = '5f'.repeat(32);
const STUB_WORKER = new URL('./actJudgeStub.mjs', import.meta.url);

/** A lair past the Bay, a spawn past the Bay and a Bay dungeon of MAPS.BSA. */
const LAIR_ID = lairPlaceId(lairCellOf(1404, -124));
const SPAWN_ID = spawnedMapId(WORLD_SALT, 2001, 400);
const BAY_DUNGEON_ID = 187853213;
/** A day the account service has drawn, and another. */
const DAY = 20441;
const OTHER_DAY = DAY + 1;
const LAIR_ROLL = Object.freeze({ kind: 0, dungeonType: 2, size: 'small', richness: 'rich', layoutSeed: 7, nameSeed: 9 });
/** The seeds a vault is rolled on here, and the level it is rolled at. */
const SEEDS = 24;
const LEVEL = 20;
/** A vault with no pile holds its piece and its gold alone. */
const PIECE_AND_GOLD = 2;

/** Buildings of Bay towns in their classic layout, and a tavern both town packs lay out. */
const CLASSIC_BUILDINGS = Object.freeze([
  { room: 'interior:m4326545.196877', type: BUILDING_TYPES.Temple },
  { room: 'interior:m4326545.66833', type: BUILDING_TYPES.Bank },
  { room: 'interior:m233992630.267', type: BUILDING_TYPES.Tavern },
]);
const PACK_LAID_TAVERN = `interior:m233992630.${266 + 3 * 0x1000000}`;

/** The world-data door taken down, as a judge's thread stands between two acts. */
function doorDown() {
  _resetWorldDataReplacement({ assets: false });
  setWorldDataDoor(null);
}

const encoder = new TextEncoder();
/** A home's ask for a delve share's roll, as the judge hears it. @param {string} room @param {number} [seed] */
const vaultAsk = (room, seed = 1) => ({ k: SPOIL_ROLL_KIND, p: 'delve', c: seed, lv: LEVEL, t: { w: room, t: 0 } });
const bodyOf = (/** @type {any} */ ask) => encoder.encode(JSON.stringify(ask));
/** An ask posted to the judge on `port` with its key: the answer's status and body. @param {number} port @param {any} ask */
async function postToJudge(port, ask) {
  const headers = { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: JUDGE_KEY };
  const answer = await fetch(`http://127.0.0.1:${port}${JUDGE_PATH}`, { method: 'POST', headers, body: JSON.stringify(ask) });
  return { status: answer.status, body: await answer.json() };
}

test('dungeon room rolls: a room names its map id and day; only a rerolled dungeon\'s day asks the service, a spawn\'s own roll is worked out (mutants: the own-roll day asks; a non-rerolling id asks)', () => {
  assert.equal(dungeonRoomIdOf(`dungeon:m${LAIR_ID}.d${DAY}`), LAIR_ID);
  assert.equal(dungeonRoomIdOf(`dungeon:m${LAIR_ID}.d${DAY}.i0123456789abcdef.89abcdef`), LAIR_ID, 'an instance names its dungeon');
  for (const key of ['world:3,4', 'interior:m12.34', 'dungeon:mx', 'dungeon:m12x', 7]) assert.equal(dungeonRoomIdOf(key), null, String(key));

  assert.deepEqual(dayRollToRead(`dungeon:m${LAIR_ID}.d${DAY}`), { id: LAIR_ID, day: DAY });
  assert.deepEqual(dayRollToRead(`dungeon:m${SPAWN_ID}.d${DAY}`), { id: SPAWN_ID, day: DAY });
  assert.equal(dayRollToRead(`dungeon:m${SPAWN_ID}.d${OWN_ROLL_DAY}`), null, 'a spawn\'s own roll is no ask');
  assert.equal(dayRollToRead(`dungeon:m${LAIR_ID}`), null, 'a room on the map id\'s own layout');
  assert.equal(dayRollToRead(`dungeon:m${BAY_DUNGEON_ID}.d${DAY}`), null, 'a Bay dungeon never rerolls');

  const read = { day: DAY, roll: LAIR_ROLL };
  assert.equal(roomLaidRoll(`dungeon:m${LAIR_ID}`, read), null, 'no day: the map id\'s own layout');
  assert.equal(roomLaidRoll(`dungeon:m${LAIR_ID}.d${DAY}`, read), read);
  assert.equal(roomLaidRoll(`dungeon:m${LAIR_ID}.d${OTHER_DAY}`, read), undefined, 'another day\'s roll lays nothing');
  assert.equal(roomLaidRoll(`dungeon:m${LAIR_ID}.d${DAY}`), undefined, 'no roll in hand');
  assert.deepEqual(roomLaidRoll(`dungeon:m${SPAWN_ID}.d${OWN_ROLL_DAY}`), ownSpawnEntryOf(SPAWN_ID));
  assert.equal(roomLaidRoll(`dungeon:m${LAIR_ID}.d${OWN_ROLL_DAY}`), undefined, 'a lair has no own roll');
});

test('vault day roll: the main thread reads the roll for a delve vault in a day room alone, hands it beside the body, and answers "not yet" without it (mutants: any body is read; a missing roll rolls bare)', async () => {
  const lairRoom = `dungeon:m${LAIR_ID}.d${DAY}`;
  assert.deepEqual(vaultDayRollWanted(bodyOf(vaultAsk(lairRoom))), { id: LAIR_ID, day: DAY });
  assert.equal(vaultDayRollWanted(bodyOf({ ...vaultAsk(lairRoom), p: 'gate' })), null, 'another pool');
  assert.equal(vaultDayRollWanted(bodyOf(vaultAsk(`dungeon:m${BAY_DUNGEON_ID}`))), null, 'a Bay room');
  assert.equal(vaultDayRollWanted(encoder.encode('{not json')), null);
  const padded = { ...vaultAsk(lairRoom), pad: 'x'.repeat(VAULT_ASK_BYTES_MAX) };
  assert.equal(vaultDayRollWanted(bodyOf(padded)), null, 'a body bigger than any ask is never read');

  /** @type {any[]} */
  const runs = [];
  const run = async (/** @type {Uint8Array} */ bytes, /** @type {any} */ dayRoll) => (runs.push(dayRoll ?? null), { status: 200, body: { ok: true } });
  const asked = [];
  const dayRolls = { rollOf: async (/** @type {number} */ id, /** @type {number} */ day) => (asked.push([id, day]), id === LAIR_ID && day === DAY ? LAIR_ROLL : null) };
  const forged = { ...vaultAsk(lairRoom), dayRoll: { day: DAY, roll: { ...LAIR_ROLL, richness: 'rich', dungeonType: 13 } } };
  assert.equal((await judgedWithDayRoll(bodyOf(forged), { run, dayRolls })).status, 200);
  assert.deepEqual(runs.pop(), { day: DAY, roll: LAIR_ROLL }, 'the service\'s roll, never the body\'s');
  assert.deepEqual(asked, [[LAIR_ID, DAY]]);

  assert.equal(await judgedWithDayRoll(bodyOf(vaultAsk(`dungeon:m${LAIR_ID}.d${OTHER_DAY}`)), { run, dayRolls }), NO_DAY_ROLL, 'no roll kept');
  assert.equal(await judgedWithDayRoll(bodyOf(vaultAsk(lairRoom)), { run, dayRolls: null }), NO_DAY_ROLL, 'no reader');
  assert.equal(runs.length, 0, 'neither reaches a thread');
  await judgedWithDayRoll(bodyOf({ ...vaultAsk(lairRoom), p: 'gate' }), { run, dayRolls });
  assert.deepEqual(runs, [null], 'any other body runs as it came');
  assert.equal(asked.length, 2);
});

test('vault day roll: a day room with no roll in hand is not rolled bare; with its roll and no files to lay it, the piece and gold stand (mutants: the vault rolls bare)', () => {
  const lairRoom = `dungeon:m${LAIR_ID}.d${DAY}`;
  const waiting = spoilRolledBody(vaultAsk(lairRoom));
  assert.equal(waiting.status, 503);
  assert.equal(waiting.body.why, 'day');
  assert.equal(spoilRolledBody(vaultAsk(lairRoom), { day: OTHER_DAY, roll: LAIR_ROLL }).status, 503, 'another day\'s roll');
  assert.equal(vaultLocationOf(lairRoom), null);
  // a thread that read no game files lays no dungeon: its vault is the piece and the gold
  const bare = spoilRolledBody(vaultAsk(lairRoom), { day: DAY, roll: LAIR_ROLL });
  assert.equal(bare.status, 200);
  assert.equal(bare.body.ls.length, PIECE_AND_GOLD);
});

test('vault day roll at the door: the thread is handed the reader\'s roll for a vault in a day room, and none is handed one without it (mutants: the roll is not passed to the thread)', async () => {
  const lairRoom = `dungeon:m${LAIR_ID}.d${DAY}`;
  const dayRolls = { rollOf: async (/** @type {number} */ id, /** @type {number} */ day) => (id === LAIR_ID && day === DAY ? LAIR_ROLL : null) };
  const judge = await createActJudge({ key: JUDGE_KEY, port: 0, workers: 1, worker: STUB_WORKER, log: () => {}, dayRolls });
  const post = (/** @type {any} */ ask) => postToJudge(judge.port, ask);
  try {
    await judge.ready;
    const handed = await post(vaultAsk(lairRoom));
    assert.deepEqual(handed.body.set.dayRoll, { day: DAY, roll: LAIR_ROLL });
    const unread = await post(vaultAsk(`dungeon:m${LAIR_ID}.d${OTHER_DAY}`));
    assert.deepEqual(unread, { status: 503, body: { ok: false, why: 'day' } });
    assert.equal((await post({ ...vaultAsk(lairRoom), p: 'gate' })).body.set.dayRoll, undefined);
  } finally {
    await judge.close();
  }
});

test('a made dungeon\'s location leaves the world-data door down; a room that lays its blocks puts it up (mutants: a vault\'s dungeon puts the door up)', () => {
  doorDown();
  const castleId = capitalPlaceId(0, 0);
  const files = { maps: { regionCount: 0, getClimateIndex: () => CLIMATES.Woodlands }, blocks: {} };
  try {
    assert.equal(roomDungeonLocation(files, castleId).mapTableData.mapId, castleId, 'the castle is found');
    assert.equal(worldDataDoor(), null, 'and the door is still down');
    assert.equal(madeDungeonOf(files, castleId).mapTableData.mapId, castleId);
    assert.notEqual(worldDataDoor(), null, 'a room\'s own read serves the port\'s blocks');
  } finally {
    doorDown();
  }
});

test('a delve vault past the Bay leaves every classic building of the thread its type, after a pack-laid building was read too (mutants: a vault\'s dungeon puts the door up)', { skip, timeout: 120_000 }, async () => {
  doorDown();
  await judgeSetup({ arena2: ARENA2 });
  const typesRead = () => CLASSIC_BUILDINGS.map(({ room }) => actPlaceOf({ at: room }).building?.type);
  const expected = CLASSIC_BUILDINGS.map(({ type }) => type);
  assert.deepEqual(typesRead(), expected, 'as the thread starts');
  // the town packs' files are opened by the first pack-laid building a thread reads, and stay open
  assert.equal(actPlaceOf({ at: PACK_LAID_TAVERN }).building.type, BUILDING_TYPES.Tavern);
  assert.equal(vaultLocationOf(`dungeon:m${LAIR_ID}.d${DAY}`, { day: DAY, roll: LAIR_ROLL }).hasDungeon, true, 'the vault\'s dungeon is laid');
  assert.deepEqual(typesRead(), expected, 'after the vault');
});

/** @type {any} */
let gameFiles = null;
const game = () => (gameFiles ??= loadGameFiles(/** @type {string} */ (ARENA2)));
/** The number of things the vault of `room` holds on each seed, `dayRoll` handed. @param {any} ctx @param {string} room @param {any} [dayRoll] */
const vaultSizes = (ctx, room, dayRoll = null) =>
  Array.from({ length: SEEDS }, (_, seed) => {
    const answer = judgeBody(bodyOf(vaultAsk(room, seed + 1)), dayRoll ? { ...ctx, dayRoll } : ctx);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    return answer.body.ls.length;
  });
const mean = (/** @type {number[]} */ sizes) => sizes.reduce((sum, size) => sum + size, 0) / sizes.length;

test('delve vault past the Bay: a lair\'s day room, a spawn on its own roll and a Bay dungeon each hold the pile of the dungeon their room is laid from, through a real judge thread too (mutants: the vault\'s dungeon is never laid; the day\'s roll is dropped; the thread never hears the roll)', { skip, timeout: 300_000 }, async () => {
  const ctx = await judgeSetup({ arena2: ARENA2 });
  assert.equal(await tamrielReady(game()), true);

  // a lair standing past the Bay, on a day's roll that lays it
  const random = seededRng(23);
  let lair = null;
  for (let py = -600; py < 1400 && !lair; py += 8 * 13) for (let px = -900; px < 3300 && !lair; px += 8 * 17) {
    if (inBay(px, py)) continue;
    const cell = lairCellOf(px, py);
    const roll = rollLairDay(DEFAULT_DAY_ODDS, random);
    const laid = roll && lairAt(game(), cell, { day: DAY, roll });
    if (laid && rolledDayOf(laid) === DAY) lair = { id: lairPlaceId(cell), roll, laid };
  }
  assert.ok(lair, 'a lair laid from a day\'s roll');
  const lairRoom = `dungeon:m${lair.id}.d${DAY}`;
  const lairDay = { day: DAY, roll: lair.roll };
  assert.deepEqual(vaultLocationOf(lairRoom, lairDay), madeDungeonOf(game(), lair.id, lairDay), 'the room\'s own dungeon');
  assert.equal(vaultLocationOf(lairRoom, lairDay).mapTableData.dungeonType, lair.laid.mapTableData.dungeonType);
  const lairSizes = vaultSizes(ctx, lairRoom, lairDay);
  assert.ok(mean(lairSizes) > PIECE_AND_GOLD + 2, `the lair's pile: ${lairSizes}`);
  assert.equal(judgeBody(bodyOf(vaultAsk(lairRoom)), ctx).status, 503, 'its day\'s roll not handed');

  // the whole way: the judge's main thread reads the lair's day's roll, and a thread of its own rolls the pile
  const dayRolls = { rollOf: async (/** @type {number} */ id, /** @type {number} */ day) => (id === lair.id && day === DAY ? lair.roll : null) };
  const judge = await createActJudge({ key: JUDGE_KEY, port: 0, workers: 1, arena2: ARENA2, log: () => {}, dayRolls });
  try {
    await judge.ready;
    const threadSizes = [];
    for (let seed = 1; seed <= SEEDS / 4; seed++) threadSizes.push((await postToJudge(judge.port, vaultAsk(lairRoom, seed))).body.ls?.length ?? 0);
    assert.ok(mean(threadSizes) > PIECE_AND_GOLD + 2, `the thread's lair pile: ${threadSizes}`);
  } finally {
    await judge.close();
  }

  // a spawn standing past the Bay, on the roll worked out off its pixel
  let spawnId = null;
  for (let px = -1200; px < 3500 && spawnId === null; px += 53) for (let py = -800; py < 1500 && spawnId === null; py += 37) {
    if (!inBay(px, py) && spawnsDungeon(WORLD_SALT, px, py) && worldSpawnAt(game().maps, px, py)) spawnId = spawnedMapId(WORLD_SALT, px, py);
  }
  assert.ok(spawnId !== null, 'a spawn past the Bay');
  const spawnRoom = `dungeon:m${spawnId}.d${OWN_ROLL_DAY}`;
  assert.deepEqual(vaultLocationOf(spawnRoom), madeDungeonOf(game(), spawnId, ownSpawnEntryOf(spawnId)));
  const spawnSizes = vaultSizes(ctx, spawnRoom);
  assert.ok(mean(spawnSizes) > PIECE_AND_GOLD + 2, `the spawn's pile: ${spawnSizes}`);

  // a Bay dungeon, as MAPS.BSA types it
  const bayRoom = `dungeon:m${BAY_DUNGEON_ID}`;
  assert.equal(vaultLocationOf(bayRoom).mapTableData.dungeonType, bayLocationOf(game().maps, BAY_DUNGEON_ID).mapTableData.dungeonType);
  assert.ok(mean(vaultSizes(ctx, bayRoom)) > PIECE_AND_GOLD + 2);
});
