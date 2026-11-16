// tools/siteParts.mjs: the bot's panel cut for the website. A part keeps only what the site uses, says where it came
// from on its first line, and imports the other parts as the game's code does; the sheet carries the kit.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
  importsOf,
  partsOf,
  cutPart,
  writeSiteParts,
  PART_HEAD,
  PANEL_ENTRY,
  PANEL_SHEET,
  ROOT,
} from '../../tools/siteParts.mjs';

test('SITEPARTS imports are read with the names they take: braced, renamed, over lines, a default and a namespace', () => {
  const source = [
    "import { a, b as c } from './one.js';",
    'import {\n  d,\n  e\n} from "../two.js";',
    "import f from './three.js';",
    "import * as g from './four.js';",
    "export { h } from './five.js';",
    "import { outside } from 'node:fs';",
  ].join('\n');
  assert.deepEqual(importsOf(source), [
    { from: './one.js', names: ['a', 'b'] },
    { from: '../two.js', names: ['d', 'e'] },
    { from: './three.js', names: ['default'] },
    { from: './four.js', names: ['*'] },
    { from: './five.js', names: ['h'] },
  ]);
});

test('SITEPARTS the parts are what the panel reaches, and nothing the game\'s own page alone needs', () => {
  const parts = partsOf();
  assert.ok(parts.includes(PANEL_ENTRY));
  for (const part of ['src/bot/messageLaw.js', 'src/bot/botModules.js', 'src/systems/pageQuery.js', 'src/systems/appStorage.js'])
    assert.ok(parts.includes(part), part);
  assert.ok(!parts.includes('src/panel/panelStart.js'), 'the game\'s entry stays the game\'s');
  for (const part of parts) assert.match(part, /^src\/(panel|bot|systems)\/[A-Za-z]+\.js$/, part);
});

test('SITEPARTS a cut keeps the names asked for and what they need, drops the rest and every comment', async () => {
  const one = await cutPart(join(ROOT, 'src/systems/pageQuery.js'), ['pageParam']);
  assert.equal(one.split('\n')[0], PART_HEAD);
  assert.match(one, /function pageParam\(/);
  assert.doesNotMatch(one.slice(PART_HEAD.length), /pageHas|\/\/|\/\*/, 'no other export, and no comment but the first line');
  assert.match(one, /export \{\n {2}pageParam\n\};\n$/);
  const law = await cutPart(join(ROOT, 'src/bot/botConfigLaw.js'), ['defaults']);
  assert.doesNotMatch(law, /function validate\(|^Object\.freeze\(/m, 'nor a frozen table nothing reads');
  const pictures = await cutPart(join(ROOT, 'src/panel/panelPictures.js'), ['picturesSection']);
  assert.match(pictures, /^import \{ element \} from "\.\/panelDom\.js";$/m, 'another part is imported as the game imports it');
});

test('SITEPARTS a site is given its parts with the names its own code and the other parts use; --check finds a change', async () => {
  const site = mkdtempSync(join(tmpdir(), 'siteparts-'));
  try {
    writeFileSync(join(site, 'package.json'), '{}');
    mkdirSync(join(site, 'src/site/pages'), { recursive: true });
    writeFileSync(join(site, 'src/site/pages/panelPage.js'), "import { startPanel } from '../../panel/panelMain.js';\nstartPanel();\n");
    writeFileSync(join(site, 'src/site/shell.js'), "import { appStorage, tabStorage } from '../systems/appStorage.js';\nimport { pageParam } from '../systems/pageQuery.js';\n");
    const first = await writeSiteParts(site);
    assert.deepEqual(first.differ, first.parts, 'every part is new');
    assert.ok(first.parts.includes(PANEL_SHEET));
    const read = (part) => readFileSync(join(site, part), 'utf8');
    assert.match(read(PANEL_ENTRY), /export \{\n {2}startPanel\n\};\n$/, 'the entry gives the site what it starts');
    assert.match(read('src/systems/pageQuery.js'), /export \{\n {2}pageHas,\n {2}pageParam\n\};/, 'the panel\'s own need is kept');
    assert.match(read('src/systems/appStorage.js'), /tabStorage/, 'and so is the site\'s');
    const sheet = read(PANEL_SHEET);
    assert.equal(sheet.split('\n')[0], `/* ${PART_HEAD.slice(3)} */`);
    assert.ok(sheet.includes(readFileSync(join(ROOT, PANEL_SHEET), 'utf8')), 'the game\'s sheet, whole');
    assert.match(sheet, /\.bot-panel > section::before \{/, 'the kit\'s fittings on the panel\'s windows');
    assert.deepEqual((await writeSiteParts(site, { check: true })).differ, []);
    writeFileSync(join(site, 'src/bot/messageLaw.js'), `${PART_HEAD}\nexport const edited = 1;\n`);
    assert.deepEqual((await writeSiteParts(site, { check: true })).differ, ['src/bot/messageLaw.js']);
  } finally {
    rmSync(site, { recursive: true, force: true });
  }
});
