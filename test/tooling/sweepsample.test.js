// A long sweep checks its sample on a pull request's check and every seed on main's verify, which gates every deploy and
// release; on a contributor's machine it checks every seed too. A law pin never samples. The helper runs here, its
// environment read by a child process as the runner reads it; the wiring and the law pins are read from the files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { numbersFrom, sweepOver } from '../sweepSample.mjs';

const repositoryRoot = fileURLToPath(new URL('../../', import.meta.url));
const readRepositoryFile = (path) => readFileSync(join(repositoryRoot, path), 'utf8');

/** Whether the helper samples, as a child process with `TEST_SWEEP` set to `value` (or unset) reads it. */
function sampledUnder(value) {
  const environment = { ...process.env };
  delete environment.TEST_SWEEP;
  if (value !== undefined) environment.TEST_SWEEP = value;
  const helper = new URL('../sweepSample.mjs', import.meta.url).href;
  return execFileSync(process.execPath, ['--input-type=module', '-e', `import { SWEEP_SAMPLED } from '${helper}'; process.stdout.write(String(SWEEP_SAMPLED));`], { env: environment, encoding: 'utf8' });
}

test('SWEEP-SAMPLE THE HELPER: every item unless the run samples, then the sample; a sample must be some of the items, and hold one; only TEST_SWEEP=sample samples (mutants: always the sample; a sample of an item the sweep lacks; any value samples)', () => {
  assert.deepEqual(sweepOver([1, 2, 3], [1], false), [1, 2, 3], 'main\'s verify and a contributor\'s machine: every one');
  assert.deepEqual(sweepOver([1, 2, 3], [1, 3], true), [1, 3], 'a pull request\'s check: its sample');
  assert.throws(() => sweepOver([1, 2, 3], [4], false), /sample holds 4, which the sweep does not/, 'a case main never checks');
  assert.throws(() => sweepOver([1, 2, 3], [], true), /sample holds nothing/);
  assert.deepEqual(numbersFrom(1, 4), [1, 2, 3, 4]);
  assert.deepEqual(numbersFrom(3, 3), [3]);
  assert.equal(sampledUnder('sample'), 'true');
  assert.equal(sampledUnder(undefined), 'false', 'unset: every seed');
  assert.equal(sampledUnder('full'), 'false');
  assert.equal(sampledUnder(''), 'false');
});

test('SWEEP-SAMPLE THE WIRING: verify.yml takes `sample`, false unless asked, and hands it to every shard as TEST_SWEEP; only the pull request\'s check asks it; no deploy or release does (mutants: the shard never told; the check not sampling)', () => {
  const verify = readRepositoryFile('.github/workflows/verify.yml');
  assert.match(verify, /\n {6}sample:\n {8}description: [^\n]+\n {8}type: boolean\n {8}default: false\n/);
  assert.match(verify, /- name: Test shard \$\{\{ matrix\.shard \}\} of \$\{\{ needs\.plan\.outputs\.count \}\}\n {8}env:\n {10}TEST_SWEEP: \$\{\{ inputs\.sample && 'sample' \|\| '' \}\}\n {8}run: node tools\/testShards\.mjs/);
  assert.match(readRepositoryFile('.github/workflows/check.yml'), /\n {2}verify:\n {4}uses: \.\/\.github\/workflows\/verify\.yml\n {4}with:\n {6}sample: true\n/);
  for (const workflow of ['deploy.yml', 'account-deploy.yml', 'relay-deploy.yml', 'release-desktop.yml', 'eg-sweep.yml', 'test-times.yml']) {
    assert.doesNotMatch(readRepositoryFile(`.github/workflows/${workflow}`), /\bsample:/, `${workflow}: every seed`);
  }
});

test('SWEEP-SAMPLE A LAW PIN NEVER SAMPLES: no test titled a law pin calls sweepOver, in any file that imports it - a pin hashes every hall it lays', () => {
  const testDirectory = join(repositoryRoot, 'test');
  const sampling = readdirSync(testDirectory, { recursive: true })
    .filter((path) => path.endsWith('.test.js'))
    .map((path) => join(testDirectory, path))
    .filter((path) => readFileSync(path, 'utf8').includes('sweepSample.mjs'));
  assert.ok(sampling.length >= 8, `${sampling.length} files sample a sweep`);
  for (const path of sampling) {
    for (const block of readFileSync(path, 'utf8').split('\ntest(').slice(1)) {
      const title = block.slice(0, block.indexOf('\n'));
      if (/LAW PIN/.test(title)) assert.doesNotMatch(block, /sweepOver\(/, `${relative(repositoryRoot, path)}: ${title.slice(0, 80)}`);
    }
  }
});
