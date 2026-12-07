// The staff site's own copy of the map's files (staff/app/arena2Pick.js), read beside the game's own copy in a
// browser (staff/app/bayLand.js browserFiles): a chosen folder gives the four files whatever their case, they are
// kept in the site's own store, and the game's own copy is read first where the page can see it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { memoryIdb } from '../memoryIdb.mjs';
import { mapFilesOf, keepMapFiles, MAP_FILES, BAY_FILES, CONTINENT_FILES, STAFF_DB, STAFF_FILE_STORE } from '../../staff/app/arena2Pick.js';
import { browserFiles, GAME_DB, GAME_STORE } from '../../staff/app/bayLand.js';

/** A store made as its owner makes it, holding `files`. */
function made(idb, dbName, storeName, files = {}) {
  return new Promise((resolve) => {
    const request = idb.open(dbName);
    request.onupgradeneeded = () => request.result.createObjectStore(storeName);
    request.onsuccess = () => {
      const transaction = request.result.transaction(storeName, 'readwrite');
      for (const [name, bytes] of Object.entries(files)) transaction.objectStore(storeName).put(bytes, name);
      transaction.oncomplete = resolve;
    };
  });
}
const bytesOf = (...values) => new Uint8Array(values).buffer;

test("a chosen folder gives the map's seven files whatever their case, and names the ones it lacks", () => {
  const picked = [{ name: 'maps.bsa' }, { name: 'WOODS.WLD' }, { name: 'Climate.Pak' }, { name: 'POLITIC.PAK' }, { name: 'ARCH3D.BSA' }, { name: 'maps.bsa' },
    { name: 'tmap00i0.img' }, { name: 'TAMRIEL2.IMG' }, { name: 'Map.Pal' }];
  const { found, missing } = mapFilesOf(picked);
  assert.deepEqual([...found.keys()].sort(), [...MAP_FILES].sort());
  assert.deepEqual(MAP_FILES, [...BAY_FILES, ...CONTINENT_FILES], "the Bay's files and the three Tamriel is traced from");
  assert.equal(found.get('MAPS.BSA'), picked[0], 'the first of a name');
  assert.deepEqual(missing, []);
  assert.deepEqual(mapFilesOf([{ name: 'WOODS.WLD' }]).missing, ['MAPS.BSA', 'CLIMATE.PAK', 'POLITIC.PAK', ...CONTINENT_FILES]);
  assert.deepEqual(mapFilesOf([]).missing, [...MAP_FILES]);
});

test("the files are kept in the site's own store and read from it where the game's copy is not here", async () => {
  const idb = memoryIdb();
  await made(idb, GAME_DB, GAME_STORE);
  const kept = new Map(MAP_FILES.map((name, index) => [name, bytesOf(index, index + 1)]));
  assert.equal(await keepMapFiles(idb, kept), true);
  const read = await browserFiles(idb, ['WOODS.WLD', 'MAPS.BSA']);
  assert.deepEqual([...read.get('WOODS.WLD')], [1, 2]);
  assert.deepEqual([...read.get('MAPS.BSA')], [0, 1]);
  assert.equal(STAFF_DB !== GAME_DB && STAFF_FILE_STORE === 'arena2', true, 'a store of its own, never the game\'s');

  // the game's own copy, where this page can read it, comes first
  const shared = memoryIdb();
  await made(shared, GAME_DB, GAME_STORE, { 'WOODS.WLD': bytesOf(9) });
  await keepMapFiles(shared, new Map([['WOODS.WLD', bytesOf(7)], ['CLIMATE.PAK', bytesOf(8)]]));
  const both = await browserFiles(shared, ['WOODS.WLD', 'CLIMATE.PAK', 'POLITIC.PAK']);
  assert.deepEqual([both.get('WOODS.WLD')?.[0], both.get('CLIMATE.PAK')?.[0], both.get('POLITIC.PAK')], [9, 8, null]);
  assert.deepEqual([...(await browserFiles(null, ['MAPS.BSA'])).values()], [null], 'no store at all');
});

test('the top bar sets the ARENA2 folder beside Refresh, and the page loads again to read it', async () => {
  const { readFileSync } = await import('node:fs');
  const main = readFileSync(new URL('../../staff/app/staffMain.js', import.meta.url), 'utf8');
  assert.match(main, /arena2Button\(\{ words: 'Set ARENA2 folder', onKept: \(\) => globalThis\.location\.reload\(\), say: \(words\) => setStatus\(words, true\) \}\),\n\s*h\('button', \{ class: 'btn', type: 'button', hint: '[^']+', onclick: \(\) => live\?\.refresh\?\.\(\) \}, 'Refresh'\),/);
});
