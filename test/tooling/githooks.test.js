// The repository's git hooks: npm install points a checkout's git at tools/githooks/, and its pre-push refuses a push
// whose lint fails, so a branch that fails lint never reaches a pull request.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { HOOKS_PATH, installGitHooks } from '../../tools/gitHooks.mjs';

const ROOT = new URL('../../', import.meta.url);
const NOT_ACTIONS = { GITHUB_ACTIONS: undefined };

/** Runs `use` in a fresh empty folder, removed after. @param {(folder: string) => void} use */
function inFolder(use) {
  const folder = mkdtempSync(join(tmpdir(), 'git-hooks-'));
  try {
    use(folder);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** A checkout's own core.hooksPath, or '' when it has none. @param {string} folder */
const hooksPathOf = (folder) =>
  spawnSync('git', ['config', '--local', '--get', 'core.hooksPath'], { cwd: folder, encoding: 'utf8' }).stdout.trim();

test('npm install runs the hook installer, and the pre-push hook git is pointed at runs the pre-push check', () => {
  const scripts = JSON.parse(readFileSync(new URL('package.json', ROOT), 'utf8')).scripts;
  assert.equal(scripts.prepare, 'node tools/gitHooks.mjs');
  assert.equal(HOOKS_PATH, 'tools/githooks');
  assert.match(readFileSync(new URL(`${HOOKS_PATH}/pre-push`, ROOT), 'utf8'), /exec node tools\/prePush\.mjs "\$@"/);
});

test('the pre-push hook is committed executable, so git runs it on Linux and macOS too', () => {
  const entry = spawnSync('git', ['ls-files', '--stage', `${HOOKS_PATH}/pre-push`], {
    cwd: new URL('.', ROOT),
    encoding: 'utf8',
  }).stdout;
  assert.match(entry, /^100755 /, 'git add --chmod=+x tools/githooks/pre-push');
});

test('a checkout with no hooks folder of its own is pointed at the repository\'s (mutant: the path never set)', () => {
  inFolder((folder) => {
    spawnSync('git', ['init', '-q'], { cwd: folder });
    assert.equal(installGitHooks({ cwd: folder, env: NOT_ACTIONS }), `on: core.hooksPath is ${HOOKS_PATH}`);
    assert.equal(hooksPathOf(folder), HOOKS_PATH);
    assert.equal(installGitHooks({ cwd: folder, env: NOT_ACTIONS }), `already on ${HOOKS_PATH}`, 'a second install');
  });
});

test('GitHub Actions, a folder that is no checkout and a checkout with its own hooks folder are left alone (mutants: the Actions skip dropped; a chosen hooks folder overwritten)', () => {
  inFolder((folder) => {
    assert.equal(installGitHooks({ cwd: folder, env: NOT_ACTIONS }), 'skipped: not a git checkout');
    spawnSync('git', ['init', '-q'], { cwd: folder });
    assert.equal(installGitHooks({ cwd: folder, env: { GITHUB_ACTIONS: 'true' } }), 'skipped in GitHub Actions');
    assert.equal(hooksPathOf(folder), '');
    spawnSync('git', ['config', 'core.hooksPath', '.husky'], { cwd: folder });
    assert.equal(installGitHooks({ cwd: folder, env: NOT_ACTIONS }), 'left alone: core.hooksPath is already .husky');
    assert.equal(hooksPathOf(folder), '.husky');
  });
});

test("the pre-push hook hands git's arguments to the check, refuses the push when it fails and lets it through when it passes (mutant: the failure ignored)", () => {
  const hook = readFileSync(new URL(`${HOOKS_PATH}/pre-push`, ROOT), 'utf8');
  inFolder((folder) => {
    const bin = join(folder, 'bin');
    mkdirSync(bin);
    writeFileSync(join(folder, 'pre-push'), hook);
    const pushWithCheck = (checkExit) => {
      writeFileSync(join(bin, 'node'), `#!/bin/sh\necho "node $*"\nexit ${checkExit}\n`, { mode: 0o755 });
      const pathSeparator = process.platform === 'win32' ? ';' : ':';
      return spawnSync('sh', ['pre-push', 'origin', 'https://example.invalid/repo.git'], {
        cwd: folder,
        encoding: 'utf8',
        env: { ...process.env, PATH: `${bin}${pathSeparator}${process.env.PATH}` },
      });
    };
    const refused = pushWithCheck(1);
    assert.equal(refused.status, 1);
    assert.match(refused.stdout, /^node tools\/prePush\.mjs origin https:\/\/example\.invalid\/repo\.git$/m);
    assert.equal(pushWithCheck(0).status, 0);
  });
});
