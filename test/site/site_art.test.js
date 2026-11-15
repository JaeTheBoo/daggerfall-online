// The website's pictures and glyphs: drawn by code at build, the same at every build, small, and named only where
// one exists. And what moves as a page rolls.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { inflateSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { SITE_PAGES, SITE_ORIGIN, sitePage } from '../../src/site/siteMap.js';
import { SITE_GLYPH_ROWS, SCRIPT_GLYPHS, siteGlyphCss, siteGlyphSvg } from '../../src/site/siteGlyphs.js';
import { CLOCK_GLYPHS } from '../../src/site/clockView.js';
import { rollShare, followRoll, BAR_STUCK_AFTER } from '../../src/site/siteMotion.js';
import { chartSvg } from '../../src/site/tamrielChart.js';
import { SEAS } from '../../src/world/tamriel/tamrielGeography.js';
import { RELIEF_DATA } from '../../src/world/tamriel/tamrielReliefData.js';
import { makeSheet, box, ink, inkAt, pngOf, grown, seededRandom, ridge, patternOn } from '../../scripts/siteArtCanvas.mjs';
import { SITE_ART } from '../../scripts/siteArtScenes.mjs';
import { tamrielChartSheet, chartHeights, CHART_SEA_LEVEL } from '../../scripts/siteArtChart.mjs';
import { transformSitePage, fillSiteKeys, siteArt, shareTags, siteTop, siteFoot, SITE_ART_DIR, SITE_FONTS_URL } from '../../scripts/siteHtml.mjs';
import { sheetOfPng, shrunk, fewInks, trimmed, logoSheet, logoIcon, withLogo, LOGO_FILES } from '../../scripts/siteArtLogo.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (path) => readFileSync(join(ROOT, path), 'utf8');
const pageHtml = (page) => read(`${page.dir}/index.html`);

/** A PNG's size, its kind of colour and its rows, read back from its bytes. */
function readPng(png) {
  assert.deepEqual([...png.subarray(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a], 'a PNG begins with its mark');
  const chunks = {};
  for (let at = 8; at < png.length; ) {
    const size = png.readUInt32BE(at);
    chunks[png.toString('latin1', at + 4, at + 8)] = png.subarray(at + 8, at + 8 + size);
    at += 12 + size;
  }
  return { width: chunks.IHDR.readUInt32BE(0), height: chunks.IHDR.readUInt32BE(4), kind: chunks.IHDR[9], inks: chunks.PLTE ? chunks.PLTE.length / 3 : 0, rows: inflateSync(chunks.IDAT), ended: 'IEND' in chunks };
}

test('SITE-ART the sheet: a picture of few inks is written with a palette, and reads back cell for cell', () => {
  const sheet = makeSheet(5, 3);
  box(sheet, 0, 0, 5, 3, ink('#102030'));
  box(sheet, 1, 1, 2, 1, ink('#ff8800'));
  const png = readPng(pngOf(sheet));
  assert.deepEqual([png.width, png.height, png.kind, png.inks, png.ended], [5, 3, 3, 2, true]);
  assert.equal(png.rows.length, (5 + 1) * 3, 'one byte a cell and one a row');
  assert.deepEqual([...png.rows.subarray(6, 12)], [0, 0, 1, 1, 0, 0], 'the second row holds the box');
  assert.deepEqual(inkAt(sheet, 1, 1), [255, 136, 0, 255]);
  assert.deepEqual(inkAt(sheet, 9, 9), [0, 0, 0, 0], 'outside the sheet is clear');
  const twice = grown(sheet, 2);
  assert.deepEqual([twice.width, twice.height, inkAt(twice, 3, 2)], [10, 6, [255, 136, 0, 255]]);
  const many = makeSheet(20, 20);
  for (let at = 0; at < 400; at++) box(many, at % 20, Math.floor(at / 20), 1, 1, [at % 256, Math.floor(at / 2), 7, 255]);
  assert.equal(readPng(pngOf(many)).kind, 6, 'past 256 inks a picture is written in full colour');
});

test('SITE-ART the same seed draws the same picture, and the pattern shades by its share', () => {
  const one = seededRandom(7);
  const two = seededRandom(7);
  assert.deepEqual([one(), one(), one()], [two(), two(), two()]);
  const line = ridge(seededRandom(3), 100, 20, 60);
  assert.equal(line.length, 100);
  assert.ok(Math.min(...line) >= 20 - 1e-9 && Math.max(...line) <= 60 + 1e-9, 'a ridge stays between its peak and its foot');
  let on = 0;
  for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) if (patternOn(x, y, 0.5)) on += 1;
  assert.equal(on, 32, 'half a share inks half the cells');
  assert.equal(patternOn(3, 3, 0), false);
  assert.equal(patternOn(3, 3, 1), true);
});

test('SITE-ART every picture is drawn the same twice, in its size, and is small', () => {
  const sizes = { hero: [640, 360], mast: [640, 220], view: [320, 200], share: [1280, 720], foot: [640, 44], chart: [RELIEF_DATA.w, RELIEF_DATA.h] };
  const logos = { 'logo-bar': [96, 123], 'logo-foot': [360, 122], 'logo-mark': [640, 216], 'icon-tab': [64, 64], 'icon-touch': [180, 180] };
  let all = 0;
  for (const name of Object.keys(SITE_ART)) {
    const art = siteArt(name);
    assert.ok(art, name);
    assert.deepEqual([art.width, art.height], logos[name] ?? sizes[name.split('-')[0]], `${name}: its size`);
    assert.match(art.mark, /^[0-9a-f]{8}$/);
    // a link's preview alone fetches the share picture, and it carries the name: it may weigh more than a page's own
    assert.ok(art.png.length < (name === 'share' ? 160 : 64) * 1024, `${name} is ${art.png.length} bytes`);
    const again = pngOf(SITE_ART[name]());
    assert.ok(again.equals(art.png), `${name} is the same at every build`);
    if (name !== 'share') all += art.png.length;
  }
  assert.ok(all < 400 * 1024, `the pictures the pages show are ${all} bytes together`);
  assert.equal(siteArt('nothing'), null);
  assert.equal(siteArt('constructor'), null, 'a name is looked up among the pictures alone');
});

test('SITE-ART no picture of the site is a file in the tree: each is made by the build', () => {
  const tracked = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', SITE_ART_DIR], { cwd: ROOT, encoding: 'utf8' }).trim();
  assert.equal(tracked, '');
  for (const file of ['scripts/siteArtCanvas.mjs', 'scripts/siteArtParts.mjs', 'scripts/siteArtScenes.mjs'])
    assert.equal(/readFileSync|ARENA2|from '\.\.\/src\/formats/.test(read(file)), false, `${file} reads no file and nothing of the game's data`);
  // the logos are the owner's own pictures, the only files a site picture is read from
  const logo = read('scripts/siteArtLogo.mjs');
  assert.equal((logo.match(/readFileSync\(/g) ?? []).length, 1);
  assert.match(logo, /readFileSync\(new URL\(`\.\.\/\$\{LOGO_FILES\[which\]\}`, import\.meta\.url\)\)/);
  assert.deepEqual(LOGO_FILES, { emblem: 'src/assets/branding/dfo-emblem.png', wordmark: 'src/assets/branding/dfo-wordmark.png' });
  assert.equal(/ARENA2|from '\.\.\/src\/formats/.test(logo), false);
});

test('SITE-ART a page names its pictures by name, and the seam gives each its file, its size and an empty alt', () => {
  const filled = fillSiteKeys('<img class="lay" data-art="hero-back" />');
  const art = siteArt('hero-back');
  assert.match(filled, new RegExp(`src="\\.\\./${SITE_ART_DIR}/hero-back\\.png\\?v=${art.mark}"`));
  assert.match(filled, /width="640" height="360" alt="" decoding="async"/);
  assert.match(fillSiteKeys('<img data-art="view-sea" alt="A ship" />'), /alt="A ship"/, 'a picture that says something keeps its words');
  assert.throws(() => fillSiteKeys('<img data-art="nothing" />'), /no picture named "nothing"/);
  const used = new Set();
  for (const source of [...SITE_PAGES.map(pageHtml), siteTop(SITE_PAGES[0]), siteFoot('x')]) for (const [, name] of source.matchAll(/\sdata-art="([^"]*)"/g)) used.add(name);
  for (const name of used) assert.ok(Object.hasOwn(SITE_ART, name), `${name} is a picture`);
  // the two icons are named in every page's head, the share picture in a live page's, the chart by the World page's seam
  const head = transformSitePage(pageHtml(SITE_PAGES[0]), SITE_PAGES[0]).tags.filter((tag) => tag.tag === 'link').map((tag) => `${tag.attrs.rel} ${tag.attrs.href}`);
  for (const [rel, name] of [['icon', 'icon-tab'], ['apple-touch-icon', 'icon-touch']]) {
    assert.ok(head.includes(`${rel} ../${SITE_ART_DIR}/${name}.png?v=${siteArt(name).mark}`), `${name} is the page's ${rel}`);
    used.add(name);
  }
  for (const name of Object.keys(SITE_ART)) {
    if (['share', 'chart-tamriel'].includes(name)) continue;
    assert.ok(used.has(name), `${name} is shown by some page`);
  }
});

test('SITE-ART the glyphs are twelve rows of twelve, and a page carries only the ones it names', () => {
  for (const [name, rows] of Object.entries(SITE_GLYPH_ROWS)) {
    assert.equal(rows.length, 12, name);
    for (const row of rows) assert.equal(row.length, 12, name);
    assert.ok(rows.join('').includes('#'), `${name} has a lit cell`);
    assert.match(siteGlyphSvg(rows), /^<svg [^>]*viewBox='0 0 12 12'[^>]*><path d='(M\d+ \d+h\d+v1h-\d+z)+'\/><\/svg>$/);
  }
  assert.equal(siteGlyphSvg(['##..........', ...Array(11).fill('............')]), "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12' shape-rendering='crispEdges'><path d='M0 0h2v1h-2z'/></svg>");
  const sheet = siteGlyphCss(['sword', 'sword', 'globe']);
  assert.equal((sheet.match(/\[data-glyph="/g) ?? []).length, 2, 'each asked once');
  assert.throws(() => siteGlyphCss(['no-such']), /none named "no-such"/);
  for (const name of [...SCRIPT_GLYPHS, ...Object.values(CLOCK_GLYPHS)]) assert.ok(Object.hasOwn(SITE_GLYPH_ROWS, name), name);
  for (const glyph of Object.values(CLOCK_GLYPHS)) assert.ok(SCRIPT_GLYPHS.includes(glyph), `${glyph}: a glyph a script draws is carried by every page`);
  for (const page of SITE_PAGES) {
    const built = transformSitePage(pageHtml(page), page);
    const css = built.tags.find((tag) => tag.attrs?.id === 'site-glyphs').children;
    const carried = new Set([...css.matchAll(/\[data-glyph="([a-z-]+)"\] \{/g)].map((found) => found[1]));
    const named = new Set([...SCRIPT_GLYPHS, ...[...built.html.matchAll(/\sdata-glyph="([a-z-]+)"/g)].map((found) => found[1])]);
    assert.deepEqual([...carried].sort(), [...named].sort(), `${page.dir}: its glyph sheet`);
    const weight = built.html.length + built.tags.reduce((sum, tag) => sum + (typeof tag.children === 'string' ? tag.children.length : 0), 0);
    assert.ok(weight < 96 * 1024, `${page.dir} is ${weight} bytes before its script`);
  }
});

test('SITE-ART the chart is the continent\'s relief: land, sea, the Inner Sea filled, and the names over its picture', () => {
  const sheet = tamrielChartSheet();
  assert.deepEqual([sheet.width, sheet.height], [RELIEF_DATA.w, RELIEF_DATA.h]);
  const heights = chartHeights();
  let land = 0;
  for (const height of heights) if (height > CHART_SEA_LEVEL) land += 1;
  assert.ok(land > heights.length * 0.25 && land < heights.length * 0.7, `the land is ${land} of ${heights.length} cells`);
  const inner = SEAS.find((sea) => sea.name === 'Inner Sea');
  const cell = Math.round(inner.at[1] * RELIEF_DATA.scale) * RELIEF_DATA.w + Math.round(inner.at[0] * RELIEF_DATA.scale);
  assert.ok(heights[cell] > CHART_SEA_LEVEL, 'the water round Vvardenfell is land, as on the game\'s own map');
  assert.deepEqual(inkAt(sheet, 0, 0).slice(0, 3), [14, 29, 51], 'the far corner is deep sea');
  const svg = chartSvg({ names: { Skyrim: 'Skyrim' }, label: 'A chart', relief: '../site-art/chart-tamriel.png?v=abc' });
  assert.match(svg, /<image class="chart-relief" href="\.\.\/site-art\/chart-tamriel\.png\?v=abc" x="0" y="0" width="320" height="200"/);
  assert.match(svg, /viewBox="0 0 320 200"/);
  assert.equal(/chart-land/.test(svg), false, 'over the relief the authored outlines are not drawn');
  assert.match(svg, /data-city="Solitude"/);
  assert.match(chartSvg({}), /chart-land/, 'with no relief the authored outlines stand');
});

test('SITE-ART the roll: the bar takes its ground past the top, and the picture\'s layers part unless less motion is asked', () => {
  assert.deepEqual([rollShare(0, 800), rollShare(400, 800), rollShare(2000, 800), rollShare(-5, 800), rollShare(10, 0)], [0, 0.5, 1, 0, 0]);
  const made = (still) => {
    const ears = {};
    const marks = new Set();
    const kept = {};
    const bar = { toggleAttribute: (name, on) => (on ? marks.add(name) : marks.delete(name)) };
    const art = { offsetHeight: 800, style: { setProperty: (name, value) => { kept[name] = value; } } };
    const doc = { getElementById: (id) => ({ bar, 'hero-art': art })[id] ?? null };
    const win = { scrollY: 0, matchMedia: () => ({ matches: still }), requestAnimationFrame: (run) => run(), addEventListener: (type, fn) => { ears[type] = fn; }, removeEventListener: (type) => { delete ears[type]; } };
    return { stop: followRoll(doc, win), ears, marks, kept, win };
  };
  const moving = made(false);
  assert.equal(moving.marks.has('data-stuck'), false);
  assert.equal(moving.kept['--roll'], '0.000');
  moving.win.scrollY = BAR_STUCK_AFTER + 388;
  moving.ears.scroll();
  assert.equal(moving.marks.has('data-stuck'), true);
  assert.equal(moving.kept['--roll'], '0.500');
  moving.stop();
  assert.equal(moving.ears.scroll, undefined, 'the stop takes the listener off');
  const still = made(true);
  still.win.scrollY = 400;
  still.ears.scroll();
  assert.equal(still.marks.has('data-stuck'), true);
  assert.equal(still.kept['--roll'], undefined, 'a reader who asked for less motion gets the bar alone');
  const bare = followRoll({ getElementById: () => null }, { scrollY: 0, addEventListener() {}, removeEventListener() {} });
  assert.equal(typeof bare, 'function', 'a page with no bar and no picture is left alone');
});

test('SITE-ART a live page carries its card for a shared link and its one address; a page that is not live carries neither', () => {
  const page = sitePage('world');
  const dark = transformSitePage(pageHtml(page), page, { live: false }).tags;
  assert.ok(dark.some((tag) => tag.attrs?.name === 'robots' && tag.attrs.content === 'noindex, nofollow'));
  assert.equal(dark.some((tag) => tag.attrs?.property === 'og:image' || tag.attrs?.rel === 'canonical'), false);
  const live = transformSitePage(pageHtml(page), page, { live: true }).tags;
  assert.equal(live.some((tag) => tag.attrs?.name === 'robots'), false);
  const said = Object.fromEntries(shareTags(page).filter((tag) => tag.attrs.property).map((tag) => [tag.attrs.property, tag.attrs.content]));
  assert.match(SITE_ORIGIN, /^https:\/\/[a-z0-9.-]+$/);
  assert.equal(said['og:url'], `${SITE_ORIGIN}/world/`);
  assert.equal(said['og:title'], 'World - DFO Online');
  assert.ok(said['og:description'].length > 40);
  assert.match(said['og:image'], new RegExp(`^${SITE_ORIGIN}/${SITE_ART_DIR}/share\\.png\\?v=[0-9a-f]{8}$`));
  assert.deepEqual([said['og:image:width'], said['og:image:height']], ['1280', '720']);
  assert.ok(live.some((tag) => tag.attrs?.rel === 'canonical' && tag.attrs.href === `${SITE_ORIGIN}/world/`));
});

test('SITE-ART the logos are shown from small copies the build makes: no page carries a whole picture', () => {
  // the reader, against a sheet this file's own writer wrote in full colour, cell for cell
  const made = makeSheet(40, 30);
  for (let at = 0; at < 1200; at++) box(made, at % 40, Math.floor(at / 40), 1, 1, [(at * 7) % 256, (at * 3) % 256, at % 256, 55 + (at % 200)]);
  const back = sheetOfPng(pngOf(made));
  assert.deepEqual([back.width, back.height, [...back.data]], [40, 30, [...made.data]]);
  assert.throws(() => sheetOfPng(pngOf(makeSheet(2, 2))), /with cover, not interlaced/, 'a palette PNG is not what it reads');
  const half = shrunk(made, 20);
  assert.deepEqual([half.width, half.height], [20, 15]);
  const flat = makeSheet(8, 8);
  box(flat, 0, 0, 8, 8, ink('#804020'));
  assert.deepEqual(inkAt(shrunk(flat, 2), 1, 1), [128, 64, 32, 255], 'a flat colour stays itself');
  const few = fewInks(shrunk(made, 20), 16);
  const inks = new Set();
  for (let at = 0; at < few.data.length; at += 4) inks.add(few.data.subarray(at, at + 4).join(','));
  assert.ok(inks.size <= 17, `${inks.size} inks`);
  // a picture's clear margin is cut away, so a logo fills the room a page gives it
  const roomy = makeSheet(20, 12);
  box(roomy, 6, 3, 9, 4, ink('#c04020'));
  const cut = trimmed(roomy);
  assert.deepEqual([cut.width, cut.height, inkAt(cut, 0, 0), inkAt(cut, 8, 3)], [9, 4, [192, 64, 32, 255], [192, 64, 32, 255]]);
  assert.deepEqual([trimmed(makeSheet(5, 5)).width, trimmed(makeSheet(5, 5)).height], [1, 1], 'a clear sheet has nothing to keep');
  // the mark is the bar's and the icons'; the name written out is Home's and the foot's
  const mark = logoSheet('emblem', 96);
  assert.deepEqual([mark.width, mark.height], [96, 123]);
  assert.equal(readPng(pngOf(mark)).kind, 3, 'a small logo is written with a palette');
  const inked = (/** @type {number[]} */ cols, /** @type {number[]} */ rows) => cols.some((col) => rows.some((row) => inkAt(mark, col, row)[3] > 0));
  const span = (/** @type {number} */ count) => Array.from({ length: count }, (_, at) => at);
  for (const [side, cols, rows] of [['left', [0, 1, 2], span(123)], ['right', [93, 94, 95], span(123)], ['top', span(96), [0, 1, 2]], ['foot', span(96), [120, 121, 122]]])
    assert.ok(inked(cols, rows), `the mark reaches the sheet's ${side}: no margin is left round it`);
  const name = logoSheet('wordmark', 360);
  assert.deepEqual([name.width, name.height], [360, 122]);
  assert.throws(() => logoSheet('nothing', 10), /no logo is called "nothing"/);
  assert.throws(() => logoSheet('constructor', 10), /no logo is called/);
  const tab = logoIcon('emblem', 64);
  assert.deepEqual([tab.width, tab.height, inkAt(tab, 0, 0)[3], inkAt(tab, 63, 63)[3]], [64, 64, 0, 0], 'the tab\'s icon is the mark on nothing');
  let drawn = 0;
  for (let at = 3; at < tab.data.length; at += 4) if (tab.data[at]) drawn += 1;
  assert.ok(drawn > 64 * 64 * 0.25, `the mark fills ${drawn} of the icon's cells`);
  const touch = logoIcon('emblem', 180, ink('#05070f'));
  for (const corner of [inkAt(touch, 0, 0), inkAt(touch, 179, 179)]) {
    assert.equal(corner[3], 255);
    assert.ok(Math.abs(corner[0] - 5) + Math.abs(corner[1] - 7) + Math.abs(corner[2] - 15) <= 6, `a home screen's icon is the mark on the night: ${corner}`);
  }
  let clear = 0;
  for (let at = 3; at < touch.data.length; at += 4) if (touch.data[at] < 255) clear += 1;
  assert.equal(clear, 0, 'with no clear cell for a device to fill');
  // the share picture carries the name over the scene, and the scene beside it is left as it was drawn
  const scene = makeSheet(900, 400);
  box(scene, 0, 0, 900, 400, ink('#102040'));
  const named = withLogo(scene, 'wordmark', 600, 450, 60, 32);
  assert.deepEqual([inkAt(named, 5, 5), inkAt(named, 890, 390)], [[16, 32, 64, 255], [16, 32, 64, 255]]);
  const under = new Set();
  for (let row = 60; row < 60 + Math.round((600 * 687) / 2033); row++) for (let col = 150; col < 750; col++) under.add(inkAt(named, col, row).join(','));
  assert.ok(under.size > 8 && under.size <= 32, `${under.size} inks under the name`);
  for (const [which, file] of Object.entries(LOGO_FILES)) {
    const whole = readFileSync(join(ROOT, file)).length;
    for (const picture of which === 'emblem' ? ['logo-bar', 'icon-tab', 'icon-touch'] : ['logo-foot', 'logo-mark']) assert.ok(siteArt(picture).png.length < whole / 20, `${picture} is a small part of its file's weight`);
  }
  for (const page of SITE_PAGES) {
    const built = transformSitePage(pageHtml(page), page).html;
    for (const file of Object.values(LOGO_FILES)) assert.equal(built.includes(file.split('/').at(-1)), false, `${page.dir} does not ask for a whole logo`);
    assert.match(built, /site-art\/logo-bar\.png\?v=[0-9a-f]{8}" width="96" height="123"/, `${page.dir}: the bar's mark`);
    assert.match(built, /site-art\/logo-foot\.png\?v=[0-9a-f]{8}" width="360" height="122"/, `${page.dir}: the foot's name`);
  }
  assert.match(transformSitePage(pageHtml(sitePage('home')), sitePage('home')).html, /class="hero-mark"[^>]*site-art\/logo-mark\.png\?v=[0-9a-f]{8}" width="640" height="216"/);
  assert.equal(/Cormorant|Barlow/.test(SITE_FONTS_URL), false, 'the site asks only for the faces its sheet sets');
  assert.match(SITE_FONTS_URL, /Jacquard\+12/);
  assert.match(SITE_FONTS_URL, /Pixelify\+Sans/);
});

test('SITE-ART the sheet: a row a script draws keeps its own flow, focus is always shown, and the menu folds with no script', () => {
  const sheet = read('src/site/site.css');
  // the clock's grid is for rows that carry a tile; a desk's or a hall's row is laid as a row of words and buttons
  assert.match(sheet, /\.live li:has\(> \.tile\) \{ display: grid;/);
  assert.match(sheet, /\.live li\.panel:not\(:has\(> \.tile\)\) \{ display: flex; flex-wrap: wrap;/);
  assert.equal(/\n\.live li \{[^}]*display: grid/.test(sheet), false, 'no grid on every row');
  // nothing takes the focus ring off a link or a button, and a primary button's own colour does not outrank its focus
  assert.equal(/:focus-visible[^{]*\{[^}]*outline: none/.test(sheet), false);
  assert.ok(sheet.indexOf('.btn.primary { color') < sheet.indexOf('.btn:hover, .btn:focus-visible'), 'the focus rule follows the primary rule');
  assert.ok(sheet.indexOf(".bar nav a[aria-current='page']") < sheet.indexOf('.bar nav a:hover, .bar nav a:focus-visible'));
  // the menu folds by a tick box, so it folds before any script runs, and the folded menu holds the way to Account
  const top = siteTop(SITE_PAGES[0]);
  assert.match(top, /<input class="bar-check" id="bar-check" type="checkbox"/);
  assert.match(top, /<label class="btn small bar-toggle" for="bar-check"/);
  assert.match(top, /<a class="nav-account" data-to="account"/);
  assert.match(sheet, /\.bar-check:checked ~ nav \{ display: flex; \}/);
  assert.equal(/data-folds/.test(sheet + top), false);
  assert.match(sheet, /\.bar nav \.nav-account \{ display: block; \}/, 'shown where the bar\'s own Account link is not');
});
