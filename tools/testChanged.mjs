#!/usr/bin/env node
// THE TESTS A CHANGE CAN MOVE, AND NO OTHERS: the loop while working, and what a pull request's check runs. A test
// file is chosen when it changed; when a file it imports, at any depth, changed; when its text names a changed file by
// path or name (by name it chooses too many sometimes, never too few); when it quotes a changed file's folder, as
// `'tools/mutants'` or `'src'`, to read it whole; or when it is a gate or asks git for every tracked file, so reads the
// whole tree. A change to a file every test leans on (package.json, the lockfile, tsconfig.json, this selector, the
// shard runner) runs everything. Changed is: against the merge base with origin/main (else HEAD), plus what is staged,
// unstaged and untracked; on a pull request's check, what its test merge commit changes (`mergeChanges`). A rename is
// both its paths. Main's verify runs every test file before every deploy, so a miss turns main red, not the PR.
//
//   npm run test:changed                       # run them
//   node tools/testChanged.mjs --list          # print them, one a line
//   node tools/testChanged.mjs --base HEAD~3   # changed since another point
import { readFileSync, readdirSync, existsSync, statSync } from 'node:fs';
import { join, dirname, relative, normalize, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { isMain } from './lib/isMain.mjs';
import { testFiles, runTests, runnerFlags } from './testShards.mjs'; // run as every list of tests is run - longest first, every core

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');

/** Files whose change can move every test: the whole suite runs. The selector and the shard runner are among them, so a
 *  change to how tests are chosen or run is checked against every test, never only the few it would choose. */
export const EVERYTHING = new Set([
  'package.json',
  'package-lock.json',
  'tsconfig.json',
  'tools/testChanged.mjs',
  'tools/testShards.mjs',
]);

/** The course sweep's entry (tools/egSpanSolve.mjs): a change to any file it imports can move the sweep. */
export const SWEEP_ENTRY = 'tools/egSpanSolve.mjs';

/** The workflows that wire the sweep into a check, the pull request's own among them: a change to them can move it too. */
export const SWEEP_WIRING = [
  '.github/workflows/eg-sweep.yml',
  '.github/workflows/verify.yml',
  '.github/workflows/check.yml',
];

/** A test that asks git for the tracked files (`git ls-files`) reads the whole tree's list, so any change can move it:
 *  a new file, a renamed one, wherever it lies. */
export const LISTS_TRACKED_FILES = /['"`]ls-files['"`]/;

/** Git's options for a list of changed paths: every path as it is (no quotes or escapes around a name outside ASCII),
 *  and a rename as both its paths, so the tests that still read the old one are chosen too. */
const PATH_LIST = ['-c', 'core.quotePath=false'];
const NO_RENAMES = '--no-renames';

const IMPORT_RE =
  /(?:^|[\s;])(?:import|export)\s[^'"`;]*?from\s*['"]([^'"]+)['"]|import\(\s*['"]([^'"]+)['"]\s*\)|^\s*import\s+['"]([^'"]+)['"]/gm;

/** The relative specifiers a module's text imports, resolved against its own path (repo-relative), existing files
 *  only. Pure but for the existence check. */
export function importsOf(file, text, root = ROOT) {
  const out = [];
  for (const m of text.matchAll(IMPORT_RE)) {
    const spec = m[1] ?? m[2] ?? m[3];
    if (!spec || !spec.startsWith('.')) continue;
    const base = normalize(join(dirname(file), spec));
    for (const cand of [base, `${base}.js`, `${base}.mjs`, join(base, 'index.js')]) {
      const abs = join(root, cand);
      if (existsSync(abs) && statSync(abs).isFile()) {
        out.push(relative(root, abs).split('\\').join('/'));
        break;
      }
    }
  }
  return out;
}

/** Every file a test file reaches through its imports, itself included. */
export function closureOf(test, root = ROOT, cache = new Map()) {
  const seen = new Set([test]);
  const stack = [test];
  while (stack.length) {
    const f = stack.pop();
    let deps = cache.get(f);
    if (!deps) {
      let text = '';
      try {
        text = readFileSync(join(root, f), 'utf8');
      } catch {
        /* gone: no imports */
      }
      deps = importsOf(f, text, root);
      cache.set(f, deps);
    }
    for (const d of deps)
      if (!seen.has(d)) {
        seen.add(d);
        stack.push(d);
      }
  }
  return seen;
}

/**
 * A file's folders, the deepest first: `src/assets/skyrim/a.png` gives `src/assets/skyrim`, `src/assets` and `src`.
 * @param {string} file a repo-relative path
 * @returns {string[]}
 */
export function foldersOf(file) {
  const parts = file.split('/');
  const folders = [];
  for (let depth = parts.length - 1; depth >= 1; depth--) folders.push(parts.slice(0, depth).join('/'));
  return folders;
}

/** How a test that reads a folder whole writes its path: opened by a quote or a slash, closed by a quote, or by a
 *  slash and a quote or a template's `${` - `'src'`, `join(ROOT, 'tools/mutants')`, `'../../src/'`. A comment naming one
 *  file in the folder (`tools/mutants/flow1.json`) is none of these, nor is `'node:test'` a read of `test`. */
export const folderQuotes = (folder) =>
  ["'", '"', '`', '/'].flatMap((start) => ["'", '"', '`', "/'", '/"', '/`', '/${'].map((end) => start + folder + end));

/** The gates (package.json's `gates` script): they read the whole tree against its references - every cite, every
 *  mutant record, every comment and player string - so any change can move them. None without a package.json. */
export function gateFiles(root = ROOT) {
  let script = '';
  try {
    script = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).scripts?.gates ?? '';
  } catch {
    return [];
  }
  return script.split(/\s+/).filter((word) => word.endsWith('.test.js'));
}

/**
 * THE CHOICE: the test files among `tests` a change to `changed` (repo-relative paths) can move - or 'all'. Any change
 * moves the gates. Pure but for reading the files.
 * @param {string[]} changed @param {string[]} tests @returns {string[] | 'all'}
 */
export function testsFor(changed, tests, root = ROOT) {
  if (changed.some((f) => EVERYTHING.has(f))) return 'all';
  if (!changed.length) return [];
  const set = new Set(changed);
  const names = [...new Set(changed.map((f) => basename(f)))];
  const quotedFolders = [...new Set(changed.flatMap(foldersOf))].flatMap(folderQuotes);
  const gates = new Set(gateFiles(root));
  const cache = new Map();
  const chosen = [];
  for (const t of tests) {
    if (set.has(t) || gates.has(t)) {
      chosen.push(t);
      continue;
    }
    const reach = closureOf(t, root, cache);
    if (changed.some((f) => reach.has(f))) {
      chosen.push(t);
      continue;
    }
    let text = '';
    try {
      text = readFileSync(join(root, t), 'utf8');
    } catch {
      continue;
    }
    // it names a changed file; else it reads a changed file's folder whole, or git's list of every tracked file
    if (changed.some((f) => text.includes(f)) || names.some((n) => text.includes(n))) chosen.push(t);
    else if (quotedFolders.some((quoted) => text.includes(quoted))) chosen.push(t);
    else if (LISTS_TRACKED_FILES.test(text)) chosen.push(t);
  }
  return chosen;
}

/** Runs git in `root`; its output, or null when it fails. */
function gitOutput(root, args) {
  try {
    return execFileSync('git', args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
  } catch {
    return null;
  }
}

/**
 * What a pull request changes, as its check sees it: the files the checked-out test merge commit changes against its
 * first parent, the base it merges into. Null when HEAD is no merge of two commits - a branch checked by hand, or a
 * clone too shallow to hold the parents - and the caller then runs everything.
 * @returns {string[] | null}
 */
export function mergeChanges(root = ROOT) {
  const commits = (gitOutput(root, ['rev-list', '--parents', '-n', '1', 'HEAD']) ?? '').trim().split(/\s+/);
  if (commits.length !== 3) return null;
  const listed = gitOutput(root, [...PATH_LIST, 'diff', '--name-only', NO_RENAMES, 'HEAD^1', 'HEAD']);
  if (listed === null) return null;
  return listed
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)
    .sort();
}

/**
 * Whether a change can move the Elite Breach course sweep: it changed a file the sweep imports, the workflows that run
 * it, or a file every test leans on. Unknown changes (null) can move anything.
 * @param {string[] | null} changed
 * @returns {boolean}
 */
export function sweepMoves(changed, root = ROOT) {
  if (changed === null) return true;
  if (changed.some((file) => EVERYTHING.has(file) || SWEEP_WIRING.includes(file))) return true;
  const sweepReads = closureOf(SWEEP_ENTRY, root);
  return changed.some((file) => sweepReads.has(file));
}

/** What changed: against the merge base with origin/main (else `base`, else HEAD), and every uncommitted file. */
export function changedFiles(base = null, root = ROOT) {
  const git = (...args) => {
    try {
      return execFileSync('git', [...PATH_LIST, ...args], {
        cwd: root,
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'ignore'],
      });
    } catch {
      return '';
    }
  };
  const from = base ?? (git('merge-base', 'HEAD', 'origin/main').trim() || 'HEAD');
  const lines = [
    git('diff', '--name-only', NO_RENAMES, `${from}...HEAD`),
    git('diff', '--name-only', NO_RENAMES),
    git('diff', '--name-only', NO_RENAMES, '--cached'),
    git('ls-files', '--others', '--exclude-standard'),
  ].join('\n');
  return [
    ...new Set(
      lines
        .split('\n')
        .map((l) => l.trim())
        .filter(Boolean),
    ),
  ].sort();
}

function main(argv) {
  const at = argv.indexOf('--base');
  const changed = changedFiles(at >= 0 ? argv[at + 1] : null);
  const tests = testFiles();
  const chosen = testsFor(changed, tests);
  const files = chosen === 'all' ? tests : chosen;
  if (argv.includes('--list')) {
    for (const f of files) console.log(f);
    return 0;
  }
  console.log(
    `${changed.length} changed files -> ${chosen === 'all' ? 'the whole suite (a file every test leans on changed)' : `${files.length} of ${tests.length} test files`}`,
  );
  return runTests(files, { extra: runnerFlags(argv) });
}

if (isMain(import.meta.url)) process.exitCode = main(process.argv.slice(2));
