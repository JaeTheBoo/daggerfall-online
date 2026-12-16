// The code store: the packs a copy holds in <userData>/Shell, checked again at every start. No file names the
// version to run - the newest pack that verifies runs - and state.json only makes the loader more careful: the floor
// no pack goes below, the version on trial, the versions that failed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync, writeFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { codePack, FIXED, OTHER_FIXED, MAIN, BACKUP, INSTALLED_KEYS, newKey, packOf, tempFolder, writeFile } from '../codePackFixtures.mjs';

const require = createRequire(import.meta.url);
const codeStore = require('../../app/lib/codeStore.cjs');
const { trustedKeysOf } = require('../../app/lib/signingKeys.cjs');
const fileStorage = require('../../app/lib/fileStorage.cjs');

const KEYS = trustedKeysOf(INSTALLED_KEYS);
const INSTALLED = { installedVersion: '0.2.0', fixed: FIXED, keys: KEYS };

/** A store over a new folder holding the given packs. @param {Record<string, Buffer>} packs version -> file */
function storeWith(packs = {}) {
  const root = tempFolder('codestore');
  for (const [version, bytes] of Object.entries(packs)) writeFile(join(root, codeStore.packFileName(version)), bytes);
  return { root, store: codeStore.openCodeStore({ root }) };
}
const onDisk = (root) => readdirSync(root).filter((name) => name.startsWith('code-v')).sort();

test('CODESTORE-1: the newest pack that verifies is chosen, newest first by number', () => {
  const { store } = storeWith({ '0.2.1': packOf('0.2.1'), '0.2.10': packOf('0.2.10'), '0.2.9': packOf('0.2.9') });
  assert.deepEqual(store.packVersions(), ['0.2.10', '0.2.9', '0.2.1']);
  const { pack, passedOver } = store.chooseCode(INSTALLED);
  assert.equal(pack?.version, '0.2.10');
  assert.deepEqual(passedOver, []);
});

test('CODESTORE-2: a pack that does not verify, holds another version or was built for another install is passed over and deleted', () => {
  const tampered = packOf('0.2.5');
  tampered[tampered.length - 20] ^= 1;
  const { root, store } = storeWith({
    '0.2.5': tampered,
    '0.2.4': packOf('0.2.3'),
    '0.2.3': packOf('0.2.3', { fixed: OTHER_FIXED }),
    '0.2.2': packOf('0.2.2', { key: newKey('stranger').privateKey }),
    '0.2.1': packOf('0.2.1'),
  });
  const { pack, passedOver } = store.chooseCode(INSTALLED);
  assert.equal(pack?.version, '0.2.1');
  assert.equal(passedOver.length, 4);
  assert.match(passedOver[0], /^v0\.2\.5: it does not verify/);
  assert.match(passedOver[1], /^v0\.2\.4: it holds v0\.2\.3/);
  assert.match(passedOver[2], /^v0\.2\.3: it was built for another installed copy/);
  assert.match(passedOver[3], /^v0\.2\.2: it does not verify/);
  assert.deepEqual(onDisk(root), ['code-v0.2.1.json']);
});

test('CODESTORE-3: no pack runs at or below the installed version, and none below the floor', () => {
  const { root, store } = storeWith({ '0.2.0': packOf('0.2.0'), '0.1.9': packOf('0.1.9') });
  assert.equal(store.chooseCode(INSTALLED).pack, null);
  assert.deepEqual(onDisk(root), [], 'the installed copy is as new: those packs can never run');
  const floored = storeWith({ '0.2.3': packOf('0.2.3'), '0.2.2': packOf('0.2.2') });
  floored.store.startTrial('0.2.3');
  floored.store.prove('0.2.3');
  writeFile(join(floored.root, codeStore.packFileName('0.2.2')), packOf('0.2.2'));
  writeFile(join(floored.root, codeStore.packFileName('0.2.3')), Buffer.from('gone bad'));
  const { pack, passedOver } = floored.store.chooseCode(INSTALLED);
  assert.equal(pack, null, 'the pack that ran no longer verifies, and the one below the floor never runs');
  assert.match(passedOver[1], /older than v0\.2\.3, which ran/);
});

test('CODESTORE-4: a version on trial gets TRIAL_STARTS starts to come up, then it has failed and the one before runs', () => {
  assert.equal(codeStore.TRIAL_STARTS, 2);
  const { root, store } = storeWith({ '0.2.1': packOf('0.2.1') });
  assert.equal(store.startTrial('0.2.1'), true);
  store.prove('0.2.1');
  assert.equal(store.state().floor, '0.2.1');
  writeFile(join(root, codeStore.packFileName('0.2.2')), packOf('0.2.2'));
  assert.equal(store.judgeTrial(), null);
  assert.equal(store.chooseCode(INSTALLED).pack?.version, '0.2.2');
  assert.equal(store.startTrial('0.2.2'), true);
  const second = codeStore.openCodeStore({ root });
  assert.equal(second.judgeTrial(), null, 'one start without coming up is not yet a failure');
  assert.equal(second.startTrial('0.2.2'), true);
  assert.deepEqual(second.state().trial, { version: '0.2.2', starts: 2 });
  const third = codeStore.openCodeStore({ root });
  assert.equal(third.judgeTrial(), '0.2.2');
  assert.deepEqual(third.state().failed, ['0.2.2']);
  assert.equal(third.state().trial, null);
  assert.equal(third.chooseCode(INSTALLED).pack?.version, '0.2.1', 'the version that came up before runs again');
  assert.equal(third.startTrial('0.2.1'), false, 'the floor needs no trial');
});

test('CODESTORE-5: coming up ends the trial, raises the floor and deletes every older pack', () => {
  const { root, store } = storeWith({ '0.2.1': packOf('0.2.1'), '0.2.2': packOf('0.2.2'), '0.2.3': packOf('0.2.3') });
  store.startTrial('0.2.2');
  store.prove('0.2.3');
  assert.deepEqual(store.state().trial, { version: '0.2.2', starts: 1 }, 'only the version on trial can prove itself');
  store.prove('0.2.2');
  assert.equal(store.state().floor, '0.2.2');
  assert.deepEqual(onDisk(root), ['code-v0.2.2.json', 'code-v0.2.3.json']);
  assert.equal(codeStore.openCodeStore({ root }).state().floor, '0.2.2', 'the floor is on disk');
});

test('CODESTORE-6: a failed version never runs again, is deleted, and the remembered list is capped', () => {
  const { root, store } = storeWith({ '0.2.1': packOf('0.2.1') });
  store.fail('0.2.1');
  assert.deepEqual(onDisk(root), []);
  writeFile(join(root, codeStore.packFileName('0.2.1')), packOf('0.2.1'));
  assert.equal(store.chooseCode(INSTALLED).pack, null);
  assert.throws(() => store.stage(packOf('0.2.1'), INSTALLED), /failed here/);
  for (let patch = 2; patch < 30; patch++) store.fail(`0.2.${patch}`);
  assert.equal(store.state().failed.length, codeStore.FAILED_KEEP);
  assert.equal(store.state().failed.at(-1), '0.2.29');
});

test('CODESTORE-7: a staged pack must verify and may run, or nothing is written', () => {
  const { root, store } = storeWith();
  assert.equal(store.stage(packOf('0.2.4'), INSTALLED), '0.2.4');
  assert.deepEqual(readFileSync(join(root, codeStore.packFileName('0.2.4'))), packOf('0.2.4'), 'kept as the release carries it');
  assert.equal(store.chooseCode(INSTALLED).pack?.version, '0.2.4');
  assert.throws(() => store.stage(packOf('0.2.0'), INSTALLED), /not newer than the installed copy/);
  assert.throws(() => store.stage(packOf('0.2.5', { fixed: OTHER_FIXED }), INSTALLED), /another installed copy/);
  assert.throws(() => store.stage(packOf('0.2.6', { key: newKey('stranger').privateKey }), INSTALLED), (error) => error.code === 'unknown-key');
  store.startTrial('0.2.4');
  store.prove('0.2.4');
  assert.throws(() => store.stage(packOf('0.2.3'), INSTALLED), /older than v0\.2\.4/);
  assert.deepEqual(onDisk(root), ['code-v0.2.4.json']);
});

test('CODESTORE-8: the key list replaces the installed keys, and a copy never goes back to an older list', () => {
  const { root, store } = storeWith();
  assert.deepEqual(store.keyListFor(INSTALLED_KEYS), { keyList: INSTALLED_KEYS, serial: 0 }, 'no list: the installed keys');
  const newMain = newKey('main-2');
  const second = codePack.signKeyList({ serial: 2, keys: [newMain.entry, BACKUP.entry] }, BACKUP.privateKey);
  assert.equal(store.acceptKeyList(second, INSTALLED_KEYS), 2);
  assert.deepEqual(store.keyListFor(INSTALLED_KEYS)?.keyList.map((key) => key.name), ['main-2', 'backup']);
  const first = codePack.signKeyList({ serial: 1, keys: [MAIN.entry] }, BACKUP.privateKey);
  assert.throws(() => store.acceptKeyList(first, INSTALLED_KEYS), /older/);
  writeFileSync(join(root, codeStore.KEY_LIST_FILE), first);
  assert.equal(store.keyListFor(INSTALLED_KEYS), null, 'an older list on disk is doubt, never the installed keys');
  writeFileSync(join(root, codeStore.KEY_LIST_FILE), 'broken');
  assert.equal(store.keyListFor(INSTALLED_KEYS), null);
  const { rmSync } = require('node:fs');
  rmSync(join(root, codeStore.KEY_LIST_FILE));
  assert.equal(store.keyListFor(INSTALLED_KEYS), null, 'a list gone after one was taken is doubt too');
  const byMain = codePack.signKeyList({ serial: 3, keys: [MAIN.entry] }, MAIN.privateKey);
  assert.throws(() => store.acceptKeyList(byMain, INSTALLED_KEYS), (error) => error.code === 'unknown-key');
});

test('CODESTORE-9: a pack signed by a key the list dropped is refused, one signed by its new key runs', () => {
  const newMain = newKey('main-2');
  const { store } = storeWith({ '0.2.2': packOf('0.2.2'), '0.2.1': packOf('0.2.1', { key: newMain.privateKey }) });
  store.acceptKeyList(codePack.signKeyList({ serial: 1, keys: [newMain.entry, BACKUP.entry] }, BACKUP.privateKey), INSTALLED_KEYS);
  const keys = trustedKeysOf(store.keyListFor(INSTALLED_KEYS)?.keyList ?? []);
  const { pack, passedOver } = store.chooseCode({ ...INSTALLED, keys });
  assert.equal(pack?.version, '0.2.1');
  assert.match(passedOver[0], /^v0\.2\.2: it does not verify .*does not trust/);
});

test('CODESTORE-10: state.json that does not read is doubt; a reset starts the store over without its packs', () => {
  const { root, store } = storeWith({ '0.2.1': packOf('0.2.1') });
  assert.equal(store.stateUnreadable(), false, 'no state.json yet is a new store, not doubt');
  for (const broken of ['{', JSON.stringify({ format: 1, floor: 'x', trial: null, failed: [], keySerial: 0 }), JSON.stringify({ format: 1, floor: null, trial: { version: '0.2.1', starts: 0 }, failed: [], keySerial: 0 }), JSON.stringify({ format: 1, floor: null, trial: null, failed: ['nope'], keySerial: 0 }), JSON.stringify({ format: 1, floor: null, trial: null, failed: [], keySerial: -1 }), JSON.stringify({ format: 2 })]) {
    writeFileSync(join(root, codeStore.STATE_FILE), broken);
    assert.equal(codeStore.openCodeStore({ root }).stateUnreadable(), true, broken);
  }
  const reopened = codeStore.openCodeStore({ root });
  reopened.reset();
  assert.equal(reopened.stateUnreadable(), false);
  assert.deepEqual(onDisk(root), []);
  assert.deepEqual(codeStore.stateOf(readFileSync(join(root, codeStore.STATE_FILE), 'utf8')), { format: 1, floor: null, trial: null, failed: [], keySerial: 0 });
});

test('CODESTORE-11: the log keeps a line a start and is cut to its newer half past its cap, and never throws', () => {
  const { root, store } = storeWith();
  const line = 'x'.repeat(1000);
  for (let index = 0; index < 80; index++) store.log(`${index} ${line}`);
  const logged = readFileSync(join(root, codeStore.LOG_FILE), 'utf8');
  assert.ok(statSync(join(root, codeStore.LOG_FILE)).size <= codeStore.LOG_MAX_BYTES);
  assert.match(logged, /79 x+\n$/);
  assert.match(logged, /^\d{4}-\d\d-\d\dT[^ ]+ \d+ x+\n/, 'the cut is at a line, each line dated');
  const notAFolder = join(root, codeStore.LOG_FILE, 'inside');
  assert.doesNotThrow(() => codeStore.openCodeStore({ root: notAFolder }).log('lost'));
});

test('CODESTORE-12: the page bridge cannot reach the store: a pref name never leaves Prefs', () => {
  const userData = tempFolder('bridge');
  fileStorage.writePref(userData, `../${codeStore.CODE_STORE_FOLDER}/${codeStore.packFileName('9.9.9')}`, 'x');
  fileStorage.writePref(userData, `..\\${codeStore.CODE_STORE_FOLDER}\\keys.json`, 'x');
  assert.equal(existsSync(join(userData, codeStore.CODE_STORE_FOLDER)), false);
  assert.ok(readdirSync(join(userData, 'Prefs')).length === 2);
});
