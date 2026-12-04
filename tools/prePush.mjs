// The check tools/githooks/pre-push runs: lint and the formatter, on what a push sends. Each pushed commit is compared
// with where it leaves main, and each file it changes is read from the commit itself. An uncommitted fix or an
// untracked file changes nothing, and an error main already holds blocks nobody. A change to the rules or to a
// checker's version checks every file. A lint error, or a file the formatter would change, refuses the push.
//   git push runs it. By hand: echo "<ref> <sha> <remote ref> <remote sha>" | node tools/prePush.mjs origin
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { ROOT, formattedFolders, isFormattedPath } from './format.mjs';

/** The folders `npm run lint` gives ESLint; it also gives the `*.config.js` files at the root. */
export const LINT_FOLDERS = Object.freeze([
  'src/',
  'server/src/',
  'server-account/src/',
  'game-server/',
  'infra/',
  'test/',
  'tools/',
  'scripts/',
  'app/',
]);

/** Settings ESLint and Prettier read from the working tree, never from the commit: they must match what is pushed. */
export const READ_FROM_DISK = Object.freeze(['eslint.config.js', 'tools/formatted.json', '.prettierrc.json']);

/** A push that changes one of these checks every file: the rules each file is held to. */
export const CHECKS_EVERYTHING = Object.freeze(['eslint.config.js', '.prettierrc.json']);

/** The checkers, whose versions package.json and package-lock.json pin. */
const CHECKERS = Object.freeze(['eslint', 'prettier']);

const NO_OBJECT = /^0+$/;
const ROOT_CONFIG = /^[^/]+\.config\.js$/;

/** Whether `npm run lint` reads a repo-relative path. @param {string} path */
export const isLinted = (path) =>
  /\.[cm]?js$/.test(path) && (LINT_FOLDERS.some((folder) => path.startsWith(folder)) || ROOT_CONFIG.test(path));

/**
 * Runs git in a checkout.
 * @param {string} root the checkout
 * @param {string[]} args
 * @param {string} [input] what to write to git's standard input
 * @returns {Buffer | null} what git printed, or null when it failed
 */
function runGit(root, args, input) {
  const result = spawnSync('git', args, { cwd: root, input, maxBuffer: 2 ** 30 });
  return result.status === 0 ? result.stdout : null;
}

/**
 * The commits a push sends, from the lines git writes to the hook: `<local ref> <local sha> <remote ref> <remote sha>`.
 * A line that deletes a remote ref sends nothing.
 * @param {string} hookInput what git wrote to the hook's standard input
 * @returns {string[]} each commit once
 */
export function pushedCommits(hookInput) {
  const commits = hookInput
    .split('\n')
    .map((line) => line.trim().split(/\s+/)[1])
    .filter((sha) => sha && !NO_OBJECT.test(sha));
  return [...new Set(commits)];
}

/**
 * Where a commit leaves main: its merge base with the pushed-to remote's main, else with origin's.
 * @param {string} root @param {string} commit @param {string} remote the remote's name, as git gives it to the hook
 * @returns {string | null} null when neither main is known here
 */
export function mainBase(root, commit, remote) {
  for (const ref of [`refs/remotes/${remote}/main`, 'refs/remotes/origin/main']) {
    const base = runGit(root, ['merge-base', ref, commit]);
    if (base) return base.toString().trim();
  }
  return null;
}

/**
 * Each file's text as a commit holds it, read by one git process. A path the commit does not hold as a file is left
 * out.
 * @param {string} root @param {string} commit @param {string[]} paths repo-relative
 * @returns {Map<string, string>}
 */
export function readAtCommit(root, commit, paths) {
  const texts = new Map();
  if (!paths.length) return texts;
  const output = runGit(root, ['cat-file', '--batch'], paths.map((path) => `${commit}:${path}\n`).join(''));
  let offset = 0;
  for (const path of paths) {
    const headerEnd = output.indexOf(0x0a, offset);
    const [, type, size] = output.toString('utf8', offset, headerEnd).split(' ');
    offset = headerEnd + 1;
    if (size === undefined) continue; // "missing": no body follows
    if (type === 'blob') texts.set(path, output.toString('utf8', offset, offset + Number(size)));
    offset += Number(size) + 1;
  }
  return texts;
}

/** Every file a commit holds, repo-relative. @param {string} root @param {string} commit @returns {string[]} */
function filesAt(root, commit) {
  return (runGit(root, ['ls-tree', '-r', '-z', '--name-only', commit]) ?? '').toString().split('\0').filter(Boolean);
}

/**
 * The checkers' versions a commit pins in package.json and package-lock.json, as one line to compare.
 * @param {string} root @param {string} commit
 * @returns {string}
 */
export function checkerVersions(root, commit) {
  const texts = readAtCommit(root, commit, ['package.json', 'package-lock.json']);
  const parsed = (path) => {
    try {
      return JSON.parse(texts.get(path) ?? '{}');
    } catch {
      return {};
    }
  };
  const manifest = parsed('package.json');
  const lock = parsed('package-lock.json');
  const pinned = (name) =>
    `${name} ${manifest.devDependencies?.[name]} ${lock.packages?.[`node_modules/${name}`]?.version}`;
  return CHECKERS.map(pinned).join('; ');
}

/**
 * The entries of tools/formatted.json a commit holds and its base does not.
 * @param {string} root @param {string} base @param {string} commit
 * @returns {Set<string>}
 */
export function newlyFormatted(root, base, commit) {
  const listAt = (ref) => {
    try {
      return JSON.parse(readAtCommit(root, ref, ['tools/formatted.json']).get('tools/formatted.json') ?? '[]');
    } catch {
      return [];
    }
  };
  const before = new Set(listAt(base));
  return new Set(listAt(commit).filter((entry) => !before.has(entry)));
}

/**
 * The files a commit's check reads: those it adds or changes against its base, and the files of each entry it adds
 * to tools/formatted.json. Every file it holds when there is no base, or when it changes the rules or a checker's
 * version.
 * @param {string} root @param {string} commit @param {string | null} base
 * @returns {{ files: string[], everything: boolean }}
 */
export function filesToCheck(root, commit, base) {
  if (!base) return { files: filesAt(root, commit), everything: true };
  const fields = (runGit(root, ['diff', '--name-status', '--no-renames', '-z', base, commit]) ?? '')
    .toString()
    .split('\0')
    .filter(Boolean);
  const changed = [];
  const kept = [];
  for (let i = 0; i + 1 < fields.length; i += 2) {
    changed.push(fields[i + 1]);
    if (fields[i] !== 'D') kept.push(fields[i + 1]);
  }
  const packagesChanged = changed.includes('package.json') || changed.includes('package-lock.json');
  const versionsMoved = packagesChanged && checkerVersions(root, base) !== checkerVersions(root, commit);
  if (versionsMoved || changed.some((path) => CHECKS_EVERYTHING.includes(path)))
    return { files: filesAt(root, commit), everything: true };
  if (!changed.includes('tools/formatted.json')) return { files: kept, everything: false };
  const added = newlyFormatted(root, base, commit);
  const keptSet = new Set(kept);
  const joined = filesAt(root, commit).filter((path) => !keptSet.has(path) && isFormattedPath(path, added));
  return { files: [...kept, ...joined], everything: false };
}

/** A text with its line endings made LF, as git stores them. @param {string | undefined} text */
const withLf = (text) => text?.replace(/\r\n/g, '\n');

/**
 * The settings the checkers read from the working tree that differ from a commit's, line endings aside.
 * @param {string} root @param {string} commit
 * @returns {string[]}
 */
export function settingsDrift(root, commit) {
  const committed = readAtCommit(root, commit, [...READ_FROM_DISK]);
  return READ_FROM_DISK.filter((path) => {
    const onDisk = existsSync(join(root, path)) ? readFileSync(join(root, path), 'utf8') : undefined;
    return withLf(onDisk) !== withLf(committed.get(path));
  });
}

/**
 * The checkers this checkout cannot load. A checkout that never ran npm install has neither.
 * @param {(name: string) => string} [resolve] finds an installed package, and throws for one that is not
 * @returns {string[]}
 */
export function missingTools(resolve = (name) => import.meta.resolve(name)) {
  return CHECKERS.filter((name) => {
    try {
      resolve(name);
      return false;
    } catch {
      return true;
    }
  });
}

/**
 * ESLint's report on the linted files that hold an error, each linted as the commit holds it.
 * @param {string} root @param {Map<string, string>} texts
 * @returns {Promise<string>} empty when none does
 */
async function lintReport(root, texts) {
  const { ESLint } = await import('eslint');
  const eslint = new ESLint({ cwd: root });
  const failing = [];
  for (const [path, text] of texts) {
    if (!isLinted(path)) continue;
    const filePath = join(root, path);
    if (await eslint.isPathIgnored(filePath)) continue;
    const [result] = await eslint.lintText(text, { filePath, warnIgnored: false });
    if (result.errorCount > 0) failing.push(result);
  }
  if (!failing.length) return '';
  return (await eslint.loadFormatter('stylish')).format(failing);
}

/**
 * The formatted files Prettier would change, each checked as the commit holds it.
 * @param {string} root @param {Map<string, string>} texts @param {Set<string>} listed the entries of tools/formatted.json
 * @returns {Promise<string[]>}
 */
async function unformattedFiles(root, texts, listed) {
  const prettier = await import('prettier');
  const unformatted = [];
  for (const [path, text] of texts) {
    if (!isFormattedPath(path, listed)) continue;
    const filepath = join(root, path);
    const options = await prettier.resolveConfig(filepath);
    if (!(await prettier.check(text, { ...options, filepath }))) unformatted.push(path);
  }
  return unformatted;
}

/**
 * Checks every commit a push sends and prints what fails.
 * @param {object} options
 * @param {string} [options.root] the checkout
 * @param {string} [options.remote] the remote pushed to
 * @param {string} options.hookInput what git wrote to the hook's standard input
 * @param {(line: string) => void} [options.log]
 * @param {(name: string) => string} [options.resolve] finds an installed package (missingTools)
 * @returns {Promise<number>} the hook's exit code: 0 lets the push through
 */
export async function checkPush({ root = ROOT, remote = 'origin', hookInput, log = console.error, resolve }) {
  const missing = missingTools(resolve);
  if (missing.length) {
    log(`pre-push: ${missing.join(' and ')} not installed here (no node_modules). Run npm install, then push again.`);
    return 1;
  }
  let refused = false;
  for (const pushed of pushedCommits(hookInput)) {
    const commit = runGit(root, ['rev-parse', '--verify', '--quiet', `${pushed}^{commit}`])
      ?.toString()
      .trim();
    if (!commit) continue;
    const drift = settingsDrift(root, commit);
    if (drift.length) {
      log(
        `pre-push: ${drift.join(', ')} on disk differ from the pushed commit. Commit or stash them, then push again.`,
      );
      refused = true;
      continue;
    }
    const listed = new Set(formattedFolders(root));
    const { files, everything } = filesToCheck(root, commit, mainBase(root, commit, remote));
    const texts = readAtCommit(
      root,
      commit,
      files.filter((path) => isLinted(path) || isFormattedPath(path, listed)),
    );
    const report = await lintReport(root, texts);
    const unformatted = await unformattedFiles(root, texts, listed);
    if (report) log(`${report}\npre-push: lint failed. Fix what it names above, commit, then push again.`);
    if (unformatted.length) {
      log(`pre-push: Prettier would change ${unformatted.length} file(s). Run this, commit, then push again:`);
      log(`  npx prettier --write ${unformatted.join(' ')}`);
    }
    if (report || unformatted.length) refused = true;
    else log(`pre-push: lint and format passed on ${texts.size} file(s)${everything ? ', every file checked' : ''}.`);
  }
  return refused ? 1 : 0;
}

if (isMain(import.meta.url)) {
  process.exitCode = await checkPush({ remote: process.argv[2], hookInput: readFileSync(0, 'utf8') });
}
