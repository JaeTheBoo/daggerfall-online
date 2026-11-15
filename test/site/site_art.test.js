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
import { transformSitePage, fillSiteKeys, siteArt, shareTags, SITE_ART_DIR } from '../../scripts/siteHtml.mjs';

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
  let all = 0;
  for (const name of Object.keys(SITE_ART)) {
    const art = siteArt(name);
    assert.ok(art, name);
    assert.deepEqual([art.width, art.height], sizes[name.split('-')[0]], `${name}: its size`);
    assert.match(art.mark, /^[0-9a-f]{8}$/);
    assert.ok(art.png.length < 64 * 1024, `${name} is ${art.png.length} bytes`);
    const again = pngOf(SITE_ART[name]());
    assert.ok(again.equals(art.png), `${name} is the same at every build`);
    all += art.png.length;
  }
  assert.ok(all < 320 * 1024, `the pictures together are ${all} bytes`);
  assert.equal(siteArt('nothing'), null);
  assert.equal(siteArt('constructor'), null, 'a name is looked up among the pictures alone');
});

test('SITE-ART no picture of the site is a file in the tree: each is made by the build', () => {
  const tracked = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', SITE_ART_DIR], { cwd: ROOT, encoding: 'utf8' }).trim();
  assert.equal(tracked, '');
  for (const file of ['scripts/siteArtCanvas.mjs', 'scripts/siteArtParts.mjs', 'scripts/siteArtScenes.mjs'])
    assert.equal(/readFileSync|ARENA2|from '\.\.\/src\/formats/.test(read(file)), false, `${file} reads no file and nothing of the game's data`);
});

test('SITE-ART a page names its pictures by name, and the seam gives each its file, its size and an empty alt', () => {
  const filled = fillSiteKeys('<img class="lay" data-art="hero-back" />');
  const art = siteArt('hero-back');
  assert.match(filled, new RegExp(`src="\\.\\./${SITE_ART_DIR}/hero-back\\.png\\?v=${art.mark}"`));
  assert.match(filled, /width="640" height="360" alt="" decoding="async"/);
  assert.match(fillSiteKeys('<img data-art="view-sea" alt="A ship" />'), /alt="A ship"/, 'a picture that says something keeps its words');
  assert.throws(() => fillSiteKeys('<img data-art="nothing" />'), /no picture named "nothing"/);
  const used = new Set();
  for (const page of SITE_PAGES) for (const [, name] of pageHtml(page).matchAll(/\sdata-art="([^"]*)"/g)) used.add(name);
  for (const name of used) assert.ok(Object.hasOwn(SITE_ART, name), `${name} is a picture`);
  for (const name of Object.keys(SITE_ART)) {
    if (['share', 'foot-ridge', 'chart-tamriel'].includes(name)) continue;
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
