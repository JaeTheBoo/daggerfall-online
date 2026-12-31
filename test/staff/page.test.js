// The staff page as a build's page: it is an input of the build, it loads only its own script and style, D3 is
// the copy the repository carries byte for byte, and its words keep the plain-text rule.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';

const read = (rel) => readFileSync(new URL(`../../${rel}`, import.meta.url), 'utf8');
const bytes = (rel) => readFileSync(new URL(`../../${rel}`, import.meta.url));
const APP = readdirSync(new URL('../../staff/app/', import.meta.url));

test('the page is one of the build\'s inputs, in a folder of its own', async () => {
  const input = (await import('../../vite.config.js')).default.build.rollupOptions.input;
  assert.equal(input.staff, 'staff/index.html');
});

test('the page loads one script and one style, both its own, and nothing from another site', () => {
  const html = read('staff/index.html');
  const scripts = [...html.matchAll(/<script\b[^>]*>/g)].map((m) => m[0]);
  assert.deepEqual(scripts, ['<script type="module" src="/staff/app/staffMain.js">']);
  assert.deepEqual([...html.matchAll(/<link\b[^>]*>/g)].map((m) => m[0]), ['<link rel="stylesheet" href="/staff/app/staff.css" />']);
  assert.ok(!/(?:src|href)="(?:https?:)?\/\//.test(html), 'no address of another site');
  assert.match(html, /<meta name="robots" content="noindex, nofollow" \/>/);
  for (const file of APP) {
    const text = read(`staff/app/${file}`);
    assert.ok(!text.includes('\r'), `${file} is LF only`);
    if (file.endsWith('.css')) assert.ok(!/url\(|@import/.test(text), 'the style fetches nothing');
    else assert.ok(!/from\s+['"]https?:|import\(\s*['"]https?:/.test(text), `${file} imports nothing from another site`);
  }
});

test('the page\'s modules reach the game\'s code only for small, pure things', () => {
  const allowed = new Set([
    'net/metricsLaw.js', 'world/tamriel/tamrielFrame.js', 'world/tamriel/tamrielGeography.js', 'formats/woodsFile.js', 'ui/intro/introMap.js',
    'formats/pakFile.js', 'formats/mapsTables.js', 'ui/ink/mapLines.js', 'world/tamriel/tamrielLand.js',
    'ui/tamrielTracedLines.js', 'formats/politicRegion.js', 'formats/bsaFile.js', 'net/staffEvent/staffEventLaw.js',
    'net/staffEvent/toyboxEvent.js', 'systems/toybox/toyboxLaw.js',
    // the land past the Bay: the lore land the game ships, read as the game reads it
    'world/tamriel/loreTrace.js',
    // what each staff position may see and do, read by the service too
    'net/staffGrants.js',
    // how a node draws over a climate's common table, the game's own law: it imports nothing
    'net/commonDraws.js',
    // the gem table and the gem kinds, the law's own bounds and names
    'net/gemTables.js',
    // the Bestiary's sprites: the game's own texture reader, animation tables and Enemy Expansion's art index
    'formats/textureFile.js', 'formats/dfPalette.js', 'characters/mobile/mobileUnit.js', 'systems/enemyExpansion/dexArt.js',
  ]);
  for (const file of APP.filter((f) => f.endsWith('.js'))) {
    for (const [, from] of read(`staff/app/${file}`).matchAll(/from\s+'([^']+)'/g)) {
      if (from.startsWith('./')) continue;
      if (from === '../lib/d3/d3.min.js') continue;
      // the Bestiary's map from Enemy Expansion's pictures to the base game's records: data, not code
      if (from === '../../vendor/daggerfall-enemy-expansion/derived.json') continue;
      assert.ok(from.startsWith('../../src/') && allowed.has(from.slice('../../src/'.length)), `${file} imports ${from}`);
    }
  }
});

test('and every game module the page reaches stays light: the map\'s shared modules import only each other', () => {
  const reachable = new Set([
    'formats/mapsTables.js', 'formats/politicRegion.js', 'formats/pakFile.js', 'formats/woodsFile.js', 'net/metricsLaw.js', 'ui/ink/mapLines.js', 'ui/intro/introMap.js',
    'ui/tamrielTracedLines.js', 'world/segment.js', 'world/tamriel/tamrielFrame.js',
    'world/tamriel/loreTrace.js', 'world/tamriel/loreLand.js', 'formats/rawDeflate.js', 'world/tamriel/loreSeam.js', 'world/tamriel/loreBorders.js',
    'world/tamriel/loreNiben.js', 'world/tamriel/loreCauseway.js', 'world/tamriel/loreIsles.js',
    'world/tamriel/tamrielGeography.js', 'world/tamriel/loreRingsData.js', 'world/tamriel/tamrielLand.js', 'world/tamriel/tamrielLines.js', 'world/tamriel/fineLandLaw.js', 'world/tamriel/traceWater.js',
    'formats/bsaFile.js', 'net/staffEvent/staffEventLaw.js', 'net/staffEvent/toyboxEvent.js', 'systems/toybox/toyboxLaw.js',
    'formats/baseImageFile.js', 'formats/dfPalette.js', 'systems/races.js',
    'systems/armorMaterials.js', 'net/staffGrants.js', 'net/commonDraws.js', 'net/gemTables.js', 'systems/loot/gemGrades.js',
    'formats/textureFile.js', 'characters/mobile/mobileUnit.js', 'formats/dfRandom.js', 'characters/mobile/mobileTypes.js', 'systems/enemyExpansion/dexArt.js',
  ]);
  const seen = new Set();
  const waiting = APP.filter((f) => f.endsWith('.js')).map((f) => new URL(`../../staff/app/${f}`, import.meta.url));
  while (waiting.length) {
    const url = waiting.pop();
    if (seen.has(url.href)) continue;
    seen.add(url.href);
    const text = readFileSync(url, 'utf8');
    for (const [, from] of text.matchAll(/(?:from|import)\s+'(\.[^']+)'/g)) {
      if (from === '../lib/d3/d3.min.js') continue;
      const next = new URL(from, url);
      const inGame = next.pathname.split('/src/')[1];
      if (inGame) assert.ok(reachable.has(inGame), `the page reaches src/${inGame}`);
      waiting.push(next);
    }
  }
});

test('D3 is the official package\'s own built file, byte for byte, with its licence beside it', () => {
  assert.equal(createHash('sha256').update(bytes('staff/lib/d3/d3.min.js')).digest('hex'), '912111098ea99503a6f4967361d2bbdc9dbf58cf9c678c8e27e5b02d1a07f0c1');
  assert.match(read('staff/lib/d3/d3.min.js').slice(0, 80), /^\/\/ https:\/\/d3js\.org v7\.\d+\.\d+ Copyright/);
  assert.match(read('staff/lib/d3/LICENSE'), /Permission to use, copy, modify, and\/or distribute this software/);
});

test('the words the page shows are short: at most 40 words a string and 25 a sentence', () => {
  let seen = 0;
  for (const file of APP.filter((f) => f.endsWith('.js'))) {
    // comments carry apostrophes and backticks of their own: only the code's strings are read
    const code = read(`staff/app/${file}`).replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
    for (const [, , text] of code.matchAll(/(['`])((?:(?!\1)[^\\\n]|\\.)*)\1/g)) {
      const words = text.split(/\s+/).filter((w) => /[A-Za-z]/.test(w));
      if (words.length < 4) continue;
      seen += 1;
      assert.ok(words.length <= 40, `${file}: ${text}`);
      for (const sentence of text.split(/[.!?](?:\s|$)/)) assert.ok(sentence.split(/\s+/).filter(Boolean).length <= 25, `${file}: ${sentence}`);
    }
  }
  assert.ok(seen > 20, `${seen} strings read`);
});
