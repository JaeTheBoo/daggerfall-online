// Signed releases: each desktop release carries a statement of its files, signed with a key only the release's sign
// job holds, and the shell takes no update - the game's files, an installer, a swapped-in copy - that the statement
// does not vouch for. Whoever can write the public releases cannot ship code to the copies without that key.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { generateKeyPairSync, createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
import {
  EXPECTED_RELEASE_FILES,
  SIGNED_RELEASE_FILES,
  ALIAS_COPIES,
  releaseStatementOf,
  statementProblems,
  fileDigestsOf,
} from '../../scripts/desktopRelease.mjs';
import { makeReleaseKey } from '../../tools/releaseKey.mjs';

const require = createRequire(import.meta.url);
const S = require('../../app/lib/releaseSignature.cjs');
const { RELEASES_URL } = require('../../app/lib/downloads.cjs');
const { GAME_FILES } = require('../../app/lib/gameChannel.cjs');
const HOSTING = require('../../app/lib/hostingPin.cjs');

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const SCRIPT = fileURLToPath(new URL('../../scripts/desktopRelease.mjs', import.meta.url));
const TAG = 'app-v0.3.120';
const COMMIT = 'c'.repeat(40);

/** A fresh Ed25519 pair, its public half as releaseKeys.json lists it. */
function newKey(name = 'main') {
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  return { privateKey, entry: { name, publicKey: publicKey.export({ format: 'jwk' }).x } };
}

/** The digests the statement lists for `bytes`. */
const digests = (bytes) => ({
  size: bytes.length,
  sha256: createHash('sha256').update(bytes).digest('hex'),
  sha512: createHash('sha512').update(bytes).digest('base64'),
});

const SETUP = Buffer.from('the windows installer');
const MANIFEST = Buffer.from('the game manifest');

/** A statement as the sign job builds it, over two files. */
const statementFor = (tag = TAG, files = { 'Daggerfall-Online-win-x64-setup.exe': SETUP, [GAME_FILES.manifest]: MANIFEST }) => ({
  format: S.STATEMENT_FORMAT,
  kind: S.STATEMENT_KIND,
  tag,
  version: tag.replace(/^app-v/, ''),
  commit: COMMIT,
  files: Object.entries(files).map(([name, bytes]) => ({ name, ...digests(bytes) })),
});

const main = newKey('main');
const backup = newKey('backup');
const KEYS = S.trustedKeysOf([main.entry, backup.entry]);
const signed = (statement = statementFor(), key = main.privateKey) => S.signReleaseStatement(statement, key);
const refusedWith = (code) => (error) => error instanceof S.ReleaseSignatureError && error.code === code;

/** A signed file with its envelope or its statement changed by `change`, re-encoded as the release would carry it. */
function tampered(change, { resign = false } = {}) {
  const envelope = JSON.parse(signed().toString('utf8'));
  const statement = JSON.parse(Buffer.from(envelope.statement, 'base64').toString('utf8'));
  change(envelope, statement);
  if (resign) return S.signReleaseStatement(statement, main.privateKey);
  envelope.statement = Buffer.from(JSON.stringify(statement)).toString('base64');
  return Buffer.from(JSON.stringify(envelope));
}

test('a statement signed by a trusted key reads back: its tag, version, commit and each file by name', () => {
  const statement = S.readReleaseStatement(signed(), { keys: KEYS, tag: TAG });
  assert.equal(statement.tag, TAG);
  assert.equal(statement.version, '0.3.120');
  assert.equal(statement.commit, COMMIT);
  assert.deepEqual(statement.files.get(GAME_FILES.manifest), { name: GAME_FILES.manifest, ...digests(MANIFEST) });
  const byBackup = S.readReleaseStatement(signed(statementFor(), backup.privateKey), { keys: KEYS, tag: TAG });
  assert.equal(byBackup.tag, TAG, 'the backup key is trusted as the main one is');
});

test('a statement is refused when anything but the trusted key made it, or it is about another release', () => {
  const read = (bytes, tag = TAG) => () => S.readReleaseStatement(bytes, { keys: KEYS, tag });
  assert.throws(read(tampered((_, statement) => { statement.files[0].sha512 = statementFor().files[1].sha512; })), refusedWith('signature'),
    'a file\'s digest changed after signing');
  assert.throws(read(tampered((envelope) => { envelope.signature = Buffer.alloc(64).toString('base64'); })), refusedWith('signature'));
  assert.throws(read(tampered((envelope) => { envelope.signature = 'AAAA'; })), refusedWith('signature'), 'a signature of the wrong length');
  assert.throws(read(signed(statementFor(), newKey().privateKey)), refusedWith('unknown-key'), 'a key the shell does not ship');
  assert.throws(read(signed(), 'app-v0.3.121'), refusedWith('tag'), 'another release\'s statement, replayed');
  assert.throws(read(tampered((_, statement) => { statement.version = '0.3.121'; }, { resign: true })), refusedWith('tag'));
  assert.throws(read(tampered((_, statement) => { statement.tag = 'app-v0.3.121'; }, { resign: true })), refusedWith('tag'), 'its own version, another tag');
  assert.throws(read(tampered((_, statement) => { statement.kind = 'something-else'; }, { resign: true })), refusedWith('kind'),
    'a signature this key made for anything else');
  assert.throws(read(tampered((envelope) => { envelope.format = 2; })), refusedWith('format'));
  assert.throws(read(tampered((_, statement) => { statement.files.push(statement.files[0]); }, { resign: true })), refusedWith('shape'), 'a file listed twice');
  assert.throws(read(tampered((_, statement) => { statement.files[0].name = '../main.cjs'; }, { resign: true })), refusedWith('shape'), 'a path, never a name');
  assert.throws(read(tampered((_, statement) => { statement.commit = 'main'; }, { resign: true })), refusedWith('shape'));
  assert.throws(read(Buffer.from('not json')), refusedWith('shape'));
  assert.throws(read(Buffer.alloc(300 * 1024, 32)), refusedWith('shape'), 'nothing that large is read');
  assert.throws(() => S.signReleaseStatement(statementFor(), generateKeyPairSync('ec', { namedCurve: 'P-256' }).privateKey), refusedWith('key'));
  assert.throws(() => S.trustedKeysOf([{ name: 'bad', publicKey: 'not-a-key' }]), refusedWith('key'));
});

test('bytes and an update are held to the statement: the size and digests it signs, for a file it lists', () => {
  const statement = S.readReleaseStatement(signed(), { keys: KEYS, tag: TAG });
  S.checkSignedBytes(statement, GAME_FILES.manifest, MANIFEST);
  assert.throws(() => S.checkSignedBytes(statement, GAME_FILES.manifest, Buffer.from('the game manifesT')), refusedWith('mismatch'));
  assert.throws(() => S.checkSignedBytes(statement, GAME_FILES.pack, MANIFEST), refusedWith('unsigned-file'));
  // what electron-updater reads from latest.yml
  const setup = digests(SETUP);
  const info = { version: '0.3.120', files: [{ url: 'Daggerfall-Online-win-x64-setup.exe', sha512: setup.sha512, size: setup.size }], path: 'Daggerfall-Online-win-x64-setup.exe', sha512: setup.sha512 };
  S.checkUpdateInfo(statement, info);
  S.checkUpdateInfo(statement, { ...info, files: [{ ...info.files[0], url: `${RELEASES_URL}/download/${TAG}/Daggerfall-Online-win-x64-setup.exe` }] });
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, files: [{ ...info.files[0], sha512: digests(MANIFEST).sha512 }] }), refusedWith('mismatch'),
    'electron-updater would hold the download to this sha512');
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, files: [...info.files, { url: 'payload.exe', sha512: setup.sha512 }] }), refusedWith('unsigned-file'));
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, sha512: digests(MANIFEST).sha512 }), refusedWith('mismatch'), 'the older top-level entry too');
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, files: [{ ...info.files[0], size: 1 }] }), refusedWith('mismatch'));
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, files: [{ ...info.files[0], sha2: 'f'.repeat(64) }] }), refusedWith('mismatch'));
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, version: '0.3.121' }), refusedWith('tag'));
  assert.throws(() => S.checkUpdateInfo(statement, { ...info, packages: { x64: {} } }), refusedWith('unsigned-file'), 'a web installer\'s package');
  assert.throws(() => S.checkUpdateInfo(statement, { version: '0.3.120', files: [] }), refusedWith('unsigned-file'));
});

test('a statement is fetched once a release from the release downloads, and a failure is asked again next time', async () => {
  const calls = [];
  let answer = { ok: true, status: 200, bytes: signed() };
  const fetch = async (url) => {
    calls.push(url);
    if (answer instanceof Error) throw answer;
    return { ok: answer.ok, status: answer.status, arrayBuffer: async () => answer.bytes };
  };
  const releases = S.createSignedReleases({ fetch, keyList: [main.entry, backup.entry] });
  assert.equal((await releases.statementOf(TAG)).tag, TAG);
  await releases.statementOf(TAG);
  assert.deepEqual(calls, [`${RELEASES_URL}/download/${TAG}/${S.RELEASE_STATEMENT_FILE}`], 'once, from this repository\'s release downloads');
  answer = { ok: false, status: 404 };
  await assert.rejects(releases.statementOf('app-v0.3.121'), refusedWith('missing'), 'a release with no statement is refused');
  answer = { ok: true, status: 200, bytes: signed(statementFor('app-v0.3.121')) };
  assert.equal((await releases.statementOf('app-v0.3.121')).tag, 'app-v0.3.121', 'asked again after a failure');
  await assert.rejects(releases.statementOf('../../evil'), refusedWith('tag'));
  assert.equal(S.releaseStatementUrl('app-v1.2'), null);
  assert.equal(S.releaseStatementUrl('app-v1.2.3/../x'), null);
  const untrusting = S.createSignedReleases({ fetch, keyList: [] });
  const before = calls.length;
  await assert.rejects(untrusting.statementOf(TAG), refusedWith('unknown-key'), 'a shell with no key takes nothing');
  assert.equal(calls.length, before, 'and asks nothing');
});

test('the shell ships two trusted keys, main and backup, each a whole Ed25519 public key with its own id', () => {
  const { keys } = JSON.parse(read('app/lib/releaseKeys.json'));
  assert.deepEqual(keys.map((key) => key.name).sort(), ['backup', 'main'], 'run node tools/releaseKey.mjs main <file> and backup <file>');
  const trusted = S.trustedKeysOf(keys);
  assert.equal(trusted.size, 2, 'two different keys');
  assert.ok(JSON.parse(read('app/package.json')).build.files.includes('lib/**'), 'packed into the shell with lib/');
});

test('the hosting pin carries its manifest\'s sha256, so private servers take only the manifest the shell names', () => {
  if (HOSTING.HOSTING_PIN === null) return;
  assert.match(HOSTING.HOSTING_MANIFEST_SHA256, /^[0-9a-f]{64}$/);
});

test('the release side: every file the legs build is signed, the older names and the statement aside, and a folder short of one signs nothing', () => {
  const aliases = new Set(ALIAS_COPIES.map(([, name]) => name));
  assert.ok(EXPECTED_RELEASE_FILES.includes(S.RELEASE_STATEMENT_FILE), 'a release without its statement publishes nothing');
  assert.deepEqual([...SIGNED_RELEASE_FILES].sort(), EXPECTED_RELEASE_FILES.filter((name) => name !== S.RELEASE_STATEMENT_FILE && !aliases.has(name)).sort());
  for (const name of ['latest.yml', 'latest-mac.yml', 'latest-linux.yml', GAME_FILES.manifest, GAME_FILES.pack, 'Daggerfall-Online-win-x64-portable.exe']) {
    assert.ok(SIGNED_RELEASE_FILES.includes(name), `${name} is signed`);
  }
  const dir = mkdtempSync(join(tmpdir(), 'release-sign-'));
  try {
    SIGNED_RELEASE_FILES.forEach((name, i) => writeFileSync(join(dir, name), `${name} ${i}`));
    const statement = releaseStatementOf(dir, { tag: TAG, commit: COMMIT });
    assert.deepEqual(statement.files.map((file) => file.name), [...SIGNED_RELEASE_FILES].sort());
    assert.deepEqual(statement.files.find((file) => file.name === 'latest.yml'), { name: 'latest.yml', ...fileDigestsOf(join(dir, 'latest.yml')) });
    assert.equal(fileDigestsOf(join(dir, 'latest.yml')).sha512, digests(readFileSync(join(dir, 'latest.yml'))).sha512, 'sha512 in base64, as latest.yml writes it');
    writeFileSync(join(dir, S.RELEASE_STATEMENT_FILE), S.signReleaseStatement(statement, main.privateKey));
    const keyList = [main.entry, backup.entry];
    assert.deepEqual(statementProblems(dir, TAG, keyList), []);
    assert.match(statementProblems(dir, TAG, [backup.entry])[0], /signed with key [0-9a-f]{16}, which this copy does not trust/);
    assert.match(statementProblems(dir, 'app-v0.3.121', keyList)[0], /the statement does not check out/);
    const partial = { ...statement, files: statement.files.filter((file) => file.name !== 'latest.yml') };
    writeFileSync(join(dir, S.RELEASE_STATEMENT_FILE), S.signReleaseStatement(partial, main.privateKey));
    assert.deepEqual(statementProblems(dir, TAG, keyList), ['the statement does not list latest.yml'], 'a signed file the statement leaves out');
    writeFileSync(join(dir, S.RELEASE_STATEMENT_FILE), S.signReleaseStatement(statement, main.privateKey));
    const signedYml = readFileSync(join(dir, 'latest.yml'), 'utf8');
    writeFileSync(join(dir, 'latest.yml'), `X${signedYml.slice(1)}`);
    assert.deepEqual(statementProblems(dir, TAG, keyList), ['latest.yml is not the file the statement signs'], 'changed after signing, its size kept');
    rmSync(join(dir, GAME_FILES.pack));
    assert.ok(statementProblems(dir, TAG, keyList).includes(`${GAME_FILES.pack} is listed but not in the release`));
    assert.throws(() => releaseStatementOf(dir, { tag: TAG, commit: COMMIT }), /missing DFO-Online-game\.pack - nothing is signed/);
    assert.throws(() => releaseStatementOf(dir, { tag: 'v1', commit: COMMIT }), /not a release tag/);
    assert.throws(() => releaseStatementOf(dir, { tag: TAG, commit: 'HEAD' }), /not a commit/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('the sign and verify commands: no key or a key the shell does not trust signs nothing, and nothing unsigned verifies', () => {
  const dir = mkdtempSync(join(tmpdir(), 'release-cli-'));
  const release = { VERSION: TAG.replace('app-v', ''), DAGGERFALL_ONLINE_SHELL: 'b'.repeat(64), DAGGERFALL_ONLINE_FIXED: 'f'.repeat(64) };
  const node = (args, env = {}) => spawnSync(process.execPath, [SCRIPT, ...args], { encoding: 'utf8', env: { ...process.env, RELEASE_SIGNING_KEY: '', ...release, ...env } });
  try {
    SIGNED_RELEASE_FILES.forEach((name) => writeFileSync(join(dir, name), name));
    const out = join(dir, 'signed');
    const noKey = node(['sign', dir, TAG, COMMIT, out]);
    assert.equal(noKey.status, 1);
    assert.match(noKey.stderr, /RELEASE_SIGNING_KEY is not set - nothing is signed/);
    const strangerPem = newKey().privateKey.export({ format: 'pem', type: 'pkcs8' });
    const stranger = node(['sign', dir, TAG, COMMIT, out], { RELEASE_SIGNING_KEY: strangerPem });
    assert.equal(stranger.status, 1, 'the shell would refuse every update it signs');
    assert.match(stranger.stderr, /the release could not be signed - nothing is published: signed with key/);
    assert.ok(!existsSync(join(out, S.RELEASE_STATEMENT_FILE)), 'and no statement is handed on');
    assert.ok(!existsSync(join(out, 'Daggerfall-Online-code.json')), 'nor a code pack');
    const noFixed = node(['sign', dir, TAG, COMMIT, out], { RELEASE_SIGNING_KEY: strangerPem, DAGGERFALL_ONLINE_FIXED: '' });
    assert.match(noFixed.stderr, /DAGGERFALL_ONLINE_FIXED must be the fixed part id/, 'a pack is never built for no fixed part');
    writeFileSync(join(dir, S.RELEASE_STATEMENT_FILE), S.signReleaseStatement(releaseStatementOf(dir, { tag: TAG, commit: COMMIT }), newKey().privateKey));
    const verify = node(['verify', dir, TAG, COMMIT]);
    assert.equal(verify.status, 1);
    assert.match(verify.stderr, /the release's signature does not hold - nothing is published/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('the key tool writes the private half outside the repository, never over a file, and adds the public half to the trusted keys', () => {
  const dir = mkdtempSync(join(tmpdir(), 'release-key-'));
  try {
    const repo = join(dir, 'repo');
    mkdirSync(repo);
    const keysFile = join(repo, 'releaseKeys.json');
    writeFileSync(keysFile, '{ "keys": [] }\n');
    const made = makeReleaseKey({ name: 'main', privateKeyFile: join(dir, 'main.pem'), keysFile, root: repo });
    const { keys } = JSON.parse(readFileSync(keysFile, 'utf8'));
    assert.deepEqual(keys, [{ name: 'main', publicKey: made.publicKey }]);
    assert.equal(made.id, S.releaseKeyId(made.publicKey));
    const pem = readFileSync(join(dir, 'main.pem'), 'utf8');
    const statement = S.readReleaseStatement(S.signReleaseStatement(statementFor(), pem), { keys: S.trustedKeysOf(keys), tag: TAG });
    assert.equal(statement.tag, TAG, 'the file it wrote signs what the key it listed verifies');
    assert.throws(() => makeReleaseKey({ name: 'backup', privateKeyFile: join(repo, 'backup.pem'), keysFile, root: repo }), /outside the repository/);
    assert.throws(() => makeReleaseKey({ name: 'backup', privateKeyFile: join(dir, 'main.pem'), keysFile, root: repo }), /never written over/);
    assert.throws(() => makeReleaseKey({ name: 'main', privateKeyFile: join(dir, 'again.pem'), keysFile, root: repo }), /already trusted/);
    assert.throws(() => makeReleaseKey({ name: 'Main Key', privateKeyFile: join(dir, 'x.pem'), keysFile, root: repo }), /lowercase/);
    assert.equal(JSON.parse(readFileSync(keysFile, 'utf8')).keys.length, 1, 'a refused key adds nothing');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

/** A job's text in release-desktop.yml, up to the next job. */
function jobText(workflow, name) {
  const start = workflow.indexOf(`\n  ${name}:\n`);
  assert.ok(start > 0, `a ${name} job`);
  const next = workflow.slice(start + 1).search(/\n {2}[a-z][\w-]*:\n/);
  return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
}

test('the workflow: a sign job alone holds the key, in its own environment, and publish waits for it and checks it before staging', () => {
  const workflow = read('.github/workflows/release-desktop.yml');
  const sign = jobText(workflow, 'sign');
  const publish = jobText(workflow, 'publish');
  assert.match(sign, /^ {4}needs: \[version, build\]$/m);
  assert.match(sign, /^ {4}if: \$\{\{ !cancelled\(\) && needs\.version\.outputs\.tag != '' && needs\.build\.result == 'success' \}\}$/m);
  assert.match(sign, /^ {4}environment: release-signing$/m);
  assert.match(sign, /^ {4}permissions:\n {6}contents: read$/m, 'it writes nothing to the repository');
  assert.match(sign, /RELEASE_SIGNING_KEY: \$\{\{ secrets\.RELEASE_SIGNING_KEY \}\}\n[\s\S]*?run: node scripts\/desktopRelease\.mjs sign release "\$TAG" "\$RELEASE_COMMIT" signed\n/);
  assert.match(sign, /DAGGERFALL_ONLINE_SHELL: \$\{\{ needs\.version\.outputs\.shell \}\}\n {10}DAGGERFALL_ONLINE_FIXED: \$\{\{ needs\.version\.outputs\.fixed \}\}\n/, 'the pack names the release\'s shell and fixed part');
  assert.match(sign, /name: desktop-signature\n {10}path: signed\/\n {10}if-no-files-found: error/, 'the statement, the code pack and any key list are handed on');
  assert.equal((workflow.match(/secrets\.RELEASE_SIGNING_KEY/g) ?? []).length, 1, 'no other step holds the key');
  for (const other of ['account-recovery.yml', 'deploy.yml', 'release-notes.yml']) {
    assert.doesNotMatch(read(`.github/workflows/${other}`), /RELEASE_SIGNING_KEY|release-signing/, `${other} never sees the key`);
  }
  assert.match(publish, /^ {4}needs: \[version, build, sign\]$/m);
  assert.match(publish, /&& needs\.sign\.result == 'success' \}\}$/m, 'an unsigned release is never published');
  assert.match(publish, /pattern: desktop-\*/, 'the signature is collected with the legs\' files');
  const check = publish.indexOf('- name: The set is whole');
  const verify = publish.indexOf('- name: The signature vouches for every file');
  const stage = publish.indexOf('- name: Stage the release as a draft');
  assert.ok(check > 0 && verify > check && stage > verify, 'checked before anything is staged');
  assert.match(publish.slice(verify), /run: node scripts\/desktopRelease\.mjs verify release "\$TAG" "\$RELEASE_COMMIT"\n/);
});

/** The source of a top-level function in app/main.cjs, to the next top-level declaration. */
const shellSource = read('app/main.cjs');
function shellFunction(declaration) {
  const start = shellSource.indexOf(declaration);
  assert.ok(start >= 0, `${declaration} is in app/main.cjs`);
  const next = shellSource.slice(start + declaration.length).search(/\n(?:async )?function |\n\/\*\* |\nconst [A-Za-z_]+ = |\nlet |\napp\./);
  return shellSource.slice(start, start + declaration.length + next);
}

test('the shell\'s installer path: electron-updater checks, the statement vouches for latest.yml, and only then is anything downloaded', async () => {
  assert.match(shellFunction('function autoUpdater()'), /au\.autoDownload = false;/, 'never a download on its own');
  assert.doesNotMatch(shellFunction('function autoUpdater()'), /'update-available'/, 'an update is announced only once it is vouched for');
  const source = shellFunction('function askUpdater()');
  const setup = digests(SETUP);
  const latestYml = { version: '0.3.120', files: [{ url: 'Daggerfall-Online-win-x64-setup.exe', sha512: setup.sha512, size: setup.size }] };
  const signedStatementOf = async (tag) => S.readReleaseStatement(signed(), { keys: KEYS, tag });
  /** askUpdater's own source, run against a fake electron-updater that finds `updateInfo`. */
  const askerWith = ({ updateInfo, statementOf }) => {
    const seen = { events: [], downloads: [], tags: [] };
    const token = { id: 1 };
    const updater = {
      checkForUpdates: async () => ({ isUpdateAvailable: true, cancellationToken: token, updateInfo }),
      downloadUpdate: (downloadToken) => { seen.downloads.push(downloadToken); return Promise.resolve(['file']); },
    };
    const releases = { statementOf: (tag) => { seen.tags.push(tag); return statementOf(tag); } };
    const askUpdater = new Function('autoUpdater', 'signedReleases', 'checkUpdateInfo', 'onUpdaterEvent', 'stopStallWatch', 'launcherDispatch',
      `let downloading = null;\n${source}\nreturn askUpdater;`)(
      () => updater, releases, S.checkUpdateInfo, (kind) => seen.events.push(kind), () => {}, (event) => seen.events.push(event.type));
    return { askUpdater, seen, token };
  };
  const unsigned = askerWith({ updateInfo: latestYml, statementOf: async () => { throw new S.ReleaseSignatureError('missing', 'no statement'); } });
  await assert.rejects(unsigned.askUpdater(), refusedWith('missing'));
  assert.deepEqual([unsigned.seen.events, unsigned.seen.downloads], [[], []], 'an unsigned release: nothing announced, nothing downloaded');
  const forged = askerWith({ updateInfo: { ...latestYml, files: [{ ...latestYml.files[0], sha512: digests(MANIFEST).sha512 }] }, statementOf: signedStatementOf });
  await assert.rejects(forged.askUpdater(), refusedWith('mismatch'), 'a latest.yml naming other bytes than the statement signs');
  assert.deepEqual(forged.seen.downloads, []);
  const vouched = askerWith({ updateInfo: latestYml, statementOf: signedStatementOf });
  const result = await vouched.askUpdater();
  assert.deepEqual(vouched.seen.tags, [TAG], 'the statement of the release electron-updater found');
  assert.deepEqual(vouched.seen.downloads, [vouched.token], 'downloaded under the check\'s own token');
  assert.deepEqual(vouched.seen.events, ['available'], 'announced once vouched for');
  assert.ok(result.downloadPromise instanceof Promise);
});

test('the shell\'s other paths: the game\'s manifest, a swapped-in copy, an offered download and the hosting pin are each held to what is signed', () => {
  const game = shellFunction('async function askGame()');
  const statementAt = game.indexOf('const statement = await signedReleases.statementOf(latest.tag);');
  const checkAt = game.indexOf('checkSignedBytes(statement, GAME_FILES.manifest, manifestBytes);');
  const parseAt = game.indexOf('const manifest = parseManifestFile(manifestBytes, { version });');
  assert.ok(statementAt > 0 && checkAt > statementAt && parseAt > checkAt, 'the manifest is checked before a byte of it is read');
  const notice = shellFunction('async function noticeCheck()');
  assert.match(notice, /const statement = await signedReleases\.statementOf\(latest\.tag\)\.catch\(/);
  /** Whether `first` stands in `text`, and before `then`. */
  const before = (text, first, then) => text.indexOf(first) >= 0 && text.indexOf(first) < text.indexOf(then);
  assert.ok(before(notice, 'if (!statement) return null;', 'manualUpdate = {'), 'an unsigned release is never offered');
  assert.match(notice, /startSwap\(version, latest, statement\);/);
  const swap = shellFunction('function startSwap(');
  assert.match(swap, /const signed = latest\.assetName \? statement\.files\.get\(latest\.assetName\) : null;\s*if \(!plan\.kind \|\| !signed \|\| !latest\.download\) return;/);
  assert.match(swap, /await downloadChecked\(latest\.download, plan\.kind === 'portable' \? plan\.staged : dest, signed\);/);
  assert.match(shellFunction('async function downloadChecked('), /if \(hash\.digest\('hex'\) !== check\.sha256\) throw/, 'the sha256 always, never only where one is listed');
  const loud = shellFunction('async function checkForUpdates()');
  assert.ok(before(loud, 'await signedReleases.statementOf(latest.tag)', "buttons: ['Download', 'Later']"), 'no Download button for an unsigned release');
  const hosting = shellFunction('async function hostingGame()');
  assert.ok(before(hosting, 'sha256(manifestBytes) !== HOSTING_MANIFEST_SHA256', 'parseManifestFile(manifestBytes'), 'the pinned manifest is the one the shell names');
  assert.doesNotMatch(shellSource, /\.digest\b(?!\()|assetCheck/, 'GitHub\'s own listing of a file\'s digest is never what an update is held to');
});

test("a statement names the lowest macOS its app opens on: app/package.json's, signed and read back, and null in an older one", () => {
  const minimum = JSON.parse(read('app/package.json')).build.mac.minimumSystemVersion;
  assert.match(minimum, /^\d+(?:\.\d+){0,2}$/, "the build names one, which electron-builder writes into the app's Info.plist");
  const dir = mkdtempSync(join(tmpdir(), 'release-macos-'));
  try {
    SIGNED_RELEASE_FILES.forEach((name, i) => writeFileSync(join(dir, name), `${name} ${i}`));
    const statement = releaseStatementOf(dir, { tag: TAG, commit: COMMIT });
    assert.equal(statement.minimumMacOS, minimum);
    assert.equal(S.readReleaseStatement(signed(statement), { keys: KEYS, tag: TAG }).minimumMacOS, minimum);
    assert.throws(() => releaseStatementOf(dir, { tag: TAG, commit: COMMIT, minimumMacOS: 'Ventura' }), /not a macOS version/);
    assert.throws(() => releaseStatementOf(dir, { tag: TAG, commit: COMMIT, minimumMacOS: null }), /not a macOS version/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.equal(S.readReleaseStatement(signed(), { keys: KEYS, tag: TAG }).minimumMacOS, null, 'a statement from before the field');
  assert.throws(() => S.readReleaseStatement(tampered((_, statement) => { statement.minimumMacOS = '13; open'; }, { resign: true }), { keys: KEYS, tag: TAG }),
    refusedWith('shape'));
});
