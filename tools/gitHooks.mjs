// Turns on the repository's own git hooks for this checkout: git reads them from tools/githooks/, whose pre-push runs
// lint and refuses the push when it fails. npm runs this on every install (package.json "prepare"). It sets nothing in
// GitHub Actions, where nothing pushes, or outside a git checkout. A checkout that already names its own hooks folder
// keeps it: overwriting that would silently turn off hooks someone chose.
//   node tools/gitHooks.mjs    point this checkout's git at tools/githooks/
import { spawnSync } from 'node:child_process';
import { isMain } from './lib/isMain.mjs';

/** The hooks folder, relative to the checkout's root, as core.hooksPath holds it. */
export const HOOKS_PATH = 'tools/githooks';

/**
 * Points a checkout's git at the repository's hooks folder, unless the environment or the checkout says not to.
 * @param {{ cwd?: string, env?: Record<string, string | undefined> }} [options] the checkout, and the environment read
 * @returns {string} what it did, one line for the install log
 */
export function installGitHooks({ cwd = process.cwd(), env = process.env } = {}) {
  if (env.GITHUB_ACTIONS === 'true') return 'skipped in GitHub Actions';
  const runGit = (...args) => spawnSync('git', args, { cwd, encoding: 'utf8' });
  const insideCheckout = runGit('rev-parse', '--is-inside-work-tree');
  if (insideCheckout.error || insideCheckout.stdout.trim() !== 'true') return 'skipped: not a git checkout';
  const currentPath = runGit('config', '--get', 'core.hooksPath').stdout.trim();
  if (currentPath === HOOKS_PATH) return `already on ${HOOKS_PATH}`;
  if (currentPath) return `left alone: core.hooksPath is already ${currentPath}`;
  const setPath = runGit('config', 'core.hooksPath', HOOKS_PATH);
  if (setPath.status !== 0) return `not set: ${setPath.stderr.trim()}`;
  return `on: core.hooksPath is ${HOOKS_PATH}`;
}

if (isMain(import.meta.url)) console.log(`git hooks ${installGitHooks()}`);
