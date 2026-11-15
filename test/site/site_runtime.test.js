// What the website's pages do once they are read: the language, the shared clock, the news, the status, the download marker.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { SITE_PAGES, sitePage } from '../../src/site/siteMap.js';
import { transformSitePage, siteLocaleTable, readSiteLocale } from '../../scripts/siteHtml.mjs';
import { SITE_WORDS } from '../../src/site/words/siteWords.js';
import { SITE_LOCALES, SITE_LOCALE_DIR, SITE_KEY_PREFIXES, siteLocaleName } from '../../src/site/siteLocales.js';
import { wantedLocale, gameLanguage, keepLocale, loadSiteLocale, applySiteWords, SITE_LANG_KEY, GAME_PREFS_KEY } from '../../src/site/siteText.js';
import { setLocale, BASE_LOCALE, clearLocaleTables, t } from '../../src/systems/textManager.js';
import { LOCALE_CATALOG } from '../../src/systems/localeCatalog.js';
import { worldClock, clockHeadlines, siteClockText, gateRows, serpentRows, ketchRows, seatRows, resetRows, KETCH_EVERY_HOURS } from '../../src/site/siteClock.js';
import { timerText, eventTimerRows } from '../../src/systems/eventTimers.js';
import { gateAt } from '../../src/net/gate/gateLaw.js';
import { serpentAt } from '../../src/net/serpent/serpentLaw.js';
import { ketchVoyageAt, KT_THEATRES, KT_STATION_CITIES } from '../../src/net/ketch/ketchLaw.js';
import { seatWeekOf, seatWeekStartMs } from '../../src/net/townSeatLaw.js';
import { drawClock, runClock, clockItem, CLOCK_TICK_MS } from '../../src/site/clockView.js';
import { newsParts, newsRuns, drawNews } from '../../src/site/newsText.js';
import { newsCard, drawPosts, newsTitle, newsDay } from '../../src/site/newsView.js';
import { statusWord, statusLine, onlineLine, dayShare, dayLabel, drawDays } from '../../src/site/statusView.js';
import { showStatus } from '../../src/site/pages/statusPage.js';
import { systemOf, markSystem } from '../../src/site/pages/downloadPage.js';
import { lightStations, nameProvinces } from '../../src/site/pages/worldPage.js';
import { chartSvg, chartCities, chartBox, BAY_CITIES } from '../../src/site/tamrielChart.js';
import { provinceNames } from '../../src/site/worldChart.js';
import { PROVINCES, provinceAt } from '../../src/world/tamriel/tamrielGeography.js';
import { siteGet, siteServiceBase, DEV_HOSTS, ACCOUNT_SERVICE, SITE_SERVICE_KEY } from '../../src/site/siteApi.js';
import { DEFAULT_ACCOUNT_SERVICE, SERVICE_KEY as GAME_SERVICE_KEY, serviceBase as gameServiceBase } from '../../src/net/accountClient.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const pageDoc = (id) => {
  const page = sitePage(id);
  return siteDocument(transformSitePage(read(`${page.dir}/index.html`), page).html);
};

test('SITE-RUN the language: the address first, then the site\'s choice, the game\'s, the browser\'s, then English', () => {
  const storage = siteStorageFake();
  assert.equal(wantedLocale({ storage, languages: ['en-US', 'fr'] }), 'en', 'a reader of English first is not moved');
  assert.equal(wantedLocale({ storage, languages: ['fr-CA', 'en'] }), 'fr');
  assert.equal(wantedLocale({ storage, languages: ['ja'] }), 'en', 'a language still being drafted is not offered');
  storage.setItem(GAME_PREFS_KEY, JSON.stringify({ language: 'de' }));
  assert.equal(gameLanguage(storage), 'de');
  assert.equal(wantedLocale({ storage, languages: ['fr'] }), 'de', 'the game\'s choice over the browser\'s');
  assert.ok(keepLocale(storage, 'es'));
  assert.equal(storage.getItem(SITE_LANG_KEY), 'es');
  assert.equal(wantedLocale({ storage, languages: ['fr'] }), 'es', 'the site\'s own choice over the game\'s');
  assert.equal(wantedLocale({ asked: 'it', storage }), 'it', 'the address over all');
  assert.equal(wantedLocale({ asked: 'xx', storage }), 'es', 'an unknown language asked for is passed over');
  assert.equal(keepLocale(storage, 'qps-ploc'), false);
  assert.equal(gameLanguage(siteStorageFake({ [GAME_PREFS_KEY]: 'not json' })), null);
  assert.equal(gameLanguage({ getItem() { throw new Error('private window'); } }), null);
  assert.match(read('src/systems/uiPrefs.js'), new RegExp(`const STORAGE_KEY = '${GAME_PREFS_KEY.replace('.', '\\.')}';`), 'the game\'s shelf is where the site reads');
});

test('SITE-RUN the languages offered are the ones drafted whole, each under its own name', () => {
  assert.deepEqual(SITE_LOCALES, LOCALE_CATALOG.filter((entry) => entry.code !== 'en' && !entry.hidden && !entry.drafting).map((entry) => entry.code));
  assert.ok(SITE_LOCALES.includes('fr') && !SITE_LOCALES.includes('ja') && !SITE_LOCALES.includes('qps-ploc') && !SITE_LOCALES.includes('en'));
  assert.equal(siteLocaleName('en'), 'English');
  assert.equal(siteLocaleName('fr'), 'Français');
  assert.equal(siteLocaleName('ja'), null);
});

test('SITE-RUN a language\'s site words are cut from its table by their key, and laid over a built page', async () => {
  const csv = 'Key,Value\nsite.home.play,"Jouer"\nsite.shell.navGame,"Le jeu"\naccount.agree.terms,"Conditions"\naccount.refusal.badLogin,"Non"\n';
  assert.deepEqual(siteLocaleTable(csv), { 'site.home.play': 'Jouer', 'site.shell.navGame': 'Le jeu', 'account.refusal.badLogin': 'Non' });
  assert.deepEqual(SITE_KEY_PREFIXES, ['site.', 'account.refusal.', 'coll.src.spire']);
  assert.deepEqual(readSiteLocale('fr', () => { throw new Error('no file'); }), {});
  const asked = [];
  const fetch = async (url) => {
    asked.push(url);
    return { ok: true, json: async () => siteLocaleTable(csv) };
  };
  try {
    assert.equal(await loadSiteLocale('fr', { fetch }), 'fr');
    assert.deepEqual(asked, [`../${SITE_LOCALE_DIR}/fr.json`]);
    const doc = pageDoc('home');
    const laid = applySiteWords(doc, { shell: SITE_WORDS.shell, home: SITE_WORDS.home });
    assert.ok(laid > 30, `the page's words were laid (${laid})`);
    assert.equal(doc.querySelector('.hero .btn.primary').textContent, 'Jouer');
    assert.equal(doc.querySelector('#bar-nav a').textContent, 'Le jeu');
    assert.equal(doc.querySelector('.hero h1').textContent, 'All of Tamriel, online.', 'a word with no translation keeps its English');
    assert.equal(doc.querySelector('.hero-mark').getAttribute('alt'), 'DFO Online');
  } finally {
    setLocale(BASE_LOCALE);
    clearLocaleTables('fr');
  }
  assert.equal(await loadSiteLocale('fr', { fetch: async () => ({ ok: false, status: 404 }) }), 'en', 'a language that will not load leaves English');
  assert.equal(await loadSiteLocale('ja', { fetch }), 'en', 'a language not offered is not fetched');
  assert.equal(asked.length, 1);
});

test('SITE-RUN the clock\'s countdown is the game\'s own, to the second', () => {
  for (const ms of [0, 1, 999, 1000, 59_999, 60_000, 3_599_000, 3_600_000, 86_399_000, 86_400_000, 200_000_000, -5])
    assert.equal(siteClockText(ms), timerText(ms), `${ms} ms`);
});

test('SITE-RUN the clock\'s moments are the laws\' own, and agree with the game\'s Timers', () => {
  const now = 1_794_700_000_000;
  const gate = gateAt(now);
  const rows = gateRows(now);
  assert.equal(rows[0].kind, 'gate');
  assert.ok([gate.openAt, gate.sealAt, gate.wrathAt].includes(rows[0].at) || rows[0].at > now);
  const game = eventTimerRows({ now, seatsOpen: true });
  const gameGate = game.find((row) => row.kind === 'gate');
  assert.equal(rows[0].at, gameGate.at, 'the breach');
  assert.equal(rows[0].live, gameGate.live);
  const gameSerpent = game.find((row) => row.kind === 'serpent');
  assert.equal(serpentRows(now)[0].at, gameSerpent.at, 'the serpent');
  assert.ok(serpentRows(now)[0].name.includes('Sethrakul') || serpentRows(now)[0].name.length > 0);
  assert.equal(serpentAt(now).riseAt > 0, true);
  const turning = seatRows(now).find((row) => row.id.startsWith('turning:'));
  assert.equal(turning.at, seatWeekStartMs(seatWeekOf(now) + 1));
  assert.equal(turning.at, game.find((row) => row.id === 'turning').at, 'the Turning');
  assert.equal(seatRows(now)[0].at, game.find((row) => row.id === 'reckoning').at, 'the Reckoning');
  assert.equal(resetRows(now)[1].at, game.find((row) => row.id === 'daily').at, 'the day');
  assert.equal(resetRows(now)[0].at, game.find((row) => row.id === 'gameday').at, 'the event day');
});

test('SITE-RUN the Sky-Ketch has one row a station, live rows first, and each names its city', () => {
  for (const now of [1_794_700_000_000, 1_794_712_345_000, 1_794_750_000_000]) {
    const rows = ketchRows(now);
    assert.equal(rows.length, KT_THEATRES.length);
    assert.deepEqual([...new Set(rows.map((row) => row.place))].sort(), KT_THEATRES.map((theatre) => KT_STATION_CITIES[theatre]).sort());
    assert.ok(rows.every((row, i) => i === 0 || rows[i - 1].live || !row.live), 'live first');
    for (const row of rows) {
      const theatre = KT_THEATRES.find((each) => KT_STATION_CITIES[each] === row.place);
      const voyage = ketchVoyageAt(now, theatre);
      assert.equal(row.live, voyage.phase === 'docked', `${row.place}: ${voyage.phase}`);
      assert.ok(row.at > now, `${row.place} counts to a moment still to come`);
      assert.ok(row.name.includes(row.place));
    }
  }
  assert.equal(KETCH_EVERY_HOURS, 10);
});

test('SITE-RUN every row the clock gives counts forward, and the headlines are four', () => {
  for (let step = 0; step < 200; step++) {
    const now = 1_794_700_000_000 + step * 173_000;
    const clock = worldClock(now);
    for (const rows of Object.values(clock)) {
      assert.ok(rows.length > 0);
      for (const row of rows) {
        assert.ok(row.at > now, `${row.id} at +${step}`);
        assert.ok(row.name && row.note, row.id);
      }
    }
    assert.equal(clockHeadlines(now).length, 4);
  }
});

test('SITE-RUN a clock is drawn as rows and kept in step', () => {
  const doc = siteDocument('<html><body><ul id="live"></ul></body></html>');
  const list = doc.getElementById('live');
  const now = 1_794_700_000_000;
  assert.equal(drawClock(doc, list, clockHeadlines(now), now), 4);
  assert.equal(list.children.length, 4);
  const item = clockItem(doc, { id: 'x:1', kind: 'gate', name: '<b>name</b>', note: 'note', place: null, live: true, at: now + 65_000 }, now);
  assert.equal(item.querySelector('.name').textContent, '<b>name</b>', 'words are text, never markup');
  assert.equal(item.querySelector('.when-time').textContent, '1:05');
  assert.equal(item.querySelector('.when-label').textContent, 'Ends in');
  assert.ok(item.classList.contains('on'));
  assert.equal(drawClock(doc, null, [], now), 0);
  let ticks = 0;
  let timer = null;
  const seen = [];
  const stop = runClock(doc, [[list, (at) => { seen.push(at); return clockHeadlines(at); }]], {
    now: () => now + ticks * CLOCK_TICK_MS,
    every: (fn, ms) => { timer = { fn, ms }; return 7; },
    stop: (id) => { timer = { stopped: id }; },
    after: () => { ticks += 1; },
  });
  assert.equal(timer.ms, CLOCK_TICK_MS);
  timer.fn();
  assert.deepEqual(seen, [now, now + CLOCK_TICK_MS]);
  stop();
  assert.deepEqual(timer, { stopped: 7 });
});

test('SITE-RUN the chart is the authored geography: nine provinces, their capitals and the Bay\'s crowns, each on its own land', () => {
  const svg = chartSvg({ names: provinceNames(), label: 'A chart' });
  assert.equal((svg.match(/class="chart-name"/g) ?? []).length, PROVINCES.length);
  for (const province of PROVINCES) assert.ok(svg.includes(`data-province="${province.key}"`), province.key);
  assert.match(svg, />Cyrodiil</);
  assert.match(svg, />Summerset</);
  assert.doesNotMatch(svg, />Sumurset Isle<|>Imperial Province</, 'the page\'s names stand over the geography\'s');
  assert.match(svg, /<title>A chart<\/title>/);
  assert.doesNotMatch(svg, /<image|href=/, 'no picture is read');
  const cities = chartCities();
  for (const name of Object.values(KT_STATION_CITIES).filter(Boolean)) assert.ok(cities.some((city) => city.name === name), `the Sky-Ketch's ${name} is on the chart`);
  for (const city of BAY_CITIES) assert.equal(provinceAt(city.at[0], city.at[1])?.key, city.province, `${city.name} stands in ${city.province}`);
  const [x0, y0, width, height] = chartBox();
  for (const city of cities) assert.ok(city.x > x0 && city.x < x0 + width && city.y > y0 && city.y < y0 + height, city.name);
});

test('SITE-RUN the World page lights the stations the Sky-Ketch is on and names the provinces', () => {
  const doc = pageDoc('world');
  assert.equal(doc.querySelectorAll('.chart-city').length, chartCities().length);
  const now = 1_794_700_000_000;
  const ketch = ketchRows(now);
  const lit = lightStations(doc, ketch);
  assert.equal(lit, ketch.filter((row) => row.live).length);
  assert.deepEqual(doc.querySelectorAll('.chart-city.lit').map((city) => city.getAttribute('data-city')).sort(), ketch.filter((row) => row.live).map((row) => row.place).sort());
  lightStations(doc, []);
  assert.equal(doc.querySelectorAll('.chart-city.lit').length, 0);
  nameProvinces(doc);
  assert.equal(doc.querySelector('.chart-name[data-province="Imperial"]').textContent, 'Cyrodiil');
});

test('SITE-RUN patch notes are read into parts, and nothing in them becomes markup', () => {
  const notes = '# Patch Notes: A <b>title</b>\r\n\r\n## Launcher\n\n- First **bold** and `code`.\n* Second [a link](https://evil.invalid/x).\n\nA paragraph\nthat wraps.\n\n# Patch Notes\n\n- bare';
  const parts = newsParts(notes);
  assert.deepEqual(parts, [
    { kind: 'title', text: 'A <b>title</b>' },
    { kind: 'head', text: 'Launcher' },
    { kind: 'item', text: 'First **bold** and `code`.' },
    { kind: 'item', text: 'Second a link.' },
    { kind: 'para', text: 'A paragraph that wraps.' },
    { kind: 'item', text: 'bare' },
  ]);
  assert.deepEqual(newsRuns('First **bold** and `code`.'), [{ text: 'First ' }, { text: 'bold', strong: true }, { text: ' and ' }, { text: 'code', code: true }, { text: '.' }]);
  assert.deepEqual(newsParts(null), []);
  const doc = siteDocument();
  const into = doc.createElement('div');
  assert.equal(drawNews(doc, into, parts), 6);
  assert.deepEqual(into.children.map((node) => node.tagName), ['H3', 'H4', 'UL', 'P', 'UL']);
  assert.equal(into.children[0].textContent, 'A <b>title</b>');
  assert.equal(into.querySelectorAll('b').length, 0, 'a tag in a note is text');
  assert.equal(into.querySelector('strong').textContent, 'bold');
  assert.equal(into.querySelector('code').textContent, 'code');
  assert.equal(into.querySelectorAll('a').length, 0, 'a note sends nobody anywhere');
  const short = doc.createElement('div');
  assert.equal(drawNews(doc, short, parts, { limit: 3 }), 3);
});

test('SITE-RUN a post is a card with its day and title; bad rows are passed over', () => {
  const doc = siteDocument('<html><body><div id="posts"></div></body></html>');
  const post = { id: 'app-v0.1.412', at: 1_794_700_000, update: '0.3.12', title: 'The old launcher', notes: '# Patch Notes: The old launcher\n\n## Launcher\n\n- One.\n- Two.' };
  const card = newsCard(doc, post, { locale: 'en' });
  assert.equal(card.id, 'post-app-v0-1-412');
  assert.equal(card.querySelector('time').getAttribute('datetime'), new Date(post.at * 1000).toISOString());
  assert.equal(card.querySelector('h2').textContent, 'The old launcher');
  assert.equal(card.querySelectorAll('h3').length, 0, 'the notes\' own title is not said twice');
  assert.equal(card.querySelectorAll('li').length, 2);
  assert.equal(newsTitle({ title: '', update: '0.3.12' }), 'Update 0.3.12');
  assert.equal(newsTitle({ title: '', update: null }), 'Update');
  assert.match(newsDay(post.at, 'en'), /2026/);
  assert.match(newsDay(post.at, 'not a locale'), /^\d{4}-\d{2}-\d{2}$|2026/);
  const into = doc.getElementById('posts');
  assert.equal(drawPosts(doc, into, [post, null, { id: 7 }, { ...post, id: 'app-v0.1.413' }, { ...post, id: 'app-v0.1.414' }], { most: 2 }), 2);
  assert.equal(into.children.length, 2);
});

test('SITE-RUN the status in words: each state, the one line, the count, and each day\'s bar', () => {
  assert.deepEqual([statusWord('ok'), statusWord('slow'), statusWord('down'), statusWord('else')], [
    { text: 'Up', cls: 'good' }, { text: 'Slow', cls: 'warn' }, { text: 'Down', cls: 'bad' }, { text: 'Not known', cls: '' },
  ]);
  assert.equal(statusLine({ accounts: 'ok', relay: 'ok' }).cls, 'good');
  assert.equal(statusLine({ accounts: 'ok', relay: 'unknown' }).cls, 'good');
  assert.equal(statusLine({ accounts: 'slow', relay: 'ok' }).cls, 'warn');
  assert.equal(statusLine({ accounts: 'ok', relay: 'down' }).cls, 'bad');
  assert.equal(statusLine({ accounts: 'down', relay: 'ok' }).cls, 'bad');
  assert.equal(statusLine(null, 'offline').cls, 'bad');
  assert.equal(statusLine(null, 'site-closed').cls, '');
  assert.equal(statusLine(null, 'rate').cls, 'warn');
  assert.equal(onlineLine({ online: 1 }), '1 player online now');
  assert.equal(onlineLine({ online: 240 }), '240 players online now');
  assert.equal(onlineLine({ online: null }), null);
  assert.equal(onlineLine(null), null);
  assert.deepEqual(dayShare({ up: 288, of: 288 }), { share: 1, cls: 'good' });
  assert.equal(dayShare({ up: 280, of: 288 }).cls, 'warn');
  assert.equal(dayShare({ up: 100, of: 288 }).cls, 'bad');
  assert.equal(dayShare({ up: 0, of: 0 }).share, 0);
  assert.equal(dayLabel({ day: '2026-11-14', up: 287, of: 288 }), '2026-11-14: up 99.6% of the time');
  const doc = siteDocument();
  const into = doc.createElement('ol');
  assert.equal(drawDays(doc, into, [{ day: '2026-11-13', up: 288, of: 288 }, { day: '2026-11-14', up: 10, of: 288 }, { day: 5 }]), 2);
  assert.deepEqual(into.children.map((bar) => bar.className), ['day good', 'day bad']);
  assert.equal(into.children[0].getAttribute('title'), '2026-11-13: up 100% of the time');
});

test('SITE-RUN the Status page shows an answer, and says so when the service cannot be reached', () => {
  const doc = pageDoc('status');
  showStatus(doc, { accounts: 'ok', relay: 'down', online: 12, days: [{ day: '2026-11-14', up: 288, of: 288 }] }, null);
  assert.equal(doc.getElementById('status-accounts').textContent, 'Up');
  assert.equal(doc.getElementById('status-relay').textContent, 'Down');
  assert.equal(doc.getElementById('status-line').className, 'state bad');
  assert.equal(doc.getElementById('status-online').textContent, '12 players online now');
  assert.equal(doc.getElementById('status-online').hidden, false);
  assert.equal(doc.getElementById('status-days').children.length, 1);
  assert.equal(doc.getElementById('status-none').hidden, true);
  showStatus(doc, null, 'offline');
  assert.equal(doc.getElementById('status-accounts').textContent, 'Down');
  assert.equal(doc.getElementById('status-relay').textContent, 'Not known');
  assert.equal(doc.getElementById('status-online').hidden, true);
  assert.equal(doc.getElementById('status-none').hidden, false);
  showStatus(doc, null, 'site-closed');
  assert.equal(doc.getElementById('status-accounts').textContent, 'Not known');
});

test('SITE-RUN the download page marks the reader\'s own system, and none on a phone', () => {
  assert.equal(systemOf({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', platform: 'Win32' }), 'windows');
  assert.equal(systemOf({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', platform: 'MacIntel', maxTouchPoints: 0 }), 'mac');
  assert.equal(systemOf({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', platform: 'MacIntel', maxTouchPoints: 5 }), null, 'an iPad asking for the desktop site');
  assert.equal(systemOf({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64)', platform: 'Linux x86_64' }), 'linux');
  assert.equal(systemOf({ userAgent: 'Mozilla/5.0 (Linux; Android 14; Pixel 8)', platform: 'Linux armv81' }), null);
  assert.equal(systemOf({ userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)', platform: 'iPhone' }), null);
  assert.equal(systemOf({ userAgentData: { platform: 'Windows', mobile: false } }), 'windows');
  assert.equal(systemOf({ userAgentData: { platform: 'Android', mobile: true } }), null);
  assert.equal(systemOf(null), null);
  const doc = pageDoc('download');
  assert.equal(markSystem(doc, 'linux'), true);
  const first = doc.getElementById('systems').children[0];
  assert.equal(first.getAttribute('data-system'), 'linux', 'the reader\'s system comes first');
  assert.ok(first.hasAttribute('data-yours'));
  assert.equal(first.querySelector('.caps').hidden, false);
  assert.ok(first.querySelector('.btn').classList.contains('primary'));
  assert.equal(markSystem(doc, null), false);
  assert.equal(markSystem(doc, 'amiga'), false);
});

test('SITE-RUN the site asks the account service the game asks, and never throws', async () => {
  assert.equal(ACCOUNT_SERVICE, DEFAULT_ACCOUNT_SERVICE);
  assert.equal(SITE_SERVICE_KEY, GAME_SERVICE_KEY);
  const storage = siteStorageFake({ [SITE_SERVICE_KEY]: 'https://other.invalid' });
  // a page of the site reads no address kept on the device: whatever it named would be handed a player's password
  assert.equal(siteServiceBase(storage), ACCOUNT_SERVICE);
  assert.equal(siteServiceBase(storage, 'daggerfallonline.com'), ACCOUNT_SERVICE);
  assert.equal(siteServiceBase(storage, 'localhost.evil.example'), ACCOUNT_SERVICE);
  // a page served from a developer's own machine does, as the game does
  for (const host of DEV_HOSTS) assert.equal(siteServiceBase(storage, host), 'https://other.invalid', host);
  assert.equal(siteServiceBase(storage, 'localhost'), gameServiceBase(storage));
  assert.equal(siteServiceBase(siteStorageFake({ [SITE_SERVICE_KEY]: 'http://plain.invalid' }), 'localhost'), ACCOUNT_SERVICE);
  assert.equal(siteServiceBase(null, 'localhost'), ACCOUNT_SERVICE);
  const asked = [];
  const ok = await siteGet('/v1/site/news', { fetch: async (url) => { asked.push(url); return { ok: true, status: 200, json: async () => ({ posts: [] }) }; } });
  assert.deepEqual(ok, { ok: true, data: { posts: [] } });
  assert.deepEqual(asked, [`${ACCOUNT_SERVICE}/v1/site/news`]);
  assert.deepEqual(await siteGet('/x', { fetch: async () => { throw new Error('down'); } }), { ok: false, error: 'offline' });
  assert.deepEqual(await siteGet('/x', { fetch: async () => ({ ok: false, status: 503, json: async () => ({ error: 'site-closed' }) }) }), { ok: false, error: 'site-closed', status: 503 });
  assert.deepEqual(await siteGet('/x', { fetch: async () => ({ ok: false, status: 502, json: async () => { throw new Error('html'); } }) }), { ok: false, error: 'server', status: 502 });
  assert.deepEqual(await siteGet('/x', { fetch: async () => ({ ok: true, status: 200, json: async () => 'text' }) }), { ok: false, error: 'server', status: 200 });
});

test('SITE-RUN every page builds into a document the fake can read, with its lists and marks where its module looks', () => {
  for (const page of SITE_PAGES) assert.ok(pageDoc(page.id).querySelector('main'), page.id);
  const home = pageDoc('home');
  assert.ok(home.getElementById('live') && home.getElementById('now').hidden && home.getElementById('posts') && home.getElementById('news').hidden);
  const world = pageDoc('world');
  for (const id of ['clock-events', 'clock-ketch', 'clock-seat', 'clock-reset', 'clock-off']) assert.ok(world.getElementById(id), id);
  const news = pageDoc('news');
  assert.ok(news.getElementById('news-said') && news.getElementById('posts'));
  assert.equal(t('site.clock.endsIn', 'Ends in'), 'Ends in');
});
