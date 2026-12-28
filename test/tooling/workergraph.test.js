// What each worker of the page bundles. A worker is one file, and every module its entry reaches goes into it, so one
// import of a save, a window or a renderer puts the whole game into the worker, once for each worker started. The walk
// follows import() too, since the bundler puts those modules into the same file.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { graph } from '../importGraph.mjs';

const SOURCES = new URL('../../src/', import.meta.url);
/** Modules that stand for the game's hosts, saves and windows: each reaches most of the game. */
const GAME_MODULES = Object.freeze([
  'src/scenes/dataSource.js',
  'src/scenes/world.js',
  'src/systems/save/save.js',
  'src/systems/worldTick.js',
  'src/systems/talk/talk.js',
  'src/ui/hud/hud.js',
]);
const workers = readdirSync(SOURCES, { recursive: true })
  .map((file) => `src/${String(file).replaceAll('\\', '/')}`)
  .filter((file) => file.endsWith('Worker.js'));

test('no worker bundles the game (mutant: dataSource.js imported by firstVisitStore.js again)', () => {
  assert.ok(workers.includes('src/world/tamrielRoadsWorker.js') && workers.length > 15, 'the workers are found');
  const heavy = workers.flatMap((worker) => {
    const reached = new Set(graph(worker));
    return GAME_MODULES.filter((module) => reached.has(module)).map((module) => `${worker} reaches ${module}`);
  });
  assert.deepEqual(heavy, []);
});
