// @ts-check
// The loader's work at every start: which of the shell's code runs, the installed copy's or a newer signed pack's.
//
// A pack runs only when every check passes: a packaged main-game copy, a code seed that names the installed copy's
// fixed part, a store and key list that read, and a pack that verifies (codeStore.cjs chooseCode). Any doubt runs the
// installed copy. A pack that throws while it loads has failed: the app starts again on the installed copy at once.
// Electron is handed in, so test/tooling/shellloader.test.js drives this over temp folders.
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { realmOf } = require('./realm.cjs');
const { userDataFolder } = require('./userDataFolder.cjs');
const { CODE_SEED_FILE, CODE_PACK_ENTRY, INSTALLED_ONLY, fixedOfSeed } = require('./codePack.cjs');
const { CODE_STORE_FOLDER, openCodeStore } = require('./codeStore.cjs');
const { trustedKeysOf } = require('./signingKeys.cjs');
const { runFromMemory } = require('./memoryModules.cjs');
const { relaunchApp } = require('./relaunch.cjs');

/** Start on the installed copy's code whatever packs there are: for support, and for the start after a pack failed. */
const INSTALLED_SHELL_SWITCH = '--installed-shell';

/**
 * @typedef {{ source: 'installed' | 'pack' | 'none', version: string | null, shell: string | null, onTrial: boolean,
 *   why: string }} RunningCode
 * `none`: a second copy, which only hands its start to the first and quits. `shell` is a pack's whole shell id; the
 * installed copy's is in its game seed.
 */

/** @param {string} file @returns {string | null} */
const readTextOrNull = (file) => {
  try {
    return fs.readFileSync(file, 'utf8');
  } catch {
    return null;
  }
};

/**
 * Which code this start runs: the pack to run with its store, or why the installed copy runs.
 * @param {{ app: any, argv: string[], appDir: string, realm: object | null, installedKeyList: any[],
 *   readText: (file: string) => string | null }} start
 */
function decideCode({ app, argv, appDir, realm, installedKeyList, readText }) {
  if (!app.isPackaged) return { store: null, pack: null, why: 'an unpackaged run' };
  if (realm) return { store: null, pack: null, why: 'a realm copy updates from its own feed' };
  const store = openCodeStore({ root: path.join(app.getPath('userData'), CODE_STORE_FOLDER) });
  const installedVersion = app.getVersion();
  if (argv.includes(INSTALLED_SHELL_SWITCH)) return { store, pack: null, why: `${INSTALLED_SHELL_SWITCH} asked for it` };
  const fixed = fixedOfSeed(readText(path.join(appDir, CODE_SEED_FILE)), installedVersion);
  if (!fixed) return { store, pack: null, why: 'this copy has no code seed' };
  if (store.stateUnreadable()) {
    store.reset();
    return { store, pack: null, why: 'the store state did not read, so it starts again' };
  }
  const failedVersion = store.judgeTrial();
  if (failedVersion) store.log(`v${failedVersion} never came up: it failed`);
  const keyList = store.keyListFor(installedKeyList);
  if (!keyList) return { store, pack: null, why: 'the key list does not verify' };
  const { pack, passedOver } = store.chooseCode({ installedVersion, fixed, keys: trustedKeysOf(keyList.keyList) });
  for (const line of passedOver) store.log(`passed over ${line}`);
  if (!pack) return { store, pack: null, why: 'no newer pack' };
  return { store, pack, onTrial: store.startTrial(pack.version), why: '' };
}

/**
 * Start the shell: set the userData folder, take the single-copy lock, choose the code and run it.
 * `chosen` hears what runs, and a `codeUp` that ends its trial, before any of its code runs. `spawnProcess` starts the
 * restart's shell under an AppImage (lib/relaunch.cjs), Node's spawn when not given.
 * @param {{ app: any, argv: string[], env: Record<string, string | undefined>, appDir: string,
 *   chosen: (running: RunningCode, codeUp: () => void) => void,
 *   requireInstalled?: (packPath: string) => any, readText?: (file: string) => string | null,
 *   spawnProcess?: typeof import('node:child_process').spawn }} start
 */
function startShell({ app, argv, env, appDir, chosen, requireInstalled, readText = readTextOrNull, spawnProcess }) {
  const fromInstalled = requireInstalled ?? ((/** @type {string} */ packPath) => require(path.join(appDir, packPath)));
  const realm = realmOf({ env, pkg: fromInstalled('package.json') });
  app.setPath('userData', userDataFolder({ appData: app.getPath('appData'), env, realm }));
  // a second copy hands its start to the first and quits, before it judges or changes anything
  if (!app.requestSingleInstanceLock()) {
    chosen({ source: 'none', version: null, shell: null, onTrial: false, why: 'another copy is running' }, () => {});
    app.quit();
    return;
  }
  /** @type {ReturnType<typeof decideCode>} */
  let decision;
  try {
    decision = decideCode({ app, argv, appDir, realm, installedKeyList: fromInstalled('lib/releaseKeys.json').keys, readText });
  } catch (error) {
    decision = { store: null, pack: null, why: `the check failed (${/** @type {Error} */ (error).message})` };
  }
  const { store, pack } = decision;
  if (!pack || !store) {
    store?.log(`ran the installed v${app.getVersion()}: ${decision.why}`);
    chosen({ source: 'installed', version: app.getVersion(), shell: null, onTrial: false, why: decision.why }, () => {});
    fromInstalled(CODE_PACK_ENTRY);
    return;
  }
  const onTrial = decision.onTrial === true;
  let cameUp = !onTrial;
  const codeUp = () => {
    if (cameUp) return;
    cameUp = true;
    store.prove(pack.version);
    store.log(`v${pack.version} came up`);
  };
  store.log(`ran v${pack.version}${onTrial ? ' on trial' : ''}`);
  chosen({ source: 'pack', version: pack.version, shell: pack.shell, onTrial, why: '' }, codeUp);
  try {
    runFromMemory({ files: pack.files, entry: CODE_PACK_ENTRY, appDir, installedOnly: INSTALLED_ONLY });
  } catch (error) {
    store.log(`v${pack.version} did not load: ${/** @type {Error} */ (error).stack ?? error}`);
    try {
      store.fail(pack.version);
    } catch (failError) {
      store.log(`v${pack.version} could not be marked failed: ${/** @type {Error} */ (failError).message}`);
    }
    // the switch holds this session to the installed copy even when the failure could not be written down
    relaunchApp(app, [...argv.slice(1), INSTALLED_SHELL_SWITCH], { env, spawnProcess });
    app.exit(0);
  }
}

module.exports = { INSTALLED_SHELL_SWITCH, startShell };
