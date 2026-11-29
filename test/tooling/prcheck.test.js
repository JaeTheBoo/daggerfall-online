// A pull request's check runs the test files its merge can move, in as many shards as their recorded time fills, and the
// course sweep only when the merge can move it; main's verify runs every test file and the sweep before every deploy
// and release. The choice reads the checked-out test merge commit (tools/testChanged.mjs), the plan sizes the shards to
// it (tools/testShards.mjs), and verify.yml hands the plan's answers to the shards, the sweep and the times. The git
// cases run in a scratch repository; the job gates run through test/workflowIf.mjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { testsFor, foldersOf, mergeChanges, sweepMoves } from '../../tools/testChanged.mjs';
import { shardsNeeded, planOutputs } from '../../tools/testShards.mjs';
import { jobIf, jobNeeds, runsIf } from '../workflowIf.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const readRepositoryFile = (path) => readFileSync(join(ROOT, path), 'utf8');
const VERIFY = readRepositoryFile('.github/workflows/verify.yml');
const CHECK = readRepositoryFile('.github/workflows/check.yml');
const ENVIRONMENT = Object.fromEntries(Object.entries(process.env).filter(([name]) => name !== 'NODE_TEST_CONTEXT'));

/** A scratch folder, removed when the test ends. */
function scratchFolder(context) {
  const folder = mkdtempSync(join(tmpdir(), 'prcheck-'));
  context.after(() => rmSync(folder, { recursive: true, force: true }));
  return folder;
}

/** Writes `text` at `path` under `folder`, making the folders it needs. */
function writeAt(folder, path, text) {
  mkdirSync(dirname(join(folder, path)), { recursive: true });
  writeFileSync(join(folder, path), text);
}

/** Runs git in `folder` as a throwaway author, with no signing asked. */
function gitIn(folder, ...args) {
  const identity = ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', '-c', 'commit.gpgsign=false'];
  return execFileSync('git', [...identity, ...args], { cwd: folder, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

/** A job's text in a workflow, from its key to the next job's. */
function jobText(workflow, job) {
  const start = workflow.indexOf(`\n  ${job}:\n`);
  assert.ok(start >= 0, `no job named ${job}`);
  const next = workflow.slice(start + 1).search(/\n {2}[\w-]+:\n/);
  return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
}

test('PR-CHECK A TEST THAT READS A FOLDER WHOLE IS MOVED BY ANY FILE IN IT: the folder quoted, a top folder too, or opened by a template; a quoted path to one file in it is no read of the rest, nor is `node:test` a read of test/; any change moves the gates and a test that lists every tracked file, wherever the file lies, and no change moves nothing (mutants: the folder rule off; a file\'s path taken for its folder; an unopened quote read; the gates skipped; the tree listers skipped)', (context) => {
  const folder = scratchFolder(context);
  writeAt(folder, 'package.json', JSON.stringify({ scripts: { gates: 'node --test test/gate.test.js' } }));
  writeAt(folder, 'data/rows/old.sql', 'select 1;\n');
  writeAt(folder, 'data/rows/new.sql', 'select 2;\n');
  writeAt(folder, 'src/a.js', 'export const a = 1;\n');
  writeAt(folder, 'test/lib/helper.mjs', 'export const help = 1;\n');
  writeAt(folder, 'test/gate.test.js', '// reads every cite in the tree\n');
  writeAt(folder, 'test/reads.test.js', "const rows = readdirSync(join(ROOT, 'data/rows'));\n");
  writeAt(folder, 'test/template.test.js', 'const row = read(`data/rows/${name}`);\n');
  writeAt(folder, 'test/mentions.test.js', "import { test } from 'node:test';\nconst first = read('data/rows/old.sql');\n");
  writeAt(folder, 'test/top.test.js', "const everything = readdirSync('data');\n");
  writeAt(folder, 'test/other.test.js', "import { a } from '../src/a.js';\n");
  writeAt(folder, 'test/tracked.test.js', "const every = execFileSync('git', ['ls-files']).split('\\n');\n");
  const tests = readdirSync(join(folder, 'test')).filter((name) => name.endsWith('.test.js')).sort().map((name) => `test/${name}`);
  const always = ['test/gate.test.js', 'test/tracked.test.js'];
  const withAlways = (chosen) => [...chosen, ...always].sort();
  assert.deepEqual(testsFor(['data/rows/new.sql'], tests, folder), withAlways(['test/reads.test.js', 'test/template.test.js', 'test/top.test.js']), 'the folder\'s readers, not the reader of old.sql alone');
  assert.deepEqual(testsFor(['data/rows/old.sql'], tests, folder), withAlways(['test/mentions.test.js', 'test/reads.test.js', 'test/template.test.js', 'test/top.test.js']), 'named, and read with its folder');
  assert.deepEqual(testsFor(['src/a.js'], tests, folder), withAlways(['test/other.test.js']), 'its importer');
  assert.deepEqual(testsFor(['test/lib/helper.mjs'], tests, folder), always, 'node:test names no folder');
  assert.deepEqual(testsFor(['landing.html'], tests, folder), always, 'a new page at the top, in no folder: what reads the whole tree');
  assert.deepEqual(testsFor([], tests, folder), [], 'nothing changed: nothing runs');
  assert.deepEqual(foldersOf('src/assets/skyrim/flora.png'), ['src/assets/skyrim', 'src/assets', 'src']);
  assert.deepEqual(foldersOf('package.json'), []);
});

test('PR-CHECK WHAT A PULL REQUEST CHANGES IS WHAT ITS TEST MERGE COMMIT CHANGES ON ITS BASE: not what the base did meanwhile; a moved file as both its paths, so a test still reading the old one is chosen; a name outside ASCII as it is, never quoted; a plain commit or a clone too shallow to hold the parents gives none, so everything runs (mutants: a plain commit read as a merge; a rename read as its new path only; a path quoted)', (context) => {
  const folder = scratchFolder(context);
  gitIn(folder, 'init', '-q', '-b', 'main');
  writeAt(folder, 'a.txt', 'a\n');
  writeAt(folder, 'b.txt', 'b\n');
  writeAt(folder, 'src/old.js', 'export const one = 1;\nexport const two = 2;\nexport const three = 3;\n');
  gitIn(folder, 'add', '.');
  gitIn(folder, 'commit', '-q', '-m', 'base');
  gitIn(folder, 'checkout', '-q', '-b', 'feature');
  writeAt(folder, 'b.txt', 'b changed\n');
  writeAt(folder, 'c.txt', 'c\n');
  writeAt(folder, 'café.txt', 'crème\n');
  gitIn(folder, 'mv', 'src/old.js', 'src/new.js');
  gitIn(folder, 'add', '.');
  gitIn(folder, 'commit', '-q', '-m', 'the pull request');
  gitIn(folder, 'checkout', '-q', 'main');
  writeAt(folder, 'a.txt', 'a changed on main\n');
  gitIn(folder, 'commit', '-q', '-am', 'main moves on');
  gitIn(folder, 'merge', '-q', '--no-ff', '-m', 'the test merge', 'feature');
  assert.deepEqual(mergeChanges(folder), ['b.txt', 'c.txt', 'café.txt', 'src/new.js', 'src/old.js'], 'the pull request\'s files, both paths of the move, not main\'s a.txt');

  const shallow = join(folder, 'shallow');
  gitIn(folder, 'clone', '-q', '--depth', '1', pathToFileURL(folder).href, shallow);
  assert.equal(mergeChanges(shallow), null, 'a depth-one clone of the merge: its parents are not there');

  gitIn(folder, 'checkout', '-q', 'feature');
  assert.equal(mergeChanges(folder), null, 'a branch checked by hand: no merge to read');
});

test('PR-CHECK THE SWEEP RUNS WHEN THE CHANGE CAN MOVE IT: a file the sweep imports, the workflows that run it or call it, a file every test leans on, or a change unknown; never for a page of the bible or the account service (mutants: the sweep never run; the sweep blind to its wiring; the sweep blind to its caller; unknown changes skipping it)', () => {
  assert.equal(sweepMoves(null), true, 'no merge read: everything');
  assert.equal(sweepMoves(['src/player/motor.js']), true, 'the motor the sweep crosses with');
  assert.equal(sweepMoves(['tools/egSpanSolve.mjs']), true, 'the sweep itself');
  assert.equal(sweepMoves(['.github/workflows/eg-sweep.yml']), true, 'its workflow');
  assert.equal(sweepMoves(['.github/workflows/check.yml']), true, 'the pull request\'s check, which asks verify for it');
  assert.equal(sweepMoves(['package-lock.json']), true, 'a file every test leans on');
  assert.equal(sweepMoves(['bible/09-Testing/Testing.md']), false);
  assert.equal(sweepMoves(['server-account/src/discord.js']), false);
  assert.equal(sweepMoves([]), false, 'nothing changed');
});

test('PR-CHECK THE SHARDS A CHANGE NEEDS: as many as its files\' recorded time fills at the whole suite\'s time a shard, at least one, at most the whole suite\'s count, none for no files; the plan names them one to the count, for the matrix (mutants: a shard for nothing; the shards list short)', () => {
  const suite = Array.from({ length: 80 }, (_, index) => `test/file${index}.test.js`);
  const times = Object.fromEntries(suite.map((file) => [file, 1000]));
  assert.equal(shardsNeeded([], suite, 8, times), 0, 'nothing to run: no shard');
  assert.equal(shardsNeeded(suite, suite, 8, times), 8, 'the whole suite: all eight');
  assert.equal(shardsNeeded(suite.slice(0, 1), suite, 8, times), 1, 'one file: one shard');
  assert.equal(shardsNeeded(suite.slice(0, 8), suite, 8, times), 1, 'a tenth: one shard');
  assert.equal(shardsNeeded(suite.slice(0, 40), suite, 8, times), 4, 'half: four');
  assert.equal(shardsNeeded(suite.slice(0, 41), suite, 8, times), 5, 'past half: five, so no shard runs past its share');
  assert.equal(planOutputs({ count: 3, sweep: false }), 'count=3\nshards=[1,2,3]\nsweep=false\n');
  assert.equal(planOutputs({ count: 0, sweep: true }), 'count=0\nshards=[]\nsweep=true\n', 'no shards: an empty list');
  const whole = spawnSync(process.execPath, ['tools/testShards.mjs', '--outputs', '8'], { cwd: ROOT, encoding: 'utf8', env: ENVIRONMENT });
  assert.equal(whole.status, 0, whole.stderr);
  assert.equal(whole.stdout, planOutputs({ count: 8, sweep: true }), 'main\'s verify: every file in eight shards, and the sweep');
  const bad = spawnSync(process.execPath, ['tools/testShards.mjs', '--outputs', '0'], { cwd: ROOT, encoding: 'utf8', env: ENVIRONMENT });
  assert.equal(bad.status, 2);
  assert.match(bad.stderr, /--outputs wants the shards the whole suite runs in/);
});

test('PR-CHECK A CHANGE TO HOW TESTS ARE CHOSEN OR RUN RUNS EVERY TEST: the selector, the shard runner, the package files (mutants: the selector\'s change checked by few)', () => {
  for (const file of ['tools/testChanged.mjs', 'tools/testShards.mjs', 'package.json', 'package-lock.json', 'tsconfig.json']) {
    assert.equal(testsFor([file], ['test/any.test.js'], ROOT), 'all', file);
  }
});

test('PR-CHECK THE WIRING: only a pull request\'s check asks for `affected`; the plan needs the times, holds the merge and its base, and answers for both its own run and the shards\'; the shards run the plan\'s count with the same choice, and none when it is nought; the sweep runs when the plan says; a check that ran no shard saves no times (mutants: every check affected; a shallow plan; the shards blind to the plan; an empty matrix run; the sweep always; times saved from nothing; the plan by other times)', () => {
  assert.match(VERIFY, /\n {6}affected:\n {8}description: [^\n]+\n {8}type: boolean\n {8}default: false\n/, 'off unless asked');
  assert.match(VERIFY, /\n {6}shards:\n {8}description: [^\n]+\n {8}value: \$\{\{ jobs\.plan\.outputs\.count \}\}\n/);
  assert.match(CHECK, /\n {2}verify:\n {4}uses: \.\/\.github\/workflows\/verify\.yml\n {4}with:\n {6}sample: true\n {6}affected: \$\{\{ github\.event_name == 'pull_request' \}\}\n/, 'a pull request\'s merge; a run by hand checks a branch, so all of it');
  for (const workflow of readdirSync(join(ROOT, '.github/workflows')).filter((name) => name.endsWith('.yml'))) {
    if (workflow === 'check.yml' || workflow === 'verify.yml') continue;
    assert.doesNotMatch(readRepositoryFile(`.github/workflows/${workflow}`), /\baffected:/, `${workflow}: every test file before anything ships`);
  }

  const plan = jobText(VERIFY, 'plan');
  assert.deepEqual(jobNeeds(VERIFY, 'plan'), ['times']);
  assert.match(plan, /- uses: actions\/checkout@v4\n {8}with:\n {10}ref: \$\{\{ inputs\.ref \}\}\n {10}fetch-depth: 2 [^\n]*\n {10}persist-credentials: false/, 'the merge and its base, no token kept');
  assert.match(plan, /\n {6}count: \$\{\{ steps\.plan\.outputs\.count \}\}\n {6}shards: \$\{\{ steps\.plan\.outputs\.shards \}\}\n {6}sweep: \$\{\{ steps\.plan\.outputs\.sweep \}\}\n/);
  const affectedFlag = "${{ inputs.affected && ' --affected' || '' }}";
  assert.ok(plan.includes(`id: plan\n        run: node tools/testShards.mjs --outputs 8${affectedFlag} >> "$GITHUB_OUTPUT"\n`), 'the plan, for the whole suite in eight');

  const shards = jobText(VERIFY, 'test');
  assert.deepEqual(jobNeeds(VERIFY, 'test'), ['times', 'plan']);
  assert.match(shards, /- uses: actions\/checkout@v4\n {8}with:\n {10}ref: \$\{\{ inputs\.ref \}\}\n {10}fetch-depth: 2 [^\n]*\n/, 'the same two commits as the plan');
  assert.ok(shards.includes(`run: node tools/testShards.mjs \${{ matrix.shard }}/\${{ needs.plan.outputs.count }}${affectedFlag} --record`), 'the same choice the plan sized');
  const shardsRun = (count) => runsIf(jobIf(VERIFY, 'test'), { needs: { times: { result: 'success' }, plan: { result: 'success', outputs: { count } } } });
  assert.equal(shardsRun('3'), true);
  assert.equal(shardsRun('0'), false, 'no shard for a change that moves no test file');

  assert.deepEqual(jobNeeds(VERIFY, 'sweep'), ['plan']);
  const sweepRuns = (sweep) => runsIf(jobIf(VERIFY, 'sweep'), { needs: { plan: { result: 'success', outputs: { sweep } } } });
  assert.equal(sweepRuns('true'), true);
  assert.equal(sweepRuns('false'), false);

  const timesSaved = (shardCount) => runsIf(jobIf(CHECK, 'times'), { needs: { verify: { result: 'success', outputs: { shards: shardCount } } } });
  assert.equal(timesSaved('4'), true);
  assert.equal(timesSaved('0'), false, 'no shard ran, so there are no records to merge');
});
