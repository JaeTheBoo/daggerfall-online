// The game window runs in Chromium's sandbox. Its preload (app/preload.cjs) may require electron alone, so the file
// store lives in the main process (app/lib/storageHost.cjs) and the preload keeps the read cache and the list of keys.
// These tests run the real preload in a vm whose require gives out electron alone, as the sandbox's does, over the
// real store in a temporary folder: what the page reads and writes, what reaches the disk, and how often the page
// waits on the main process.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';

import { saveSlot, enumerateSaves, loadSlot, deleteSave, screenshotOf } from '../../src/systems/save/saveSlots.js';
import { appStorage } from '../../src/systems/appStorage.js';

const require = createRequire(import.meta.url);
const { STORAGE_CHANNEL, createGameStorage, answerStorage } = require('../../app/lib/storageHost.cjs');
const { savesPathOf } = require('../../app/lib/fileStorage.cjs');

const read = (file) => fs.readFileSync(new URL(`../../${file}`, import.meta.url), 'utf8');
const PRELOAD = read('app/preload.cjs');
const MAIN = read('app/main.cjs');
const SHOT_URL = `data:image/jpeg;base64,${Buffer.from([0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]).toString('base64')}`;
const VULKAN = 'ANGLE (NVIDIA, Vulkan 1.4.357 (NVIDIA NVIDIA GeForce RTX 4080 (0x00002704)), NVIDIA)';
/** The preload's own timings: a value is kept a second, the list of keys two. */
const READ_KEPT_MS = 1000;
const KEYS_KEPT_MS = 2000;

const temporaryUserData = () => fs.mkdtempSync(path.join(os.tmpdir(), 'dagger-sandbox-'));
const removeFolder = (folder) => fs.rmSync(folder, { recursive: true, force: true });

/** A document whose canvas answers getContext('webgl2') with `context` (null: no context). */
function documentWith(context) {
  return { createElement: (tag) => ({ getContext: (kind) => (tag === 'canvas' && kind === 'webgl2' ? context : null) }) };
}

/** A WebGL2 context that names `renderer` through WEBGL_debug_renderer_info, and records its own loss. */
function contextNaming(renderer) {
  const context = { lost: false, RENDERER: 0x1f01 };
  const debug = { UNMASKED_RENDERER_WEBGL: 0x9246 };
  context.getExtension = (name) => {
    if (name === 'WEBGL_debug_renderer_info') return debug;
    if (name === 'WEBGL_lose_context') return { loseContext: () => { context.lost = true; } };
    return null;
  };
  context.getParameter = (parameter) => (parameter === debug.UNMASKED_RENDERER_WEBGL ? renderer : 'WebKit WebGL');
  return context;
}

/**
 * The real preload, run as the sandbox runs it, over the real store in `userData`. The main process's answers go
 * through structuredClone, as IPC's do. `clock.now` is the page's Date.now().
 * @param {{ userData: string, clock?: { now: number }, backendProbe?: boolean, page?: object }} options
 */
function loadPreload({ userData, clock = { now: 1_000_000 }, backendProbe = false, page = documentWith(null) }) {
  const store = createGameStorage(userData);
  const asked = [];
  const sent = [];
  const answers = {
    [STORAGE_CHANNEL]: (request) => answerStorage(store, request),
    'dagger:saves-path': () => savesPathOf(userData),
    'dagger:backend-probe': () => backendProbe,
    'dagger:frames-lifted': () => false,
    'dagger:private-server': () => null,
  };
  const ipcRenderer = {
    sendSync(channel, request) {
      asked.push({ channel, request });
      if (!answers[channel]) throw new Error(`the main process has no answer on ${channel}`);
      return structuredClone(answers[channel](request));
    },
    send: (channel, payload) => sent.push({ channel, payload: structuredClone(payload) }),
    on: () => {},
    invoke: async () => null,
  };
  const exposed = {};
  const contextBridge = { exposeInMainWorld: (name, api) => { exposed[name] = api; } };
  const sandboxRequire = (name) => {
    if (name === 'electron') return { contextBridge, ipcRenderer };
    throw new Error(`a sandboxed preload cannot require ${name}`);
  };
  const sandbox = vm.createContext({
    require: sandboxRequire,
    process: { platform: 'win32', env: {}, versions: { electron: '45.6.2' } },
    document: page,
    Date: { now: () => clock.now },
  });
  vm.runInContext(PRELOAD, sandbox, { filename: 'app/preload.cjs' });
  const storageAsks = (op) => asked.filter((ask) => ask.channel === STORAGE_CHANNEL && (!op || ask.request.op === op)).length;
  return { shell: exposed.daggerShell, storage: exposed.daggerShell.storage, asked, sent, storageAsks, clock };
}

test('the game window runs in Chromium\'s sandbox, and its preload requires electron alone', () => {
  const gameWindowSource = MAIN.slice(MAIN.indexOf('async function createWindow('), MAIN.indexOf('gameWindow = win;'));
  assert.match(gameWindowSource, /preload: path\.join\(__dirname, 'preload\.cjs'\),\s*contextIsolation: true,\s*nodeIntegration: false,[^}]*sandbox: true,/,
    'sandboxed and isolated, as the launcher is');
  assert.deepEqual([...PRELOAD.matchAll(/require\(\s*['"]([^'"]+)['"]\s*\)/g)].map((match) => match[1]), ['electron'], 'no disk, no Node, no file of its own');
  const userData = temporaryUserData();
  try {
    const { shell } = loadPreload({ userData });
    assert.deepEqual(Object.keys(shell.storage).sort(), ['getItem', 'key', 'length', 'removeItem', 'setItem'], 'the five words');
    assert.equal(shell.savesPath, path.join(userData, 'Saves'), 'the Saves folder itself, from the main process');
  } finally {
    removeFolder(userData);
  }
});

test('the page\'s storage reaches the disk through the main process, in DFU\'s layout, with localStorage\'s answers', () => {
  const userData = temporaryUserData();
  try {
    const { storage } = loadPreload({ userData });
    storage.setItem('dagger.settings.v1', '{"fov":90}');
    storage.setItem('dagger.save.3', '{"name":"Aliera"}');
    storage.setItem('dagger.saveshot.3', SHOT_URL);
    assert.equal(fs.readFileSync(path.join(userData, 'Prefs', 'dagger.settings.v1'), 'utf8'), '{"fov":90}');
    assert.equal(fs.readFileSync(path.join(userData, 'Saves', 'SAVE3', 'SaveData.txt'), 'utf8'), '{"name":"Aliera"}');
    assert.ok(fs.existsSync(path.join(userData, 'Saves', 'SAVE3', 'Screenshot.jpg')), 'a real JPEG a player can open');
    assert.equal(storage.getItem('dagger.saveshot.3'), SHOT_URL);
    assert.equal(storage.getItem('dagger.absent'), null, 'absent reads as null');
    const keys = [];
    for (let index = 0; index < storage.length(); index++) keys.push(storage.key(index));
    assert.deepEqual(keys.sort(), ['dagger.save.3', 'dagger.saveshot.3', 'dagger.settings.v1']);
    storage.removeItem('dagger.settings.v1');
    assert.equal(storage.getItem('dagger.settings.v1'), null);
    assert.ok(!fs.existsSync(path.join(userData, 'Prefs', 'dagger.settings.v1')));
    assert.ok(!Array.from({ length: storage.length() }, (_, index) => storage.key(index)).includes('dagger.settings.v1'));
  } finally {
    removeFolder(userData);
  }
});

test('a read the page keeps never waits on the main process: one ask a key a second, a hand-edited file seen within it, a screenshot never kept', () => {
  const userData = temporaryUserData();
  try {
    const { storage, storageAsks, clock } = loadPreload({ userData });
    storage.setItem('dagger.account.session', 'first');
    const asksAfterWrite = storageAsks('get');
    for (let frame = 0; frame < 500; frame++) assert.equal(storage.getItem('dagger.account.session'), 'first');
    assert.equal(storageAsks('get'), asksAfterWrite, 'a value just written is the page\'s answer');
    fs.writeFileSync(path.join(userData, 'Prefs', 'dagger.account.session'), 'edited by hand');
    clock.now += READ_KEPT_MS - 1;
    assert.equal(storage.getItem('dagger.account.session'), 'first', 'kept for a second');
    clock.now += 1;
    assert.equal(storage.getItem('dagger.account.session'), 'edited by hand', 'then the store is asked again');
    assert.equal(storageAsks('get'), asksAfterWrite + 1);
    storage.setItem('dagger.saveshot.0', SHOT_URL);
    storage.getItem('dagger.saveshot.0');
    storage.getItem('dagger.saveshot.0');
    assert.equal(storageAsks('get'), asksAfterWrite + 3, 'the screenshot is read only to be shown, and never kept');
  } finally {
    removeFolder(userData);
  }
});

test('the list of keys stands two seconds, a save copied in by hand shows at the next list, and a fresh list empties the read cache', () => {
  const userData = temporaryUserData();
  try {
    const { storage, storageAsks, clock } = loadPreload({ userData });
    assert.equal(storage.length(), 0);
    fs.mkdirSync(path.join(userData, 'Saves', 'SAVE7'), { recursive: true });
    fs.writeFileSync(path.join(userData, 'Saves', 'SAVE7', 'SaveInfo.txt'), '{}');
    clock.now += KEYS_KEPT_MS - 1;
    assert.equal(storage.length(), 0, 'a sweep keeps one list');
    assert.equal(storageAsks('keys'), 1);
    storage.setItem('dagger.ui.v1', 'kept');
    fs.writeFileSync(path.join(userData, 'Prefs', 'dagger.ui.v1'), 'edited by hand');
    clock.now += 1;
    assert.equal(storage.length(), 2, 'the copied save is listed beside the page\'s own key');
    assert.ok(Array.from({ length: storage.length() }, (_, index) => storage.key(index)).includes('dagger.saveinfo.7'));
    assert.equal(storage.getItem('dagger.ui.v1'), 'edited by hand', 'written a moment ago, yet read again: the fresh list emptied the cache');
  } finally {
    removeFolder(userData);
  }
});

test('a write that fails throws in the page and lists no key, and the next read asks the store', () => {
  const userData = temporaryUserData();
  try {
    const { storage, storageAsks } = loadPreload({ userData });
    assert.equal(storage.length(), 0, 'the list stands for the rest of the test');
    fs.writeFileSync(path.join(userData, 'Prefs'), 'a file where the Prefs folder should be');
    assert.throws(() => storage.setItem('dagger.keybinds', '{}'), /./, 'the page sees the failure, as localStorage\'s QuotaExceededError');
    assert.equal(storage.length(), 0, 'no ghost key');
    const asks = storageAsks('get');
    assert.equal(storage.getItem('dagger.keybinds'), null);
    assert.equal(storageAsks('get'), asks + 1, 'nothing was kept for it');
  } finally {
    removeFolder(userData);
  }
});

test('the main process answers the game\'s own window alone, never throws, and the preload asks on its channel', () => {
  assert.match(MAIN, /ipcMain\.on\(STORAGE_CHANNEL, \(e, request\) => \{\s*if \(!fromGame\(e\)\) \{\s*e\.returnValue = \{ error: /);
  assert.ok(PRELOAD.includes(`const STORAGE_CHANNEL = '${STORAGE_CHANNEL}';`), 'one channel, spelt in both');
  const userData = temporaryUserData();
  try {
    const store = createGameStorage(userData);
    assert.match(answerStorage(store, { op: 'format' }).error, /not a storage request/);
    assert.match(answerStorage(store, null).error, /not a storage request/);
    const failing = { ...store, setItem: () => { throw new Error('ENOSPC: no space left on device'); } };
    assert.deepEqual(answerStorage(failing, { op: 'set', key: 'dagger.quicksave', value: '{}' }), { error: 'ENOSPC: no space left on device' });
  } finally {
    removeFolder(userData);
  }
});

test('the REAL saveSlots laws run through the sandboxed preload unchanged', () => {
  const previousShell = globalThis.daggerShell;
  const userData = temporaryUserData();
  try {
    globalThis.daggerShell = loadPreload({ userData }).shell;
    const storage = appStorage();
    const snapshot = { v: 1, name: 'Aliera', classicMinutes: 12345 };
    const { ok, key } = saveSlot('Aliera', 'First', snapshot, { storage, screenshot: SHOT_URL, now: 1000 });
    assert.ok(ok);
    assert.ok(fs.existsSync(path.join(userData, 'Saves', `SAVE${key}`, 'SaveInfo.txt')));
    assert.equal(screenshotOf(key, storage), SHOT_URL);
    assert.equal(saveSlot('Aliera', 'First', { ...snapshot, classicMinutes: 99 }, { storage, now: 2000 }).key, key, 'the same pair overwrites');
    assert.equal(loadSlot(key, storage).classicMinutes, 99);
    globalThis.daggerShell = loadPreload({ userData }).shell;   // a restart reads the disk again
    assert.ok(enumerateSaves(appStorage()).info.has(key));
    assert.ok(deleteSave(key, appStorage()));
    assert.ok(!fs.existsSync(path.join(userData, 'Saves', `SAVE${key}`)));
  } finally {
    if (previousShell === undefined) delete globalThis.daggerShell;
    else globalThis.daggerShell = previousShell;
    removeFolder(userData);
  }
});

test('GPU-BACKEND webgl2Report in the preload: the page\'s own WebGL2 context, its unmasked renderer, lost again at once; no context, or a throwing one, is no WebGL2; none made unless the guard asks', () => {
  const userData = temporaryUserData();
  try {
    const report = (page, backendProbe = true) => loadPreload({ userData, page, backendProbe }).sent.filter((message) => message.channel === 'dagger:backend-webgl2').map((message) => message.payload);
    const context = contextNaming(VULKAN);
    assert.deepEqual(report(documentWith(context)), [{ webgl2: true, renderer: VULKAN }]);
    assert.equal(context.lost, true, 'the probe\'s context is given back');
    assert.deepEqual(report(documentWith(null)), [{ webgl2: false, renderer: '' }]);
    const throwing = { createElement: () => ({ getContext: () => { throw new Error('no GPU'); } }) };
    assert.deepEqual(report(throwing), [{ webgl2: false, renderer: '' }]);
    const untouched = contextNaming(VULKAN);
    assert.deepEqual(report(documentWith(untouched), false), [], 'a launch with no backend switches makes no context');
    assert.equal(untouched.lost, false);
  } finally {
    removeFolder(userData);
  }
});
