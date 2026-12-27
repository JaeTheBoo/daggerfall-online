// @ts-check
// The game page's file store, answered in the main process. The game window runs in Chromium's sandbox, so its
// preload cannot reach the disk: it asks here, and fileStorage.cjs reads and writes. The page keeps the settings and
// the list of keys itself (app/preload.cjs) and says which writing of each setting it holds, so the store here keeps
// nothing and reads the disk each time it is asked. A failed write comes back as an error that the preload throws in
// the page, the contract localStorage's callers already handle.
//
// Pure, no Electron: app/main.cjs wires it to ipcMain for the game's own window alone.
'use strict';

const { createFileStorage, keepsValue } = require('./fileStorage.cjs');

/** The channel the game page's storage asks on: it waits for an answer, or takes it later (ipcMain.on and .handle). */
const STORAGE_CHANNEL = 'dagger:storage';

/**
 * The store the main process answers the game page from, with both of its own caches off: the page keeps them.
 * @param {string} userData the shell's user-data directory
 * @returns {ReturnType<typeof createFileStorage>}
 */
const createGameStorage = (userData) => createFileStorage(userData, { scanTtlMs: 0, readTtlMs: 0 });

/**
 * Every key the store holds, read fresh from the disk.
 * @param {ReturnType<typeof createFileStorage>} store
 * @returns {string[]}
 */
function keysOf(store) {
  const count = store.length();
  const keys = [];
  for (let index = 0; index < count; index++) keys.push(String(store.key(index)));
  return keys;
}

/**
 * One request from the game page, answered as plain data. Never throws: a failure is `{ error }`.
 * - `{ op: 'prefs', versions }` answers `{ changed, gone }`: every setting that is not the writing the page holds
 *   (`versions`, a Map of key to version), as `{ key, value, version }`, and the keys of the ones that are gone;
 * - `{ op: 'keys', versions }` answers `{ keys, changed, gone }`;
 * - `{ op: 'get', key }` answers `{ value, keep }`, `value` null for a key that is not there and `keep` whether
 *   the page may cache it;
 * - `{ op: 'set', key, value }` answers `{ keep, version }` once the file is written;
 * - `{ op: 'remove', key }` answers `{ version }`, null unless a setting's file would not go.
 * @param {ReturnType<typeof createFileStorage>} store
 * @param {unknown} request
 * @returns {{ value?: string | null, keep?: boolean, version?: string | null, keys?: string[],
 *   changed?: { key: string, value: string, version: string }[], gone?: string[], error?: string }}
 */
function answerStorage(store, request) {
  const { op, key, value, versions = new Map() } = /** @type {{ op?: unknown, key?: unknown, value?: unknown, versions?: Map<string, string | null> }} */ (request ?? {});
  try {
    if (op === 'prefs') return store.prefsSince(versions);
    if (op === 'keys') return { keys: keysOf(store), ...store.prefsSince(versions) };
    if (op === 'get') return { value: store.getItem(String(key)), keep: keepsValue(String(key)) };
    if (op === 'set') {
      store.setItem(String(key), String(value));
      return { keep: keepsValue(String(key)), version: store.prefVersion(String(key)) };
    }
    if (op === 'remove') {
      store.removeItem(String(key));
      return { version: store.prefVersion(String(key)) };
    }
    return { error: `not a storage request: ${String(op)}` };
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) };
  }
}

module.exports = { STORAGE_CHANNEL, createGameStorage, answerStorage };
