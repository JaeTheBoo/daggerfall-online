// The website's own repository, as tools/siteRepo.mjs writes it: the site's files, the repository's own, and of the
// game only the parts the site reads. Each part answers as the game answers, and the tree stands, builds and passes
// its tests with nothing of this one beside it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync, existsSync, statSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { pathToFileURL } from 'node:url';
import { isDeepStrictEqual } from 'node:util';
import {
  ROOT, SITE_REPO_PARTS, SITE_SKIN_FILE, GAME_PART_HEAD, GAME_SHEET_HEAD, isGamePart, isGameSheet, mayCarry, plainCode, siteRepoCopies, siteRepoOwnParts, siteRepoSkin,
  siteRepoGameParts, siteRepoGameSheets,
  siteRepoLocale, siteRepoLocaleRefreshed, gameSaidKeys, writeSiteRepo, refreshSiteRepo,
} from '../../tools/siteRepo.mjs';
import { SITE_SKIN, SITE_KIT_ROLES } from '../../scripts/siteSkin.mjs';
import { siteLocaleTable } from '../../scripts/siteHtml.mjs';
import { SITE_LOCALES } from '../../src/site/siteLocales.js';
import { parseStringTableCsv } from '../../src/systems/textManager.js';
import { worldClock, clockHeadlines } from '../../src/site/siteClock.js';
import { worldChartSvg } from '../../src/site/worldChart.js';

/** The parts of the game the website's repository carries. A part joins this list by a change that names it. */
const GAME_PARTS = Object.freeze([
  'src/bot/antiraidShape.js', 'src/bot/automodShape.js', 'src/bot/botAccessLaw.js', 'src/bot/botConfigLaw.js', 'src/bot/botModules.js', 'src/bot/communityShape.js',
  'src/bot/engagementShape.js', 'src/bot/logsShape.js', 'src/bot/messageJson.js', 'src/bot/messageLaw.js', 'src/bot/moderationShape.js',
  'src/net/admitProof.js', 'src/net/armoryLaw.js', 'src/net/effectLaw.js', 'src/net/frontLaw.js', 'src/net/gate/gateLaw.js', 'src/net/handleShape.js',
  'src/net/ketch/ketchLaw.js', 'src/net/kingdomLaw.js', 'src/net/legalLaw.js', 'src/net/serpent/serpentLaw.js', 'src/net/shopLaw.js', 'src/net/sitePaths.js',
  'src/net/siteRefusals.js', 'src/net/townSeatLaw.js', 'src/net/wire.js', 'src/panel/panelApi.js', 'src/panel/panelComposerTools.js', 'src/panel/panelDom.js',
  'src/panel/panelForm.js', 'src/panel/panelMain.js', 'src/panel/panelMessage.js', 'src/panel/panelParts.js', 'src/panel/panelPictures.js', 'src/panel/panelPreview.js',
  'src/panel/panelTemplates.js', 'src/systems/appStorage.js', 'src/systems/localeCatalog.js', 'src/systems/pageQuery.js',
  'src/systems/textManager.js', 'src/ui/menu/menuGlyphs.js', 'src/world/ethericSea.js', 'src/world/tamriel/tamrielFrame.js', 'src/world/tamriel/tamrielGeography.js',
  'src/world/tamriel/tamrielRelief.js', 'src/world/tamriel/tamrielReliefData.js',
]);

const filesOf = (folder) =>
  readdirSync(folder, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(folder, join(entry.parentPath, entry.name)).split(sep).join('/'))
    .filter((file) => !file.startsWith('.git/') && !file.startsWith('node_modules/') && !file.startsWith('dist/'))
    .sort();
const marksOf = (folder) => Object.fromEntries(filesOf(folder).map((file) => [file, createHash('sha256').update(readFileSync(join(folder, file))).digest('hex')]));

/** One tree for the whole file: writing it cuts the game once. */
let made = null;
async function tree(t) {
  if (!made) {
    const folder = mkdtempSync(join(tmpdir(), 'site-repo-'));
    made = { folder, files: await writeSiteRepo(folder) };
  }
  t.after(() => {});
  return made;
}
test.after(() => {
  if (made) rmSync(made.folder, { recursive: true, force: true });
});

test('SITE-REPO the tree holds the site\'s files, the repository\'s own, and of the game only the parts named here', async (t) => {
  const { folder, files } = await tree(t);
  assert.deepEqual(files, filesOf(folder));
  assert.deepEqual(files.filter(isGamePart), [...GAME_PARTS], 'a part of the game reaches the public repository only by being named in this list');
  assert.deepEqual(files.filter(isGameSheet), ['src/panel/panel.css'], 'the Discord bot\'s page links the panel\'s sheet, and it alone');
  const copies = siteRepoCopies();
  const own = siteRepoOwnParts();
  for (const file of files) {
    const bytes = readFileSync(join(folder, file));
    if (copies.includes(file)) assert.ok(bytes.equals(readFileSync(join(ROOT, file))), `${file} is the file as it is here`);
    else if (own.has(file)) assert.ok(bytes.equals(own.get(file)), `${file} is the repository's own`);
    else assert.ok(isGamePart(file) || isGameSheet(file) || file === SITE_SKIN_FILE || /^locales\/[\w-]+\/Port_Strings\.csv$/.test(file), `${file} has no place in the tree`);
  }
  for (const file of copies) assert.ok(files.includes(file), `${file} is copied`);
  // nothing of the service, the panel, the game's own pages or the internal notes
  for (const file of files) assert.equal(/^(server|server-account|staff|bible|tools|play|terms|privacy|app|public|vendor|\.claude)\/|CLAUDE\.md$/.test(file), false, file);
  assert.deepEqual([...own.keys()].sort(), ['.github/workflows/verify.yml', '.gitignore', 'HOSTING.md', 'README.md', 'package-lock.json', 'package.json', 'test/site_repo.test.js', 'vercel.json', 'vite.config.js']);
  assert.deepEqual(readdirSync(join(ROOT, SITE_REPO_PARTS)).sort(), ['HOSTING.md', 'README.md', 'gitignore', 'package-lock.json', 'package.json', 'site_repo_test.js', 'vercel.json', 'verify.yml', 'vite.config.js'],
    'kept here under names that start no workflow, hide no file and join no test run of this repository');
  assert.equal(isGamePart('src/site/siteMap.js'), false);
  assert.equal(isGamePart('src/assets/branding/dfo-emblem.png'), false);
  assert.equal(isGamePart('src/net/wire.js'), true);
});

test('SITE-REPO a part of the game carries its head, no comment, and no word of what it is not read for', async (t) => {
  const { folder, files } = await tree(t);
  for (const file of files.filter(isGamePart)) {
    const code = readFileSync(join(folder, file), 'utf8');
    assert.ok(code.startsWith(GAME_PART_HEAD), `${file} says where it is from`);
    assert.equal(/^\s*\/\/|\/\*/m.test(code.slice(GAME_PART_HEAD.length)), false, `${file} carries no comment`);
  }
  for (const file of files.filter(isGameSheet)) {
    const sheet = readFileSync(join(folder, file), 'utf8');
    assert.ok(sheet.startsWith(GAME_SHEET_HEAD), `${file} says where it is from`);
    assert.equal(sheet.slice(GAME_SHEET_HEAD.length), readFileSync(join(ROOT, file), 'utf8'), `${file} is the game's sheet whole`);
  }
  const whole = files.filter((file) => /\.(m?js|json|md|html|css|yml|csv)$/.test(file)).map((file) => readFileSync(join(folder, file), 'utf8')).join('\n');
  for (const word of ['lootLevelGate', 'staffTeleport', 'identityToken', 'D1Database', 'DISCORD_BOT_TOKEN']) assert.equal(whole.includes(word), false, `${word} is not in the tree`);
  // the wire's part is the shared clock's few lines, of the megabyte the game's own file is
  const wire = readFileSync(join(folder, 'src/net/wire.js'), 'utf8');
  assert.ok(wire.length < 2000, `${wire.length} bytes`);
  assert.match(wire, /wallMsForClassicMinutes/);
  assert.ok(statSync(join(ROOT, 'src/net/wire.js')).size > 500_000);
  assert.equal(plainCode('// a note\nexport const one = 1; /* aside */\n/** told */\nexport const two = () => one + 1;\n').includes('note'), false);
  assert.match(plainCode('export const kept = /* @__PURE__ */ new Map();'), /^const kept = new Map\(\);/);
});

test('SITE-REPO each part answers as the game answers: its constants, the clock, the chart, the words', async (t) => {
  const { folder, files } = await tree(t);
  const there = (file) => import(pathToFileURL(join(folder, file)).href);
  const here = (file) => import(pathToFileURL(join(ROOT, file)).href);
  let compared = 0;
  for (const file of files.filter(isGamePart)) {
    const [part, whole] = await Promise.all([there(file), here(file)]);
    for (const [name, value] of Object.entries(part)) {
      assert.ok(name in whole, `${file}: ${name} is the game's own export`);
      if (typeof value === 'function') continue;
      assert.ok(isDeepStrictEqual(JSON.parse(JSON.stringify(value) ?? 'null'), JSON.parse(JSON.stringify(whole[name]) ?? 'null')), `${file}: ${name} is what the game holds`);
      compared += 1;
    }
  }
  assert.ok(compared > 40, `${compared} constants compared`);
  // the clock: the site's own module over the parts, against the site's module over the game, an instant every 97 minutes
  const clock = await there('src/site/siteClock.js');
  const from = Date.UTC(2026, 10, 1);
  for (let step = 0; step < 900; step++) {
    const now = from + step * 97 * 60_000;
    assert.deepEqual(clock.worldClock(now), worldClock(now), `the clock at ${new Date(now).toISOString()}`);
    assert.deepEqual(clock.clockHeadlines(now), clockHeadlines(now));
  }
  const chart = await there('src/site/worldChart.js');
  assert.equal(chart.worldChartSvg('x.png'), worldChartSvg('x.png'));
  const text = await there('src/systems/textManager.js');
  const csv = 'Key,Value\nsite.a,"One ""two"", three"\nsite.b,"{n, plural, one {# day} other {# days}}"\n';
  assert.deepEqual(text.parseStringTableCsv(csv), parseStringTableCsv(csv));
  const wire = await Promise.all([there('src/net/wire.js'), here('src/net/wire.js')]);
  for (const minutes of [0, 523530, 600000.5, 9e6]) assert.equal(wire[0].wallMsForClassicMinutes(minutes), wire[1].wallMsForClassicMinutes(minutes));
  const shape = await Promise.all([there('src/net/handleShape.js'), here('src/net/handleShape.js')]);
  for (const name of ['Nystul', 'a@b.example', 'x', 'Name With Space', 'Ünï'])
    assert.deepEqual([shape[0].HANDLE_RE.test(name), shape[0].handleLooksLikeEmail(name)], [shape[1].HANDLE_RE.test(name), shape[1].handleLooksLikeEmail(name)], name);
  const query = await Promise.all([there('src/systems/pageQuery.js'), here('src/systems/pageQuery.js')]);
  for (const search of ['?lang=de&x=1', '', '?discord=signed'])
    assert.deepEqual([query[0].pageParam('lang', search), query[0].pageParam('discord', search)], [query[1].pageParam('lang', search), query[1].pageParam('discord', search)]);
  const catalog = await Promise.all([there('src/systems/localeCatalog.js'), here('src/systems/localeCatalog.js')]);
  for (const langs of [['de-AT', 'en'], ['pt-PT'], ['xx'], []]) assert.deepEqual(catalog[0].localeForBrowser(langs), catalog[1].localeForBrowser(langs));
});

test('SITE-REPO the skin and the languages there are the ones here', async (t) => {
  const { folder } = await tree(t);
  const skin = await import(pathToFileURL(join(folder, SITE_SKIN_FILE)).href);
  assert.deepEqual({ ...skin.SITE_SKIN }, { ...SITE_SKIN });
  assert.deepEqual(JSON.parse(JSON.stringify(skin.SITE_KIT_ROLES)), JSON.parse(JSON.stringify(SITE_KIT_ROLES)));
  assert.ok(Object.values(SITE_SKIN).every((part) => typeof part === 'string' && part.length > 20));
  assert.equal(/import /.test(siteRepoSkin()), false, 'the skin there imports nothing: it is the strings alone');
  const kept = [process.env.VERCEL_GIT_COMMIT_SHA, process.env.GITHUB_SHA];
  t.after(() => {
    for (const [name, value] of [['VERCEL_GIT_COMMIT_SHA', kept[0]], ['GITHUB_SHA', kept[1]]]) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
  });
  delete process.env.VERCEL_GIT_COMMIT_SHA;
  delete process.env.GITHUB_SHA;
  assert.equal(skin.siteBuildSha(), '');
  process.env.GITHUB_SHA = '0123456789abcdef0123';
  assert.equal(skin.siteBuildSha(), '0123456789ab');
  process.env.VERCEL_GIT_COMMIT_SHA = 'fedcba9876543210ffff';
  assert.equal(skin.siteBuildSha(), 'fedcba987654', 'the host\'s word for the commit comes first');
  for (const code of SITE_LOCALES) {
    const mine = readFileSync(join(ROOT, `locales/${code}/Port_Strings.csv`), 'utf8');
    const theirs = readFileSync(join(folder, `locales/${code}/Port_Strings.csv`), 'utf8');
    assert.deepEqual(Object.fromEntries(parseStringTableCsv(theirs)), siteLocaleTable(mine), `${code}: the site's rows, and no other`);
    assert.ok(theirs.length < mine.length / 4, `${code}: a small part of the game's table`);
  }
  assert.equal(siteRepoLocale('Key,Value\nsite.a,"A"\ngame.b,"B"\naccount.refusal.c,"C"\n'), 'Key,Value\nsite.a,"A"\naccount.refusal.c,"C"\n');
});

test('SITE-REPO the tree stands alone: every import ends inside it, and it asks for one package', async (t) => {
  const { folder, files } = await tree(t);
  const asked = new Set();
  for (const file of files.filter((name) => /\.m?js$/.test(name))) {
    const code = readFileSync(join(folder, file), 'utf8');
    for (const [, spec] of code.matchAll(/(?:^|[\s;])(?:import|export)\s[^'"`;]*?from\s*['"]([^'"]+)['"]|import\(\s*['"]([^'"]+)['"]\s*\)/gm)) {
      if (!spec) continue;
      if (!spec.startsWith('.')) {
        asked.add(spec.startsWith('node:') ? 'node:' : spec);
        continue;
      }
      const to = resolve(dirname(join(folder, file)), spec);
      assert.ok(to.startsWith(folder + sep) && existsSync(to), `${file} imports ${spec}, which is not in the tree`);
    }
  }
  assert.deepEqual([...asked].sort(), ['node:', 'vite']);
  const pack = JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8'));
  assert.deepEqual([Object.keys(pack.dependencies ?? {}), Object.keys(pack.devDependencies)], [[], ['vite']]);
  assert.equal(pack.devDependencies.vite, JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8')).devDependencies.vite, 'the build tool this repository builds with');
  assert.equal(pack.license, 'MIT');
  assert.ok(readFileSync(join(folder, 'LICENSE'), 'utf8').startsWith('MIT License'));
  // what the two documents say of this repository is what a reader outside may read
  for (const file of ['README.md', 'HOSTING.md']) {
    const said = readFileSync(join(folder, file), 'utf8');
    assert.equal(/[\w.+-]+@[\w-]+\.[\w.]+|workers\.dev|CLAUDE|bible\//.test(said), false, `${file} names no person, service address or internal note`);
    for (const line of said.split('\n')) assert.ok(line.length <= 120 || line.startsWith('|') || line.startsWith('http'), `${file}: a line of ${line.length}`);
  }
});

test('SITE-REPO the tree passes its own tests and builds, with nothing of this repository beside it', async (t) => {
  const { folder } = await tree(t);
  // a test run started from inside a test run reports to its parent and prints nothing, unless it is told it has none
  const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => name !== 'NODE_TEST_CONTEXT'));
  const run = (command, args) => spawnSync(command, args, { cwd: folder, encoding: 'utf8', timeout: 400_000, env });
  assert.equal(run('git', ['init', '-q', '.']).status, 0);
  assert.equal(run('git', ['add', '-A', '.']).status, 0);
  symlinkSync(join(ROOT, 'node_modules'), join(folder, 'node_modules'), 'dir');
  const tests = run(process.execPath, ['--test', 'test/site_repo.test.js', 'test/site/site_art.test.js', 'test/site/site_pages.test.js']);
  assert.equal(tests.status, 0, tests.stdout.split('\n').filter((line) => /^not ok|^# fail/.test(line)).join('\n'));
  assert.match(tests.stdout, /# fail 0/);
  assert.match(tests.stdout, /# pass 2[0-9]/);
  const build = run(process.execPath, [join(ROOT, 'node_modules/vite/bin/vite.js'), 'build']);
  assert.equal(build.status, 0, build.stderr.slice(-600));
  for (const page of ['home', 'account', 'world', 'character']) assert.ok(existsSync(join(folder, 'dist', page, 'index.html')), `${page} is built`);
  assert.ok(existsSync(join(folder, 'dist/site-art/logo-bar.png')) && existsSync(join(folder, 'dist/site-locale/de.json')) && existsSync(join(folder, 'dist/account/push-sw.js')));
  // the game's own file is a megabyte; cut to what the site reads, every script of the site together is far under it
  const scripts = readdirSync(join(folder, 'dist/assets')).filter((name) => name.endsWith('.js')).reduce((sum, name) => sum + statSync(join(folder, 'dist/assets', name)).size, 0);
  assert.ok(scripts < 400_000, `${scripts} bytes of script`);
});

test('SITE-REPO a refresh writes the game\'s parts again and leaves the site\'s files as they are there', async (t) => {
  const { folder } = await tree(t);
  const fresh = mkdtempSync(join(tmpdir(), 'site-repo-'));
  t.after(() => rmSync(fresh, { recursive: true, force: true }));
  await writeSiteRepo(fresh);
  const before = marksOf(fresh);
  assert.deepEqual(before, Object.fromEntries(Object.entries(marksOf(folder)).filter(([file]) => file in before)), 'written twice, the tree is the same');
  await refreshSiteRepo(fresh);
  assert.deepEqual(marksOf(fresh), before, 'a refresh of a tree just written changes nothing');
  await assert.rejects(writeSiteRepo(fresh), /is not empty/, 'the whole tree is written into an empty folder alone');

  // there: a file of the site's own is changed, a part is left that nothing reads any more, and German rows are changed
  const clock = join(fresh, 'src/site/siteClock.js');
  const changed = `${readFileSync(clock, 'utf8')}\n// a line of their own\n`;
  writeFileSync(clock, changed);
  writeFileSync(join(fresh, 'src/net/onceRead.js'), `${GAME_PART_HEAD}export const once = 1;\n`);
  const german = join(fresh, 'locales/de/Port_Strings.csv');
  const rows = parseStringTableCsv(readFileSync(german, 'utf8'));
  const ownRow = rows.find(([key]) => key === 'site.home.title');
  const gameRow = rows.find(([key]) => key === 'account.refusal.notMuted');
  const saidRow = rows.find(([key]) => key === 'site.account.appealLong');
  assert.ok(ownRow && gameRow && saidRow);
  writeFileSync(german, readFileSync(german, 'utf8').replace(`"${ownRow[1]}"`, '"Geändert"').replace(`"${gameRow[1]}"`, '"Falsch"').replace(`"${saidRow[1]}"`, '"Auch falsch"'));
  const touched = await refreshSiteRepo(fresh);
  assert.equal(existsSync(join(fresh, 'src/net/onceRead.js')), false, 'a part nothing reads any more is taken out');
  assert.ok(touched.includes('src/net/onceRead.js'));
  assert.equal(existsSync(join(fresh, 'src/net/ketch/ketchLaw.js')), true, 'and a part that is read stays');
  assert.equal(readFileSync(clock, 'utf8'), changed, 'the site\'s own file is left as it is there');
  const after = Object.fromEntries(parseStringTableCsv(readFileSync(german, 'utf8')));
  assert.equal(after['site.home.title'], 'Geändert', 'a row of the site\'s own words is theirs');
  assert.equal(after['account.refusal.notMuted'], gameRow[1], 'a row of the game\'s refusals is put back');
  assert.equal(after['site.account.appealLong'], saidRow[1], 'and so is a row for a sentence one of the game\'s parts says');
  assert.deepEqual(Object.keys(after), Object.keys(after).slice().sort(), 'the rows are in order');

  // a file of their own standing where a part would is never written over or taken out
  writeFileSync(join(fresh, 'src/net/theirs.js'), 'export const theirs = 1;\n');
  await assert.rejects(refreshSiteRepo(fresh), /stands where a part of the game would/);
  assert.equal(readFileSync(join(fresh, 'src/net/theirs.js'), 'utf8'), 'export const theirs = 1;\n');

  const said = gameSaidKeys(new Map([['x.js', 't("site.a", "A"); t(\'game.b\', "B")']]));
  assert.deepEqual([...said].sort(), ['game.b', 'site.a']);
  assert.equal(
    siteRepoLocaleRefreshed('Key,Value\nsite.a,"theirs"\nsite.z,"kept"\naccount.refusal.x,"theirs"\nother.q,"dropped"\n', 'Key,Value\nsite.a,"ours"\nsite.z,"ours"\naccount.refusal.x,"ours"\n', said),
    'Key,Value\naccount.refusal.x,"ours"\nsite.a,"ours"\nsite.z,"kept"\n',
  );
});

test('SITE-REPO a public tree carries only the parts named for it: never the loot gate, never a path out of src/, never a file git does not hold', async () => {
  for (const part of GAME_PARTS) assert.ok(mayCarry(part), part);
  for (const out of ['src/systems/loot/lootLevelGate.js', 'src/systems/combat.js', 'src/panel/../systems/loot/lootLevelGate.js', 'src/net/../../server-bot/x.js'])
    assert.equal(mayCarry(out), false, out);
  assert.equal(isGameSheet('src/panel/../../../etc/x.css'), false);
  const tree = mkdtempSync(join(tmpdir(), 'site-repo-reach-'));
  try {
    const pages = join(tree, 'src', 'site', 'pages');
    (await import('node:fs')).mkdirSync(pages, { recursive: true });
    writeFileSync(join(pages, 'gate.js'), "import { RARE_GATE } from '../../systems/loot/lootLevelGate.js';\nconsole.log(RARE_GATE);\n");
    await assert.rejects(siteRepoGameParts(tree), /not among the parts it may carry/);
    writeFileSync(join(pages, 'gate.js'), '');
    (await import('node:fs')).mkdirSync(join(tree, 'peek'), { recursive: true });
    writeFileSync(join(tree, 'peek', 'index.html'), '<link rel="stylesheet" href="../src/panel/../../../outside.css">');
    assert.throws(() => siteRepoGameSheets(tree), /not a sheet of the game the site may carry/);
  } finally {
    rmSync(tree, { recursive: true, force: true });
  }
  const untracked = join(ROOT, 'src', 'site', `untracked-${process.pid}.js`);
  writeFileSync(untracked, '// a draft nobody added\n');
  try {
    assert.ok(!siteRepoCopies().some((file) => file.includes(`untracked-${process.pid}`)), 'a file git does not hold is not copied');
  } finally {
    rmSync(untracked, { force: true });
  }
});
