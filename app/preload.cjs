// DA4: THE BRIDGE - the shell's file store, handed to the page.
//
// The game window runs in Chromium's sandbox, so this preload can require electron alone and never touches the disk.
// The store (app/lib/fileStorage.cjs) lives in the main process (app/lib/storageHost.cjs), asked over one channel. The
// page sees ONE global, `daggerShell`, whose storage speaks in FUNCTIONS (length(), key(i), getItem, setItem,
// removeItem): contextBridge cannot carry a live `length` property, so the DA1 seam (src/systems/appStorage.js) wraps
// these back into localStorage's shape. Every call is synchronous, as localStorage is, and a failed setItem throws in
// the page as localStorage's QuotaExceededError does.

'use strict';

const { contextBridge, ipcRenderer } = require('electron');

/** The channel the store answers on: app/lib/storageHost.cjs STORAGE_CHANNEL, which a sandboxed preload cannot require. */
const STORAGE_CHANNEL = 'dagger:storage';
/** What a save slot's keys start with: app/lib/fileStorage.cjs's three prefixes. Every other key is a setting. */
const SLOT_PREFIXES = ['dagger.save.', 'dagger.saveinfo.', 'dagger.saveshot.'];
/** How long a slot's text stays the page's answer, and the settings go unchecked, before the store is asked again. */
const READ_KEPT_MS = 1000;
/** How long the list of keys stands before a fresh one. */
const KEYS_KEPT_MS = 2000;
/** The longest the settings go unchecked and still answer a read: a page that read nothing for longer waits for a check. */
const SETTINGS_STAND_MS = 10_000;

/**
 * One request to the store in the main process: its answer, or its error thrown here, in the page's own call.
 * @param {{ op: string, key?: string, value?: string, versions?: Map<string, string | null> }} request
 * @returns {{ value?: string | null, keep?: boolean, version?: string | null, keys?: string[],
 *   changed?: { key: string, value: string, version: string }[], gone?: string[] }}
 */
function askStore(request) {
  const answer = ipcRenderer.sendSync(STORAGE_CHANNEL, request);
  if (!answer || typeof answer !== 'object') throw new Error('the shell did not answer the file store');
  if (answer.error) throw new Error(answer.error);
  return answer;
}

/**
 * localStorage's five words over the store. The page holds every setting, taken in one request at its first read, so a
 * read never waits on a main process that is busy. The files are checked for changes made by hand behind the reads: the
 * page asks, plays on, and takes the answer when it comes. A save slot's text is asked for by its key and kept a
 * second, a screenshot never.
 */
function createStorage() {
  const settings = new Map();   // key -> { value, version }, as the disk last held it
  const slotsKept = new Map();   // key -> { value, at }
  let settingsAt = null;   // when the settings were last checked; null: the next read waits for a check
  let isChecking = false;
  let changeCount = 0;   // every write, removal and waited-for check: an answer asked for before one is out of date
  let keyList = [];
  let keyListAt = null;

  const isSlotKey = (name) => SLOT_PREFIXES.some((prefix) => name.startsWith(prefix));
  const versionsHeld = () => new Map(Array.from(settings, ([key, { version }]) => [key, version]));
  const takeSettings = ({ changed, gone }) => {
    for (const { key, value, version } of changed) settings.set(key, { value, version });
    for (const key of gone) settings.delete(key);
    settingsAt = Date.now();
  };
  const askWithVersions = (op) => {
    changeCount++;
    const answer = askStore({ op, versions: versionsHeld() });
    takeSettings(answer);
    return answer;
  };
  const checkBehindReads = async () => {
    if (isChecking) return;
    isChecking = true;
    const countAsked = changeCount;
    try {
      const answer = await ipcRenderer.invoke(STORAGE_CHANNEL, { op: 'prefs', versions: versionsHeld() });
      if (answer?.changed && countAsked === changeCount) takeSettings(answer);
    } catch {
      // the next read asks again, and past SETTINGS_STAND_MS waits for the answer and throws what went wrong
    } finally {
      isChecking = false;
    }
  };
  const refreshKeys = () => {
    keyList = askWithVersions('keys').keys;
    keyListAt = Date.now();
    slotsKept.clear();
  };

  const readSetting = (name) => {
    const age = settingsAt === null ? Infinity : Date.now() - settingsAt;
    if (age < 0 || age >= SETTINGS_STAND_MS) askWithVersions('prefs');
    else if (age >= READ_KEPT_MS) checkBehindReads();
    return settings.get(name)?.value ?? null;
  };
  const readSlot = (name) => {
    const now = Date.now();
    const kept = slotsKept.get(name);
    if (kept && now >= kept.at && now - kept.at < READ_KEPT_MS) return kept.value;
    const { value, keep } = askStore({ op: 'get', key: name });
    if (keep) slotsKept.set(name, { value, at: now });
    return value;
  };
  const writeSetting = (name, text) => {
    changeCount++;
    try {
      settings.set(name, { value: text, version: askStore({ op: 'set', key: name, value: text }).version });
    } catch (error) {
      settingsAt = null;   // a write that fails may still have moved the file
      throw error;
    }
  };
  const writeSlot = (name, text) => {
    slotsKept.delete(name);   // a write that fails may still have moved the file: ask the store again
    const { keep } = askStore({ op: 'set', key: name, value: text });
    if (keep) slotsKept.set(name, { value: text, at: Date.now() });
  };

  return {
    length() {
      if (keyListAt === null || Date.now() - keyListAt >= KEYS_KEPT_MS) refreshKeys();
      return keyList.length;
    },
    key(index) {
      if (keyListAt === null) refreshKeys();
      return keyList[index] ?? null;
    },
    getItem(key) {
      const name = String(key);
      return isSlotKey(name) ? readSlot(name) : readSetting(name);
    },
    setItem(key, value) {
      const name = String(key);
      const text = String(value);
      if (isSlotKey(name)) writeSlot(name, text);
      else writeSetting(name, text);
      if (!keyList.includes(name)) keyList.push(name);   // after the write: a failed one adds no ghost key
    },
    removeItem(key) {
      const name = String(key);
      slotsKept.delete(name);
      changeCount++;
      if (askStore({ op: 'remove', key: name }).version === null) settings.delete(name);   // a file that would not go still reads
      const index = keyList.indexOf(name);
      if (index !== -1) keyList.splice(index, 1);
    },
  };
}

/** The game page's own WebGL2 context, made once on a launch that took a graphics backend's switches: { webgl2, renderer }.
 *  `renderer` is the unmasked one (WEBGL_debug_renderer_info), ANGLE's string as getGPUInfo gives it. The context is lost
 *  again at once, so the page's own count of contexts is untouched. Never throws. */
function webgl2Report(doc) {
  let gl = null;
  try {
    gl = doc.createElement('canvas').getContext('webgl2');
  } catch {
    gl = null;
  }
  if (!gl) return { webgl2: false, renderer: '' };
  let renderer = '';
  try {
    const debug = gl.getExtension('WEBGL_debug_renderer_info');
    renderer = String(gl.getParameter(debug ? debug.UNMASKED_RENDERER_WEBGL : gl.RENDERER) ?? '');
    gl.getExtension('WEBGL_lose_context')?.loseContext();
  } catch {
    // a context that made it but answers nothing still proves WebGL2; the renderer stays unknown
  }
  return { webgl2: true, renderer };
}

const store = createStorage();

// GPU-BACKEND: on a launch that took a graphics backend's switches, this page's own WebGL2 context, made before any game
// script and told to the shell's guard (app/lib/graphicsBackend.cjs watchBackend pageReport)
if (ipcRenderer.sendSync('dagger:backend-probe') === true) ipcRenderer.send('dagger:backend-webgl2', webgl2Report(document));

// DA8: an update that arrived while the game runs (app/main.cjs tellGame).
// Heard HERE, before any game script, and kept - the page subscribes from
// its boot (src/systems/shellUpdates.js), which a download finishing
// early can beat.
let updateHeard = null;
const updateListeners = [];
ipcRenderer.on('dagger:update-ready', (_e, info) => {
  updateHeard = info;
  for (const cb of updateListeners) cb(info);
});

contextBridge.exposeInMainWorld('daggerShell', {
  // Enough identity for an about-line; never load-bearing.
  platform: process.platform,
  versions: { app: process.env.npm_package_version ?? '', electron: process.versions.electron },
  savesPath: ipcRenderer.sendSync('dagger:saves-path'),   // where the saves actually are, not the root above them
  // ESC-LOCK (2026-09-27): a pointer-lock request the page lost for want of a gesture (an Escape close after the
  // player ended the lock) is re-run by the main process AS a gesture (src/player/pointerLock.js shellRelock)
  relockPointer: () => ipcRenderer.send('dagger:relock'),
  // The game's own Discord sign-in: the way back the system browser is sent to, opened and waited on in the main
  // process (lib/discordBack.cjs), since a page cannot listen on a port. `open()` answers the loopback address;
  // `wait(state)` answers `{ state, pass }` once the browser comes back, or null.
  discordBack: {
    open: () => ipcRenderer.invoke('dagger:discord-back-open'),
    wait: (state) => ipcRenderer.invoke('dagger:discord-back-wait', state),
  },
  // DA8: { version, manual, kind } - `manual` when this copy updates by hand (the notice transport); `kind` what putting
  // it in place takes: 'game' reloads the page, 'code' and 'installer' restart the app
  onUpdateReady: (cb) => {
    updateListeners.push(cb);
    if (updateHeard) cb(updateHeard);
    // DA13: the game's boot subscribes once its entry, its language and two of its own lazily loaded modules ran (src/main.js)
    // - the word that it came up, which proves a version on trial (app/main.cjs dagger:game-up, gameStore.bootDone)
    ipcRenderer.send('dagger:game-up');
  },
  // UPDATE-RESTART: the update screen's end in the app - the update the shell holds is put in place and the app reopens
  // on it (app/main.cjs restartForUpdate); a reload would play this copy again
  restartForUpdate: () => ipcRenderer.send('dagger:restart-for-update'),
  // The game's Update button, once the page has saved: the update the shell holds is put in place the quickest way it
  // can be - a version of the game reloads the page, anything else restarts the app (app/main.cjs applyUpdate)
  applyUpdate: () => ipcRenderer.send('dagger:apply-update'),
  // FPS-VSYNC (AUDIT 28e): this launch lifted Chromium's wait (VSync off when it started) - the page paces its frames
  framesLifted: ipcRenderer.sendSync('dagger:frames-lifted') === true,
  // GPU-TRAIL (src/render/gpuTrail.js): the GPU's last samples, handed over with each one - kept by the shell and written
  // to crash.log when a process stops. Not sync: the renderer never waits on it.
  gpuTrail: (trail) => ipcRenderer.send('dagger:gpu-trail', trail),
  // The private server the launcher hosts or joined - { url } - or null for the main servers. Read once
  // here, before any game script: a local character loaded this run plays online there (src/net/privateServer.js)
  privateServer: ipcRenderer.sendSync('dagger:private-server'),
  storage: {
    length: () => store.length(),
    key: (i) => store.key(i),
    getItem: (k) => store.getItem(k),
    setItem: (k, v) => store.setItem(k, v),
    removeItem: (k) => store.removeItem(k),
  },
});
