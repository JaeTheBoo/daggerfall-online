// The Discord bot's page: the site's shell around the game's panel. Its parts are whole, its policy is wider only in
// the pictures it may show, and the panel signs in and comes back to this page, not the game's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { SITE_PAGES, SITE_FOOT, sitePage } from '../../src/site/siteMap.js';
import { transformSitePage, sitePolicy, SITE_CONTENT_POLICY } from '../../scripts/siteHtml.mjs';
import { siteDocument } from '../siteDom.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (path) => readFileSync(join(ROOT, path), 'utf8');
const tracked = (...paths) => execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', '--', ...paths], { cwd: ROOT, encoding: 'utf8' }).split('\n').filter(Boolean);
const page = sitePage('panel');
const BOT = 'https://daggerfall-bot.mackcothran.workers.dev';

test('PANEL the bot\'s page is a site page, in the foot, and the one page that shows pictures from anywhere', () => {
  assert.deepEqual(page, { id: 'panel', dir: 'panel', entry: 'panelPage.js', pictures: 'https' });
  assert.deepEqual(SITE_PAGES.filter((each) => each.pictures).map((each) => each.id), ['panel']);
  assert.ok(SITE_FOOT.some((column) => column.items.some((item) => item.to === 'panel')), 'the foot links the page');
  const built = transformSitePage(read('panel/index.html'), page, { sha: 'abc1234' }).html;
  assert.match(built, /<link rel="stylesheet" href="\.\.\/src\/panel\/panel\.css" \/>/, 'the panel\'s own sheet');
  // the panel is no live region: each page's status line is one, so a screen reader hears what changed and no more
  assert.match(built, /<main id="main">[\s\S]*<div class="bot-panel" id="app" tabindex="-1">[\s\S]*<\/main>/);
  assert.match(built, /<meta name="referrer" content="no-referrer" \/>/, 'a picture\'s host is not told the page');
});

test('PANEL the policy is the site\'s but for pictures: scripts stay the page\'s own, and a build never reaches this machine', () => {
  const policy = sitePolicy(page);
  const part = (text, name) => text.split('; ').find((one) => one.startsWith(`${name} `));
  assert.equal(part(policy, 'img-src'), "img-src 'self' data: blob: https:");
  for (const name of ['default-src', 'script-src', 'style-src', 'font-src', 'connect-src', 'object-src', 'base-uri', 'form-action'])
    assert.equal(part(policy, name), part(SITE_CONTENT_POLICY, name), name);
  assert.doesNotMatch(policy, /localhost|127\.0\.0\.1|http:/);
  const dev = sitePolicy(page, { dev: true });
  assert.equal(part(dev, 'connect-src'), "connect-src 'self' https: wss: http://localhost:* http://127.0.0.1:*");
  assert.equal(part(dev, 'img-src'), "img-src 'self' data: blob: https: http://localhost:* http://127.0.0.1:*");
  assert.equal(part(dev, 'script-src'), "script-src 'self'");
  assert.equal(sitePolicy(sitePage('home')), SITE_CONTENT_POLICY);
});

test('PANEL every import among the game\'s parts finds its file, and the name it takes is exported there', () => {
  const files = [...tracked('src/panel', 'src/bot').filter((file) => file.endsWith('.js')), 'src/site/pages/panelPage.js'];
  assert.ok(files.length >= 20, `${files.length} files`);
  for (const file of files) {
    for (const [, names, from] of read(file).matchAll(/\bimport\s*\{([^}]*)\}\s*from\s*["'](\.{1,2}\/[^"']+)["']/g)) {
      const target = join(dirname(file), from);
      assert.ok(existsSync(join(ROOT, target)), `${file}: ${from}`);
      const source = read(target);
      const exported = new Set([...source.matchAll(/\bexport\s*\{([^}]*)\}/g)].flatMap(([, list]) => list.split(',').map((one) => one.trim().split(/\s+as\s+/).pop())));
      for (const [, name] of source.matchAll(/\bexport\s+(?:const|let|function|class|async function)\s+([A-Za-z_$][\w$]*)/g)) exported.add(name);
      for (const name of names.split(',').map((one) => one.trim().split(/\s+as\s+/)[0]).filter(Boolean)) assert.ok(exported.has(name), `${file}: ${name} from ${target}`);
    }
  }
});

test('PANEL the skip link takes the focus to the panel and leaves the panel\'s hash alone', async () => {
  const { skipToPanel } = await import('../../src/site/pages/panelPage.js');
  const doc = siteDocument('<html><body><a class="skip" href="#main"></a><main id="main"><div id="app"></div></main></body></html>');
  let focused = false;
  doc.getElementById('app').focus = () => { focused = true; };
  assert.equal(skipToPanel(doc), true);
  let stopped = false;
  doc.querySelector('.skip').dispatch('click', { preventDefault: () => { stopped = true; } });
  assert.deepEqual([stopped, focused], [true, true]);
  assert.equal(skipToPanel(siteDocument('<html><body></body></html>')), false);
});

test('PANEL signed out, the panel offers Discord and asks to come back to this page; the ticket it brings is traded', async () => {
  const doc = siteDocument('<html><body><main id="main"><div class="bot-panel" id="app"></div></main></body></html>');
  const app = doc.getElementById('app');
  app.focus = () => {};
  const where = { origin: 'https://daggerfallonline.com', pathname: '/panel/', hostname: 'daggerfallonline.com', hash: '' };
  const calls = [];
  const saved = { document: globalThis.document, location: globalThis.location, window: globalThis.window, fetch: globalThis.fetch };
  Object.assign(globalThis, {
    document: doc,
    location: where,
    window: { addEventListener() {}, history: { replaceState: () => { where.hash = ''; } } },
    fetch: async (url, init = {}) => {
      calls.push({ url, method: init.method, auth: init.headers?.authorization ?? '' });
      const body = url.endsWith('/v1/auth/exchange') ? { token: 'T'.repeat(43) } : { user: { globalName: 'Mara' }, guilds: [], owner: false };
      return { ok: true, status: 200, json: async () => body };
    },
  });
  try {
    const { startPanel } = await import('../../src/panel/panelMain.js');
    startPanel(app);
    await new Promise((done) => setTimeout(done, 0));
    const door = app.querySelector('a.plaque');
    const go = new URL(door.getAttribute('href'));
    assert.equal(`${go.origin}${go.pathname}`, `${BOT}/v1/auth/discord`);
    assert.equal(go.searchParams.get('to'), 'https://daggerfallonline.com/panel/');
    // Discord's round trip comes back with a ticket in the hash: it is traded for a session, then the servers are read
    where.hash = '#ticket=abc';
    startPanel(app);
    for (let i = 0; i < 10 && !app.textContent.includes('Your servers'); i++) await new Promise((done) => setTimeout(done, 0));
    assert.deepEqual(calls.map((call) => `${call.method} ${call.url.replace(BOT, '')}`), ['POST /v1/auth/exchange', 'GET /v1/panel/me']);
    assert.equal(calls[1].auth, `Bearer ${'T'.repeat(43)}`);
    assert.match(app.textContent, /Signed in as Mara/);
  } finally {
    Object.assign(globalThis, saved);
  }
});
