// What this repository holds beside the pages' own tests: the words' limits, the languages' tables, each page's
// content policy, and the hosting file against the notes that explain it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { SITE_PAGES } from '../src/site/siteMap.js';
import { SITE_LOCALES, SITE_KEY_PREFIXES } from '../src/site/siteLocales.js';
import { parseStringTableCsv } from '../src/systems/textManager.js';
import { transformSitePage, allSiteWords, sitePolicy, SITE_CONTENT_POLICY } from '../scripts/siteHtml.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const read = (file) => readFileSync(join(ROOT, file), 'utf8');
const tracked = (...paths) => execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', '--', ...paths], { cwd: ROOT, encoding: 'utf8' }).split('\n').filter(Boolean);

/** The most words a string says, and the most a sentence of it says. */
const STRING_WORDS_MAX = 40;
const SENTENCE_WORDS_MAX = 25;
/** A string's words, a filled-in name counted as one. */
const wordsOf = (text) => String(text).replace(/\{[^{}]*\}/g, 'x').split(/\s+/).filter(Boolean);
const sentencesOf = (text) => String(text).split(/(?<=[.!?])\s+/).filter(Boolean);
/** The names a string fills in: `{name}`, `{count, number}`. */
const filled = (text) => [...String(text).matchAll(/\{\s*([A-Za-z_]\w*)\s*[,}]/g)].map((found) => found[1]).sort();

/** Every `t('key', 'English')` the site's own code and the game's refusals say, by key. */
function saidWords() {
  const said = new Map();
  for (const file of tracked('src/site', 'src/net/siteRefusals.js').filter((name) => name.endsWith('.js'))) {
    for (const [, , key, quoted] of read(file).matchAll(/\bt\(\s*(['"])([^'"]+)\1\s*,\s*('(?:[^'\\\n]|\\.)*'|"(?:[^"\\\n]|\\.)*")/g)) {
      if (SITE_KEY_PREFIXES.some((prefix) => key.startsWith(prefix))) said.set(key, Function(`return ${quoted}`)());
    }
  }
  return said;
}

test('REPO a string is at most 40 words and a sentence at most 25', () => {
  let all = 0;
  for (const [page, words] of Object.entries(allSiteWords())) {
    for (const [name, text] of Object.entries(words())) {
      all += 1;
      assert.ok(wordsOf(text).length <= STRING_WORDS_MAX, `${page}.${name} is ${wordsOf(text).length} words`);
      for (const sentence of sentencesOf(text)) assert.ok(wordsOf(sentence).length <= SENTENCE_WORDS_MAX, `${page}.${name}: a sentence of ${wordsOf(sentence).length} words`);
    }
  }
  assert.ok(all > 300, `${all} words were read`);
});

test('REPO a language holds no row the site does not say, and fills in the names the English fills in', () => {
  const said = saidWords();
  assert.ok(said.size > 400, `${said.size} keys are said`);
  assert.deepEqual(readdirSync(join(ROOT, 'locales')).sort(), [...SITE_LOCALES].sort(), 'a folder a language the site offers, and no other');
  for (const code of SITE_LOCALES) {
    const rows = parseStringTableCsv(read(`locales/${code}/Port_Strings.csv`));
    assert.ok(rows.length > 400, `${code} holds ${rows.length} rows`);
    const keys = new Set();
    for (const [key, text] of rows) {
      assert.ok(SITE_KEY_PREFIXES.some((prefix) => key.startsWith(prefix)), `${code}: ${key} is not one of the site's keys`);
      assert.equal(keys.has(key), false, `${code}: ${key} is there twice`);
      keys.add(key);
      assert.ok(text.trim(), `${code}: ${key} is empty`);
      if (!said.has(key)) continue;
      assert.deepEqual(filled(text), filled(said.get(key)), `${code}: ${key} fills in other names than the English`);
    }
    const orphans = [...keys].filter((key) => key.startsWith('site.') && !said.has(key));
    assert.deepEqual(orphans, [], `${code}: rows for words the site no longer says`);
  }
});

test('REPO every page carries the content policy: its own scripts only, and one script, its entry', () => {
  assert.match(SITE_CONTENT_POLICY, /script-src 'self'(;|$)/);
  assert.doesNotMatch(SITE_CONTENT_POLICY.split(';').find((part) => part.trim().startsWith('script-src')), /unsafe|https:|\*/);
  assert.match(SITE_CONTENT_POLICY, /object-src 'none'/);
  assert.match(SITE_CONTENT_POLICY, /base-uri 'none'/);
  for (const page of SITE_PAGES) {
    const source = read(`${page.dir}/index.html`);
    const policy = transformSitePage(source, page).tags.find((tag) => tag.attrs?.['http-equiv'] === 'Content-Security-Policy');
    assert.equal(policy?.attrs.content, sitePolicy(page), page.dir);
    // a page differs from the site's policy only where its map says so: the pictures it may show
    const wider = SITE_CONTENT_POLICY.replace("img-src 'self' data: blob:", "img-src 'self' data: blob: https:");
    assert.equal(policy.attrs.content, page.pictures === 'https' ? wider : SITE_CONTENT_POLICY, page.dir);
    assert.equal(policy.injectTo, 'head-prepend');
    assert.doesNotMatch(source, /\son[a-z]+="|style="/, `${page.dir}: no inline handler or style of its own`);
    assert.deepEqual(source.match(/<script\b[^>]*>[^<]*<\/script>/g), [`<script type="module" src="../src/site/pages/${page.entry}"></script>`], `${page.dir}: one script, its entry, and none inline`);
  }
});

test('REPO the hosting file builds this tree, sends the front door home, and passes the rest to the game last', () => {
  const host = JSON.parse(read('vercel.json'));
  const pack = JSON.parse(read('package.json'));
  assert.equal(host.framework, null);
  assert.equal(host.buildCommand, 'npm run build');
  assert.equal(pack.scripts.build, 'vite build');
  assert.equal(host.outputDirectory, 'dist', 'where the build tool writes when it is told nothing else');
  assert.equal(/outDir/.test(read('vite.config.js')), false);
  assert.equal(host.installCommand, 'npm ci');
  assert.ok(existsSync(join(ROOT, 'package-lock.json')), 'a clean install needs the lock file');
  assert.equal(host.trailingSlash, true, 'the pages link each other as ../name/');
  assert.deepEqual(host.redirects, [{ source: '/', destination: '/home/', permanent: false }]);
  assert.ok(SITE_PAGES.some((page) => page.dir === 'home'));
  // the rewrite that passes a path on is the only one, catches every path, and names one host
  assert.equal(host.rewrites.length, 1);
  assert.equal(host.rewrites[0].source, '/:path*');
  assert.match(host.rewrites[0].destination, /^https:\/\/[a-z0-9.-]+\/:path\*$/);
  for (const rule of host.headers) {
    assert.ok(rule.source.startsWith('/'), rule.source);
    for (const header of rule.headers) assert.ok(header.key && header.value, rule.source);
  }
  const everywhere = host.headers.find((rule) => rule.source === '/(.*)').headers;
  assert.deepEqual(everywhere.find((header) => header.key === 'Content-Security-Policy'), { key: 'Content-Security-Policy', value: "frame-ancestors 'self'" });
  // the notes name every header the file sets, with its value
  const notes = read('HOSTING.md');
  for (const rule of host.headers) for (const header of rule.headers) assert.ok(notes.includes(`\`${header.key}: ${header.value}\``), `HOSTING.md says ${header.key}: ${header.value}`);
  assert.ok(notes.includes('`/` goes to `/home/`'));
});

test('REPO the parts that come from the game say so on their first line', () => {
  const head = "// From the game's source: only what the site uses. The game's tool writes this file; it is not edited here.";
  const parts = tracked('src/net', 'src/systems', 'src/ui', 'src/world', 'src/panel', 'src/bot');
  assert.ok(parts.length >= 40, `${parts.length} parts`);
  for (const file of parts) assert.equal(read(file).split('\n')[0], file.endsWith('.css') ? `/* ${head.slice(3)} */` : head, file);
  assert.match(read('scripts/siteSkin.mjs'), /^\/\/ The site's skin: [^\n]*\n\/\/ The game's tool writes this file; it is not edited here\.\n/);
  for (const file of tracked('src/site', 'scripts').filter((name) => name !== 'scripts/siteSkin.mjs')) assert.notEqual(read(file).split('\n')[0], head, `${file} is the site's own`);
});
