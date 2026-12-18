// The game window runs in Chromium's sandbox. Its preload (app/preload.cjs) may require electron alone, so the file
// store lives in the main process (app/lib/storageHost.cjs) and the preload keeps the settings and the list of keys.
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
const { savesPathOf, SAVE_DATA_PREFIX, SAVE_INFO_PREFIX, SAVE_SHOT_PREFIX } = require('../../app/lib/fileStorage.cjs');

const read = (file) => fs.readFileSync(new URL(`../../${file}`, import.meta.url), 'utf8');
const PRELOAD = read('app/preload.cjs');
const MAIN = read('app/main.cjs');
const SHOT_URL = `data:image/jpeg;base64,${Buffer.from([0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]).toString('base64')}`;
const VULKAN = 'ANGLE (NVIDIA, Vulkan 1.4.357 (NVIDIA NVIDIA GeForce RTX 4080 (0x00002704)), NVIDIA)';
/** The preload's own timings: a slot's text is kept and the settings go unchecked a second, the list of keys stands two,
 *  and a read waits for a check once the settings have gone unchecked for ten. */
const READ_KEPT_MS = 1000;
const KEYS_KEPT_MS = 2000;
const SETTINGS_STAND_MS = 10_000;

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
 * through structuredClone, as IPC's do. `clock.now` is the page's Date.now(). `storageAsks` counts the requests the page
 * waited on; one it did not wait on is answered at once by the store and reaches the page at `deliver()`.
 * @param {{ userData: string, clock?: { now: number }, backendProbe?: boolean, page?: object }} options
 */
function loadPreload({ userData, clock = { now: 1_000_000 }, backendProbe = false, page = documentWith(null) }) {
  const store = createGameStorage(userData);
  const asked = [];
  const sent = [];
  const onTheWay = [];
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
    invoke: (channel, request) => new Promise((resolve) => {
      const answer = structuredClone(answers[channel](request));
      onTheWay.push(() => resolve(answer));
    }),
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
  const deliver = async () => {
    for (const arrive of onTheWay.splice(0)) arrive();
    await new Promise(setImmediate);
  };
  return { shell: exposed.daggerShell, storage: exposed.daggerShell.storage, asked, sent, storageAsks, onTheWay, deliver, clock };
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

/** A setting's file, written by hand. */
const writeByHand = (userData, key, text) => {
  fs.mkdirSync(path.join(userData, 'Prefs'), { recursive: true });
  fs.writeFileSync(path.join(userData, 'Prefs', key), text);
};

test('the first read takes every setting in one request, and no later read of one waits, whether it is there or not', async () => {
  const userData = temporaryUserData();
  try {
    for (let index = 0; index < 60; index++) writeByHand(userData, `dagger.setting.${index}`, `value ${index}`);
    const { storage, storageAsks, deliver, clock } = loadPreload({ userData });
    for (let second = 0; second < 30; second++) {
      for (let index = 0; index < 60; index++) assert.equal(storage.getItem(`dagger.setting.${index}`), `value ${index}`);
      assert.equal(storage.getItem('dagger.absent'), null);
      clock.now += READ_KEPT_MS;
      await deliver();
    }
    assert.equal(storageAsks(), 1, 'one request waited on, in half a minute of reads');
  } finally {
    removeFolder(userData);
  }
});

test('a setting edited, added or deleted by hand is found behind the reads, and the page never waits for it', async () => {
  const userData = temporaryUserData();
  try {
    writeByHand(userData, 'dagger.keybinds', 'old');
    writeByHand(userData, 'dagger.deleted', 'old');
    const { storage, storageAsks, onTheWay, deliver, clock } = loadPreload({ userData });
    assert.equal(storage.getItem('dagger.keybinds'), 'old');
    writeByHand(userData, 'dagger.keybinds', 'edited by hand');
    writeByHand(userData, 'dagger.added', 'copied in');
    fs.rmSync(path.join(userData, 'Prefs', 'dagger.deleted'));
    clock.now += READ_KEPT_MS - 1;
    storage.getItem('dagger.keybinds');
    assert.equal(onTheWay.length, 0, 'the files are left alone for a second');
    clock.now += 1;
    for (let frame = 0; frame < 500; frame++) assert.equal(storage.getItem('dagger.keybinds'), 'old', 'the page plays on');
    assert.equal(onTheWay.length, 1, 'one check on its way, however many reads');
    await deliver();
    assert.equal(storage.getItem('dagger.keybinds'), 'edited by hand');
    assert.equal(storage.getItem('dagger.added'), 'copied in');
    assert.equal(storage.getItem('dagger.deleted'), null);
    assert.equal(storageAsks(), 1, 'nothing but the first read was waited on');
  } finally {
    removeFolder(userData);
  }
});

test('a check that was on its way when the page wrote, removed or listed is dropped: the page never reads back what it replaced', async () => {
  const userData = temporaryUserData();
  try {
    writeByHand(userData, 'dagger.unsent', 'one');
    const { storage, onTheWay, deliver, clock } = loadPreload({ userData });
    const startCheck = (text) => {
      writeByHand(userData, 'dagger.unsent', text);
      clock.now += READ_KEPT_MS;
      storage.getItem('dagger.unsent');
      assert.equal(onTheWay.length, 1);
    };
    assert.equal(storage.getItem('dagger.unsent'), 'one');
    startCheck('by hand');
    storage.setItem('dagger.unsent', 'the page\'s own');
    await deliver();
    assert.equal(storage.getItem('dagger.unsent'), 'the page\'s own');
    await deliver();
    startCheck('by hand again');
    storage.removeItem('dagger.unsent');
    await deliver();
    assert.equal(storage.getItem('dagger.unsent'), null);
    await deliver();
    startCheck('by hand, a third time');
    writeByHand(userData, 'dagger.unsent', 'the newest of them');
    storage.length();
    await deliver();
    assert.equal(storage.getItem('dagger.unsent'), 'the newest of them');
  } finally {
    removeFolder(userData);
  }
});

test('a page that read nothing for ten seconds waits for a check, and only what changed is sent again', () => {
  const userData = temporaryUserData();
  try {
    writeByHand(userData, 'dagger.large', 'x'.repeat(1_000_000));
    writeByHand(userData, 'dagger.keybinds', 'old');
    const { storage, asked, storageAsks, clock } = loadPreload({ userData });
    storage.getItem('dagger.keybinds');
    storage.setItem('dagger.ui.v1', 'the page\'s own');
    writeByHand(userData, 'dagger.keybinds', 'edited by hand');
    clock.now += SETTINGS_STAND_MS;
    assert.equal(storage.getItem('dagger.keybinds'), 'edited by hand', 'the read that finds the page idle waits');
    assert.equal(storageAsks('prefs'), 2);
    const { versions } = asked.at(-1).request;
    assert.deepEqual(answerStorage(createGameStorage(userData), { op: 'prefs', versions }).changed.map(({ key }) => key), ['dagger.keybinds'],
      'neither the large file nor the page\'s own write');
    clock.now -= SETTINGS_STAND_MS;
    storage.getItem('dagger.keybinds');
    assert.equal(storageAsks('prefs'), 3, 'a clock set back is a check waited for, never ten seconds without one');
  } finally {
    removeFolder(userData);
  }
});

test('a save slot\'s text is asked for by its key and kept a second, a screenshot never', () => {
  const userData = temporaryUserData();
  try {
    const { storage, storageAsks, clock } = loadPreload({ userData });
    storage.setItem('dagger.save.0', 'first');
    for (let read = 0; read < 10; read++) assert.equal(storage.getItem('dagger.save.0'), 'first');
    assert.equal(storageAsks('get'), 0, 'a text just written is the page\'s answer');
    fs.writeFileSync(path.join(userData, 'Saves', 'SAVE0', 'SaveData.txt'), 'edited by hand');
    clock.now += READ_KEPT_MS - 1;
    assert.equal(storage.getItem('dagger.save.0'), 'first', 'kept for a second');
    clock.now += 1;
    assert.equal(storage.getItem('dagger.save.0'), 'edited by hand', 'then the store is asked again');
    storage.setItem('dagger.saveshot.0', SHOT_URL);
    storage.getItem('dagger.saveshot.0');
    storage.getItem('dagger.saveshot.0');
    assert.equal(storageAsks('get'), 3, 'the screenshot is read only to be shown, and never kept');
  } finally {
    removeFolder(userData);
  }
});

test('the list of keys stands two seconds, a save copied in by hand shows at the next list, and a fresh list reads every text again', () => {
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
    storage.setItem('dagger.save.1', 'kept');
    writeByHand(userData, 'dagger.ui.v1', 'edited by hand');
    fs.writeFileSync(path.join(userData, 'Saves', 'SAVE1', 'SaveData.txt'), 'edited by hand');
    clock.now += 1;
    assert.equal(storage.length(), 3, 'the copied save is listed beside the page\'s own keys');
    assert.ok(Array.from({ length: storage.length() }, (_, index) => storage.key(index)).includes('dagger.saveinfo.7'));
    assert.equal(storage.getItem('dagger.ui.v1'), 'edited by hand', 'a setting written a moment ago came with the list');
    assert.equal(storage.getItem('dagger.save.1'), 'edited by hand', 'and a slot\'s text is asked for again');
  } finally {
    removeFolder(userData);
  }
});

test('a write that fails throws in the page and lists no key, and the next read waits for what is on the disk', () => {
  const userData = temporaryUserData();
  try {
    const { storage, storageAsks } = loadPreload({ userData });
    assert.equal(storage.length(), 0, 'the list stands for the rest of the test');
    fs.writeFileSync(path.join(userData, 'Prefs'), 'a file where the Prefs folder should be');
    assert.throws(() => storage.setItem('dagger.keybinds', '{}'), /./, 'the page sees the failure, as localStorage\'s QuotaExceededError');
    assert.equal(storage.length(), 0, 'no ghost key');
    const asks = storageAsks('prefs');
    assert.equal(storage.getItem('dagger.keybinds'), null);
    assert.equal(storageAsks('prefs'), asks + 1, 'the settings were checked again');
  } finally {
    removeFolder(userData);
  }
});

test('a setting whose file would not go still reads', () => {
  const userData = temporaryUserData();
  try {
    const { storage } = loadPreload({ userData });
    storage.setItem('dagger.keybinds', '{}');
    const rmSync = fs.rmSync;
    fs.rmSync = () => { throw new Error('EBUSY: another program holds the file'); };
    try { storage.removeItem('dagger.keybinds'); } finally { fs.rmSync = rmSync; }
    assert.equal(storage.getItem('dagger.keybinds'), '{}');
    storage.removeItem('dagger.keybinds');
    assert.equal(storage.getItem('dagger.keybinds'), null);
  } finally {
    removeFolder(userData);
  }
});

test('the main process answers the game\'s own window alone, never throws, and the preload asks on its channel', () => {
  assert.match(MAIN, /const storageAnswer = \(e, request\) => \{\s*if \(!fromGame\(e\)\) return \{ error: /);
  assert.match(MAIN, /ipcMain\.on\(STORAGE_CHANNEL, \(e, request\) => \{ e\.returnValue = storageAnswer\(e, request\); \}\);\s*ipcMain\.handle\(STORAGE_CHANNEL, storageAnswer\);/,
    'one gate, for a page that waits and one that does not');
  assert.ok(PRELOAD.includes(`const STORAGE_CHANNEL = '${STORAGE_CHANNEL}';`), 'one channel, spelt in both');
  assert.ok(PRELOAD.includes(`const SLOT_PREFIXES = ['${SAVE_DATA_PREFIX}', '${SAVE_INFO_PREFIX}', '${SAVE_SHOT_PREFIX}'];`), 'one spelling of a slot\'s keys');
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
