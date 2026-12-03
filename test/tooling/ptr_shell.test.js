// The test realm's desktop app is packed from a staged copy of its shell (scripts/ptrShell.mjs): every script and
// style sheet minified, every page's comments out, everything else byte for byte. Staged here from the real `app/`
// into a temporary folder: no comment of the source is left, each script still parses, the modules that run outside
// Electron answer as their source does, a page's own script keeps the names its page shares, and the builder packs
// the staged copy and nothing of the source beside it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { stageShell, staged, pageBare, SHELL_PARTS, STAGE_DIR } from '../../scripts/ptrShell.mjs';

const require = createRequire(import.meta.url);
const APP = fileURLToPath(new URL('../../app/', import.meta.url));
const rd = (/** @type {string} */ f) => readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8');
/** Every file under `dir`, with forward slashes. @param {string} dir @param {string} [at] @returns {string[]} */
const under = (dir, at = '') => readdirSync(join(dir, at)).flatMap((n) => (statSync(join(dir, at, n)).isDirectory() ? under(dir, `${at}${n}/`) : [`${at}${n}`]));
/** The comment lines of a script as it was written: a line that opens one. @param {string} text */
const commentLines = (text) => text.split('\n').filter((l) => /^\s*(\/\/|\/\*|\*)/.test(l)).length;

test('ptr shell: staged, no script, style sheet or page keeps a comment, every script parses, and nothing but the shell is staged (mutants: a kind left as written; the pages left as written)', async () => {
  const out = mkdtempSync(join(tmpdir(), 'ptrshell-'));
  try {
    const rows = await stageShell({ appDir: APP, outDir: out });
    const files = under(out).sort();
    assert.deepEqual(files, rows.map((r) => r.file).sort(), 'each file staged once');
    assert.deepEqual(files, SHELL_PARTS.flatMap((p) => (statSync(join(APP, p)).isDirectory() ? under(APP, `${p}/`) : [p])).sort(), 'the shell whole, and no more');
    assert.ok(commentLines(rd('app/main.cjs')) > 400, 'the source is commented (guard)');
    for (const f of files.filter((p) => /\.(cjs|mjs|js|css)$/.test(p))) {
      const text = readFileSync(join(out, f), 'utf8');
      assert.equal(commentLines(text), 0, `${f} keeps no comment line`);
      assert.ok(text.length < readFileSync(join(APP, f), 'utf8').length, `${f} is smaller`);
    }
    for (const f of files.filter((p) => p.endsWith('.html'))) assert.equal(readFileSync(join(out, f), 'utf8').includes('<!--'), false, `${f} keeps no comment`);
    // the words of a comment the source holds are nowhere in the staged script
    assert.ok(rd('app/lib/realm.cjs').includes('The realm a copy of the app plays'));
    assert.equal(readFileSync(join(out, 'lib/realm.cjs'), 'utf8').includes('The realm a copy of the app plays'), false);
    // a font's licence and a picture are byte for byte
    for (const f of files.filter((p) => /\.(txt|png|woff2)$/.test(p))) assert.ok(readFileSync(join(out, f)).equals(readFileSync(join(APP, f))), f);
    // every script still parses
    for (const f of files.filter((p) => /\.(cjs|mjs)$/.test(p))) assert.equal(spawnSync(process.execPath, ['--check', join(out, f)]).status, 0, `${f} parses`);
    // the modules that run outside Electron answer as their source does
    const [was, now] = [require(join(APP, 'lib/realm.cjs')), require(join(out, 'lib/realm.cjs'))];
    assert.deepEqual(Object.keys(now), Object.keys(was));
    assert.deepEqual(now.realmOf({ env: { DAGGER_REALM: 'ptr' } }), was.realmOf({ env: { DAGGER_REALM: 'ptr' } }));
    assert.equal(now.gameUrl(now.realmOf({ env: { DAGGER_REALM: 'ptr' } })), was.gameUrl(was.realmOf({ env: { DAGGER_REALM: 'ptr' } })));
    const [u0, u1] = [require(join(APP, 'lib/realmUpdate.cjs')), require(join(out, 'lib/realmUpdate.cjs'))];
    assert.deepEqual([Object.keys(u1), u1.RECHECK_MS, u1.readyAsk('X', '1.2.3')], [Object.keys(u0), u0.RECHECK_MS, u0.readyAsk('X', '1.2.3')]);
    const [d0, d1] = [require(join(APP, 'lib/downloads.cjs')), require(join(out, 'lib/downloads.cjs'))];
    assert.deepEqual([Object.keys(d1), d1.latestDownloadUrl('a.exe')], [Object.keys(d0), d0.latestDownloadUrl('a.exe')]);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});

test('ptr shell: a page script keeps the names its page shares, a module script and a main-process script do not have to, and a page loses its comments alone (mutants: a page script given a format)', async () => {
  const src = Buffer.from('// said to nobody\nfunction shownToThePage(longName) { return longName + 1; }\nconst alsoShared = 2;\n');
  const classic = (await staged('launcher/x.js', src)).toString();
  assert.ok(classic.includes('shownToThePage') && classic.includes('alsoShared') && !classic.includes('said to nobody') && !classic.includes('longName'), classic);
  const main = (await staged('lib/x.cjs', Buffer.from('// why\nconst longLocalName = 1;\nmodule.exports = { answer: () => longLocalName };\n'))).toString();
  assert.ok(!main.includes('longLocalName') && main.includes('answer') && !main.includes('why'), main);
  const mod = (await staged('launcher/y.js', Buffer.from('const longLocalName = 1;\nexport const kept = () => longLocalName;\n'), { module: true })).toString();
  assert.ok(!mod.includes('longLocalName') && mod.includes('kept'), mod);
  assert.equal(pageBare('<p>a</p>\n<!-- why\n two lines -->\n<p>b</p><!--c-->'), '<p>a</p>\n<p>b</p>');
  const bytes = Buffer.from([0, 1, 2, 255]);
  assert.equal(await staged('launcher/a.png', bytes), bytes, 'any other kind is the same bytes');
});

test('ptr shell: the builder packs the staged copy and the legal law, and names no file of the source; the staged folder is no part of the repository (mutants: the source packed beside the staged copy)', () => {
  const pack = JSON.parse(rd('app/ptr.builder.json'));
  const words = pack.files.filter((/** @type {any} */ f) => typeof f === 'string');
  assert.deepEqual(words.filter((/** @type {string} */ w) => !w.startsWith('!')), ['package.json'], 'one word, so the builder adds no pattern of its own for the whole folder');
  assert.deepEqual(pack.files.filter((/** @type {any} */ f) => typeof f === 'object'), [{ from: '../src/net', to: 'lib', filter: ['legalLaw.js'] }, { from: STAGE_DIR, to: '.', filter: ['**/*'] }]);
  assert.ok(rd('.gitignore').split('\n').includes(`app/${STAGE_DIR}/`));
  assert.match(rd('bible/01-Overview/Desktop-App.md'), /node scripts\/ptrShell\.mjs/);
});
