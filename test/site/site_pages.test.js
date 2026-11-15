// The website's pages and the seam that builds them: every page is listed, filled whole, and linked only by name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import {
  SITE_PAGES,
  SITE_NAV,
  SITE_FOOT,
  SITE_LINKS,
  SITE_LIVE,
  DOWNLOADS,
  sitePage,
  sitePageOfPath,
  siteHref,
} from '../../src/site/siteMap.js';
import { SITE_WORDS, siteWord } from '../../src/site/words/siteWords.js';
import {
  transformSitePage,
  fillSiteKeys,
  siteInputs,
  siteTop,
  siteFoot,
  SITE_KIT_ROLES,
  SITE_CSS_HREF, STAFF_PANEL_DIR, STAFF_PANEL_INPUT } from '../../scripts/siteHtml.mjs';
import { SITE_WORD_ATTRS } from '../../src/site/siteText.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (path) => readFileSync(join(ROOT, path), 'utf8');
const pageHtml = (page) => read(`${page.dir}/index.html`);
const built = (page, opts) => transformSitePage(pageHtml(page), page, opts).html;

test('SITE every page is one folder deep, has its file, its entry and its words', () => {
  const dirs = new Set();
  for (const page of SITE_PAGES) {
    assert.match(page.dir, /^[a-z][a-z0-9-]*$/, page.id);
    assert.ok(!dirs.has(page.dir), `${page.dir} is listed once`);
    dirs.add(page.dir);
    assert.ok(existsSync(join(ROOT, page.dir, 'index.html')), `${page.dir}/index.html`);
    assert.ok(existsSync(join(ROOT, 'src/site/pages', page.entry)), `src/site/pages/${page.entry}`);
    assert.equal(typeof SITE_WORDS[page.id], 'function', `${page.id} has words`);
    assert.equal(sitePage(page.id), page);
    assert.equal(sitePageOfPath(`/${page.dir}/index.html`), page);
  }
  assert.equal(sitePageOfPath('/play/index.html'), null);
  assert.equal(sitePageOfPath('/index.html'), null);
  assert.equal(sitePageOfPath(`/${SITE_PAGES[0].dir}/deeper/index.html`), null);
});

test('SITE every page is a build input, and the build config takes the list whole', () => {
  // the game's tree holds the Staff Panel and builds it beside the site; the website's own repository has neither
  const game = existsSync(join(ROOT, 'server-account'));
  const inputs = siteInputs();
  assert.deepEqual(Object.values(inputs).sort(), [...SITE_PAGES.map((page) => `${page.dir}/index.html`), ...(game ? [`${STAFF_PANEL_DIR}/index.html`] : [])].sort(), 'the site\'s pages, and the Staff Panel beside them');
  assert.equal(inputs[STAFF_PANEL_INPUT], game ? 'staff/index.html' : undefined);
  const config = read('vite.config.js');
  assert.match(config, /\.\.\.siteInputs\(\),/);
  assert.match(config, game ? /landingHtml\(\), siteHtml\(\),/ : /plugins: \[siteHtml\(\)\]/);
  const tracked = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', '*/index.html'], { cwd: ROOT, encoding: 'utf8' });
  for (const page of SITE_PAGES) assert.ok(tracked.split('\n').includes(`${page.dir}/index.html`), `${page.dir} is in the tree`);
});

test('SITE a built page has every key filled, a title, a description, its menus and its entry', () => {
  for (const page of SITE_PAGES) {
    const html = built(page, { sha: 'abc1234' });
    assert.doesNotMatch(html, /<!--site:/, `${page.dir}: a marker is left`);
    assert.doesNotMatch(html, /\sdata-t="[^"]*"[^>]*><\//, `${page.dir}: an element was left without its words`);
    assert.match(html, /<title data-t="[a-z]+\.title">[^<]+<\/title>/, `${page.dir}: title`);
    assert.match(html, /<meta name="description"[^>]* content="[^"]{40,}"/, `${page.dir}: description`);
    assert.match(html, new RegExp(`<body data-page="${page.id}">`), `${page.dir}: the body names its page`);
    assert.match(html, new RegExp(`<script type="module" src="\\.\\./src/site/pages/${page.entry.replace('.', '\\.')}"></script>`));
    assert.match(html, /<header class="bar" id="bar">/);
    assert.match(html, /<footer class="foot">/);
    assert.match(html, /abc1234/, `${page.dir}: the build is named at the foot`);
    assert.equal((html.match(/<main\b/g) ?? []).length, 1, `${page.dir}: one main`);
    assert.equal((html.match(/<h1\b/g) ?? []).length, 1, `${page.dir}: one h1`);
    assert.match(html, /<main id="main">/, `${page.dir}: the skip link's target`);
  }
});

test('SITE a page links only by name: no address of its own, and every name leads somewhere', () => {
  for (const page of SITE_PAGES) {
    const source = pageHtml(page);
    for (const [tag] of source.matchAll(/<a\b[^>]*>/g)) {
      if (/\shref="#/.test(tag)) continue;
      assert.doesNotMatch(tag, /\shref=/, `${page.dir}: ${tag} spells an address - name it with data-to`);
      assert.match(tag, /\sdata-(to|dl)="/, `${page.dir}: ${tag} leads nowhere`);
    }
    for (const [, id] of source.matchAll(/\shref="#([^"]+)"/g)) assert.match(source, new RegExp(`\\sid="${id}"`), `${page.dir}: #${id}`);
    assert.doesNotMatch(source, /https?:\/\//, `${page.dir}: an outside address belongs in siteMap.js`);
    const html = built(page);
    for (const [, href] of html.matchAll(/<a\b[^>]*\shref="([^"]*)"/g))
      assert.match(href, /^(\.\.\/[a-z0-9-]+\/(#[a-z-]+)?|#[a-z-]+|https:\/\/)/, `${page.dir}: ${href}`);
    for (const [tag] of html.matchAll(/<a\b[^>]*\shref="https:[^>]*>/g)) assert.match(tag, /\srel="noopener"/, tag);
  }
});

test('SITE the menus name real places, and the bar marks the page being read', () => {
  for (const id of SITE_NAV) assert.ok(sitePage(id), `nav: ${id}`);
  for (const column of SITE_FOOT) for (const item of column.items) assert.ok(siteHref(item.to), `foot: ${item.to}`);
  assert.deepEqual(siteHref('play'), { href: '../play/', outside: false });
  assert.deepEqual(siteHref('terms'), { href: '../terms/', outside: false });
  assert.deepEqual(siteHref('discord'), { href: SITE_LINKS.discord, outside: true });
  assert.equal(siteHref('nowhere'), null);
  for (const address of [...Object.values(SITE_LINKS), ...Object.values(DOWNLOADS)]) assert.match(address, /^https:\/\//);
  const game = sitePage('game');
  const top = fillSiteKeys(siteTop(game));
  assert.equal((top.match(/aria-current="page"/g) ?? []).length, 1);
  assert.match(top, /<a data-to="game"[^>]*aria-current="page"[^>]*>The Game<\/a>/);
  assert.match(fillSiteKeys(siteFoot('')), /Not affiliated with or endorsed by Bethesda or ZeniMax/);
  assert.doesNotMatch(fillSiteKeys(siteFoot('')), /foot-build/, 'no build line without a stamp');
});

test('SITE while the site is not live every page asks not to be listed; live, none does', () => {
  assert.equal(SITE_LIVE, false);
  const page = SITE_PAGES[0];
  const robots = (opts) => transformSitePage(pageHtml(page), page, opts).tags.filter((tag) => tag.tag === 'meta' && tag.attrs.name === 'robots');
  assert.deepEqual(robots({ live: false }).map((tag) => tag.attrs.content), ['noindex, nofollow']);
  assert.deepEqual(robots({ live: true }), []);
});

test('SITE a page takes the game\'s look: the skin\'s tokens first, the site\'s sheet, then the kit on the site\'s roles', () => {
  const page = SITE_PAGES[0];
  const { tags } = transformSitePage(pageHtml(page), page);
  const ids = tags.map((tag) => tag.attrs.id ?? tag.attrs.href ?? tag.attrs.name);
  assert.equal(tags[0].attrs.id, 'enhanced-tokens');
  assert.equal(tags[0].injectTo, 'head-prepend');
  assert.ok(ids.indexOf(SITE_CSS_HREF) < ids.indexOf('site-kit'), 'the kit wins by order');
  const kit = tags.find((tag) => tag.attrs.id === 'site-kit').children;
  for (const selectors of Object.values(SITE_KIT_ROLES)) for (const selector of selectors) assert.ok(kit.includes(selector), selector);
  const sheet = read('src/site/site.css');
  for (const selector of ['.win', '.win > .win-head', '.panel', '.btn', '.well']) assert.ok(sheet.includes(`${selector} {`), `${selector} has its edge and room`);
});

test('SITE the seam refuses a key it cannot fill', () => {
  assert.throws(() => fillSiteKeys('<p data-t="home.nothing"></p>'), /no words for "home\.nothing"/);
  assert.throws(() => fillSiteKeys('<p data-t="home.play">already</p>'), /not empty/);
  assert.throws(() => fillSiteKeys('<p data-t="home.play"><b></b></p>'), /not empty/);
  assert.throws(() => fillSiteKeys('<a data-to="nowhere" data-t="home.play"></a>'), /nowhere to send/);
  assert.throws(() => fillSiteKeys('<a data-dl="amiga" data-t="home.play"></a>'), /no download named/);
  assert.throws(() => fillSiteKeys('<a data-t-href="home.play"></a>'), /cannot go into the attribute "href"/);
  assert.throws(() => transformSitePage('<html><body></body></html>', SITE_PAGES[0]), /no <!--site:top-->/);
  assert.throws(() => transformSitePage('<html><body><!--site:top--><!--site:foot--></body></html>', SITE_PAGES[0]), /its one script must be/);
  assert.throws(() => transformSitePage(`<html><body><!--site:top--><!--site:foot--><script type="module" src="../src/site/pages/${SITE_PAGES[0].entry}"></script><script>alert(1)</script></body></html>`, SITE_PAGES[0]), /its one script must be/);
  assert.equal(fillSiteKeys('<p data-t="home.play"></p>'), '<p data-t="home.play">Play now</p>');
  assert.equal(fillSiteKeys('<img data-t-alt="shell.brand" alt="" />'), '<img data-t-alt="shell.brand" alt="DFO Online" />');
  assert.equal(fillSiteKeys('<a data-to="guide#saves" data-t="home.guide"></a>'), '<a data-to="guide#saves" data-t="home.guide" href="../guide/#saves">Read the full guide</a>');
  assert.ok(SITE_WORD_ATTRS.includes('content') && SITE_WORD_ATTRS.includes('aria-label'));
});

test('SITE a word\'s name is its catalog key\'s last part, under its page', () => {
  for (const [page, words] of Object.entries(SITE_WORDS)) {
    const source = read(`src/site/words/${page === 'shell' ? 'shellWords' : `${page}PageWords`}.js`);
    const named = [...source.matchAll(/^\s{2}([A-Za-z0-9]+): t\(\s*'site\.([a-z]+)\.([A-Za-z0-9]+)'/gm)];
    assert.equal(named.length, Object.keys(words()).length, `${page}: every word is one t() on its own line`);
    for (const [, name, inPage, last] of named) {
      assert.equal(inPage, page, `${page}.${name} is keyed under its page`);
      assert.equal(last, name, `${page}.${name} is keyed by its name`);
    }
    for (const [name, text] of Object.entries(words())) assert.ok(typeof text === 'string' && text.trim(), `${page}.${name}`);
  }
  assert.equal(siteWord('home.play'), 'Play now');
  assert.equal(siteWord('home.nothing'), null);
  assert.equal(siteWord('nowhere.play'), null);
});

test('SITE every word a page defines is read by some page, and a page reads only the words its entry loads', () => {
  const used = new Set();
  const sources = [...SITE_PAGES.map((page) => [page.id, pageHtml(page), page]), ['shell', siteTop(SITE_PAGES[0]) + siteFoot('x'), null]];
  for (const [id, source, page] of sources) {
    // a page that is all words loads every page's; any other loads its own and the ones it names in `reads`
    const loads = page?.entry === 'plainPage.js' ? Object.keys(SITE_WORDS) : [id, 'shell', ...(page?.reads ?? [])];
    const entry = page && page.entry !== 'plainPage.js' ? read(`src/site/pages/${page.entry}`) : '';
    for (const other of page?.reads ?? []) {
      if (page.entry === 'plainPage.js') continue;
      assert.match(entry, new RegExp(`\\b${other}: \\w+Words\\b`), `${id}'s entry loads the words of ${other}`);
    }
    for (const [, ref] of source.matchAll(/\sdata-t(?:-[a-z-]+)?="([^"]*)"/g)) {
      assert.ok(loads.includes(ref.split('.')[0]), `${id} reads ${ref}`);
      used.add(ref);
    }
  }
  const scripts = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', 'src/site'], { cwd: ROOT, encoding: 'utf8' })
    .split('\n').filter((path) => path.endsWith('.js') && !path.includes('/words/')).map(read).join('\n');
  for (const [page, words] of Object.entries(SITE_WORDS)) {
    for (const name of Object.keys(words())) {
      const inScript = new RegExp(`\\b(?:words|said|${page})\\.${name}\\b`).test(scripts);
      assert.ok(used.has(`${page}.${name}`) || inScript, `${page}.${name} is read nowhere`);
    }
  }
});

test('SITE a browser\'s list of elements is not an array: no page script maps or filters one without spreading it', () => {
  // a browser answers querySelectorAll with a NodeList and children with an HTMLCollection; neither has map or filter
  const scripts = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', 'src/site', 'staff/app', 'account/push-sw.js'], { cwd: ROOT, encoding: 'utf8' }).split('\n').filter((file) => file.endsWith('.js'));
  assert.ok(scripts.length > 40, `${scripts.length} scripts read`);
  for (const file of scripts) {
    const found = read(file).match(/(querySelectorAll\([^)]*\)|\.children|\.childNodes)\.(map|filter|some|find|every|reduce|slice|at|flatMap)\(/g);
    assert.equal(found, null, `${file}: ${found?.[0]} - spread it first`);
  }
});
