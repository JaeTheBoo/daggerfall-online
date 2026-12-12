// @ts-check
// The shell's code through releases: each release builds and signs a code pack, every installer names its fixed part,
// and a copy takes a release's game and code pack together when only the shell's code moved. The release side runs
// over temp folders with test keys; the store, the channel and the launcher run as they do in the app; the wiring in
// app/main.cjs and the workflow are pinned by their source.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import {
  SIGNED_RELEASE_FILES,
  appFilesAt,
  codePackOf,
  codePackProblems,
  fixedId,
  gameSeed,
  judgeDelta,
  packGame,
  releaseStatementOf,
  shellId,
  signRelease,
  unansweredRequires,
} from '../../scripts/desktopRelease.mjs';
import { signTrustedKeys } from '../../tools/signKeyList.mjs';
import { FIXED, OTHER_FIXED, SHELL, MAIN, BACKUP, INSTALLED_KEYS, codePack, newKey, packOf, tempFolder } from '../codePackFixtures.mjs';

const require = createRequire(import.meta.url);
const releaseSignature = require('../../app/lib/releaseSignature.cjs');
const gameChannel = require('../../app/lib/gameChannel.cjs');
const { openGameStore } = require('../../app/lib/gameStore.cjs');
const { openCodeStore } = require('../../app/lib/codeStore.cjs');
const { createCodeChannel, codeAssetsOf } = require('../../app/lib/codeChannel.cjs');
const launcherState = require('../../app/lib/launcherState.cjs');
const { RELEASES_URL } = require('../../app/lib/downloads.cjs');

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const readRepo = (/** @type {string} */ repoPath) => readFileSync(join(ROOT, repoPath), 'utf8');
const TAG = 'app-v0.3.120';
const COMMIT = 'c'.repeat(40);
const RUNNING_SHELL = 'a'.repeat(64);

/**
 * A fake git for fixedId: app/'s files with their object ids, and one outside input.
 * @param {Record<string, string>} appObjects path from app/ -> object id
 */
function fakeGit(appObjects) {
  return (/** @type {string[]} */ args) => {
    if (args[0] === 'ls-tree') {
      return Object.entries(appObjects).map(([appPath, object]) => `100644 blob ${object}\tapp/${appPath}`).join('\0');
    }
    if (args[0] === 'rev-parse') return `object-of-${args[1]}`;
    throw new Error(`fake git: ${args.join(' ')}`);
  };
}

test('SHELLCHANNEL-1: a change to the main process scripts keeps the fixed part, any other shell change moves it', () => {
  const inputs = ['app', 'public/icons/icon-512.png'];
  const before = { 'main.cjs': 'm1', 'lib/gameStore.cjs': 'g1', 'loader.cjs': 'l1', 'preload.cjs': 'p1', 'lib/releaseKeys.json': 'k1' };
  const fixedBefore = fixedId(fakeGit(before), 'HEAD', inputs);
  assert.match(fixedBefore, /^[0-9a-f]{64}$/);
  assert.equal(fixedId(fakeGit({ ...before, 'main.cjs': 'm2', 'lib/gameStore.cjs': 'g2' }), 'HEAD', inputs), fixedBefore, 'code a pack carries');
  assert.equal(fixedId(fakeGit({ ...before, 'lib/new.cjs': 'n1' }), 'HEAD', inputs), fixedBefore, 'a new script under lib/');
  for (const moved of ['loader.cjs', 'preload.cjs', 'lib/releaseKeys.json']) {
    assert.notEqual(fixedId(fakeGit({ ...before, [moved]: 'changed' }), 'HEAD', inputs), fixedBefore, moved);
  }
  assert.notEqual(fixedId(fakeGit(before), 'HEAD', ['app', 'src/ui/menu/menuPad.js']), fixedBefore, 'an outside input counts');
  const files = appFilesAt(fakeGit(before), 'HEAD');
  assert.deepEqual(files.map((appFile) => appFile.path), Object.keys(before).sort(), 'git\'s list, in path order');
});

test('SHELLCHANNEL-2: the pack the release builds from this app carries its main process code, and every require it makes is answered', () => {
  const pack = codePackOf({ version: '0.3.120', commit: COMMIT, fixed: FIXED, shell: SHELL }, { root: ROOT });
  const paths = Object.keys(pack.files);
  assert.ok(paths.includes('main.cjs') && paths.includes('lib/gameStore.cjs') && paths.includes('lib/codeChannel.cjs'));
  for (const packPath of paths) assert.ok(codePack.isCodePackFile(packPath), packPath);
  for (const installed of codePack.INSTALLED_ONLY) {
    assert.ok(!paths.includes(installed), `${installed} is the installed copy's`);
    assert.ok(existsSync(join(ROOT, 'app', installed)), `${installed} is in the app`);
  }
  assert.deepEqual(unansweredRequires(pack.files, codePack.INSTALLED_ONLY), [], 'memoryModules answers every relative require');
  assert.deepEqual(unansweredRequires({ 'main.cjs': "require('./lib/gone.cjs')" }, []), ['main.cjs requires ./lib/gone.cjs']);
  const signed = codePack.signCodePack(pack, MAIN.privateKey);
  assert.ok(signed.length < codePack.CODE_PACK_MAX_BYTES / 4, `${signed.length} bytes, far under the cap`);
  assert.ok(existsSync(join(ROOT, 'app/lib/arena2Probe.cjs')), 'the probe a utility process starts from its file');
  assert.match(readRepo('app/main.cjs'), /const PROBE = path\.join\(__dirname, 'lib', 'arena2Probe\.cjs'\);/);
});

/** A release's folder with every signed file but the pack and the statement, as the legs hand them on. */
function releaseFolder() {
  const dir = tempFolder('shell-release');
  for (const name of SIGNED_RELEASE_FILES) {
    if (name !== codePack.CODE_PACK_RELEASE_FILE) writeFileSync(join(dir, name), name);
  }
  return dir;
}

test('SHELLCHANNEL-3: signing a release builds and signs its code pack first, and the statement lists it', () => {
  const dir = releaseFolder();
  const outDir = join(dir, 'signed');
  const keyListFile = join(tempFolder('no-key-list'), 'signedKeyList.json');
  const written = signRelease(
    { dir, outDir, tag: TAG, commit: COMMIT, fixed: FIXED, shell: SHELL, privateKey: MAIN.privateKey },
    { root: ROOT, keyListFile, keyList: INSTALLED_KEYS },
  );
  assert.deepEqual(written, [codePack.CODE_PACK_RELEASE_FILE, releaseSignature.RELEASE_STATEMENT_FILE]);
  const keys = releaseSignature.trustedKeysOf(INSTALLED_KEYS);
  const statement = releaseSignature.readReleaseStatement(readFileSync(join(outDir, releaseSignature.RELEASE_STATEMENT_FILE)), { keys, tag: TAG });
  const packBytes = readFileSync(join(outDir, codePack.CODE_PACK_RELEASE_FILE));
  assert.doesNotThrow(() => releaseSignature.checkSignedBytes(statement, codePack.CODE_PACK_RELEASE_FILE, packBytes));
  const pack = codePack.readCodePack(packBytes, { keys });
  assert.deepEqual([pack.version, pack.commit, pack.fixed, pack.shell], ['0.3.120', COMMIT, FIXED, SHELL]);
  assert.deepEqual(codePackProblems(dir, TAG, COMMIT, INSTALLED_KEYS), []);
  assert.match(codePackProblems(dir, 'app-v0.3.121', COMMIT, INSTALLED_KEYS).join(), /the code pack is v0\.3\.120, the release app-v0\.3\.121/);
  assert.match(codePackProblems(dir, TAG, 'd'.repeat(40), INSTALLED_KEYS).join(), /built from c+, the release from d+/);
  writeFileSync(join(dir, codePack.CODE_PACK_RELEASE_FILE), packOf('0.3.120', { key: newKey('stranger').privateKey }));
  assert.match(codePackProblems(dir, TAG, COMMIT, INSTALLED_KEYS).join(), /the code pack does not check out/);
  const stranger = newKey('stranger').privateKey;
  assert.throws(
    () => signRelease({ dir: releaseFolder(), outDir: join(tempFolder('out'), 'x'), tag: TAG, commit: COMMIT, fixed: FIXED, shell: SHELL, privateKey: stranger }, { root: ROOT, keyListFile, keyList: INSTALLED_KEYS }),
    /does not trust/,
    'a key the shell does not trust signs no pack',
  );
});

test('SHELLCHANNEL-4: a key list the backup key signed rides every release while it is in the tree, and no other list does', () => {
  const keysFolder = tempFolder('key-list');
  const keysFile = join(keysFolder, 'releaseKeys.json');
  const listFile = join(keysFolder, 'signedKeyList.json');
  writeFileSync(keysFile, JSON.stringify({ keys: INSTALLED_KEYS }));
  const backupPem = String(BACKUP.privateKey.export({ format: 'pem', type: 'pkcs8' }));
  assert.deepEqual(signTrustedKeys({ privateKeyPem: backupPem, keysFile, listFile }), { serial: 1, names: ['main', 'backup'] });
  assert.equal(signTrustedKeys({ privateKeyPem: backupPem, keysFile, listFile }).serial, 2, 'each list one past the last');
  const mainPem = String(MAIN.privateKey.export({ format: 'pem', type: 'pkcs8' }));
  assert.throws(() => signTrustedKeys({ privateKeyPem: mainPem, keysFile, listFile: join(keysFolder, 'other.json') }), /signs key lists|does not trust/);
  const dir = releaseFolder();
  const written = signRelease(
    { dir, outDir: join(dir, 'signed'), tag: TAG, commit: COMMIT, fixed: FIXED, shell: SHELL, privateKey: MAIN.privateKey },
    { root: ROOT, keyListFile: listFile, keyList: INSTALLED_KEYS },
  );
  assert.ok(written.includes(codePack.KEY_LIST_RELEASE_FILE));
  assert.deepEqual(codePackProblems(dir, TAG, COMMIT, INSTALLED_KEYS), []);
  writeFileSync(join(dir, codePack.KEY_LIST_RELEASE_FILE), codePack.signKeyList({ serial: 3, keys: [MAIN.entry] }, MAIN.privateKey));
  assert.match(codePackProblems(dir, TAG, COMMIT, INSTALLED_KEYS).join(), /the key list does not check out/);
  const mainSignedList = join(keysFolder, 'main-signed.json');
  writeFileSync(mainSignedList, codePack.signKeyList({ serial: 3, keys: [MAIN.entry] }, MAIN.privateKey));
  assert.throws(
    () => signRelease({ dir: releaseFolder(), outDir: join(tempFolder('out'), 'x'), tag: TAG, commit: COMMIT, fixed: FIXED, shell: SHELL, privateKey: MAIN.privateKey }, { root: ROOT, keyListFile: mainSignedList, keyList: INSTALLED_KEYS }),
    (error) => error.code === 'unknown-key',
    'a release never carries a list main signed',
  );
});

test('SHELLCHANNEL-5: the game rides the channel when only the shell code moved, and its share is held to the cap', () => {
  const manifest = (/** @type {string} */ shell, /** @type {number} */ changed) => ({
    version: '0.1.2',
    shell,
    pack: { size: 100 },
    files: [{ sha256: `x${changed}`, length: changed }, { sha256: 'same', length: 100 - changed }],
  });
  const previous = { ...manifest(SHELL, 10), version: '0.1.1', files: [{ sha256: 'old', length: 10 }, { sha256: 'same', length: 90 }] };
  const codeOnly = judgeDelta(previous, manifest(RUNNING_SHELL, 10), { shellChanged: true, fixedSame: true });
  assert.deepEqual(codeOnly.problems, []);
  assert.match(codeOnly.said, /the shell code changed: this release goes out as a code pack/);
  const heavy = judgeDelta({ ...previous, files: [{ sha256: 'old', length: 100 }] }, manifest(RUNNING_SHELL, 90), { shellChanged: true, fixedSame: true });
  assert.match(heavy.problems.join(), /no longer the files that changed/, 'a code-pack release re-downloading most of the game fails');
  const installer = judgeDelta({ ...previous, files: [{ sha256: 'old', length: 100 }] }, manifest(RUNNING_SHELL, 90), { shellChanged: true, fixedSame: false });
  assert.deepEqual(installer.problems, []);
  assert.match(installer.said, /goes out by the installer/);
});

test('SHELLCHANNEL-6: a release whose game was built for another shell takes the code route only where a pack can carry it', () => {
  const seed = { shell: SHELL };
  const release = { channel: gameChannel.GAME_CHANNEL, version: '0.2.0', shell: RUNNING_SHELL };
  assert.deepEqual(gameChannel.routeFor({ seed, manifest: release }), { route: 'installer', why: 'the release changes the app itself' });
  assert.deepEqual(gameChannel.routeFor({ seed, manifest: release, codeCarried: true }), { route: 'code', why: '' });
  assert.equal(gameChannel.routeFor({ seed, manifest: release, shell: RUNNING_SHELL }).route, 'game', 'a pack built for it runs');
  assert.equal(gameChannel.routeFor({ seed, manifest: release, codeCarried: true, failed: ['0.2.0'] }).route, 'installer');
  assert.equal(gameChannel.routeFor({ seed, manifest: { ...release, channel: 99 }, codeCarried: true }).route, 'installer');
});

/** A game build: its dist on disk, its pack and manifest, and its seed. */
function gameBuild(root, name, version, shell, entryText) {
  const dist = join(root, name, 'dist');
  for (const [gamePath, bytes] of Object.entries({ 'play/index.html': entryText, 'assets/a.js': `const a = '${name}';` })) {
    mkdirSync(dirname(join(dist, gamePath)), { recursive: true });
    writeFileSync(join(dist, gamePath), bytes);
  }
  const out = join(root, name, 'release');
  const manifest = packGame(dist, out, { version, update: null, shell });
  return { dist, manifest, pack: readFileSync(join(out, gameChannel.GAME_FILES.pack)), seed: gameSeed(dist, { version, shell }) };
}

/** The pack's host, one range a request. @param {Buffer} pack */
const rangesOf = (pack) => async (/** @type {number} */ start, /** @type {number} */ end) => ({
  status: 206,
  contentRange: `bytes ${start}-${end - 1}/${pack.length}`,
  bytes: Buffer.from(pack.subarray(start, end)),
});

test('SHELLCHANNEL-7: a game version plays only on the shell it was built for', async () => {
  const root = tempFolder('shell-game');
  const installed = gameBuild(root, 'v1', '0.1.1', SHELL, '<p>one</p>');
  const codeRelease = gameBuild(root, 'v2', '0.1.2', RUNNING_SHELL, '<p>two</p>');
  const gameRoot = join(root, 'Game');
  const onInstalled = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist });
  assert.equal(onInstalled.shell, SHELL, 'the installed copy\'s shell by default');
  await onInstalled.stage(codeRelease.manifest, { fetchRange: rangesOf(codeRelease.pack) });
  assert.equal(JSON.parse(readFileSync(join(gameRoot, 'v0.1.2', 'index.json'), 'utf8')).shell, RUNNING_SHELL, 'the index names its shell');
  assert.throws(() => onInstalled.activate('0.1.2'), (error) => error.code === 'shell', 'never under the installed code');
  onInstalled.markReady('0.1.2');
  // the pack did not run: the readied version is dropped, never played on the installed code
  const stillInstalled = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist });
  assert.deepEqual(stillInstalled.startup(), {});
  assert.equal(stillInstalled.version(), '0.1.1');
  assert.equal(stillInstalled.ready(), null);
  // the pack runs: its game is played on it
  await stillInstalled.stage(codeRelease.manifest, { fetchRange: rangesOf(codeRelease.pack) });
  stillInstalled.markReady('0.1.2');
  const onPack = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist, shell: RUNNING_SHELL, codeOnTrial: true });
  assert.deepEqual(onPack.startup(), { activated: '0.1.2' });
  onPack.bootStarting();
  // its first boot never came up, but the pack is on trial too: the game gets the pack's starts
  const secondStart = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist, shell: RUNNING_SHELL, codeOnTrial: true });
  assert.deepEqual(secondStart.startup(), {});
  assert.equal(secondStart.version(), '0.1.2');
  // the pack failed and the installed code runs again: the game it was built for gives way to the install's own
  const afterFailure = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist });
  const did = afterFailure.startup();
  assert.equal(did.rolledBack, '0.1.2');
  assert.equal(afterFailure.version(), '0.1.1');
  assert.ok(!existsSync(join(gameRoot, 'v0.1.2')));
});

test('SHELLCHANNEL-8: a version in use that was built for another shell gives way to the newest that fits, or stays when none does', async () => {
  const root = tempFolder('shell-leave');
  const installed = gameBuild(root, 'v1', '0.1.1', SHELL, '<p>one</p>');
  const codeRelease = gameBuild(root, 'v2', '0.1.2', RUNNING_SHELL, '<p>two</p>');
  const gameRoot = join(root, 'Game');
  const onPack = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist, shell: RUNNING_SHELL });
  await onPack.stage(codeRelease.manifest, { fetchRange: rangesOf(codeRelease.pack) });
  onPack.activate('0.1.2');
  onPack.bootDone();
  const thirdShell = 'd'.repeat(64);
  const onOther = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist, shell: thirdShell });
  assert.deepEqual(onOther.startup(), {}, 'nothing here was built for it: what plays stays');
  assert.equal(onOther.version(), '0.1.2');
  const onInstalled = openGameStore({ root: gameRoot, seed: installed.seed, dist: installed.dist });
  assert.deepEqual(onInstalled.startup(), { leftForShell: '0.1.2' });
  assert.equal(onInstalled.version(), '0.1.1');
  assert.equal(onInstalled.hasFailed('0.1.2'), false, 'not failed: a pack built for it may run again');
});

/** A fetch over a release's files by link. @param {Record<string, Buffer>} files */
function releaseHost(files) {
  const asked = [];
  const fetch = async (/** @type {string} */ url) => {
    asked.push(url);
    const bytes = files[url];
    if (!bytes) return { ok: false, status: 404, headers: { get: () => null }, arrayBuffer: async () => new ArrayBuffer(0) };
    return { ok: true, status: 200, headers: { get: () => String(bytes.length) }, arrayBuffer: async () => bytes };
  };
  return { fetch, asked };
}

/** A release's statement over the pack, signed by main and read back. @param {Buffer} packBytes */
function statementOver(packBytes) {
  const dir = releaseFolder();
  writeFileSync(join(dir, codePack.CODE_PACK_RELEASE_FILE), packBytes);
  const signed = releaseSignature.signReleaseStatement(releaseStatementOf(dir, { tag: TAG, commit: COMMIT }), MAIN.privateKey);
  return releaseSignature.readReleaseStatement(signed, { keys: releaseSignature.trustedKeysOf(INSTALLED_KEYS), tag: TAG });
}

const PACK_URL = `${RELEASES_URL}/download/${TAG}/${codePack.CODE_PACK_RELEASE_FILE}`;
const KEYS_URL = `${RELEASES_URL}/download/${TAG}/${codePack.KEY_LIST_RELEASE_FILE}`;

test('SHELLCHANNEL-9: the code channel takes a pack only when the statement lists its bytes and the store would run it', async () => {
  const packBytes = packOf('0.3.120');
  const store = openCodeStore({ root: tempFolder('code-channel') });
  const { fetch, asked } = releaseHost({ [PACK_URL]: packBytes });
  const channel = createCodeChannel({ store, fetch, installedVersion: '0.3.100', fixed: FIXED, installedKeyList: INSTALLED_KEYS });
  assert.equal(channel.carries(), true);
  const { pack, bytes } = await channel.fetchPack(PACK_URL, statementOver(packBytes));
  assert.equal(pack.version, '0.3.120');
  assert.deepEqual(store.packVersions(), [], 'fetched, not kept');
  assert.equal(channel.keep(bytes), '0.3.120');
  assert.deepEqual(store.packVersions(), ['0.3.120']);
  assert.deepEqual(asked, [PACK_URL]);
  await assert.rejects(channel.fetchPack(PACK_URL, statementOver(packOf('0.3.120', { shell: RUNNING_SHELL }))), /not the file the statement signs/);
  const otherCopy = packOf('0.3.121', { fixed: OTHER_FIXED });
  const forOther = createCodeChannel({ store, fetch: releaseHost({ [PACK_URL]: otherCopy }).fetch, installedVersion: '0.3.100', fixed: FIXED, installedKeyList: INSTALLED_KEYS });
  await assert.rejects(forOther.fetchPack(PACK_URL, statementOver(otherCopy)), /another installed copy/);
  const noSeed = createCodeChannel({ store, fetch, installedVersion: '0.3.100', fixed: null, installedKeyList: INSTALLED_KEYS });
  assert.equal(noSeed.carries(), false);
  await assert.rejects(noSeed.fetchPack(PACK_URL, statementOver(packBytes)), /no code seed/);
  const huge = { ok: true, status: 200, headers: { get: () => String(codePack.CODE_PACK_MAX_BYTES + 1) }, arrayBuffer: async () => new ArrayBuffer(0) };
  const tooBig = createCodeChannel({ store, fetch: async () => huge, installedVersion: '0.3.100', fixed: FIXED, installedKeyList: INSTALLED_KEYS });
  await assert.rejects(tooBig.fetchPack(PACK_URL, statementOver(packBytes)), /more than/);
});

test('SHELLCHANNEL-10: a release\'s key list is taken once, and changes the keys only when it is newer', async () => {
  const newMain = newKey('main-2');
  const listBytes = codePack.signKeyList({ serial: 1, keys: [newMain.entry, BACKUP.entry] }, BACKUP.privateKey);
  const store = openCodeStore({ root: tempFolder('code-keys') });
  const { fetch, asked } = releaseHost({ [KEYS_URL]: listBytes });
  const channel = createCodeChannel({ store, fetch, installedVersion: '0.3.100', fixed: FIXED, installedKeyList: INSTALLED_KEYS });
  assert.deepEqual(channel.keyList(), INSTALLED_KEYS);
  assert.equal(await channel.takeKeyList(KEYS_URL), true);
  assert.deepEqual(channel.keyList().map((key) => key.name), ['main-2', 'backup']);
  assert.equal(await channel.takeKeyList(KEYS_URL), false, 'the same list is not fetched again');
  assert.equal(asked.length, 1);
  const again = createCodeChannel({ store, fetch, installedVersion: '0.3.100', fixed: FIXED, installedKeyList: INSTALLED_KEYS });
  assert.equal(await again.takeKeyList(KEYS_URL), false, 'a list this copy holds changes nothing');
  const byMain = codePack.signKeyList({ serial: 5, keys: [MAIN.entry] }, MAIN.privateKey);
  const forged = createCodeChannel({ store, fetch: releaseHost({ [KEYS_URL]: byMain }).fetch, installedVersion: '0.3.100', fixed: FIXED, installedKeyList: INSTALLED_KEYS });
  await assert.rejects(forged.takeKeyList(KEYS_URL), (error) => error.code === 'unknown-key');
  assert.deepEqual(channel.keyList().map((key) => key.name), ['main-2', 'backup']);
  const statementUrl = releaseSignature.releaseStatementUrl(TAG);
  const statementFolder = releaseFolder();
  writeFileSync(join(statementFolder, codePack.CODE_PACK_RELEASE_FILE), packOf('0.3.120'));
  const byNewMain = releaseSignature.signReleaseStatement(releaseStatementOf(statementFolder, { tag: TAG, commit: COMMIT }), newMain.privateKey);
  const signedReleases = releaseSignature.createSignedReleases({ fetch: releaseHost({ [statementUrl]: byNewMain }).fetch, keyList: INSTALLED_KEYS });
  await assert.rejects(signedReleases.statementOf(TAG), (error) => error.code === 'unknown-key');
  signedReleases.useKeys(channel.keyList());
  assert.equal((await signedReleases.statementOf(TAG)).tag, TAG, 'the new main key signs once its list is taken');
  const listed = {
    assets: [
      { name: codePack.CODE_PACK_RELEASE_FILE, browser_download_url: PACK_URL },
      { name: codePack.KEY_LIST_RELEASE_FILE, browser_download_url: KEYS_URL },
    ],
  };
  assert.deepEqual(codeAssetsOf(listed), { code: PACK_URL, keyList: KEYS_URL });
  assert.deepEqual(codeAssetsOf({ assets: [{ name: codePack.CODE_PACK_RELEASE_FILE, browser_download_url: 'https://elsewhere.example/x' }] }), { code: null, keyList: null });
});

test('SHELLCHANNEL-11: with the launcher waiting, a code update starts the app again before play', () => {
  const step = (state, event) => launcherState.reduce(state, event);
  let state = launcherState.initialState({ checkEnabled: true, transport: 'notice', platform: 'win32', current: '0.3.100', arena2Dir: 'C:/Games/ARENA2' });
  state = step(state, { type: 'game-available', version: '0.3.120', total: 10 });
  assert.equal(state.update.status, 'downloading');
  state = step(state, { type: 'code-ready', version: '0.3.120' });
  assert.equal(state.update.status, 'restarting');
  assert.equal(launcherState.nextStep(state), 'restart');
  const view = launcherState.viewOf(state);
  assert.equal(view.status, 'Restarting to v0.3.120');
  assert.equal(view.play.enabled, false, 'Play waits for the restart');
  const launched = step({ ...state, launch: 'requested', update: { ...state.update, status: 'downloading' } }, { type: 'code-ready', version: '0.3.120' });
  assert.equal(launched.update.status, 'downloading', 'after Play, the running game hears of it instead');
});

/** The source of a top-level function in app/main.cjs, to the next top-level declaration. */
function shellFunction(/** @type {string} */ declaration) {
  const source = readRepo('app/main.cjs');
  const start = source.indexOf(declaration);
  assert.ok(start >= 0, `${declaration} is in app/main.cjs`);
  const next = source.slice(start + declaration.length).search(/\n(?:async )?function |\n\/\*\* |\nconst [A-Za-z_]+ = |\nlet |\napp\./);
  return source.slice(start, start + declaration.length + next);
}

test('SHELLCHANNEL-12: the shell takes the key list first, keeps a pack only after its game, and restarts onto it', () => {
  const ask = shellFunction('async function askGame()');
  const keyList = ask.indexOf('if (latest.keyList) await takeReleaseKeyList(latest.keyList);');
  const statement = ask.indexOf('const statement = await signedReleases.statementOf(latest.tag);');
  assert.ok(keyList > 0 && statement > keyList, 'the key list before the statement it may vouch for');
  assert.match(ask, /shell: gameStore\.shell, codeCarried: codeChannel\.carries\(\) && !!latest\.code/);
  assert.match(ask, /if \(pack\.version !== version \|\| pack\.shell !== manifest\.shell\) throw/);
  const download = shellFunction('function downloadGame(');
  assert.match(download, /if \(!codeBytes\) \{ gameArrived\(version\); return; \}\s*try \{ codeChannel\.keep\(codeBytes\); \} catch \(err\) \{ gameFailed\(version, err\); return; \}\s*codeArrived\(version\);/);
  assert.match(shellFunction('function codeArrived('), /if \(launcher && !launcher\.state\.launch\) \{ launcherDispatch\(\{ type: 'code-ready', version \}\); return; \}/);
  assert.match(shellFunction('function playReadyGame()'), /if \(!r \|\| gameJob \|\| updateReady\?\.code\) return;/, 'never played under the old code');
  const relaunch = shellFunction('function relaunchOntoUpdate(');
  assert.match(relaunch, /!\(code && a === INSTALLED_SHELL_SWITCH\)/, 'the new pack runs at the next start');
  assert.match(shellFunction('async function restartToUpdate()'), /if \(updateReady\?\.game && !updateReady\.code\) \{ reloadOntoUpdate\(\); return; \}/);
  assert.match(readRepo('app/main.cjs'), /openGameStore\(\{ root: GAME_ROOT\(\), seed, dist: DIST, shell: RUNNING_PACK\?\.shell \?\? seed\.shell, codeOnTrial: RUNNING_PACK\?\.onTrial === true \}\)/);
  assert.match(shellFunction('async function takeReleaseKeyList('), /if \(await codeChannel\.takeKeyList\(url\)\) signedReleases\.useKeys\(codeChannel\.keyList\(\)\);/);
});

test('SHELLCHANNEL-13: the workflow names the fixed part once, and every installer of a release carries its code seed', () => {
  const workflow = readRepo('.github/workflows/release-desktop.yml');
  assert.match(workflow, /FIXED_ID=\$\(node scripts\/desktopRelease\.mjs fixed\)/);
  assert.match(workflow, /fixed: \$\{\{ steps\.reltag\.outputs\.fixed \}\}/);
  assert.match(workflow, /- name: Write the code seed\n {8}if: needs\.version\.outputs\.tag != ''\n {8}shell: bash\n[\s\S]*?DAGGERFALL_ONLINE_FIXED: \$\{\{ needs\.version\.outputs\.fixed \}\}\n {8}run: node scripts\/desktopRelease\.mjs codeseed app\/code-seed\.json\n/);
  const seedStep = workflow.indexOf('- name: Write the code seed');
  assert.ok(seedStep > 0 && seedStep < workflow.indexOf('- name: Build installers'), 'written before electron-builder packs the app');
  assert.match(readRepo('app/package.json'), /"code-seed\.json"/);
  const shellIdNow = shellId();
  assert.match(shellIdNow, /^[0-9a-f]{64}$/);
  assert.notEqual(fixedId(), shellIdNow, 'the fixed part is the shell less its code');
});

test('SHELLCHANNEL-14: a pack is one file of the release, sized like its code', () => {
  assert.ok(SIGNED_RELEASE_FILES.includes(codePack.CODE_PACK_RELEASE_FILE));
  const digest = createHash('sha256').update(packOf('0.3.120')).digest('hex');
  assert.match(digest, /^[0-9a-f]{64}$/);
});

test('SHELLCHANNEL-15: a private server plays its pinned game on any shell, the pin vouching for it', async () => {
  const root = tempFolder('shell-pin');
  const installed = gameBuild(root, 'v1', '0.1.20', SHELL, '<p>installed</p>');
  const pinned = gameBuild(root, 'v2', '0.1.10', 'e'.repeat(64), '<p>pinned</p>');
  const hostingRoot = join(root, 'Hosting game');
  const unpinned = openGameStore({ root: hostingRoot, seed: installed.seed, dist: installed.dist });
  await unpinned.stage(pinned.manifest, { fetchRange: rangesOf(pinned.pack) });
  assert.throws(() => unpinned.activate('0.1.10'), (error) => error.code === 'shell', 'a store that is not pinned refuses it');
  const hostingStore = openGameStore({ root: hostingRoot, seed: installed.seed, dist: installed.dist, pinned: true });
  await hostingStore.stage(pinned.manifest, { fetchRange: rangesOf(pinned.pack) });
  hostingStore.activate('0.1.10');
  assert.equal(hostingStore.version(), '0.1.10');
  assert.equal(readFileSync(/** @type {string} */ (hostingStore.resolve('play/index.html')), 'utf8'), '<p>pinned</p>');
  assert.deepEqual(hostingStore.startup(), {}, 'it never gives way for the shell it was built for');
  assert.equal(hostingStore.version(), '0.1.10');
  const hosting = shellFunction('async function hostingGame()');
  const opened = hosting.indexOf("hostingStore ??= openGameStore({ root: path.join(app.getPath('userData'), 'Hosting game'), seed: gameStore.seed, dist: DIST, pinned: true });");
  const kept = hosting.indexOf('if (hostingStore.active() && hostingStore.version() === version) return hostingStore;');
  const asked = hosting.indexOf('net.fetch(RELEASES_TAG_API + HOSTING_PIN');
  const vouched = hosting.indexOf('if (sha256(manifestBytes) !== HOSTING_MANIFEST_SHA256) throw');
  const staged = hosting.indexOf('await hostingStore.stage(manifest');
  assert.ok(opened > 0 && kept > opened && asked > kept, 'one pinned store, and a game it holds already plays with nothing fetched');
  assert.ok(vouched > asked && staged > vouched, 'a game it lacks is staged only from the manifest the pin vouches for');
  assert.equal(hosting.match(/openGameStore\(/g)?.length, 1, 'never a store that is not pinned');
});

test('SHELLCHANNEL-16: the pinned game stays between starts though the install is newer, until a new install', async () => {
  const root = tempFolder('pin-kept');
  const installed = gameBuild(root, 'v1', '0.1.20', SHELL, '<p>installed</p>');
  const pinned = gameBuild(root, 'v2', '0.1.10', 'e'.repeat(64), '<p>pinned</p>');
  const hostingRoot = join(root, 'Hosting game');
  const firstStart = openGameStore({ root: hostingRoot, seed: installed.seed, dist: installed.dist, pinned: true });
  await firstStart.stage(pinned.manifest, { fetchRange: rangesOf(pinned.pack) });
  firstStart.activate('0.1.10');
  const nextStart = openGameStore({ root: hostingRoot, seed: installed.seed, dist: installed.dist, pinned: true });
  assert.equal(nextStart.active(), true, 'played from disk, with nothing to fetch');
  assert.equal(nextStart.version(), '0.1.10');
  assert.equal(readFileSync(/** @type {string} */ (nextStart.resolve('play/index.html')), 'utf8'), '<p>pinned</p>');
  // the files the pinned game shares with the install are the old install's, so a new install starts over
  const newInstall = gameBuild(root, 'v3', '0.1.21', SHELL, '<p>newer</p>');
  const afterInstall = openGameStore({ root: hostingRoot, seed: newInstall.seed, dist: newInstall.dist, pinned: true });
  assert.equal(afterInstall.active(), false);
  assert.ok(!existsSync(join(hostingRoot, 'v0.1.10')));
});
