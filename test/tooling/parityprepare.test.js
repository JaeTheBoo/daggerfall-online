// tools/parity/prepare.sh fetches the DFU sources the parity harness compiles. It fetches one pinned DFU commit, and it
// deletes only its own ./dfu: a folder that DFU_PATH names is never deleted. Each case runs a copy of the script in a
// new folder, beside a git that records its calls and fetches nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';

const PREPARE = new URL('../../tools/parity/prepare.sh', import.meta.url);
const PINNED_COMMIT = /^DFU_COMMIT="\$\{DFU_COMMIT:-([0-9a-f]{40})\}"$/m.exec(readFileSync(PREPARE, 'utf8'))?.[1];
const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';
const PATH_KEY = Object.keys(process.env).find((name) => name.toUpperCase() === 'PATH') ?? 'PATH';
const forwardSlashes = (path) => path.replace(/\\/g, '/');

/**
 * Runs a copy of prepare.sh in a new folder, with DFU_PATH set to `dfuPath` under it when one is given.
 * @param {{ dfuPath?: string, dfuCommit?: string, setUp?: (root: string) => void }} [options]
 * @returns {{ status: number | null, stderr: string, calls: string[], root: string }}
 */
function runPrepare({ dfuPath = '', dfuCommit = '', setUp = () => {} } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'dfo-prepare-'));
  const parity = join(root, 'parity');
  const bin = join(root, 'bin');
  mkdirSync(parity);
  mkdirSync(bin);
  copyFileSync(PREPARE, join(parity, 'prepare.sh'));
  writeFileSync(join(bin, 'git'), '#!/bin/sh\necho "$*" >> "$GIT_LOG"\n');
  chmodSync(join(bin, 'git'), 0o755);
  setUp(root);
  const gitLog = join(root, 'git.log');
  const environment = { ...process.env, [PATH_KEY]: `${bin}${delimiter}${process.env[PATH_KEY]}`, GIT_LOG: forwardSlashes(gitLog) };
  delete environment.DFU_PATH;
  delete environment.DFU_COMMIT;
  if (dfuPath) environment.DFU_PATH = forwardSlashes(join(root, dfuPath));
  if (dfuCommit) environment.DFU_COMMIT = dfuCommit;
  const run = spawnSync('bash', ['prepare.sh'], { cwd: parity, env: environment, encoding: 'utf8' });
  const calls = existsSync(gitLog) ? readFileSync(gitLog, 'utf8').trim().split('\n') : [];
  return { status: run.status, stderr: run.stderr, calls, root };
}

/** The git calls a clone into a folder ending in `folder` makes, with that folder taken out. */
function cloneSteps(calls, folder) {
  const [init, ...rest] = calls;
  assert.match(init ?? '', new RegExp(`^init -q .*/${folder}$`), 'a new repository in the folder');
  return rest.map((call) => {
    const step = new RegExp(`^-C .*/${folder} (.+)$`).exec(call);
    assert.ok(step, `${call} runs in the folder`);
    return step[1];
  });
}

const STEPS = (commit) => [
  'remote add origin https://github.com/Interkarma/daggerfall-unity.git',
  'sparse-checkout set --cone Assets/Scripts',
  `fetch -q --depth 1 --filter=blob:none origin ${commit}`,
  'checkout -q FETCH_HEAD',
];

test('the pinned DFU commit is a whole commit id', () => {
  assert.match(PINNED_COMMIT ?? '', /^[0-9a-f]{40}$/);
});

test('its own ./dfu, left half made, is deleted and the pinned commit fetched into it', { skip: bashMissing }, (t) => {
  const run = runPrepare({ setUp: (root) => { mkdirSync(join(root, 'parity', 'dfu')); writeFileSync(join(root, 'parity', 'dfu', 'leftover'), 'x'); } });
  t.after(() => rmSync(run.root, { recursive: true, force: true }));
  assert.equal(existsSync(join(run.root, 'parity', 'dfu', 'leftover')), false);
  assert.deepEqual(cloneSteps(run.calls, 'parity/dfu'), STEPS(PINNED_COMMIT));
});

test('a folder DFU_PATH names that has files but no DFU in it is left as it is, and nothing is fetched', { skip: bashMissing }, (t) => {
  const run = runPrepare({ dfuPath: 'mine', setUp: (root) => { mkdirSync(join(root, 'mine', 'work'), { recursive: true }); writeFileSync(join(root, 'mine', 'work', 'notes.txt'), 'keep'); } });
  t.after(() => rmSync(run.root, { recursive: true, force: true }));
  assert.equal(run.status, 1);
  assert.match(run.stderr, /has files but no Assets\/Scripts\/API\. .*Nothing was deleted\./);
  assert.equal(readFileSync(join(run.root, 'mine', 'work', 'notes.txt'), 'utf8'), 'keep');
  assert.deepEqual(run.calls, []);
});

test('a DFU checkout DFU_PATH names is used as it is', { skip: bashMissing }, (t) => {
  const run = runPrepare({ dfuPath: 'checkout', setUp: (root) => mkdirSync(join(root, 'checkout', 'Assets', 'Scripts', 'API'), { recursive: true }) });
  t.after(() => rmSync(run.root, { recursive: true, force: true }));
  assert.ok(existsSync(join(run.root, 'checkout', 'Assets', 'Scripts', 'API')));
  assert.deepEqual(run.calls, []);
});

test('a new or empty folder DFU_PATH names gets the clone, of DFU_COMMIT when it is set', { skip: bashMissing }, (t) => {
  const fresh = runPrepare({ dfuPath: 'fresh' });
  const empty = runPrepare({ dfuPath: 'empty', dfuCommit: 'master', setUp: (root) => mkdirSync(join(root, 'empty')) });
  t.after(() => [fresh, empty].forEach((run) => rmSync(run.root, { recursive: true, force: true })));
  assert.deepEqual(cloneSteps(fresh.calls, 'fresh'), STEPS(PINNED_COMMIT));
  assert.deepEqual(cloneSteps(empty.calls, 'empty'), STEPS('master'));
});
