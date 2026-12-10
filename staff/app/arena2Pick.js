// The game's own files for the staff site's map. The site stands on its own address, so the copy the game keeps in a
// browser is not readable here. An Admin chooses their ARENA2 folder once, and the files the map reads are kept in
// this site's own store in the browser: the Bay's four (bayLand.js) and the three Tamriel is traced from
// (continent.js). The files never leave the browser.
import { h } from './dom.js';

/** This site's own store in the browser, and the files of the game's data the map reads from it. */
export const STAFF_DB = 'dfo-staff';
export const STAFF_FILE_STORE = 'arena2';
/** The Bay's own: its towns, land, climates and regions. */
export const BAY_FILES = Object.freeze(['MAPS.BSA', 'WOODS.WLD', 'CLIMATE.PAK', 'POLITIC.PAK']);
/** Tamriel's painting, its provinces' picker and the painting's palette, as the game traces the continent from them. */
export const CONTINENT_FILES = Object.freeze(['TMAP00I0.IMG', 'TAMRIEL2.IMG', 'MAP.PAL']);
export const MAP_FILES = Object.freeze([...BAY_FILES, ...CONTINENT_FILES]);

/**
 * The map's files among those a folder pick gave, by name whatever its case: `found` each name's file, and `missing`
 * the names the folder did not hold. @param {Iterable<{ name: string }>} files
 */
export function mapFilesOf(files) {
  /** @type {Map<string, any>} */
  const found = new Map();
  for (const file of files) {
    const name = String(file?.name ?? '').toUpperCase();
    if (MAP_FILES.includes(name) && !found.has(name)) found.set(name, file);
  }
  return { found, missing: MAP_FILES.filter((name) => !found.has(name)) };
}

/**
 * The files' bytes kept in this site's store, made the first time. Answers whether every one was written.
 * @param {IDBFactory} idb @param {Map<string, ArrayBuffer>} bytes
 * @returns {Promise<boolean>}
 */
export function keepMapFiles(idb, bytes) {
  return new Promise((resolve) => {
    let request;
    try {
      request = idb.open(STAFF_DB, 1);
    } catch {
      resolve(false);
      return;
    }
    request.onupgradeneeded = () => {
      if (!request.result.objectStoreNames.contains(STAFF_FILE_STORE)) request.result.createObjectStore(STAFF_FILE_STORE);
    };
    request.onerror = () => resolve(false);
    request.onblocked = () => resolve(false);
    request.onsuccess = () => {
      const db = request.result;
      try {
        const transaction = db.transaction(STAFF_FILE_STORE, 'readwrite');
        for (const [name, buffer] of bytes) transaction.objectStore(STAFF_FILE_STORE).put(buffer, name);
        transaction.oncomplete = () => {
          db.close();
          resolve(true);
        };
        transaction.onerror = () => {
          db.close();
          resolve(false);
        };
      } catch {
        db.close();
        resolve(false);
      }
    };
  });
}

/**
 * A button that asks for the ARENA2 folder and keeps the map's files from it, then calls `onKept`. `say` shows a
 * line when the folder lacks a file or the browser keeps nothing. `words` is the button's own label.
 * @param {{ onKept: () => void, say: (words: string) => void, idb?: IDBFactory, words?: string }} deps
 */
export function arena2Button({ onKept, say, idb = globalThis.indexedDB, words = 'Choose ARENA2 folder' }) {
  const input = h('input', { type: 'file', webkitdirectory: true, multiple: true, hidden: true });
  input.addEventListener('change', async () => {
    const { found, missing } = mapFilesOf(/** @type {any} */ (input).files ?? []);
    if (missing.length) {
      say(`This folder has no ${missing.join(', ')}. Choose the ARENA2 folder itself.`);
      return;
    }
    const bytes = new Map();
    for (const [name, file] of found) bytes.set(name, await file.arrayBuffer());
    if (!idb || !(await keepMapFiles(idb, bytes))) {
      say('This browser kept nothing. Try another browser, or leave private browsing.');
      return;
    }
    onKept();
  });
  const button = h('button', { class: 'btn', type: 'button', hint: 'Choose your ARENA2 folder. The map and the town lists read its files, which stay in this browser.', onclick: () => /** @type {any} */ (input).click() }, words);
  return h('span', { class: 'arena2pick' }, button, input);
}
