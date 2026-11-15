// A front door picked in the street is proved against the game's files (game-server/src/frontDoors.js): its town is a
// MAPS.BSA row of its region by name, standing in the seat's street room, and the building is a record its block holds
// on the town's grid, in the town's own row or in a town pack's. A made-up door, a door of another street and a
// building past its block's records earn nothing; past the Bay a door stays the page's word, off the Bay's map alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { frontDoorHeld } from '../../game-server/src/frontDoors.js';
import { seatDeed } from '../../game-server/src/seatDeeds.js';
import { readGsDeed, deedMarkOf } from '../../src/net/gsDeedLaw.js';
import { townBookId } from '../../src/systems/discovery.js';
import { makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { SKILLS } from '../../src/systems/skills.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(/** @type {string} */ (ARENA2));
/** The page's mark for a door: its lock key (scenes/worldModes.js) past `front:`, cut as gsShadowHost cuts it. */
const doorMark = (/** @type {string} */ book, /** @type {number} */ key) => deedMarkOf(`${book}:${key}`);
/** Stifylir's Guard, region 44: one block (CASTAA11, one building), on pixel 205,433 of the cell world:12,27. */
const GUARD = townBookId(44, "Stifylir's Guard");
/** Mes'kern Hall, region 44, pixel 210,440 (world:13,27): a town pack lays it out on a wider grid than MAPS.BSA's. */
const HALL = townBookId(44, "Mes'kern Hall");

test('a front door is proved by the game\'s files: the town in its street, the building in its block (mutants: the town\'s name not read; the street not read; the record not bounded; the pack\'s row not read; the grid not bounded)', { skip }, () => {
  const street = fieldLevel(files, 'world:12,27');
  assert.equal(frontDoorHeld(street, doorMark(GUARD, makeBuildingKey(0, 0, 0))), true, 'the guard\'s one building');
  assert.equal(frontDoorHeld(street, doorMark(GUARD, makeBuildingKey(0, 0, 1))), false, 'its block holds one building');
  assert.equal(frontDoorHeld(street, doorMark(GUARD, makeBuildingKey(1, 0, 0))), false, 'its grid is one block');
  assert.equal(frontDoorHeld(street, doorMark(townBookId(44, 'Fakeville'), makeBuildingKey(0, 0, 0))), false, 'a town the region has not');
  assert.equal(frontDoorHeld(street, doorMark(townBookId(45, "Stifylir's Guard"), makeBuildingKey(0, 0, 0))), false, 'the town of another region');
  assert.equal(frontDoorHeld(fieldLevel(files, 'world:20,27'), doorMark(GUARD, makeBuildingKey(0, 0, 0))), false, 'a street far from the town');
  assert.equal(frontDoorHeld(street, doorMark(GUARD, 3456)), false, "a key past the town's grid");
  assert.equal(frontDoorHeld(street, '12:3456'), false, 'a mark that names no town');
  // the pack's row: a block MAPS.BSA's grid has not, on a page that loads the pack
  const hall = fieldLevel(files, 'world:13,27');
  assert.equal(frontDoorHeld(hall, doorMark(HALL, makeBuildingKey(1, 1, 0))), true, 'a building of the pack\'s grid');
  assert.equal(frontDoorHeld(hall, doorMark(HALL, makeBuildingKey(1, 1, 4))), false, 'past the pack\'s block');
  assert.equal(frontDoorHeld({ field: true, roomKey: 'world:12,27' }, doorMark(GUARD, makeBuildingKey(0, 0, 0))), false, 'no game files prove nothing');
});

test('a front door past the Bay is the page\'s word, in a street off the Bay\'s map alone (mutants: the Bay\'s map not read)', { skip }, () => {
  const past = doorMark(townBookId(3, 'Karthwasten', 2_000_000), 5);
  assert.equal(frontDoorHeld(fieldLevel(files, 'world:-40,10'), past), true, 'a town past the Bay, west of it');
  assert.equal(frontDoorHeld(fieldLevel(files, 'world:62,10'), past), true, 'a cell the Bay\'s east edge cuts');
  assert.equal(frontDoorHeld(fieldLevel(files, 'world:12,27'), past), false, 'not in a street of the Bay');
});

test('a seat earns Lockpicking for a door its street holds, once a door, and nothing for a made-up one (mutants: the proof not asked)', { skip }, () => {
  const room = { foes: { rolls: () => 0, rest: new Map(), foes: [] }, level: fieldLevel(files, 'world:12,27'), picks: new Map() };
  const seat = { account: 'a', ci: 'c', shadow: { motor: { pos: [0, 0, 0] } }, sheet: { skills: Array(35).fill(40), level: 5, items: [{ shortName: 'Lockpick', stackCount: 3 }] }, sheetFrom: 'stock', events: { declined: new Set(), held: new Map() }, send: () => {} };
  const held = () => seat.events.held.get(SKILLS.Lockpicking)?.n ?? 0;
  const deed = (/** @type {string | null} */ m) => seatDeed(room, seat, /** @type {any} */ (readGsDeed({ t: 'deed', k: 'dr', m, sn: 0 })));
  for (let i = 0; i < 4; i++) deed(doorMark(townBookId(44, `Fakeville${i}`), makeBuildingKey(0, 0, 0)));
  assert.equal(held(), 0, 'a made-up door earns nothing');
  deed(doorMark(GUARD, makeBuildingKey(0, 0, 0)));
  deed(doorMark(GUARD, makeBuildingKey(0, 0, 0)));
  assert.equal(held(), 1, 'a real door, once');
});
