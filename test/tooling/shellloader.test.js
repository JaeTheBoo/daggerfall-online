// The loader: at every start it runs the installed copy's code, or a newer signed pack of it from memory. Any doubt
// runs the installed copy; a pack that throws while it loads has failed, and the app starts again on the installed
// copy. Driven here with a stand-in for Electron's app over temp folders.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { FIXED, SHELL, INSTALLED_KEYS, packOf, tempFolder, writeFile } from '../codePackFixtures.mjs';

const require = createRequire(import.meta.url);
const { startShell, INSTALLED_SHELL_SWITCH } = require('../../app/lib/shellStart.cjs');
const { runFromMemory } = require('../../app/lib/memoryModules.cjs');
const codeStore = require('../../app/lib/codeStore.cjs');
const { INSTALLED_ONLY } = require('../../app/lib/codePack.cjs');
const { userDataFolder, USER_DATA_FOLDER } = require('../../app/lib/userDataFolder.cjs');

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const INSTALLED_VERSION = '0.2.0';

/**
 * An installed app's folder: its package, keys, code seed and a main.cjs that says it ran.
 * @param {{ seed?: object | null, pkg?: object, keys?: unknown }} [parts]
 */
function installedApp({ seed = { format: 1, version: INSTALLED_VERSION, fixed: FIXED }, pkg = { name: 'app' }, keys = { keys: INSTALLED_KEYS } } = {}) {
  const appDir = tempFolder('app');
  writeFile(join(appDir, 'package.json'), JSON.stringify(pkg));
  writeFile(join(appDir, 'lib', 'releaseKeys.json'), JSON.stringify(keys));
  writeFile(join(appDir, 'main.cjs'), "'use strict';\nglobalThis.installedRan = (globalThis.installedRan ?? 0) + 1;\n");
  if (seed) writeFile(join(appDir, 'code-seed.json'), JSON.stringify(seed));
  return appDir;
}

/** A stand-in for Electron's app that records what the loader asked of it. */
function fakeApp({ packaged = true, lock = true, appData = tempFolder('appdata') } = {}) {
  const paths = { appData };
  const calls = [];
  return {
    isPackaged: packaged,
    getVersion: () => INSTALLED_VERSION,
    getPath: (name) => paths[name],
    setPath: (name, value) => {
      paths[name] = value;
      calls.push(['setPath', name, value]);
    },
    requestSingleInstanceLock: () => {
      calls.push(['lock']);
      return lock;
    },
    quit: () => calls.push(['quit']),
    relaunch: (options) => calls.push(['relaunch', options]),
    exit: (code) => calls.push(['exit', code]),
    calls,
  };
}

/** One start of the loader: what it chose and what ran. */
function start({ app = fakeApp(), appDir = installedApp(), argv = ['exe'], env = {}, spawnProcess } = {}) {
  globalThis.installedRan = 0;
  globalThis.packRan = undefined;
  let running = null;
  let codeUp = null;
  startShell({ app, argv, env, appDir, spawnProcess, chosen: (code, up) => { running = code; codeUp = up; } });
  return { app, appDir, running, codeUp, installedRan: globalThis.installedRan, packRan: globalThis.packRan };
}

/** The store folder of a start's userData. */
const storeOf = (app) => join(app.getPath('userData'), codeStore.CODE_STORE_FOLDER);
/** A stand-in app whose userData already holds `packs`. */
function appWithPacks(packs) {
  const userData = tempFolder('userdata');
  for (const [version, bytes] of Object.entries(packs)) writeFile(join(userData, codeStore.CODE_STORE_FOLDER, codeStore.packFileName(version)), bytes);
  return { userData, env: { DAGGER_USER_DATA: userData } };
}

test('SHELLLOADER-1: a newer signed pack runs from memory, on trial, and coming up proves it', () => {
  const { userData, env } = appWithPacks({ '0.2.1': packOf('0.2.1') });
  const { app, running, codeUp, installedRan, packRan } = start({ env });
  assert.equal(packRan, 'the pack ran');
  assert.equal(installedRan, 0, 'the installed main.cjs never runs beside a pack');
  assert.deepEqual(running, { source: 'pack', version: '0.2.1', shell: SHELL, onTrial: true, why: '' });
  assert.equal(app.getPath('userData'), userData);
  assert.deepEqual(codeStore.openCodeStore({ root: storeOf(app) }).state().trial, { version: '0.2.1', starts: 1 });
  codeUp();
  codeUp();
  const state = codeStore.openCodeStore({ root: storeOf(app) }).state();
  assert.equal(state.floor, '0.2.1');
  assert.equal(state.trial, null);
  const log = readFileSync(join(storeOf(app), codeStore.LOG_FILE), 'utf8');
  assert.match(log, /ran v0\.2\.1 on trial\n.*v0\.2\.1 came up\n$/);
  assert.equal(log.match(/came up/g).length, 1, 'codeUp proves once');
  const again = start({ env });
  assert.deepEqual(again.running, { source: 'pack', version: '0.2.1', shell: SHELL, onTrial: false, why: '' }, 'once proved, no trial');
});

test('SHELLLOADER-2: userData is set first, then the single-copy lock is taken, before any choice', () => {
  const { env } = appWithPacks({ '0.2.1': packOf('0.2.1') });
  const { app } = start({ env });
  assert.deepEqual(app.calls.slice(0, 2).map((call) => call[0]), ['setPath', 'lock']);
  const second = fakeApp({ lock: false });
  const { running, installedRan, packRan } = start({ app: second, env });
  assert.equal(running.source, 'none');
  assert.equal(installedRan, 0);
  assert.equal(packRan, undefined);
  assert.deepEqual(second.calls.map((call) => call[0]), ['setPath', 'lock', 'quit']);
  assert.deepEqual(codeStore.openCodeStore({ root: storeOf(second) }).state().trial, { version: '0.2.1', starts: 1 }, 'a second copy judges nothing');
});

test('SHELLLOADER-3: the installed copy runs in every case of doubt', () => {
  const cases = [
    ['an unpackaged run', { app: fakeApp({ packaged: false }) }],
    ['a realm copy', { appDir: installedApp({ pkg: { name: 'app', dfoRealm: 'ptr' } }) }],
    ['the switch', { argv: ['exe', INSTALLED_SHELL_SWITCH] }],
    ['no code seed', { appDir: installedApp({ seed: null }) }],
    ['a seed of another version', { appDir: installedApp({ seed: { format: 1, version: '0.1.9', fixed: FIXED } }) }],
    ['installed keys that do not read', { appDir: installedApp({ keys: { keys: [{ name: 'bad', publicKey: 'x' }] } }) }],
  ];
  for (const [label, options] of cases) {
    const { env } = appWithPacks({ '0.2.1': packOf('0.2.1') });
    const { running, installedRan, packRan } = start({ env, ...options });
    assert.equal(running.source, 'installed', label);
    assert.equal(installedRan, 1, label);
    assert.equal(packRan, undefined, label);
  }
});

test('SHELLLOADER-4: a realm copy keeps its own folder, and the main game the folder its first versions made', () => {
  const appData = tempFolder('appdata');
  const realmStart = start({ app: fakeApp({ appData }), appDir: installedApp({ pkg: { name: 'app', dfoRealm: 'ptr' } }) });
  assert.equal(realmStart.app.getPath('userData'), join(appData, 'DFO Online PTR'));
  const mainStart = start({ app: fakeApp({ appData }) });
  assert.equal(mainStart.app.getPath('userData'), join(appData, USER_DATA_FOLDER), 'the folder test/ui/brand.test.js pins');
  assert.equal(userDataFolder({ appData, env: { DAGGER_USER_DATA: 'X' }, realm: { userData: 'R' } }), 'X');
});

test('SHELLLOADER-5: a pack that throws while it loads has failed: the app starts again on the installed copy', () => {
  const broken = packOf('0.2.2', { files: { 'main.cjs': "throw new Error('broken pack');\n" } });
  const { env } = appWithPacks({ '0.2.2': broken, '0.2.1': packOf('0.2.1') });
  const { app, running } = start({ env, argv: ['exe', '--play'] });
  assert.equal(running.version, '0.2.2');
  assert.deepEqual(app.calls.slice(-2), [['relaunch', { args: ['--play', INSTALLED_SHELL_SWITCH] }], ['exit', 0]]);
  const store = codeStore.openCodeStore({ root: storeOf(app) });
  assert.deepEqual(store.state().failed, ['0.2.2']);
  assert.equal(existsSync(join(storeOf(app), codeStore.packFileName('0.2.2'))), false);
  assert.match(readFileSync(join(storeOf(app), codeStore.LOG_FILE), 'utf8'), /v0\.2\.2 did not load: Error: broken pack/);
  const relaunched = start({ env, argv: ['exe', '--play', INSTALLED_SHELL_SWITCH] });
  assert.equal(relaunched.running.source, 'installed');
  const next = start({ env });
  assert.equal(next.running.version, '0.2.1', 'the next start without the switch takes the newest pack left');
});

test('SHELLLOADER-6: a pack on trial that never comes up in its starts has failed, and the installed copy runs again', () => {
  const { env } = appWithPacks({ '0.2.1': packOf('0.2.1') });
  assert.equal(start({ env }).running.onTrial, true);
  assert.equal(start({ env }).running.version, '0.2.1', 'a second start without coming up still tries it');
  const third = start({ env });
  assert.equal(third.running.source, 'installed');
  assert.match(readFileSync(join(storeOf(third.app), codeStore.LOG_FILE), 'utf8'), /v0\.2\.1 never came up: it failed\n.*ran the installed v0\.2\.0: no newer pack\n$/);
});

test('SHELLLOADER-7: a store state that does not read runs the installed copy once and starts the store over', () => {
  const { userData, env } = appWithPacks({ '0.2.1': packOf('0.2.1') });
  writeFileSync(join(userData, codeStore.CODE_STORE_FOLDER, codeStore.STATE_FILE), '{');
  assert.equal(start({ env }).running.source, 'installed');
  writeFile(join(userData, codeStore.CODE_STORE_FOLDER, codeStore.packFileName('0.2.1')), packOf('0.2.1'));
  assert.equal(start({ env }).running.source, 'pack');
});

test('MEMORY-1: pack scripts require each other and their data from memory, in the installed folder', () => {
  const appDir = installedApp();
  writeFile(join(appDir, 'lib', 'word.cjs'), "module.exports = { word: 'the installed file, never read' };\n");
  const files = new Map([
    ['main.cjs', "const first = require('./lib/first.cjs');\nmodule.exports = { first, dir: __dirname, file: __filename, version: require('./package.json').name };\n"],
    ['lib/first.cjs', "exports.word = require('./word.cjs').word;\nexports.data = require('./data.json');\nexports.second = require('./second.cjs').fromFirst();\n"],
    ['lib/second.cjs', "const first = require('./first.cjs');\nmodule.exports = { fromFirst: () => first.word };\n"],
    ['lib/word.cjs', "module.exports = { word: 'the pack word' };\n"],
    ['lib/data.json', '{ "kind": "data" }'],
  ]);
  const exported = runFromMemory({ files, entry: 'main.cjs', appDir, installedOnly: INSTALLED_ONLY });
  assert.equal(exported.first.word, 'the pack word');
  assert.deepEqual(exported.first.data, { kind: 'data' });
  assert.equal(exported.first.second, 'the pack word', 'a cycle gets the exports made so far, as Node gives them');
  assert.equal(exported.dir, appDir);
  assert.equal(exported.file, join(appDir, 'main.cjs'));
  assert.equal(exported.version, 'app', 'an installed-only file is the installed copy');
});

test('MEMORY-2: a require the pack cannot answer is refused, never read from the disk instead', () => {
  const appDir = installedApp();
  writeFile(join(appDir, 'lib', 'onDisk.cjs'), 'module.exports = 1;\n');
  for (const specifier of ['./lib/onDisk.cjs', '../outside.cjs', './lib/../../x.cjs', join(appDir, 'main.cjs')]) {
    const files = new Map([['main.cjs', `require(${JSON.stringify(specifier)});\n`]]);
    assert.throws(() => runFromMemory({ files, entry: 'main.cjs', appDir, installedOnly: INSTALLED_ONLY }), (error) => error.code === 'MODULE_NOT_FOUND', specifier);
  }
  const notText = new Map([['main.cjs', 'require(7);\n']]);
  assert.throws(() => runFromMemory({ files: notText, entry: 'main.cjs', appDir, installedOnly: INSTALLED_ONLY }), TypeError);
});

test('MEMORY-3: built-ins and packages come from the installed app, and a dynamic import works', async () => {
  const appDir = installedApp();
  writeFile(join(appDir, 'node_modules', 'installed-package', 'index.js'), "module.exports = 'from node_modules';\n");
  writeFile(join(appDir, 'node_modules', 'esm-package', 'package.json'), '{ "type": "module", "exports": "./index.js" }');
  writeFile(join(appDir, 'node_modules', 'esm-package', 'index.js'), "export const word = 'imported';\n");
  const files = new Map([
    ['main.cjs', "module.exports = { join: require('node:path').join, pkg: require('installed-package'), later: () => import('esm-package') };\n"],
  ]);
  const exported = runFromMemory({ files, entry: 'main.cjs', appDir, installedOnly: INSTALLED_ONLY });
  assert.equal(typeof exported.join, 'function');
  assert.equal(exported.pkg, 'from node_modules');
  assert.equal((await exported.later()).word, 'imported');
});

test('MEMORY-4: a script that throws leaves nothing half-loaded, and its error comes out', () => {
  const files = new Map([
    ['main.cjs', "try { require('./lib/bad.cjs'); } catch {}\nmodule.exports = require('./lib/bad.cjs');\n"],
    ['lib/bad.cjs', "globalThis.badRuns = (globalThis.badRuns ?? 0) + 1;\nthrow new Error('bad');\n"],
  ]);
  globalThis.badRuns = 0;
  assert.throws(() => runFromMemory({ files, entry: 'main.cjs', appDir: installedApp(), installedOnly: INSTALLED_ONLY }), /bad/);
  assert.equal(globalThis.badRuns, 2, 'the second require runs it again, not a half-made copy');
});

test('SHELLLOADER-8: the loader is the entry, and the shell tells it when it came up', () => {
  const pkg = JSON.parse(read('app/package.json'));
  assert.equal(pkg.main, 'loader.cjs');
  assert.ok(pkg.build.files.includes('loader.cjs') && pkg.build.files.includes('code-seed.json'));
  assert.match(read('scripts/ptrShell.mjs'), /SHELL_PARTS = Object\.freeze\(\['loader\.cjs', 'main\.cjs'/);
  assert.match(read('.gitignore'), /^app\/code-seed\.json$/m);
  const loader = read('app/loader.cjs');
  assert.ok(loader.indexOf('module.exports = {') < loader.indexOf('startShell({'), 'the exports are set before the shell runs and requires them');
  const main = read('app/main.cjs');
  assert.match(main, /const \{ codeUp, runningCode \} = require\('\.\/loader\.cjs'\);/);
  assert.match(main, /ipcMain\.on\('launcher:ready', \(e\) => \{\n  if \(!fromLauncher\(e\)\) return;\n  codeUp\(\);\n/);
  assert.match(main, /e\.sender !== gameWindow\.webContents\) return;\n  gameStore\?\.bootDone\(\);\n  codeUp\(\);\n/);
  assert.match(main, /app\.setPath\('userData', userDataFolder\(\{ appData: app\.getPath\('appData'\), env: process\.env, realm: REALM \}\)\);/);
  assert.match(main, /store: openCodeStore\(\{ root: path\.join\(app\.getPath\('userData'\), CODE_STORE_FOLDER\) \}\),/);
  assert.match(main, /const signedReleases = createSignedReleases\(\{ fetch: gameFetch, keyList: codeChannel\.keyList\(\) \}\);/, 'releases are checked with a taken key list');
  const required = require('../../app/loader.cjs');
  assert.equal(required.runningCode(), null, 'required as a module, the loader runs nothing');
  assert.doesNotThrow(() => required.codeUp());
});

test('SHELLLOADER-9: under an AppImage, the start after a failed pack runs the AppImage file again, from a shell Node starts', () => {
  const broken = packOf('0.2.2', { files: { 'main.cjs': "throw new Error('broken pack');\n" } });
  const { env } = appWithPacks({ '0.2.2': broken });
  const appImage = '/home/player/Daggerfall-Online-linux-x86_64.AppImage';
  const shells = [];
  const spawnProcess = (file, args) => {
    shells.push([file, ...args.slice(3)]);
    return { on: () => {}, unref: () => {}, stdin: null };
  };
  const { app } = start({ env: { ...env, APPIMAGE: appImage }, argv: ['exe', '--play'], spawnProcess });
  assert.deepEqual(shells, [['/bin/sh', '', appImage, '--play', INSTALLED_SHELL_SWITCH]]);
  assert.deepEqual(app.calls.slice(-1), [['exit', 0]], 'never through Electron\'s relaunch');
});
