// The formatter's tool (tools/format.mjs): Prettier at one pinned version and one configuration, over the files
// tools/formatted.json lists. The pre-push hook checks what a push changes; these tests hold the tool itself.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';

import * as prettier from 'prettier';
import {
  ROOT,
  IGNORE,
  formattedFolders,
  ignoreText,
  isFormattedPath,
  transform,
  unformatted,
  missingEntries,
} from '../../tools/format.mjs';

const read = (path) => readFileSync(join(ROOT, path), 'utf8');

/** Runs `use` in a fresh empty folder, removed after. @param {(folder: string) => Promise<void> | void} use */
async function inFolder(use) {
  const folder = mkdtempSync(join(tmpdir(), 'format-'));
  try {
    await use(folder);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

test('one version: the formatter is pinned exactly in package.json, and that is the one installed', () => {
  const pinned = JSON.parse(read('package.json')).devDependencies.prettier;
  assert.match(pinned, /^\d+\.\d+\.\d+$/, 'an exact version - a range would let two machines format one file two ways');
  assert.equal(JSON.parse(read('node_modules/prettier/package.json')).version, pinned);
});

test("the transform is synchronous, formats by the repository's configuration and changes nothing it already formatted (mutants: the wait dropped; the configuration unread)", () => {
  const once = transform('const a = {b:"c"}\nfunction f(){return a}\n', 'src/poi/x.js');
  assert.equal(once, "const a = { b: 'c' };\nfunction f() {\n  return a;\n}\n");
  assert.equal(transform(once, 'src/poi/x.js'), once);
});

test('a listed file the formatter would change is named, and an unlisted one - another folder, or a subfolder of a listed one - is not looked at (mutants: the check unread; a subfolder walked; a file entry read as a folder)', async () => {
  await inFolder(async (root) => {
    for (const folder of ['tools', 'a', 'b', 'a/sub']) mkdirSync(join(root, folder));
    writeFileSync(join(root, 'tools/formatted.json'), '["a"]');
    writeFileSync(join(root, 'a/messy.js'), 'const x={a:1}\n');
    writeFileSync(join(root, 'a/tidy.js'), 'const y = 1;\n');
    writeFileSync(join(root, 'b/messy.js'), 'const z={a:1}\n');
    writeFileSync(join(root, 'a/sub/messy.js'), 'const w={a:1}\n');
    assert.deepEqual(await unformatted(root), ['a/messy.js']);
    writeFileSync(join(root, 'tools/formatted.json'), '["a/sub/messy.js", "b"]');
    assert.deepEqual(await unformatted(root), ['a/sub/messy.js', 'b/messy.js'], 'a file listed on its own, beside a folder');
  });
});

test('a listed folder or file that is not there is named, and the check reads the rest (mutant: a missing entry read)', async () => {
  await inFolder(async (root) => {
    mkdirSync(join(root, 'tools'));
    mkdirSync(join(root, 'a'));
    writeFileSync(join(root, 'a/messy.js'), 'const w={a:1}\n');
    writeFileSync(join(root, 'tools/formatted.json'), '["a", "gone", "gone.js"]');
    assert.deepEqual(missingEntries(root), ['gone', 'gone.js']);
    assert.deepEqual(await unformatted(root), ['a/messy.js'], 'no throw on the missing ones');
  });
});

test('a path is the formatter\'s when it is listed, or is a .js or .mjs file directly in a listed folder (mutants: a subfolder\'s file owned; a listed file missed)', () => {
  const listed = new Set(['src/poi', 'src/systems/a.mjs']);
  assert.equal(isFormattedPath('src/poi/x.js', listed), true);
  assert.equal(isFormattedPath('src/poi/y.mjs', listed), true);
  assert.equal(isFormattedPath('src/systems/a.mjs', listed), true, 'a file listed on its own');
  assert.equal(isFormattedPath('src/poi/uv/z.js', listed), false, 'a subfolder is listed on its own');
  assert.equal(isFormattedPath('src/poi/README.md', listed), false);
  assert.equal(isFormattedPath('src/systems/b.mjs', listed), false);
  assert.equal(isFormattedPath('x.js', listed), false);
});

test(".prettierignore leaves every unlisted path alone and opens each listed folder through its parents - its own .js and .mjs files only, its subfolders shut unless listed (mutants: a parent left open; a listed folder's other files opened; its code left shut; a file entry opened as a folder)", async () => {
  const header = '# Written by node tools/format.mjs --ignore from tools/formatted.json - edit that, not this.';
  const code = (folder) => [`!/${folder}/*.js`, `!/${folder}/*.mjs`];
  assert.equal(
    ignoreText(['src/ui/ink', 'src/poi', 'src/poi/uv']),
    [
      header, '/*', '!/src/', '/src/*', '!/src/poi/', '/src/poi/*', ...code('src/poi'), '!/src/poi/uv/', '/src/poi/uv/*',
      ...code('src/poi/uv'), '!/src/ui/', '/src/ui/*', '!/src/ui/ink/', '/src/ui/ink/*', ...code('src/ui/ink'), '',
    ].join('\n'),
  );
  assert.equal(
    ignoreText(['src/systems/a.js', 'src/systems/item']),
    [
      header, '/*', '!/src/', '/src/*', '!/src/systems/', '/src/systems/*', '!/src/systems/a.js', '!/src/systems/item/',
      '/src/systems/item/*', ...code('src/systems/item'), '',
    ].join('\n'),
    'a file listed on its own opens alone, its folder shut round it',
  );
  // read as Prettier reads it: a listed folder's README and page stay its own
  await inFolder(async (root) => {
    const files = ['a/x.js', 'a/y.mjs', 'a/README.md', 'a/page.html', 'a/sub/z.js', 'b/w.js'];
    for (const file of files) {
      mkdirSync(dirname(join(root, file)), { recursive: true });
      writeFileSync(join(root, file), '');
    }
    writeFileSync(join(root, '.prettierignore'), ignoreText(['a']));
    const opened = [];
    for (const file of files) {
      const info = await prettier.getFileInfo(join(root, file), { ignorePath: join(root, '.prettierignore') });
      if (!info.ignored) opened.push(file);
    }
    assert.deepEqual(opened, ['a/x.js', 'a/y.mjs']);
  });
});

test('the repository: .prettierignore is written from the list, and the list names each entry once, in order', () => {
  const folders = formattedFolders();
  assert.equal(read(IGNORE), ignoreText(folders), 'written from the list: node tools/format.mjs --ignore');
  assert.deepEqual(folders, [...new Set(folders)].sort());
});
