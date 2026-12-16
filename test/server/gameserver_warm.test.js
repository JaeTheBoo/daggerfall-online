// A room worker's warm-up (game-server/src/levels.js warm, started by roomWorker.js). A thread's first room past the
// Bay reads the game's map again and works out the continent's towns and lairs, which takes hundreds of milliseconds,
// and a room is built in the gap after a tick. So a thread works all of it out as it starts, before any seat: these
// pins hold that a warmed thread's first builds read no file, where a cold one's do.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { createLevelSource, levelSourceFor, loadGameFiles } from '../../game-server/src/levels.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { madeTownRoom } from '../../game-server/src/madeBuildings.js';
import { pastTheBayRoom } from '../../game-server/src/madeDungeons.js';
import { deferBuilds } from '../../game-server/src/tick.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set' : false;
/** A building of a town the port made past the Bay, and a dungeon it made there: each is its kind by its id alone. */
const TOWN_ROOM = 'interior:m873988097.263424';
const LAIR_ROOM = 'dungeon:m873265279';
const BAY_ROOM = 'interior:m206728581.50462731';

/** The game's files with every later read of one counted, and a level source over them. */
function stood() {
  const files = loadGameFiles(/** @type {string} */ (ARENA2));
  /** @type {string[]} */
  const reads = [];
  const bytes = files.bytes;
  files.bytes = (/** @type {string} */ name) => {
    reads.push(name);
    return bytes(name);
  };
  return { files, reads, source: createLevelSource(/** @type {string} */ (ARENA2), undefined, { reach: 'all', loaded: files }) };
}

test('warm: a warmed thread\'s first builds past the Bay read no file, where a cold thread\'s read the map again (mutants: the towns not warmed; the lairs not warmed)', { skip, timeout: 120_000 }, async (t) => {
  assert.deepEqual([madeTownRoom(TOWN_ROOM), pastTheBayRoom(LAIR_ROOM), madeTownRoom(BAY_ROOM)], [true, true, false], 'the rooms are the kinds they stand for (guard)');
  const cold = stood();
  if (!(await tamrielReady(cold.files))) return t.skip('this folder has no picture of the continent: nothing past the Bay is built');
  await cold.source(TOWN_ROOM);
  const townReads = cold.reads.length;
  await cold.source(LAIR_ROOM);
  assert.ok(townReads > 0 && cold.reads.length > townReads, `a cold thread reads for each (guard): ${cold.reads.join(' ')}`);

  const warm = stood();
  const ms = await warm.source.warm();
  assert.ok(Number.isFinite(ms) && ms >= 0, 'answers how long it took');
  assert.ok(warm.reads.includes('MAPS.BSA'), 'the map is read by the warm-up');
  const before = warm.reads.length;
  await warm.source(TOWN_ROOM);
  assert.deepEqual(warm.reads.slice(before), [], 'a made town\'s first building reads nothing');
  await warm.source(LAIR_ROOM);
  assert.deepEqual(warm.reads.slice(before), [], 'nor does a made dungeon');
  await warm.source(BAY_ROOM);
  assert.deepEqual(warm.reads.slice(before), [], 'nor a Bay building');
  // warmed twice, nothing is read again
  await warm.source.warm();
  assert.deepEqual(warm.reads.slice(before), []);
});

test('warm: the worker\'s source carries the door, a source with no game files has nothing to warm, and a fault is said and builds go on', async () => {
  const said = [];
  const none = levelSourceFor({ arena2: null, log: (/** @type {string} */ l) => said.push(l) });
  assert.equal(await none.warm(), null);
  assert.equal(await deferBuilds(none).warm(), null, 'the held source hands the door on');
  assert.equal(await deferBuilds(() => null).warm(), null, 'a source with no door warms nothing');
  const held = deferBuilds(Object.assign(() => null, { warm: () => 12 }));
  assert.equal(await held.warm(), 12);
  // a folder that is not the game's: the warm-up's fault is said, and nothing throws
  const bad = levelSourceFor({ arena2: 'no-such-folder-for-the-warm-pin', log: (/** @type {string} */ l) => said.push(l) });
  assert.equal(await bad.warm(), null);
  assert.equal(said.filter((l) => l.startsWith('build: the warm-up failed: ')).length, 1);
  // the worker starts it before any seat, and says how long it took
  const worker = readFileSync(new URL('../../game-server/src/roomWorker.js', import.meta.url), 'utf8');
  assert.match(worker, /const builds = deferBuilds\(levelSourceFor\(\{ arena2, places, log, reach, dayRolls \}\)\);\n\/\/[^\n]*\n\/\/[^\n]*\nsetImmediate\(\(\) => void builds\.warm\(\)\.then\(\(ms\) => \(ms == null \? null : log\(`worker \$\{index\}: warmed for its first builds in \$\{Math\.round\(ms\)\} ms`\)\)\)\);/);
});
