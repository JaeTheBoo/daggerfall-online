// @ts-check
// The free fonts the game ships (src/ui/shippedFonts.js): their files and licenses, how a page gets one, and who is
// credited.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { NUMBER_FONTS } from '../../src/ui/combatNumbers/numberFonts.js';
import { fontCredits } from '../../src/ui/credits.js';
import {
  SHIPPED_FONTS,
  SHIPPED_FONTS_DIR,
  injectShippedFace,
  shippedFaceCss,
  shippedFontFile,
} from '../../src/ui/shippedFonts.js';

const PUBLIC = new URL('../../public/', import.meta.url);
/** How every woff2 file begins. */
const WOFF2_MARK = 'wOF2';
const folders = Object.keys(SHIPPED_FONTS);

test('every folder of public/fonts is a font of the list, with each weight it names, its license and no more', () => {
  assert.deepEqual(readdirSync(new URL(`${SHIPPED_FONTS_DIR}/`, PUBLIC)).sort(), [...folders].sort());
  for (const folder of folders) {
    const files = SHIPPED_FONTS[folder].weights.map((weight) => shippedFontFile(folder, weight));
    assert.deepEqual(
      readdirSync(new URL(`${SHIPPED_FONTS_DIR}/${folder}/`, PUBLIC)).sort(),
      ['OFL.txt', ...files.map((file) => file.split('/').pop())].sort(),
    );
    for (const file of files)
      assert.equal(readFileSync(new URL(file, PUBLIC)).subarray(0, 4).toString('latin1'), WOFF2_MARK, file);
  }
});

test('every license is the Open Font License, and names the author the credits name', () => {
  const credits = fontCredits();
  assert.equal(credits.length, folders.length);
  for (const [at, folder] of folders.entries()) {
    const license = readFileSync(new URL(`${SHIPPED_FONTS_DIR}/${folder}/OFL.txt`, PUBLIC), 'utf8');
    assert.match(license, /SIL OPEN FONT LICENSE\s+Version 1\.1/i, folder);
    assert.equal(credits[at].title, SHIPPED_FONTS[folder].family);
    assert.ok(license.includes(credits[at].author), `${folder}: ${credits[at].author}`);
    assert.match(credits[at].terms, /Open Font License/);
  }
});

test('a page is given a font once, one face a weight, and only a font it asked for', () => {
  /** @type {any[]} */
  const sheets = [];
  const page = {
    head: { append: (/** @type {any} */ sheet) => sheets.push(sheet) },
    getElementById: (/** @type {string} */ id) => sheets.find((sheet) => sheet.id === id) ?? null,
    createElement: () => ({}),
  };
  injectShippedFace('cinzel', page);
  injectShippedFace('cinzel', page);
  assert.equal(sheets.length, 1);
  const css = shippedFaceCss('cinzel');
  assert.equal(sheets[0].textContent, css);
  assert.deepEqual(
    [...css.matchAll(/font-weight: (\d+)/g)].map((match) => Number(match[1])),
    [...SHIPPED_FONTS.cinzel.weights],
  );
  assert.match(css, /url\("[^"]*\/fonts\/cinzel\/cinzel-latin-700-normal\.woff2"\) format\('woff2'\)/);
});

test('every shipped font is one a combat number can wear', () => {
  const worn = Object.values(NUMBER_FONTS).flatMap((font) => font.folder ?? []);
  assert.deepEqual([...worn].sort(), [...folders].sort());
});
