// Tests for Codex: module graph, routes, schema, cache, DFU lookups, CLI, and the read-only hardening.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join, relative, resolve } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createCodex, isGameRepo, resolveAllowedRoot, resolveRoot } from '../../tools/codex/engine.mjs';
import { CACHE_VERSION, cacheFilePath } from '../../tools/codex/lib/cache.mjs';

const HERE = resolve(fileURLToPath(new URL('.', import.meta.url)));
const MODULE_ROOT = resolve(HERE, '..', '..');
const CLI_PATH = resolve(MODULE_ROOT, 'tools/codex/cli.mjs');

function findTestRepoRoot() {
  const candidates = [process.env.DFO_ROOT, MODULE_ROOT, resolve(process.cwd())].filter(Boolean);
  for (const c of candidates) {
    if (isGameRepo(c)) return resolve(c);
  }
  throw new Error('Set DFO_ROOT to a game repository checkout before running codex.test.mjs.');
}

const ROOT = findTestRepoRoot();

// The DFU layer reads a Daggerfall Unity copy when one is present, and the three checked-in stand-ins otherwise, so the
// suite passes on a fresh clone with no network.
const REAL_DFU = [
  process.env.DFU_SOURCE_DIR,
  resolve(ROOT, '.cache/dfu-scripts'),
  resolve(MODULE_ROOT, '.cache/dfu-scripts'),
].some((d) => d && existsSync(resolve(d, 'Assets/Scripts')));
if (!REAL_DFU) process.env.DFU_SOURCE_DIR = resolve(HERE, '../fixtures/codex-dfu');
const DFU_MIN_FILES = REAL_DFU ? 800 : 3;
const DFU_READ_LINES = REAL_DFU ? 35 : 10;

// The fake git is a shell script; on Windows execFile finds only git.exe, so these tests would run the real git.
const FAKE_GIT_SKIP = process.platform === 'win32' && 'the fake git is a shell script, which Windows does not run';
const TMP_CACHE = mkdtempSync(join(tmpdir(), 'codex-cache-'));
const codex = createCodex({ root: ROOT, allowedRoots: [ROOT], cacheDir: TMP_CACHE });

// Tests on the real checkout read only named items it holds today, never counts or clean-tree checks.
// When its migrations stop the index from building, those tests skip and `npm run codex:check` fails with the reason.
let liveRefusal;
function liveIndex(t) {
  if (liveRefusal === undefined) {
    try {
      codex.querySchema('players');
      liveRefusal = null;
    } catch (err) {
      if (!/^Migration /.test(err.message)) throw err;
      liveRefusal = err.message;
    }
  }
  if (liveRefusal) t.skip(`the checkout's migrations stop the index: ${liveRefusal}`);
  return !liveRefusal;
}

test('Layer 1 queryModule: file AST exports, imports, inbound callers, and directory summary', (t) => {
  if (!liveIndex(t)) return;
  const formulas = codex.queryModule('src/combat/formulas.js');
  assert.ok(formulas && formulas.kind === 'file');
  assert.equal(formulas.file, 'src/combat/formulas.js');
  assert.ok(formulas.exports.some((e) => e.name === 'registerFormulaOverride'));
  assert.ok(formulas.inboundCallers.some((c) => c.file === 'game-server/src/allyBlows.js'));

  const world = codex.queryModule('src/scenes/world.js');
  assert.ok(world && world.kind === 'file');
  assert.ok(world.metrics.hostFunctions.some((h) => h.name === 'bootWorld'));

  const dirSummary = codex.queryModule('server-account/src');
  assert.ok(dirSummary && dirSummary.kind === 'directory');
});

test('Layer 1 queryRoutes: HTTP routes with auth/consistency, WS room frames, and save hooks', (t) => {
  if (!liveIndex(t)) return;
  const all = codex.queryRoutes('');

  const health = codex.queryRoutes('/v1/health');
  assert.ok(health.httpRoutes.some((r) => r.path === '/v1/health' && r.inServiceRoutes && r.auth === 'open'));

  const staffAuth = (path) => codex.queryRoutes(path).httpRoutes.find((r) => r.path === path)?.auth;
  assert.equal(staffAuth('/v1/staff/login'), 'staff-password-and-key');
  assert.equal(staffAuth('/v1/staff/enroll'), 'staff-password-and-key');
  assert.equal(staffAuth('/v1/staff/net-feed'), 'relay-signed');
  assert.equal(staffAuth('/v1/staff/discord/start'), 'staff-discord-sign-in');
  assert.equal(staffAuth('/v1/staff/discord/finish'), 'staff-discord-sign-in');
  assert.equal(staffAuth('/v1/staff/order'), 'staff-key-signed');
  assert.equal(staffAuth('/v1/mod/reaction-feed'), 'relay-signed');
  assert.equal(staffAuth('/v1/gs/seat'), 'game-server-token');
  assert.equal(staffAuth('/v1/gs/grant'), 'game-server-signed');
  assert.equal(staffAuth('/v1/gs/chapters'), 'game-server-signed');
  assert.equal(staffAuth('/v1/gs/dungeon-day'), 'game-server-signed');
  assert.equal(staffAuth('/v1/gs/metrics'), 'game-server-signed');
  assert.equal(staffAuth('/v1/mod/grant-feed'), 'relay-signed');
  assert.equal(staffAuth('/v1/mod/hidden-seen'), 'relay-signed');
  for (const p of ['/v1/pubkey', '/v1/relaykey', '/v1/seats/sieges/live', '/v1/homes/yards/cells']) {
    assert.equal(staffAuth(p), 'open', p);
  }
  for (const p of ['/v1/vault/checkout', '/v1/vault/fall', '/v1/vault/metrics', '/v1/vault/panoply']) {
    assert.equal(staffAuth(p), 'vault-key', p);
  }
  assert.equal(staffAuth('/v1/staff/me'), 'staff-session');

  const patreon = codex.queryRoutes('/v1/patreon/webhook');
  assert.ok(patreon.httpRoutes.some((r) => r.path === '/v1/patreon/webhook' && r.auth === 'patreon-open'));

  const token = codex.queryRoutes('/v1/auth/token');
  assert.ok(token.httpRoutes.some((r) => r.path === '/v1/auth/token' && r.consistency === 'primary-first'));

  const heartbeat = codex.queryRoutes('/v1/heartbeat');
  assert.ok(heartbeat.httpRoutes.some((r) => r.path === '/v1/heartbeat' && r.consistency === 'replica'));

  const market = codex.queryRoutes('/v1/market/buy');
  const buyRoute = market.httpRoutes.find((r) => r.path === '/v1/market/buy');
  assert.ok(buyRoute && buyRoute.inServiceRoutes);
  assert.ok(buyRoute.handlers.length >= 1);

  const renownFrame = all.wsFrames.find((f) => f.frame === 'renown');
  assert.ok(renownFrame && renownFrame.server);
  assert.match(String(renownFrame.server), /^server\/src\/index\.js:\d+$/);

  assert.ok(all.saveHooks.some((s) => s.kind === 'modSaveData' && s.file === 'src/scenes/bountyHost.js'));
  assert.ok(all.saveHooks.some((s) => s.kind === 'worldOrPlayerSave' && s.file === 'src/net/realm/realmSaveCodec.js'));
});

test('Layer 1 game-server and infra: route sites and WS frames are indexed beside server/src', (t) => {
  if (!liveIndex(t)) return;
  const all = codex.queryRoutes('');
  const services = new Set(all.httpRoutes.flatMap((r) => r.handlers.map((h) => h.service)));
  for (const service of ['account', 'relay', 'game-server', 'infra']) assert.ok(services.has(service), service);
  assert.ok(
    all.httpRoutes.some(
      (r) => r.path === '/v1/gs/chapters' && r.handlers.some((h) => h.file.startsWith('game-server/src/')),
    ),
  );
  assert.ok(all.wsFrames.some((f) => f.server && f.server.startsWith('game-server/src/')));
  assert.ok(all.wsFrames.some((f) => f.server && f.server.startsWith('server/src/index.js:')));
  const metrics = all.httpRoutes.find((r) => r.path === '/v1/metrics/now');
  assert.ok(metrics && metrics.inServiceRoutes);
});

test('Layer 1 querySchema: SQLite migrations, tables, columns, PKs, and room KV keys', (t) => {
  if (!liveIndex(t)) return;
  const full = codex.querySchema('');
  assert.ok(full.roomKeys.some((k) => k.name === 'WORLD_META' && k.pattern === 'world:meta'));
  assert.ok(full.roomKeys.some((k) => k.name === 'partyKey'));

  const players = codex.querySchema('players').tables.find((t) => t.name === 'players');
  assert.ok(players);
  assert.equal(players.originMigration, '0001_accounts.sql');
  assert.deepEqual(players.primaryKeys, ['id']);
  assert.ok(players.columns.some((c) => c.name === 'handle'));
});

test('Atomic disk cache: warm read hits disk cache and skips rebuild', () => {
  const dir = layerRepo();
  assert.equal(
    createCodex({ root: dir, allowedRoots: [dir], cacheDir: TMP_CACHE }).querySchema('').cacheStatus,
    'rebuilt',
  );
  const fresh = createCodex({ root: dir, allowedRoots: [dir], cacheDir: TMP_CACHE });
  const first = fresh.querySchema('players');
  assert.equal(first.cacheStatus, 'disk-hit');
  const second = fresh.querySchema('players');
  assert.equal(second.cacheStatus, 'memory-hit');
});

test('Cache: a warm read hits the disk cache', () => {
  const dir = layerRepo();
  assert.ok(CACHE_VERSION >= 6);
  assert.match(cacheFilePath(TMP_CACHE, dir), new RegExp(`index-v${CACHE_VERSION}-[0-9a-f]{16}\\.json$`));
  createCodex({ root: dir, allowedRoots: [dir], cacheDir: TMP_CACHE }).queryModule('src/main.js');
  const warm = createCodex({ root: dir, allowedRoots: [dir], cacheDir: TMP_CACHE });
  const warmWorld = warm.queryModule('src/scenes/world.js');
  assert.equal(warmWorld.cacheStatus, 'disk-hit');
  assert.deepEqual(
    warmWorld.symbols.map((s) => s.name),
    ['bootWorld'],
  );
});

test('queryDiff lists changed files, migrations, and callers', () => {
  const dir = layerRepo();
  const git = (...args) =>
    execFileSync(
      'git',
      ['-c', 'user.name=codex', '-c', 'user.email=codex@example.invalid', '-c', 'commit.gpgsign=false', ...args],
      {
        cwd: dir,
        stdio: 'ignore',
      },
    );
  git('init', '-q');
  git('add', '-A');
  git('commit', '-q', '-m', 'one');
  writeFileSync(join(dir, 'src/combat/formulas.js'), 'export function hitChance(skill) {\n  return skill / 50;\n}\n');
  writeFileSync(join(dir, 'server-account/migrations/0003_more.sql'), 'ALTER TABLE homes ADD COLUMN name TEXT;\n');
  git('add', '-A');
  git('commit', '-q', '-m', 'two');
  const diff = createCodex({ root: dir, allowedRoots: [dir], useCache: false }).queryDiff('HEAD~1', 'HEAD');
  assert.deepEqual(diff.changedFiles, ['server-account/migrations/0003_more.sql', 'src/combat/formulas.js']);
  assert.equal(diff.changedCount, 2);
  assert.deepEqual(diff.changedMigrations, ['server-account/migrations/0003_more.sql']);
  assert.deepEqual(diff.callerFiles, ['src/combat/attack.js']);
});

// A throwaway game-shaped folder: the two probes isGameRepo reads, plus whatever the test adds.
const scratchRepos = [];
function scratchRepo(parent = tmpdir()) {
  const dir = mkdtempSync(join(parent, 'codex-repo-'));
  mkdirSync(join(dir, 'server-account/migrations'), { recursive: true });
  mkdirSync(join(dir, 'src'), { recursive: true });
  writeFileSync(join(dir, 'src/main.js'), 'export const main = 1;\n');
  scratchRepos.push(dir);
  return dir;
}
after(() => {
  for (const dir of scratchRepos) rmSync(dir, { recursive: true, force: true });
  rmSync(TMP_CACHE, { recursive: true, force: true });
});

test('queryDiff refuses a base ref that starts with a dash', () => {
  const sentinel = join(mkdtempSync(join(tmpdir(), 'codex-diff-')), 'written.txt');
  scratchRepos.push(resolve(sentinel, '..'));
  assert.throws(() => codex.queryDiff(`--output=${sentinel}`), /must not start with/);
  assert.throws(() => codex.queryDiff('HEAD', '--output=x'), /must not start with/);
  assert.equal(existsSync(sentinel), false);
});

test('queryDiff passes --end-of-options before the ref', { skip: FAKE_GIT_SKIP }, () => {
  const bin = mkdtempSync(join(tmpdir(), 'codex-fakegit-'));
  scratchRepos.push(bin);
  const log = join(bin, 'calls.log');
  writeFileSync(join(bin, 'git'), `#!/bin/sh\necho "$@" >> '${log}'\nexit 0\n`);
  chmodSync(join(bin, 'git'), 0o755);
  const root = scratchRepo();
  const local = createCodex({ root, allowedRoots: [root], useCache: false });
  const savedPath = process.env.PATH;
  try {
    process.env.PATH = `${bin}${delimiter}${savedPath}`;
    local.queryDiff('HEAD~1', 'HEAD');
  } finally {
    process.env.PATH = savedPath;
  }
  assert.match(readFileSync(log, 'utf8'), /--name-only --end-of-options HEAD~1\.\.\.HEAD/);
});

test('dfu with no arguments searches and never runs git; only action fetch may clone', { skip: FAKE_GIT_SKIP }, () => {
  const bin = mkdtempSync(join(tmpdir(), 'codex-fakegit-'));
  scratchRepos.push(bin);
  const log = join(bin, 'calls.log');
  writeFileSync(join(bin, 'git'), `#!/bin/sh\necho "$@" >> '${log}'\nexit 0\n`);
  chmodSync(join(bin, 'git'), 0o755);
  const root = scratchRepo();
  const saved = { path: process.env.PATH, dfu: process.env.DFU_SOURCE_DIR };
  try {
    delete process.env.DFU_SOURCE_DIR;
    process.env.PATH = `${bin}${delimiter}${saved.path}`;
    const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE });
    const res = local.dfu({});
    assert.equal(res.totalMatches, 0);
    assert.deepEqual(res.results, []);
    assert.equal(local.dfu({ query: 'Anything' }).totalMatches, 0);
    assert.equal(existsSync(log), false, 'git ran without an explicit fetch');
    assert.throws(() => local.dfu({ action: 'bogus' }), /Unsupported dfu action/);
    local.dfu({ action: 'fetch' });
    assert.match(readFileSync(log, 'utf8'), /clone/);
  } finally {
    process.env.PATH = saved.path;
    if (saved.dfu !== undefined) process.env.DFU_SOURCE_DIR = saved.dfu;
  }
});

test('dfu-fetch runs no git command through a linked cache directory', { skip: FAKE_GIT_SKIP }, (t) => {
  const bin = mkdtempSync(join(tmpdir(), 'codex-fakegit-'));
  scratchRepos.push(bin);
  const log = join(bin, 'calls.log');
  writeFileSync(join(bin, 'git'), `#!/bin/sh\necho "$@" >> '${log}'\nexit 0\n`);
  chmodSync(join(bin, 'git'), 0o755);
  const outside = mkdtempSync(join(tmpdir(), 'codex-outside-git-'));
  scratchRepos.push(outside);
  mkdirSync(join(outside, 'src'));
  writeFileSync(join(outside, 'src/important.js'), 'export const kept = 1;\n');
  const linkedScripts = scratchRepo();
  const linkedCache = scratchRepo();
  mkdirSync(join(linkedScripts, '.cache'));
  const made =
    tryLink(outside, join(linkedScripts, '.cache/dfu-scripts')) && tryLink(outside, join(linkedCache, '.cache'));
  if (!made) {
    t.skip('this account cannot make symlinks (EPERM)');
    return;
  }
  const saved = { path: process.env.PATH, dfu: process.env.DFU_SOURCE_DIR };
  try {
    delete process.env.DFU_SOURCE_DIR;
    process.env.PATH = `${bin}${delimiter}${saved.path}`;
    for (const root of [linkedScripts, linkedCache]) {
      const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE });
      assert.throws(() => local.fetchDfu({ download: true }), /Refusing to fetch into \.cache\/dfu-scripts/, root);
      assert.throws(() => local.fetchDfu({ download: true, force: true }), /Refusing to fetch/, root);
    }
  } finally {
    process.env.PATH = saved.path;
    if (saved.dfu !== undefined) process.env.DFU_SOURCE_DIR = saved.dfu;
  }
  assert.equal(existsSync(log), false, 'git ran through a linked cache directory');
  assert.deepEqual(readdirSync(outside), ['src']);
  assert.ok(existsSync(join(outside, 'src/important.js')));
});

test('module target stays inside the repository: absolute paths, "..", and symlinks are refused', (t) => {
  const outside = mkdtempSync(join(tmpdir(), 'codex-outside-'));
  scratchRepos.push(outside);
  writeFileSync(join(outside, 'secret.js'), 'export const secret = 1;\n');
  const root = scratchRepo();
  try {
    symlinkSync(outside, join(root, 'linked'));
  } catch (err) {
    if (err.code !== 'EPERM') throw err;
    t.skip('this account cannot make symlinks (EPERM)');
    return;
  }
  const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE });
  assert.ok(local.queryModule('src/main.js'));
  assert.throws(() => local.queryModule(outside), /inside the repository/);
  assert.throws(() => local.queryModule(join(outside, 'secret.js')), /inside the repository/);
  assert.throws(() => local.queryModule('../../../etc/passwd'), /escapes the repository/);
  assert.throws(() => local.queryModule('src/../../outside'), /escapes the repository/);
  assert.throws(() => local.queryModule('linked'), /outside the repository/);
  assert.throws(() => local.queryModule('linked/secret.js'), /outside the repository/);
});

test('root: only the checkout or an explicit allow list, never sibling folders', () => {
  const real = (p) => realpathSync.native(p);
  assert.equal(resolveAllowedRoot(ROOT, ROOT), real(ROOT));
  const parent = mkdtempSync(join(tmpdir(), 'codex-parent-'));
  scratchRepos.push(parent);
  const a = scratchRepo(parent);
  const b = scratchRepo(parent);
  const nested = join(a, 'nested');
  mkdirSync(join(nested, 'server-account/migrations'), { recursive: true });
  mkdirSync(join(nested, 'src'), { recursive: true });
  writeFileSync(join(nested, 'src/main.js'), '//\n');
  const saved = process.env.DFO_ALLOWED_ROOTS;
  try {
    delete process.env.DFO_ALLOWED_ROOTS;
    assert.equal(resolveAllowedRoot(a, a), real(a));
    assert.throws(() => resolveAllowedRoot(b, a), /not the checkout or listed/);
    assert.throws(() => resolveAllowedRoot(nested, a), /not the checkout or listed/);
    process.env.DFO_ALLOWED_ROOTS = relative(process.cwd(), b);
    assert.throws(() => resolveAllowedRoot(b, a), /not the checkout or listed/, 'a relative entry is ignored');
    process.env.DFO_ALLOWED_ROOTS = b;
    assert.equal(resolveAllowedRoot(b, a), real(b));
    assert.throws(() => resolveAllowedRoot(resolve(b, '..'), a), /not a valid game repository/);
    assert.equal(resolveAllowedRoot(b, a, [b]), real(b));
    assert.throws(() => resolveAllowedRoot(b, a, [relative(process.cwd(), b)]), /not the checkout or listed/);
    assert.throws(() => resolveAllowedRoot(nested, a, [b]), /not the checkout or listed/);
  } finally {
    if (saved === undefined) delete process.env.DFO_ALLOWED_ROOTS;
    else process.env.DFO_ALLOWED_ROOTS = saved;
  }
});

test('resolveRoot is this checkout from any working directory; a named root must be listed', () => {
  const outside = mkdtempSync(join(tmpdir(), 'codex-empty-'));
  const other = scratchRepo();
  const prevCwd = process.cwd();
  const saved = { root: process.env.DFO_ROOT, allowed: process.env.DFO_ALLOWED_ROOTS };
  try {
    delete process.env.DFO_ROOT;
    delete process.env.DFO_ALLOWED_ROOTS;
    process.chdir(outside);
    const real = (p) => realpathSync.native(p);
    assert.equal(resolveRoot(), real(MODULE_ROOT));
    process.chdir(other);
    assert.equal(resolveRoot(), real(MODULE_ROOT), 'the working directory chose the root');
    assert.throws(() => resolveRoot(other), /not the checkout or listed/);
    assert.throws(() => createCodex({ root: other }), /not the checkout or listed/);
    process.env.DFO_ROOT = other;
    assert.throws(() => resolveRoot(), /not the checkout or listed/);
    assert.equal(resolveRoot(undefined, [other]), real(other));
    process.env.DFO_ALLOWED_ROOTS = other;
    assert.equal(resolveRoot(), real(other));
    assert.equal(createCodex({ root: other }).root, real(other));
  } finally {
    process.chdir(prevCwd);
    for (const [key, value] of [
      ['DFO_ROOT', saved.root],
      ['DFO_ALLOWED_ROOTS', saved.allowed],
    ]) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
    rmSync(outside, { recursive: true, force: true });
  }
});

// Replay runs statements in a timed child process. Node with setAuthorizer also enforces SQLite's authorizer;
// older Node 22 uses statement checks alone, and both produce the same refusal.
const refuses = (kind) => ` holds a statement replay refuses \\(${kind}\\)\\.`;

test('migration replay refuses ATTACH, DETACH, VACUUM, PRAGMA, pragma_ functions and recursive queries, and writes no file', () => {
  const out = mkdtempSync(join(tmpdir(), 'codex-replay-'));
  scratchRepos.push(out);
  const target = (n) => join(out, `${n}.db`).replace(/'/g, "''");
  const sink = 'CREATE TABLE sink(v);\n';
  const cases = [
    ['0001_attach.sql', "CREATE TABLE t(a);\nATTACH DATABASE ':memory:' AS other;\n", refuses('ATTACH')],
    ['0001_detach.sql', '-- note\nDETACH DATABASE other;\n', refuses('DETACH')],
    [
      '0001_case.sql',
      `SELECT 1 AS [ CASE ];\nATTACH DATABASE '${target('case')}' AS v;\nCREATE TABLE v.p(x);\n`,
      refuses('ATTACH'),
    ],
    [
      '0001_quote.sql',
      `SELECT 1 AS [x'];\nATTACH DATABASE '${target('quote')}' AS v;\nSELECT 1 AS [y'];\n`,
      refuses('ATTACH'),
    ],
    [
      '0001_vacuum.sql',
      `CREATE TABLE t(a);\nINSERT INTO t VALUES ('p');\nCOMMIT;\nVACUUM INTO '${target('commit')}';\nBEGIN;\n`,
      refuses('VACUUM'),
    ],
    ['0001_inline.sql', `CREATE TABLE t(a); COMMIT; VACUUM INTO '${target('inline')}';\n`, refuses('VACUUM')],
    ['0001_vacuum2.sql', `CREATE TABLE t(a);\nVACUUM INTO '${target('vacuum')}';\n`, refuses('VACUUM')],
    ['0001_vacuum3.sql', 'CREATE TABLE t(a);\nVACUUM;\n', refuses('VACUUM')],
    ['0001_pragma.sql', 'PRAGMA writable_schema = 1;\n', refuses('PRAGMA')],
    ['0001_rollback.sql', 'CREATE TABLE t(a);\nROLLBACK;\n', refuses('ROLLBACK')],
    ['0001_savepoint.sql', 'SAVEPOINT s;\nCREATE TABLE t(a);\nRELEASE s;\n', refuses('SAVEPOINT')],
    ['0001_tvf.sql', 'CREATE TABLE leaked AS SELECT * FROM pragma_database_list;\n', refuses('PRAGMA')],
    ['0001_tvf2.sql', `${sink}INSERT INTO sink SELECT * FROM "PRAGMA_compile_options";\n`, refuses('PRAGMA')],
    [
      '0001_trigger.sql',
      `${sink}CREATE TRIGGER tr AFTER INSERT ON d1_migrations BEGIN INSERT INTO sink SELECT name FROM pragma_database_list; END;\n`,
      refuses('PRAGMA'),
    ],
    [
      '0001_hide.sql',
      'CREATE TABLE cte_rows AS SELECT 25 AS n WHERE $hide(/*) IS NULL AND EXISTS (WITH RECURSIVE c(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM c WHERE n < 25) SELECT 1 FROM c WHERE n = 25);\n',
      refuses('host parameter'),
    ],
    [
      '0001_hideloop.sql',
      'CREATE TABLE u AS SELECT $hide(/*), (WITH RECURSIVE c(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM c) SELECT count(*) FROM c) AS k;\n',
      refuses('host parameter'),
    ],
    [
      '0001_hidepragma.sql',
      'CREATE TABLE leaked_pragmas AS SELECT * FROM (SELECT 1 WHERE $hide(/*) IS NULL), pragma_database_list;\n',
      refuses('host parameter'),
    ],
    ['0001_param.sql', 'CREATE TABLE p AS SELECT :x AS a, ?1 AS b;\n', refuses('host parameter')],
    ['0001_nul.sql', 'CREATE TABLE t(x INTEGER);\0\n', refuses('NUL byte')],
  ];
  const loops = [
    'WITH RECURSIVE c(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM c) SELECT count(*) FROM c;',
    'CREATE TABLE t(a);\nINSERT INTO t WITH c(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM c) SELECT n FROM c;',
    'SELECT * FROM (WITH "c" AS (SELECT 1 AS n UNION ALL SELECT n + 1 FROM [c]) SELECT n FROM c);',
    'WITH RECURSIVE "a""b"(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM [a"b]) SELECT count(*) FROM [a"b];',
    'WITH é(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM é) SELECT count(*) FROM é;',
    "WITH 'q'(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM 'q') SELECT count(*) FROM 'q';",
    'WITH `b`(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM B) SELECT count(*) FROM b;',
    `${sink}CREATE TRIGGER tr AFTER INSERT ON d1_migrations BEGIN INSERT INTO sink WITH "x""y"(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM [x"y]) SELECT n FROM [x"y]; END;`,
  ];
  for (const sql of loops) {
    const root = scratchRepo();
    writeFileSync(join(root, 'server-account/migrations', '0001_loop.sql'), sql);
    const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE, replayTimeoutMs: 10_000 });
    assert.throws(() => local.querySchema(''), /Migration 0001_loop\.sql holds a recursive query/, sql);
  }
  for (const [file, sql, refusal] of cases) {
    const root = scratchRepo();
    writeFileSync(join(root, 'server-account/migrations', file), sql);
    const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE, replayTimeoutMs: 10_000 });
    assert.throws(() => local.querySchema(''), new RegExp(`Migration ${file}${refusal}`));
  }
  assert.deepEqual(readdirSync(out), [], 'a refused migration wrote a file');
  const authorizer = typeof new DatabaseSync(':memory:').setAuthorizer === 'function';
  const root = scratchRepo();
  writeFileSync(
    join(root, 'server-account/migrations', '0001_ok.sql'),
    "BEGIN TRANSACTION;\n-- a ; in a comment\nPRAGMA defer_foreign_keys = on;\nCREATE TABLE [a'b] (x);;\n/* ; */ CREATE TRIGGER tr AFTER INSERT ON [a'b] BEGIN SELECT 1; END;\nINSERT INTO [a'b] VALUES (';');\nWITH c(n) AS (SELECT 1) INSERT INTO [a'b] SELECT n FROM c;\nPRAGMA foreign_keys = ON;\nCREATE TRIGGER tr2 AFTER DELETE ON [a'b]\nBEGIN\n  SELECT 1;\nEND;\nCOMMIT;\n",
  );
  const schema = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE }).querySchema('');
  assert.equal(schema.scannerStatus.replay, authorizer ? 'authorizer' : 'statement-checks');
  assert.ok(schema.tables.some((t) => t.name === "a'b"));
  assert.deepEqual(
    schema.tables.find((t) => t.name === "a'b").triggers.map((tr) => tr.name),
    ['tr', 'tr2'],
    'a trigger body keeps its BEGIN and END',
  );
});

test("migration replay skips a migration's own transaction statements, however written", () => {
  const root = scratchRepo();
  const dir = join(root, 'server-account/migrations');
  writeFileSync(
    join(dir, '0001_end.sql'),
    'BEGIN TRANSACTION;\nCREATE TABLE a(id INTEGER PRIMARY KEY);\nEND TRANSACTION;\n',
  );
  writeFileSync(
    join(dir, '0002_comment.sql'),
    'BEGIN; -- open\nCREATE TABLE b(id INTEGER PRIMARY KEY);\nCOMMIT; -- close\n',
  );
  writeFileSync(
    join(dir, '0003_literal.sql'),
    "BEGIN IMMEDIATE;\nCREATE TABLE c(t TEXT DEFAULT 'header\nBEGIN;\nCOMMIT;\nfooter');\nCOMMIT; -- x\nCREATE TABLE d(x);\nBEGIN; -- y\nEND;\n",
  );
  const schema = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE }).querySchema('');
  assert.deepEqual(
    schema.tables.map((t) => t.name).filter((n) => n.length === 1),
    ['a', 'b', 'c', 'd'],
  );
  assert.equal(schema.tables.find((t) => t.name === 'c').columns[0].defaultValue, "'header\nBEGIN;\nCOMMIT;\nfooter'");
  assert.equal(schema.tables.find((t) => t.name === 'd').originMigration, '0003_literal.sql');
});

test('migration replay stops at its deadline and names the migration', () => {
  const root = scratchRepo();
  writeFileSync(
    join(root, 'server-account/migrations', '0001_slow.sql'),
    'CREATE TABLE t(x);\nINSERT INTO t VALUES (1), (2), (3), (4), (5), (6), (7), (8), (9), (10);\n' +
      'CREATE TABLE big AS SELECT 1 AS v FROM t a, t b, t c, t d, t e, t f, t g, t h, t i, t j, t k, t l;\n',
  );
  const started = Date.now();
  assert.throws(
    () => createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE, replayTimeoutMs: 1500 }).querySchema(''),
    /Migration replay ran past its 1\.5 s limit in 0001_slow\.sql and was stopped\./,
  );
  assert.ok(Date.now() - started < 10_000, 'the replay outlived its deadline');
});

test('Layer 3 DFU C# reference: fetchDfu, searchDfu, and readDfu on WeaponManager.cs and FormulaHelper.cs', () => {
  const status = codex.fetchDfu();
  assert.ok(status.csFileCount >= DFU_MIN_FILES, `${status.csFileCount} C# files, ${DFU_MIN_FILES} expected`);

  const searchRes = codex.searchDfu('CalculateAttackDamage', 10);
  assert.ok(searchRes.totalMatches >= 1);
  assert.ok(searchRes.results.some((r) => r.file.endsWith('FormulaHelper.cs')));

  const excerpt = codex.readDfu('WeaponManager.cs', 1, DFU_READ_LINES);
  assert.ok(excerpt);
  assert.equal(excerpt.file, 'Assets/Scripts/Game/WeaponManager.cs');
  assert.equal(excerpt.startLine, 1);
  assert.equal(excerpt.endLine, DFU_READ_LINES);
  assert.equal(excerpt.lines.length, DFU_READ_LINES);
  assert.match(excerpt.excerpt, /WeaponManager/);

  assert.throws(() => codex.readDfu('../package.json', 1, 5), /Invalid C# file path/);
});

/** Makes a symlink, or returns false when this account may not (Windows without the right). */
function tryLink(target, path) {
  try {
    symlinkSync(target, path);
    return true;
  } catch (err) {
    if (err.code === 'EPERM') return false;
    throw err;
  }
}

test('module index holds no file reached through a link out of the repository, by any spelling', (t) => {
  const outside = mkdtempSync(join(tmpdir(), 'codex-outside-'));
  scratchRepos.push(outside);
  writeFileSync(join(outside, 'secret.js'), 'export function leakedOutsideExport() {}\n');
  const root = scratchRepo();
  mkdirSync(join(root, 'src/sub'), { recursive: true });
  writeFileSync(join(root, 'src/main.js'), "import { mod } from './sub/mod.js';\nexport const main = mod;\n");
  writeFileSync(join(root, 'src/sub/mod.js'), 'export const mod = 1;\n');
  if (!tryLink(outside, join(root, 'app')) || !tryLink(join(outside, 'secret.js'), join(root, 'src/leak.js'))) {
    t.skip('this account cannot make symlinks (EPERM)');
    return;
  }
  const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE });
  for (const spelling of ['app/secret', 'secret', 'src/leak', 'leak', 'leakedOutsideExport']) {
    assert.equal(local.queryModule(spelling), null, spelling);
  }
  assert.throws(() => local.queryModule('app/secret.js'), /outside the repository/);
  assert.throws(() => local.queryModule('app'), /outside the repository/);
  assert.throws(() => local.queryModule('src/leak.js'), /outside the repository/);
  const dirSummary = local.queryModule('src');
  assert.deepEqual(
    dirSummary.modules.map((m) => m.file),
    ['src/main.js', 'src/sub/mod.js'],
  );
  for (const file of readdirSync(TMP_CACHE)) {
    assert.ok(
      !readFileSync(join(TMP_CACHE, file), 'utf8').includes('leakedOutsideExport'),
      `${file} holds the outside file`,
    );
  }
  const spelled = local.queryModule('src/./sub');
  assert.equal(spelled.path, 'src/sub');
  assert.equal(spelled.totals.externalCallerCount, 1);
});

test('DFU search and read stay inside vendor/ and the checkout cache, links not followed out', (t) => {
  const outside = mkdtempSync(join(tmpdir(), 'codex-outside-cs-'));
  scratchRepos.push(outside);
  mkdirSync(join(outside, 'nested'));
  writeFileSync(join(outside, 'nested/SecretFormula.cs'), 'public class SecretFormula {\n  string s = "hunter2";\n}\n');
  const linkedVendor = scratchRepo();
  const linkedFile = scratchRepo();
  mkdirSync(join(linkedFile, 'vendor'));
  writeFileSync(join(linkedFile, 'vendor/Inside.cs'), 'public class Inside {}\n');
  mkdirSync(join(linkedFile, '.cache'));
  const made =
    tryLink(outside, join(linkedVendor, 'vendor')) &&
    tryLink(join(outside, 'nested/SecretFormula.cs'), join(linkedFile, 'vendor/Leak.cs')) &&
    tryLink(outside, join(linkedFile, '.cache/dfu-scripts'));
  if (!made) {
    t.skip('this account cannot make symlinks (EPERM)');
    return;
  }
  const saved = process.env.DFU_SOURCE_DIR;
  try {
    delete process.env.DFU_SOURCE_DIR;
    for (const root of [linkedVendor, linkedFile]) {
      const local = createCodex({ root, allowedRoots: [root], cacheDir: TMP_CACHE });
      assert.equal(local.searchDfu('hunter2').totalMatches, 0);
      assert.equal(local.searchDfu('SecretFormula').totalMatches, 0);
      assert.equal(local.readDfu('SecretFormula.cs'), null);
      assert.equal(local.readDfu('Leak.cs'), null);
    }
    const inside = createCodex({ root: linkedFile, allowedRoots: [linkedFile], cacheDir: TMP_CACHE });
    assert.equal(inside.readDfu('Inside.cs').file, 'vendor/Inside.cs');
  } finally {
    if (saved === undefined) delete process.env.DFU_SOURCE_DIR;
    else process.env.DFU_SOURCE_DIR = saved;
  }
});

test('root allow list: an empty allowedRoots option lists nothing, and DFO_ALLOWED_ROOTS splits only on the path delimiter', () => {
  const parent = mkdtempSync(join(tmpdir(), 'codex-parent-'));
  scratchRepos.push(parent);
  const a = scratchRepo(parent);
  const b = scratchRepo(parent);
  const comma = join(parent, 'dir,with,commas');
  mkdirSync(join(comma, 'server-account/migrations'), { recursive: true });
  mkdirSync(join(comma, 'src'), { recursive: true });
  writeFileSync(join(comma, 'src/main.js'), '//\n');
  const saved = process.env.DFO_ALLOWED_ROOTS;
  try {
    process.env.DFO_ALLOWED_ROOTS = b;
    assert.throws(() => resolveAllowedRoot(b, a, []), /not the checkout or listed/);
    process.env.DFO_ALLOWED_ROOTS = [b, comma].join(delimiter);
    assert.equal(resolveAllowedRoot(comma, a), realpathSync.native(comma));
    assert.equal(resolveAllowedRoot(b, a), realpathSync.native(b));
  } finally {
    if (saved === undefined) delete process.env.DFO_ALLOWED_ROOTS;
    else process.env.DFO_ALLOWED_ROOTS = saved;
  }
});

test('queryDiff refuses a head ref without a base ref', () => {
  assert.throws(() => codex.queryDiff('', 'HEAD'), /head ref needs a base ref/);
  assert.throws(() => codex.queryDiff('', '--output=x'), /must not start with "-"/);
});

const cli = (args, env = {}) =>
  spawnSync(process.execPath, ['--disable-warning=ExperimentalWarning', CLI_PATH, ...args], {
    cwd: ROOT,
    encoding: 'utf8',
    env: { ...process.env, ...env },
  });

test('CLI --root: --root=<dir> is read, and an empty or missing value is refused', () => {
  const unlisted = scratchRepo();
  const env = { DFO_ROOT: '', DFO_ALLOWED_ROOTS: '' };
  for (const args of [[`--root=${unlisted}`], ['--root', unlisted], ['--root', ''], ['--root='], ['--root']]) {
    const res = cli(['routes', '/v1/health', '--no-cache', ...args], env);
    assert.equal(res.status, 1, `${args.join(' ')}: ${res.stdout}`);
    assert.match(res.stderr, /not the checkout or listed|--root needs a directory/);
  }
  const listed = cli(['schema', '--json', '--no-cache', `--root=${unlisted}`], { DFO_ALLOWED_ROOTS: unlisted });
  assert.equal(listed.status, 0, listed.stderr);
  assert.equal(JSON.parse(listed.stdout).migrationCount, 0);
});

test('CLI moved: ledger rows that leave the repository are dropped', (t) => {
  const outside = mkdtempSync(join(tmpdir(), 'codex-outside-ledger-'));
  scratchRepos.push(outside);
  writeFileSync(join(outside, 'secret.txt'), 'secret\n');
  const root = scratchRepo();
  if (!tryLink(outside, join(root, 'junc'))) {
    t.skip('this account cannot make symlinks (EPERM)');
    return;
  }
  mkdirSync(join(root, 'tools'));
  const rel = relative(root, join(outside, 'secret.txt')).split('\\').join('/');
  writeFileSync(
    join(root, 'tools/moveLedger.json'),
    JSON.stringify([
      ['src/oldA.js', rel],
      ['src/oldB.js', join(outside, 'secret.txt')],
      ['src/oldC.js', 'junc/secret.txt'],
      ['src/oldD.js', 'junc/missing.txt'],
      ['src/oldE.js', 'src/main.js'],
      ['src/oldF.js', 'src/gone.js'],
    ]),
  );
  const env = { DFO_ALLOWED_ROOTS: root };
  for (const from of ['src/oldA.js', 'src/oldB.js', 'src/oldC.js', 'src/oldD.js']) {
    const res = cli(['moved', from, '--json', '--root', root], env);
    assert.equal(res.status, 1, `${from}: ${res.stdout}`);
  }
  const kept = cli(['moved', 'src/old', '--json', '--root', root], env);
  assert.equal(kept.status, 0, kept.stderr);
  assert.deepEqual(JSON.parse(kept.stdout).matches, [
    { from: 'src/oldE.js', to: 'src/main.js', exists: true },
    { from: 'src/oldF.js', to: 'src/gone.js', exists: false },
  ]);
});

test('routes: each route answered before the session read carries its own label', (t) => {
  if (!liveIndex(t)) return;
  const all = codex.queryRoutes('');
  const auth = (p) => all.httpRoutes.find((r) => r.path === p)?.auth;
  const expected = {
    '/v1/health': 'open',
    '/v1/discord': 'open',
    '/v1/discord/url': 'open',
    '/v1/shop/buy': 'shop-ticket',
    '/v1/shop/checkout': 'shop-ticket',
    '/v1/shop/webhook': 'stripe-signed',
    '/v1/shop/done': 'open',
    '/v1/shop/cancel': 'open',
    '/v1/auth/discord/start': 'discord-sign-in',
    '/v1/auth/discord/callback': 'discord-sign-in',
    '/v1/auth/discord/finish': 'discord-sign-in',
    '/v1/metrics/now': 'staff-session',
    '/v1/metrics/rooms': 'staff-session',
    '/v1/homes/yards': 'gone',
    '/v1/poi/live': 'open',
    '/v1/guilds/logo/:id': 'open',
    '/v1/gs/dungeon-day': 'game-server-signed',
  };
  for (const [p, label] of Object.entries(expected)) assert.equal(auth(p), label, p);
  for (const p of ['/v1/vault/checkout', '/v1/vault/commit', '/v1/vault/release']) {
    const r = all.httpRoutes.find((x) => x.path === p);
    assert.equal(r.inServiceRoutes, true, p);
    assert.equal(r.auth, 'vault-key', p);
  }
});

/** A small game repository whose account service, account dispatcher and relay are given. */
function routeRepo({ service, account, relay = '', index, files = {} }) {
  const dir = scratchRepo();
  mkdirSync(join(dir, 'server-account/src'), { recursive: true });
  mkdirSync(join(dir, 'server/src'), { recursive: true });
  mkdirSync(join(dir, 'src/saves'), { recursive: true });
  writeFileSync(join(dir, 'server-account/migrations/0001.sql'), 'CREATE TABLE players (id TEXT PRIMARY KEY);\n');
  writeFileSync(join(dir, 'server-account/src/service.js'), service);
  writeFileSync(
    join(dir, 'server-account/src/index.js'),
    index ??
      [
        "import { resolveSession } from './session.js';",
        'export default {',
        '  async fetch(request) {',
        '    const path = new URL(request.url).pathname;',
        "    if (path === '/v1/health') return new Response('ok');",
        ...(account?.pre ?? []),
        '    const who = await resolveSession(request);',
        ...(account?.post ?? []),
        "    return new Response('no', { status: 404 });",
        '  },',
        '};',
        '',
      ].join('\n'),
  );
  writeFileSync(
    join(dir, 'server/src/index.js'),
    [
      "export const WORLD_META = 'world:meta';",
      relay,
      'export class Room {',
      '  _message(m) {',
      "    if (m.t === 'ping') return this.onPing();",
      '  }',
      '}',
      '',
    ].join('\n'),
  );
  writeFileSync(join(dir, 'src/saves/modSaveData.js'), 'export function registerModSaveData() {}\n');
  writeFileSync(
    join(dir, 'src/feature.js'),
    "import { registerModSaveData } from './saves/modSaveData.js';\nregisterModSaveData('feat', { save() {} });\n",
  );
  for (const [rel, text] of Object.entries(files)) {
    mkdirSync(resolve(dir, rel, '..'), { recursive: true });
    writeFileSync(join(dir, rel), text);
  }
  return dir;
}

/** Builds a temporary game repo with one of each item Codex reads, answering `door` before reading the session. */
function layerRepo({ door = '/v1/gs/dungeon-day' } = {}) {
  return routeRepo({
    service: `export const ROUTES = new Set(['/v1/health', '/v1/thing', '${door}']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n`,
    account: {
      pre: [`    if (path === '${door}') return new Response('roll');`],
      post: ["    if (path === '/v1/thing') return new Response(String(who));"],
    },
    files: {
      'server-account/migrations/0002_homes.sql':
        'CREATE TABLE homes (id INTEGER PRIMARY KEY, owner TEXT NOT NULL);\nCREATE TRIGGER homes_touch AFTER INSERT ON homes BEGIN UPDATE homes SET owner = owner WHERE id = NEW.id; END;\n',
      'server/src/index.js': [
        "export const WORLD_META = 'world:meta';",
        'const partyKey = (id) => `party:${id}`;',
        'export class Room {',
        '  _message(m) {',
        "    if (m.t === 'ping') return this.onPing();",
        '  }',
        '  async onPing() {',
        "    await this.state.storage.get('tick');",
        '    return partyKey(1);',
        '  }',
        '}',
        '',
      ].join('\n'),
      'src/systems/save/core.js': 'export function saveWorld() {}\nexport const SAVE_VERSION = 1;\n',
      'src/combat/formulas.js':
        '// Hit rules.\n\nexport function hitChance(skill) {\n  return skill / 100;\n}\nexport const MISS = 0;\n',
      'src/combat/attack.js': "import { hitChance } from './formulas.js';\nexport const roll = (s) => hitChance(s);\n",
      'src/scenes/world.js': `export function bootWorld() {\n${Array.from({ length: 21 }, (_, i) => `  const b${i} = ${i};`).join('\n')}\n  return b0;\n}\n`,
    },
  });
}

test('CLI check fails on an unlisted dispatched route, an unreadable ROUTES, and a pre-session route labelled session', () => {
  const service =
    "export const ROUTES = new Set(['/v1/health', '/v1/thing']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n";
  const after = ["    if (path === '/v1/thing') return new Response(String(who));"];
  const check = (dir) => {
    const res = cli(['check', '--json', '--no-cache', '--root', dir], {
      DFO_ALLOWED_ROOTS: dir,
      DFU_SOURCE_DIR: join(dir, 'no-dfu'),
    });
    return { status: res.status, ...JSON.parse(res.stdout || '{}'), stderr: res.stderr };
  };

  const good = check(routeRepo({ service, account: { pre: [], post: after } }));
  assert.equal(good.status, 0, JSON.stringify(good));

  const unlisted = check(
    routeRepo({
      service,
      account: { pre: [], post: [...after, "    if (path === '/v1/mod/unlisted-feed') return new Response('feed');"] },
      relay: "const FEED = '/v1/mod/unlisted-feed';\nexport const feed = () => fetch(FEED);",
    }),
  );
  assert.equal(unlisted.status, 1);
  assert.deepEqual(unlisted.unlistedAccountRoutes, ['/v1/mod/unlisted-feed']);

  const empty = check(
    routeRepo({
      service: "// '/v1/health' and '/v1/thing' were listed here\nexport const ROUTES = new Set([]);\n",
      account: { pre: [], post: after },
    }),
  );
  assert.equal(empty.status, 1);
  assert.ok(empty.emptyScanners.includes('listed account routes'), JSON.stringify(empty));

  const early = check(
    routeRepo({
      service: "export const ROUTES = new Set(['/v1/health', '/v1/thing', '/v1/early']);\n",
      account: { pre: ["    if (path === '/v1/early') return new Response('early');"], post: after },
    }),
  );
  assert.equal(early.status, 1);
  assert.deepEqual(early.preSessionLabelledSession, ['/v1/early']);
});

const checkRepo = (dir) => {
  const res = cli(['check', '--json', '--no-cache', '--root', dir], {
    DFO_ALLOWED_ROOTS: dir,
    DFU_SOURCE_DIR: join(dir, 'no-dfu'),
  });
  return { status: res.status, ...JSON.parse(res.stdout || '{}'), stderr: res.stderr };
};

test('Layer 1 on a small repository: modules, routes, frames, save hooks, schema and room keys, counted', () => {
  const dir = layerRepo();
  const local = createCodex({ root: dir, allowedRoots: [dir], useCache: false });

  const formulas = local.queryModule('src/combat/formulas.js');
  assert.deepEqual(
    formulas.exports.map((e) => e.name),
    ['hitChance', 'MISS'],
  );
  assert.deepEqual(formulas.inboundCallers, [
    { file: 'src/combat/attack.js', imported: ['hitChance'], kind: 'static', line: 1 },
  ]);
  assert.equal(formulas.metrics.totalLines, 7);
  assert.equal(formulas.metrics.nonEmptyLines, 5);
  assert.deepEqual(local.queryModule('src/scenes/world.js').metrics.hostFunctions, [
    { name: 'bootWorld', line: 1, bindings: 21 },
  ]);
  const src = local.queryModule('src');
  assert.equal(src.kind, 'directory');
  assert.equal(src.fileCount, 7);
  assert.equal(src.totals.exportCount, 8);

  const all = local.queryRoutes('');
  assert.deepEqual([all.counts.totalHttpRoutes, all.counts.totalWsFrames, all.counts.totalSaveHooks], [3, 1, 2]);
  assert.deepEqual(
    all.httpRoutes.map((r) => [r.path, r.auth]),
    [
      ['/v1/gs/dungeon-day', 'game-server-signed'],
      ['/v1/health', 'open'],
      ['/v1/thing', 'session'],
    ],
  );
  assert.deepEqual(
    all.wsFrames.map((f) => [f.frame, f.handler]),
    [['ping', 'onPing']],
  );
  assert.match(all.wsFrames[0].server, /^server\/src\/index\.js:\d+$/);
  assert.deepEqual(
    all.saveHooks.map((h) => [h.kind, h.file]),
    [
      ['modSaveData', 'src/feature.js'],
      ['worldOrPlayerSave', 'src/systems/save/core.js'],
    ],
  );
  assert.equal(all.scannerStatus.preSessionScan, true);
  assert.equal(all.scannerStatus.preSessionRoutes, 2);
  assert.deepEqual(all.scannerStatus.preSessionAsSession, []);

  const schema = local.querySchema('');
  assert.equal(schema.migrationCount, 2);
  assert.deepEqual(
    schema.tables.map((t) => t.name),
    ['d1_migrations', 'homes', 'players', 'sqlite_sequence'],
  );
  assert.equal(schema.triggerCount, 1);
  assert.deepEqual(
    schema.roomKeys.map((k) => [k.name, k.kind, k.pattern]),
    [
      ['WORLD_META', 'constant', 'world:meta'],
      ['partyKey', 'keyBuilder', 'party:${id}'],
      ['tick', 'storageLiteral', 'tick'],
    ],
  );
  const homes = schema.tables.find((t) => t.name === 'homes');
  assert.equal(homes.originMigration, '0002_homes.sql');
  assert.deepEqual(homes.primaryKeys, ['id']);
  assert.deepEqual(
    homes.triggers.map((tr) => tr.name),
    ['homes_touch'],
  );

  const checked = checkRepo(dir);
  assert.equal(checked.status, 0, JSON.stringify(checked));
  assert.equal(checked.ok, true);
  assert.deepEqual(
    [checked.migrations, checked.tables, checked.roomKeys, checked.httpRoutes, checked.wsFrames, checked.saveHooks],
    [2, 4, 3, 3, 1, 2],
  );
  assert.equal(checked.preSessionRoutes, 2);
  assert.deepEqual(checked.emptyScanners, []);
  assert.equal(checked.dfuFiles, 0);
  const text = cli(['check', '--no-cache', '--root', dir], {
    DFO_ALLOWED_ROOTS: dir,
    DFU_SOURCE_DIR: join(dir, 'no-dfu'),
  });
  assert.equal(text.status, 0, text.stdout + text.stderr);
  assert.match(text.stdout, /DFU C#: 0 files indexed/);
  assert.match(text.stdout, /dfu-fetch/);
});

test('CLI check fails on a new route answered before the session read with no label, and on a refused migration', () => {
  const unlabelled = checkRepo(layerRepo({ door: '/v1/gs/new-door' }));
  assert.equal(unlabelled.status, 1, JSON.stringify(unlabelled));
  assert.equal(unlabelled.ok, false);
  assert.deepEqual(unlabelled.preSessionLabelledSession, ['/v1/gs/new-door']);
  assert.deepEqual(unlabelled.unlistedAccountRoutes, []);
  assert.deepEqual(unlabelled.emptyScanners, []);

  const dir = layerRepo();
  writeFileSync(join(dir, 'server-account/migrations/0003_wal.sql'), 'PRAGMA journal_mode = WAL;\n');
  const refused = checkRepo(dir);
  assert.equal(refused.status, 1);
  assert.match(refused.stderr, /Migration 0003_wal\.sql /);
});

test('CLI check follows dispatch into account modules and helpers, and the session read through a helper', () => {
  const subModule = checkRepo(
    routeRepo({
      service: "export const ROUTES = new Set(['/v1/health']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n",
      index: [
        "import { staffSub } from './staffSub.js';",
        'export default {',
        '  async fetch(req) {',
        '    const path = new URL(req.url).pathname;',
        "    if (path === '/v1/health') return new Response('ok');",
        '    const who = await resolveSession(null, req);',
        '    return staffSub(path, who);',
        '  },',
        '};',
      ].join('\n'),
      files: {
        'server-account/src/staffSub.js':
          "export function staffSub(path) { if (path === '/v1/mod/unlisted-sub') return new Response('sub'); }\n",
        'infra/smoke.js': "export const SMOKE_PATH = '/v1/mod/unlisted-sub';\n",
      },
    }),
  );
  assert.equal(subModule.status, 1, JSON.stringify(subModule));
  assert.deepEqual(subModule.unlistedAccountRoutes, ['/v1/mod/unlisted-sub']);

  const helperSession = checkRepo(
    routeRepo({
      service:
        "export const ROUTES = new Set(['/v1/health', '/v1/public/unlabelled']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n",
      index: [
        'async function readCaller(ctx, req) {',
        '  return resolveSession(ctx, req);',
        '}',
        'export default {',
        '  async fetch(req) {',
        '    const path = new URL(req.url).pathname;',
        "    if (path === '/v1/public/unlabelled') return new Response('open pre-session');",
        '    const who = await readCaller(null, req);',
        '    return new Response(String(who));',
        '  },',
        '};',
      ].join('\n'),
    }),
  );
  assert.equal(helperSession.status, 1, JSON.stringify(helperSession));
  assert.deepEqual(helperSession.preSessionLabelledSession, ['/v1/public/unlabelled']);

  const helperDispatch = checkRepo(
    routeRepo({
      service:
        "export const ROUTES = new Set(['/v1/health', '/v1/open/via-helper', '/v1/open/via-inline']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n",
      index: [
        'function doorAnswer(path) {',
        "  if (path === '/v1/open/via-helper') return new Response('open');",
        '  return null;',
        '}',
        'export default {',
        '  async fetch(req) {',
        '    const path = new URL(req.url).pathname;',
        "    if (path === '/v1/health') return new Response('ok');",
        '    const hit = doorAnswer(path);',
        '    if (hit) return hit;',
        "    if (['/v1/open/via-inline'].includes(path)) return new Response('open2');",
        '    const who = await resolveSession(null, req);',
        '    return new Response(String(who));',
        '  },',
        '};',
      ].join('\n'),
    }),
  );
  assert.equal(helperDispatch.status, 1, JSON.stringify(helperDispatch));
  assert.deepEqual(helperDispatch.preSessionLabelledSession, ['/v1/open/via-helper', '/v1/open/via-inline']);

  const noSessionRead = checkRepo(
    routeRepo({
      service: "export const ROUTES = new Set(['/v1/health']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n",
      index: [
        'export default {',
        '  async fetch(req) {',
        "    if (new URL(req.url).pathname === '/v1/health') return new Response('ok');",
        "    return new Response('no', { status: 404 });",
        '  },',
        '};',
      ].join('\n'),
    }),
  );
  assert.equal(noSessionRead.status, 1, JSON.stringify(noSessionRead));
  assert.deepEqual(noSessionRead.emptyScanners, ['session read in server-account/src/index.js']);

  const noDispatch = checkRepo(
    routeRepo({
      service: "export const ROUTES = new Set(['/v1/health']);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n",
      index: [
        'export default {',
        '  async fetch(req) {',
        '    const who = await resolveSession(req);',
        '    switch (new URL(req.url).pathname) {',
        "      case '/v1/health':",
        '        return new Response(String(who));',
        '    }',
        '  },',
        '};',
      ].join('\n'),
    }),
  );
  assert.equal(noDispatch.status, 1, JSON.stringify(noDispatch));
  assert.deepEqual(noDispatch.emptyScanners, ['account route dispatch']);
});

test('routes: a spread list resolves in the module that names it, whatever another module declares', () => {
  const dir = routeRepo({
    service:
      "import { EXTRA_PATHS } from './extra.js';\nexport const ROUTES = new Set(['/v1/health', ...EXTRA_PATHS]);\nexport const OPEN_ROUTES = new Set(['/v1/health']);\n",
    account: { pre: [], post: [] },
    files: {
      'server-account/src/extra.js': "export const EXTRA_PATHS = ['/v1/extra/door'];\n",
      'src/net/other.js': "const EXTRA_PATHS = ['not-a-route'];\nexport const other = EXTRA_PATHS;\n",
    },
  });
  const local = createCodex({ root: dir, allowedRoots: [dir], cacheDir: TMP_CACHE });
  const door = local.queryRoutes('/v1/extra/door').httpRoutes.find((r) => r.path === '/v1/extra/door');
  assert.equal(door?.inServiceRoutes, true);
});

test('CLI subcommands: module, routes, schema, dfu-read, and check', (t) => {
  const run = (args) =>
    spawnSync(process.execPath, ['--disable-warning=ExperimentalWarning', CLI_PATH, ...args], {
      cwd: ROOT,
      encoding: 'utf8',
    });

  assert.equal(
    run(['moved', '../../../../etc/hostname']).status,
    1,
    'moved answered for a path outside the repository',
  );
  assert.equal(run(['moved', '..']).status, 1, 'moved answered for the parent folder');
  const link = join(ROOT, '.cache', 'codex-moved-link');
  mkdirSync(join(ROOT, '.cache'), { recursive: true });
  rmSync(link, { force: true });
  try {
    symlinkSync(tmpdir(), link);
    assert.equal(run(['moved', '.cache/codex-moved-link']).status, 1, 'moved followed a link out of the repository');
  } catch (err) {
    if (err.code !== 'EPERM') throw err;
  } finally {
    rmSync(link, { force: true });
  }

  const dfuReadOut = run(['dfu-read', 'DaggerfallMissile.cs:1-10', '--json']);
  assert.equal(dfuReadOut.status, 0, dfuReadOut.stderr);
  const dfuJson = JSON.parse(dfuReadOut.stdout);
  assert.equal(dfuJson.file, 'Assets/Scripts/Game/DaggerfallMissile.cs');
  assert.equal(dfuJson.lines.length, 10);

  if (!liveIndex(t)) return;
  const modTarget = existsSync(resolve(ROOT, 'src/saves/modSaveData.js'))
    ? 'src/saves/modSaveData.js'
    : 'src/systems/modSaveData.js';
  const modOut = run(['module', modTarget, '--json']);
  assert.equal(modOut.status, 0, modOut.stderr);
  assert.equal(modOut.stderr, '');
  assert.ok(modOut.stdout.includes('\n  '));
  const modJson = JSON.parse(modOut.stdout);
  assert.equal(modJson.file, modTarget);
  assert.ok(modJson.exports.some((e) => e.name === 'registerModSaveData'));

  const schemaOut = run(['schema', 'homes', '--json']);
  assert.equal(schemaOut.status, 0, schemaOut.stderr);
  assert.ok(JSON.parse(schemaOut.stdout).tables.some((table) => table.name === 'homes'));

  const checkOut = run(['check', '--json']);
  const checkJson = JSON.parse(checkOut.stdout);
  assert.equal(checkOut.status, checkJson.ok ? 0 : 1, checkOut.stderr);
  for (const key of ['migrations', 'tables', 'roomKeys', 'httpRoutes', 'wsFrames', 'saveHooks', 'preSessionRoutes']) {
    assert.equal(typeof checkJson[key], 'number', key);
  }
  assert.ok(Array.isArray(checkJson.preSessionLabelledSession));
});
