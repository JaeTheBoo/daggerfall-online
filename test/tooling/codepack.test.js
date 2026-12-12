// A code pack is the shell's main-process scripts in one file a trusted key signed, and a key list replaces the keys
// packs are checked with. Nothing in either is used before its signature checks out, and a key that only signs
// releases can never change the list.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { gzipSync, gunzipSync } from 'node:zlib';
import { createRequire } from 'node:module';
import { codePack, FIXED, COMMIT, SHELL, MAIN, BACKUP, INSTALLED_KEYS, PACK_FILES, newKey, packOf } from '../codePackFixtures.mjs';

const require = createRequire(import.meta.url);
const { trustedKeysOf, releaseKeyId } = require('../../app/lib/signingKeys.cjs');
const releaseSignature = require('../../app/lib/releaseSignature.cjs');

const KEYS = trustedKeysOf(INSTALLED_KEYS);
const refusedWith = (code) => (error) => error instanceof codePack.CodePackError && error.code === code;

/** A pack file's envelope, opened. */
const envelopeOf = (fileBytes) => JSON.parse(fileBytes.toString('utf8'));
/** A pack file whose signed bytes are `statement`, gzipped, and signed with `key`: what a forger with a key makes. */
function signedStatement(statement, key = MAIN.privateKey) {
  const made = envelopeOf(packOf('0.2.0'));
  const signed = gzipSync(Buffer.from(JSON.stringify(statement)));
  const { sign } = require('node:crypto');
  return Buffer.from(JSON.stringify({ ...made, signed: signed.toString('base64'), signature: sign(null, signed, key).toString('base64') }));
}

test('CODEPACK-1: a signed pack reads back whole, and every file it carries is the text signed', () => {
  const pack = codePack.readCodePack(packOf('0.2.0'), { keys: KEYS });
  assert.equal(pack.version, '0.2.0');
  assert.equal(pack.commit, COMMIT);
  assert.equal(pack.fixed, FIXED);
  assert.equal(pack.shell, SHELL);
  assert.deepEqual(Object.fromEntries(pack.files), PACK_FILES);
  assert.equal(envelopeOf(packOf('0.2.0')).keyId, releaseKeyId(MAIN.entry.publicKey), 'the envelope names the key by its id');
});

test('CODEPACK-2: a pack no trusted key signed is refused before any of it is read', () => {
  const stranger = newKey('stranger');
  assert.throws(() => codePack.readCodePack(packOf('0.2.0', { key: stranger.privateKey }), { keys: KEYS }), refusedWith('unknown-key'));
  const forged = envelopeOf(packOf('0.2.0', { key: stranger.privateKey }));
  forged.keyId = releaseKeyId(MAIN.entry.publicKey);
  assert.throws(() => codePack.readCodePack(Buffer.from(JSON.stringify(forged)), { keys: KEYS }), refusedWith('signature'));
});

test('CODEPACK-3: one changed byte in the signed bytes, or a signature cut short, is refused', () => {
  const envelope = envelopeOf(packOf('0.2.0'));
  const signed = Buffer.from(envelope.signed, 'base64');
  signed[signed.length - 5] ^= 1;
  assert.throws(() => codePack.readCodePack(Buffer.from(JSON.stringify({ ...envelope, signed: signed.toString('base64') })), { keys: KEYS }), refusedWith('signature'));
  const short = { ...envelopeOf(packOf('0.2.0')), signature: Buffer.alloc(63).toString('base64') };
  assert.throws(() => codePack.readCodePack(Buffer.from(JSON.stringify(short)), { keys: KEYS }), refusedWith('signature'));
});

test('CODEPACK-4: a file that is not a pack, too large or of another format, is refused', () => {
  assert.throws(() => codePack.readCodePack(Buffer.from('not json'), { keys: KEYS }), refusedWith('shape'));
  assert.throws(() => codePack.readCodePack('text', { keys: KEYS }), refusedWith('shape'));
  assert.throws(() => codePack.readCodePack(Buffer.alloc(codePack.CODE_PACK_MAX_BYTES + 1, 32), { keys: KEYS }), refusedWith('shape'));
  const later = { ...envelopeOf(packOf('0.2.0')), format: 2 };
  assert.throws(() => codePack.readCodePack(Buffer.from(JSON.stringify(later)), { keys: KEYS }), refusedWith('format'));
  const noKeyId = { ...envelopeOf(packOf('0.2.0')), keyId: 'MAIN' };
  assert.throws(() => codePack.readCodePack(Buffer.from(JSON.stringify(noKeyId)), { keys: KEYS }), refusedWith('shape'));
});

test('CODEPACK-5: a signed statement about something else never reads as a pack', () => {
  const statement = JSON.parse(gunzipSync(Buffer.from(envelopeOf(packOf('0.2.0')).signed, 'base64')).toString('utf8'));
  assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, kind: 'dfo-desktop-release' }), { keys: KEYS }), refusedWith('kind'));
  assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, format: 2 }), { keys: KEYS }), refusedWith('kind'));
  // a release statement signed with the same key is not gzip, so it never unzips into a pack
  const release = releaseSignature.signReleaseStatement({ format: 1, kind: 'dfo-desktop-release' }, MAIN.privateKey);
  const asPack = { ...envelopeOf(packOf('0.2.0')), signed: envelopeOf(release).statement, signature: envelopeOf(release).signature };
  assert.throws(() => codePack.readCodePack(Buffer.from(JSON.stringify(asPack)), { keys: KEYS }), refusedWith('shape'));
});

test('CODEPACK-6: a pack carries only plain script and data paths, main.cjs among them, and none of the installed-only files', () => {
  const statement = JSON.parse(gunzipSync(Buffer.from(envelopeOf(packOf('0.2.0')).signed, 'base64')).toString('utf8'));
  for (const badPath of ['../main.cjs', 'lib/../../x.cjs', '/main.cjs', 'lib\\x.cjs', 'lib/x.js', 'lib/x.mjs', 'preload', '.hidden.cjs', 'lib//x.cjs']) {
    assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, files: { ...statement.files, [badPath]: '' } }), { keys: KEYS }), refusedWith('path'), badPath);
  }
  for (const installed of codePack.INSTALLED_ONLY) {
    assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, files: { ...statement.files, [installed]: '{}' } }), { keys: KEYS }), refusedWith('path'), installed);
  }
  assert.deepEqual([...codePack.INSTALLED_ONLY], [
    'loader.cjs',
    'package.json',
    'lib/releaseKeys.json',
    'lib/arena2Probe.cjs',
    'lib/arena2Detect.cjs',
  ]);
  const { 'main.cjs': entry, ...rest } = statement.files;
  assert.ok(entry);
  assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, files: rest }), { keys: KEYS }), refusedWith('shape'));
  assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, files: { ...statement.files, 'lib/x.cjs': 7 } }), { keys: KEYS }), refusedWith('shape'));
  assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, files: [] }), { keys: KEYS }), refusedWith('shape'));
  assert.doesNotThrow(() => codePack.readCodePack(signedStatement({ ...statement, files: { ...statement.files, 'lib/data.json': '{}', 'lib/deep/x.cjs': '' } }), { keys: KEYS }));
});

test('CODEPACK-7: a pack names its version, commit, fixed part and whole shell in their shapes', () => {
  const statement = JSON.parse(gunzipSync(Buffer.from(envelopeOf(packOf('0.2.0')).signed, 'base64')).toString('utf8'));
  const changes = [
    { version: '0.2' },
    { version: 'v0.2.0' },
    { commit: 'abc' },
    { fixed: 'F'.repeat(64) },
    { fixed: undefined },
    { shell: 'b'.repeat(63) },
    { shell: undefined },
  ];
  for (const change of changes) {
    assert.throws(() => codePack.readCodePack(signedStatement({ ...statement, ...change }), { keys: KEYS }), refusedWith('shape'), JSON.stringify(change));
  }
  assert.throws(() => codePack.signCodePack({ version: '0.2.0', commit: COMMIT, fixed: FIXED, shell: SHELL, files: {} }, MAIN.privateKey), refusedWith('shape'), 'the signer refuses what a reader would');
});

test('CODEPACK-8: a signed pack can never unzip past the cap', () => {
  const statement = JSON.parse(gunzipSync(Buffer.from(envelopeOf(packOf('0.2.0')).signed, 'base64')).toString('utf8'));
  const huge = { ...statement, files: { ...statement.files, 'lib/huge.cjs': ' '.repeat(codePack.CODE_PACK_MAX_TEXT_BYTES) } };
  assert.throws(() => codePack.readCodePack(signedStatement(huge), { keys: KEYS }), refusedWith('shape'));
});

test('CODEPACK-9: a key list signed by an installed key marked signsKeyLists replaces the keys, a release-only key cannot sign one', () => {
  const newMain = newKey('main-2');
  const listFile = codePack.signKeyList({ serial: 1, keys: [newMain.entry, BACKUP.entry] }, BACKUP.privateKey);
  const list = codePack.readKeyList(listFile, { installedKeys: KEYS });
  assert.equal(list.serial, 1);
  assert.deepEqual(list.keys.map((key) => key.name), ['main-2', 'backup']);
  const byMain = codePack.signKeyList({ serial: 2, keys: [MAIN.entry] }, MAIN.privateKey);
  assert.throws(() => codePack.readKeyList(byMain, { installedKeys: KEYS }), refusedWith('unknown-key'), 'main signs releases, never a key list');
  const unmarked = trustedKeysOf([MAIN.entry, { ...BACKUP.entry, signsKeyLists: undefined }]);
  assert.throws(() => codePack.readKeyList(listFile, { installedKeys: unmarked }), refusedWith('unknown-key'));
  // the mark must be true itself, not any truthy word
  const wordMarked = trustedKeysOf([MAIN.entry, { ...BACKUP.entry, signsKeyLists: 'yes' }]);
  assert.throws(() => codePack.readKeyList(listFile, { installedKeys: wordMarked }), refusedWith('unknown-key'));
});

test('CODEPACK-10: a key list holds a serial from 1 and one to sixteen named keys, none twice, and is never a pack', () => {
  assert.throws(() => codePack.signKeyList({ serial: 0, keys: [MAIN.entry] }, BACKUP.privateKey), refusedWith('shape'));
  assert.throws(() => codePack.signKeyList({ serial: 1, keys: [] }, BACKUP.privateKey), refusedWith('shape'));
  assert.throws(() => codePack.signKeyList({ serial: 1, keys: [MAIN.entry, MAIN.entry] }, BACKUP.privateKey), refusedWith('shape'));
  assert.throws(() => codePack.signKeyList({ serial: 1, keys: [{ name: 'x', publicKey: 'short' }] }, BACKUP.privateKey), refusedWith('shape'));
  const many = Array.from({ length: codePack.KEY_LIST_MAX_KEYS + 1 }, (_, index) => newKey(`k${index}`).entry);
  assert.throws(() => codePack.signKeyList({ serial: 1, keys: many }, BACKUP.privateKey), refusedWith('shape'));
  const listFile = codePack.signKeyList({ serial: 1, keys: [MAIN.entry] }, BACKUP.privateKey);
  assert.throws(() => codePack.readCodePack(listFile, { keys: KEYS }), refusedWith('shape'), 'a key list never reads as a pack');
  assert.throws(() => codePack.readKeyList(packOf('0.2.0', { key: BACKUP.privateKey }), { installedKeys: KEYS }), refusedWith('shape'), 'nor a pack as a key list');
});

test('CODEPACK-11: the code seed names the fixed part only for the version it was written for', () => {
  const seed = JSON.stringify({ format: 1, version: '0.2.0', fixed: FIXED });
  assert.equal(codePack.fixedOfSeed(seed, '0.2.0'), FIXED);
  assert.equal(codePack.fixedOfSeed(seed, '0.2.1'), null, 'a seed never speaks for another install');
  assert.equal(codePack.fixedOfSeed(null, '0.2.0'), null);
  assert.equal(codePack.fixedOfSeed('{', '0.2.0'), null);
  assert.equal(codePack.fixedOfSeed(JSON.stringify({ format: 2, version: '0.2.0', fixed: FIXED }), '0.2.0'), null);
  assert.equal(codePack.fixedOfSeed(JSON.stringify({ format: 1, version: '0.2.0', fixed: 'f' }), '0.2.0'), null);
  assert.equal(codePack.CODE_SEED_FILE, 'code-seed.json');
  assert.equal(codePack.fixedOfSeed(codePack.codeSeedText({ version: '0.2.0', fixed: FIXED }), '0.2.0'), FIXED, 'the seed a release writes reads back');
  assert.throws(() => codePack.codeSeedText({ version: '0.2', fixed: FIXED }), refusedWith('shape'));
  assert.throws(() => codePack.codeSeedText({ version: '0.2.0', fixed: 'f' }), refusedWith('shape'));
});

test('CODEPACK-12: versions are newer part by part, as numbers', () => {
  assert.equal(codePack.isNewerVersion('0.10.0', '0.9.9'), true);
  assert.equal(codePack.isNewerVersion('0.1.10', '0.1.9'), true);
  assert.equal(codePack.isNewerVersion('1.0.0', '0.99.99'), true);
  assert.equal(codePack.isNewerVersion('0.1.9', '0.1.9'), false);
  assert.equal(codePack.isNewerVersion('0.1.8', '0.1.9'), false);
  assert.equal(codePack.isNewerVersion('0.2', '0.1.9'), false);
  assert.equal(codePack.isNewerVersion('0.2.0', 'x'), false);
});

test('CODEPACK-13: the release checks read keys through the shared module, and still refuse a bad key as a release error', () => {
  assert.equal(releaseSignature.releaseKeyId, releaseKeyId);
  assert.throws(() => releaseSignature.trustedKeysOf([{ name: 'bad', publicKey: 'nope' }]), (error) => error.name === 'ReleaseSignatureError' && error.code === 'key');
  const installed = require('../../app/lib/releaseKeys.json').keys;
  assert.deepEqual(installed.map((key) => [key.name, key.signsKeyLists === true]), [['main', false], ['backup', true]], 'the offline backup key alone signs key lists');
});

test('CODEPACK-14: a pack carries main.cjs and the scripts and data under lib/, never an installed-only file', () => {
  for (const carried of ['main.cjs', 'lib/gameStore.cjs', 'lib/hostingPin.cjs', 'lib/deep/data.json']) {
    assert.equal(codePack.isCodePackFile(carried), true, carried);
  }
  const fixedPart = [
    'loader.cjs',
    'preload.cjs',
    'launcherPreload.cjs',
    'launcher/index.html',
    'lib/privateHost.mjs',
    'lib/legalLaw.js',
    'private/host.mjs',
    'game-seed.json',
    'afterPack.cjs',
    'lib/x.cjs.bak',
  ];
  for (const installed of [...fixedPart, ...codePack.INSTALLED_ONLY]) {
    assert.equal(codePack.isCodePackFile(installed), false, installed);
  }
});
