// The pre-push check (tools/prePush.mjs): lint and the formatter on what a push sends, read from the pushed commits and
// never from the working tree. Each case builds a small repository whose main is a local origin/main.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import {
  LINT_FOLDERS,
  checkPush,
  isLinted,
  missingTools,
  pushedCommits,
} from '../../tools/prePush.mjs';

const ROOT = new URL('../../', import.meta.url);
const NO_OBJECT = '0'.repeat(40);
const CLEAN = 'export const answer = 42;\n';
const LINT_ERROR = 'export const answer = missingName;\n';
const UNFORMATTED = 'export const answer={a:1}\n';

/** Runs git in a folder and returns what it printed. @param {string} folder @param {string[]} args */
function git(folder, args) {
  const result = spawnSync('git', args, { cwd: folder, encoding: 'utf8' });
  assert.equal(result.status, 0, `git ${args.join(' ')}: ${result.stderr}`);
  return result.stdout.trim();
}

/** Writes files into a folder. @param {string} folder @param {Record<string, string>} files */
function writeFiles(folder, files) {
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(folder, path)), { recursive: true });
    writeFileSync(join(folder, path), text);
  }
}

/** Writes files and commits them; the commit's name. @param {string} folder @param {Record<string, string>} files */
function commit(folder, files) {
  writeFiles(folder, files);
  git(folder, ['add', '-A']);
  git(folder, ['commit', '-q', '-m', 'change']);
  return git(folder, ['rev-parse', 'HEAD']);
}

/**
 * Runs `use` in a fresh repository whose main (origin/main) holds a clean file in a listed folder, the rules and the
 * formatter's settings, and whatever `onMain` adds.
 * @param {Record<string, string>} onMain
 * @param {(folder: string) => Promise<void>} use
 */
async function inRepository(onMain, use) {
  const folder = mkdtempSync(join(tmpdir(), 'pre-push-'));
  try {
    git(folder, ['init', '-q']);
    for (const [key, value] of [['user.name', 'test'], ['user.email', 'test@example.invalid'], ['commit.gpgsign', 'false'], ['core.autocrlf', 'false']])
      git(folder, ['config', key, value]);
    commit(folder, {
      'eslint.config.js': "export default [{ files: ['src/**/*.js'], rules: { 'no-undef': 'error' } }];\n",
      '.prettierrc.json': readFileSync(new URL('.prettierrc.json', ROOT), 'utf8'),
      'tools/formatted.json': '["src"]\n',
      'package.json': '{ "type": "module", "devDependencies": { "eslint": "1.0.0", "prettier": "1.0.0" } }\n',
      'src/clean.js': CLEAN,
      ...onMain,
    });
    git(folder, ['update-ref', 'refs/remotes/origin/main', 'HEAD']);
    await use(folder);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** The pre-push check of one pushed commit: its exit code and what it printed. */
async function push(folder, sha, remote = 'origin') {
  const lines = [];
  const hookInput = `refs/heads/work ${sha} refs/heads/work ${NO_OBJECT}\n`;
  const exitCode = await checkPush({ root: folder, remote, hookInput, log: (line) => lines.push(line) });
  return { exitCode, out: lines.join('\n') };
}

test('the pushed commits come from the lines git writes to the hook, each once, and a deleted ref sends none', () => {
  const input = [`refs/heads/a ${'a'.repeat(40)} refs/heads/a ${NO_OBJECT}`, `(delete) ${NO_OBJECT} refs/heads/b ${'b'.repeat(40)}`, `refs/heads/c ${'a'.repeat(40)} refs/heads/c ${NO_OBJECT}`, ''].join('\n');
  assert.deepEqual(pushedCommits(input), ['a'.repeat(40)]);
});

test('the files the check lints are the ones npm run lint reads', () => {
  const tokens = JSON.parse(readFileSync(new URL('package.json', ROOT), 'utf8')).scripts.lint.split(/\s+/);
  const takesValue = ['--cache-strategy', '--cache-location'];
  const targets = tokens.filter((token, index) => index > 0 && !token.startsWith('--') && !takesValue.includes(tokens[index - 1]));
  assert.deepEqual(targets, [...LINT_FOLDERS, '*.config.js']);
  assert.equal(isLinted('src/ui/hud/hud.js'), true);
  assert.equal(isLinted('vite.config.js'), true);
  assert.equal(isLinted('staff/page.js'), false);
  assert.equal(isLinted('src/ui/hud/hud.css'), false);
});

test('a checkout without node_modules is told to run npm install, and nothing else is checked (mutant: the missing tools unread)', async () => {
  const notInstalled = (name) => {
    throw new Error(`${name} not found`);
  };
  assert.deepEqual(missingTools(notInstalled), ['eslint', 'prettier']);
  assert.deepEqual(missingTools((name) => `/node_modules/${name}`), []);
  const lines = [];
  const exitCode = await checkPush({ root: tmpdir(), hookInput: '', log: (line) => lines.push(line), resolve: notInstalled });
  assert.equal(exitCode, 1);
  assert.match(lines.join('\n'), /eslint and prettier not installed here \(no node_modules\)\. Run npm install/);
});

test('a lint error in a pushed commit refuses the push, a fix only in the working tree does not let it through, and the fix committed does (mutants: the errors unread; the working tree read)', async () => {
  await inRepository({}, async (folder) => {
    const broken = commit(folder, { 'src/added.js': LINT_ERROR });
    const refused = await push(folder, broken);
    assert.equal(refused.exitCode, 1);
    assert.match(refused.out, /missingName/);
    assert.match(refused.out, /pre-push: lint failed/);
    writeFiles(folder, { 'src/added.js': CLEAN });
    assert.equal((await push(folder, broken)).exitCode, 1, 'the commit, not the working tree');
    const fixed = commit(folder, { 'src/added.js': CLEAN });
    assert.deepEqual(await push(folder, fixed), { exitCode: 0, out: 'pre-push: lint and format passed on 1 file(s).' });
  });
});

test('only what the branch changes is read: an untracked file and an error main already holds block nothing (mutant: every file read)', async () => {
  await inRepository({ 'src/old.js': LINT_ERROR }, async (folder) => {
    const pushed = commit(folder, { 'src/added.js': CLEAN });
    writeFiles(folder, { 'src/untracked.js': LINT_ERROR });
    assert.deepEqual(await push(folder, pushed), { exitCode: 0, out: 'pre-push: lint and format passed on 1 file(s).' });
  });
});

test('a file Prettier would change in a listed folder refuses the push and names the fix; one outside the list is not checked (mutant: the format unchecked)', async () => {
  await inRepository({}, async (folder) => {
    const pushed = commit(folder, { 'src/added.js': UNFORMATTED, 'lib/free.js': UNFORMATTED });
    const refused = await push(folder, pushed);
    assert.equal(refused.exitCode, 1);
    assert.match(refused.out, /Prettier would change 1 file\(s\)/);
    assert.match(refused.out, /npx prettier --write src\/added\.js$/);
    assert.equal((await push(folder, commit(folder, { 'src/added.js': CLEAN }))).exitCode, 0);
  });
});

test('a folder newly on the formatted list has its files checked, a change to the rules or a checker\'s version checks every file, and so does a commit with no main (mutants: the new entries unread; the rules read as any file; the versions unread; no main read as no change)', async () => {
  await inRepository({ 'lib/old.js': UNFORMATTED, 'src/old.js': LINT_ERROR }, async (folder) => {
    const listed = await push(folder, commit(folder, { 'tools/formatted.json': '["lib", "src"]\n' }));
    assert.equal(listed.exitCode, 1);
    assert.match(listed.out, /npx prettier --write lib\/old\.js$/);
    assert.doesNotMatch(listed.out, /missingName/, 'only the new entry\'s files');
    commit(folder, { 'lib/old.js': CLEAN, 'tools/formatted.json': '["src"]\n' });
    git(folder, ['update-ref', 'refs/remotes/origin/main', 'HEAD']);
    const rules = await push(folder, commit(folder, { 'eslint.config.js': "export default [{ files: ['src/**/*.js'], rules: { 'no-undef': 'error', 'semi': 'off' } }];\n" }));
    assert.match(rules.out, /missingName/);
    git(folder, ['reset', '-q', '--hard', 'origin/main']);
    const bumped = await push(folder, commit(folder, { 'package.json': '{ "type": "module", "devDependencies": { "eslint": "1.0.1", "prettier": "1.0.0" } }\n' }));
    assert.match(bumped.out, /missingName/);
    git(folder, ['reset', '-q', '--hard', 'origin/main']);
    const other = await push(folder, commit(folder, { 'package.json': '{ "type": "module", "devDependencies": { "eslint": "1.0.0", "prettier": "1.0.0" }, "scripts": {} }\n' }));
    assert.equal(other.exitCode, 0, 'another change to package.json checks only what changed');
    git(folder, ['update-ref', '-d', 'refs/remotes/origin/main']);
    const noMain = await push(folder, git(folder, ['rev-parse', 'HEAD']));
    assert.match(noMain.out, /missingName/);
  });
});

test('the rules on disk must be the pushed commit\'s, line endings aside (mutants: the drift unread; line endings compared)', async () => {
  await inRepository({}, async (folder) => {
    const pushed = commit(folder, { 'src/added.js': CLEAN });
    const rules = readFileSync(join(folder, 'eslint.config.js'), 'utf8');
    writeFiles(folder, { 'eslint.config.js': rules.replace(/\n/g, '\r\n') });
    assert.equal((await push(folder, pushed)).exitCode, 0, 'CRLF on disk is the same rules');
    writeFiles(folder, { 'eslint.config.js': `${rules}// edited\n` });
    const drifted = await push(folder, pushed);
    assert.equal(drifted.exitCode, 1);
    assert.match(drifted.out, /eslint\.config\.js on disk differ from the pushed commit\. Commit or stash them/);
  });
});
