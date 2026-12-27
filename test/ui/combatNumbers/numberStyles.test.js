// @ts-check
// How the player has the combat numbers look (src/ui/combatNumbers/numberStyles.js): what ships, what a choice changes,
// what is kept, and what is written on a number.
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { NUMBER_KINDS, NUMBER_KIND_IDS } from '../../../src/ui/combatNumbers/numberKinds.js';
import { NUMBER_FONTS } from '../../../src/ui/combatNumbers/numberFonts.js';
import { outlineShadows } from '../../../src/ui/combatNumbers/numberOutline.js';
import {
  NUMBER_OUTLINE_MAX,
  NUMBER_STYLES_KEY,
  _forgetNumberStylesForTests,
  dressNumber,
  numberStyle,
  numberStyleChanged,
  resetNumberStyle,
  setNumberStyle,
} from '../../../src/ui/combatNumbers/numberStyles.js';

/** What is on the shelf. @type {Map<string, string>} */
let shelf;
beforeEach(() => {
  shelf = new Map();
  Object.defineProperty(globalThis, 'localStorage', {
    configurable: true,
    writable: true,
    value: {
      getItem: (/** @type {string} */ key) => shelf.get(key) ?? null,
      setItem: (/** @type {string} */ key, /** @type {string} */ value) => shelf.set(key, value),
      removeItem: (/** @type {string} */ key) => shelf.delete(key),
    },
  });
  _forgetNumberStylesForTests();
});
afterEach(() => {
  delete (/** @type {any} */ (globalThis).document);
  delete (/** @type {any} */ (globalThis).localStorage);
  _forgetNumberStylesForTests();
});

/** A number dressed as its kind looks now: each property written, and whether it was insisted on. */
function dressed(/** @type {string} */ kindId, /** @type {number} */ size = NUMBER_KINDS[kindId].size) {
  /** @type {Record<string, string>} */
  const written = {};
  /** @type {any} */
  const node = {
    style: {
      setProperty(/** @type {string} */ name, /** @type {string} */ value, priority = '') {
        written[name] = priority ? `${value} !${priority}` : value;
      },
    },
  };
  dressNumber(node, kindId, size);
  return written;
}

test('an untouched shelf: every kind shows as it ships, with no outline, and nothing is written over the sheets', () => {
  assert.equal(numberStyleChanged(), false);
  for (const kindId of NUMBER_KIND_IDS) {
    const { size, weight, color, edge, glow } = NUMBER_KINDS[kindId];
    assert.deepEqual(dressed(kindId), {
      '--num-size': String(size),
      '--num-color': color,
      '--num-edge': edge,
      '--num-glow': glow,
      '--num-weight': String(weight),
      '--num-outline': '0',
      '--num-outline-shadows': outlineShadows(0, '#000000'),
    });
    assert.equal(numberStyle(kindId).shown, true, kindId);
    assert.match(numberStyle(kindId).color, /^#[0-9a-f]{6}$/, 'a color the picker can hold');
  }
});

test('a choice changes the kinds it was made for and no other, and is there the next time the game starts', () => {
  setNumberStyle(['crit', 'backstab'], { size: 1.5, italic: true });
  setNumberStyle(['crit'], { color: '#ff0000', shown: false });
  _forgetNumberStylesForTests();
  const { size, italic, color, shown, bold, font } = numberStyle('crit');
  assert.deepEqual(
    { size, italic, color, shown, bold, font },
    { size: 1.5, italic: true, color: '#ff0000', shown: false, bold: true, font: 'text' },
  );
  assert.deepEqual([numberStyle('backstab').size, numberStyle('backstab').shown], [1.5, true]);
  assert.deepEqual([numberStyleChanged(), numberStyleChanged('crit'), numberStyleChanged('hit')], [true, true, false]);
  assert.deepEqual(
    Object.keys(JSON.parse(shelf.get(NUMBER_STYLES_KEY) ?? '')),
    ['crit', 'backstab'],
    'only what was chosen is kept',
  );
});

test('a reset puts back the kinds it names, and one of them all leaves the shelf empty', () => {
  setNumberStyle(NUMBER_KIND_IDS, { size: 0.5 });
  resetNumberStyle(['hit']);
  assert.deepEqual([numberStyleChanged('hit'), numberStyleChanged('crit')], [false, true]);
  resetNumberStyle();
  assert.equal(numberStyleChanged(), false);
  assert.equal(shelf.has(NUMBER_STYLES_KEY), false);
});

test('a choice back at what ships is no change', () => {
  setNumberStyle(['hit'], { italic: true });
  setNumberStyle(['hit'], { italic: false });
  assert.equal(numberStyleChanged('hit'), false);
});

test('a shelf that makes no sense is not believed: broken text, unknown kinds and parts, values out of range', () => {
  for (const broken of ['{', 'null', '7', '[]', '{"hit":null}']) {
    shelf.set(NUMBER_STYLES_KEY, broken);
    _forgetNumberStylesForTests();
    assert.equal(numberStyleChanged(), false, broken);
  }
  const stored = {
    hit: { size: 99, font: 'toString', bold: 'yes', color: 'red;}', shown: 0, italic: true, extra: 1, outline: 1.5 },
    nobody: { size: 1.2 },
    crit: { size: 0.1, fontName: 5, outline: NUMBER_OUTLINE_MAX + 1, outlineColor: '#12345' },
  };
  shelf.set(NUMBER_STYLES_KEY, JSON.stringify(stored));
  _forgetNumberStylesForTests();
  const shipped = { shown: true, font: 'text', fontName: '', size: 1, bold: true, outline: 0, outlineColor: '#000000' };
  assert.deepEqual(numberStyle('hit'), { ...shipped, italic: true, color: '#e6dcb8' });
  assert.deepEqual(numberStyle('crit'), { ...shipped, italic: false, color: '#f1c04f' });
});

test('no storage at all: a choice still holds for as long as the game runs', () => {
  delete (/** @type {any} */ (globalThis).localStorage);
  setNumberStyle(['hit'], { size: 2 });
  assert.equal(numberStyle('hit').size, 2);
});

test('what the player chose is written on the number, over every sheet; their color lights the glow it had', () => {
  setNumberStyle(['crit', 'hit'], { font: 'mono', bold: false, italic: true, color: '#00ff00', size: 2 });
  const crit = dressed('crit');
  assert.equal(crit['--num-size'], '72');
  assert.equal(crit['--num-color'], '#00ff00');
  assert.equal(crit['--num-glow'], '#00ff0073');
  assert.equal(crit['font-weight'], '500 !important');
  assert.equal(crit['font-style'], 'italic !important');
  assert.match(crit['font-family'], /monospace !important$/);
  assert.equal(
    crit['font-synthesis'],
    'weight style !important',
    'a face with no bold or italic of its own still slants',
  );
  assert.equal(dressed('hit')['--num-glow'], NUMBER_KINDS.hit.glow, 'a kind with a dark halo keeps it');
  assert.equal(dressed('hit', 12)['--num-size'], '24', 'a tag is its own size, times the share');
});

test("each font is a face of its own; the player's own font is safe in the style, and unnamed it is the game's words'", () => {
  const faces = Object.keys(NUMBER_FONTS).map((font) => {
    setNumberStyle(['hit'], { font, fontName: '' });
    return dressed('hit')['font-family'];
  });
  assert.equal(faces.filter((face) => face === undefined).length, 2, 'the text font, and My font with no name yet');
  assert.equal(new Set(faces).size, faces.length - 1);
  setNumberStyle(['hit'], { font: 'system', fontName: "Comic Sans'; } body { display: none" });
  assert.doesNotMatch(dressed('hit')['font-family'], /[;{}]/);
  assert.match(dressed('hit')['font-family'], /^'Comic Sans/);
});

test('an outline is written as thick as it was chosen, in its color; the letters of a dim kind are solid inside one', () => {
  assert.equal(dressed('miss')['--num-color'], NUMBER_KINDS.miss.color, 'as it ships');
  assert.match(NUMBER_KINDS.miss.color, /^#[0-9a-f]{8}$/, 'which is dim');
  setNumberStyle(['miss'], { outline: 3, outlineColor: '#ff0000' });
  const miss = dressed('miss');
  assert.deepEqual([miss['--num-outline'], miss['--num-outline-shadows']], ['3', outlineShadows(3, '#ff0000')]);
  assert.match(miss['--num-color'], /^#[0-9a-f]{6}$/);
});

test('the pixel fonts keep their hard edges and every other is smoothed, whatever the words round it are', () => {
  const smoothing = (/** @type {string} */ font) => {
    setNumberStyle(['hit'], { font });
    return dressed('hit')['-webkit-font-smoothing'];
  };
  assert.deepEqual(['pixel', 'arcade', 'serif', 'cinzel'].map(smoothing), [
    'none !important',
    'none !important',
    'auto !important',
    'auto !important',
  ]);
});

test('under Grimoire, whose face has one weight, a kind reads as not bold until the player asks for it', () => {
  /** @type {any} */ (globalThis).document = { documentElement: { dataset: { plusDress: 'grimoire' } } };
  assert.equal(numberStyle('crit').bold, false);
  setNumberStyle(['crit'], { bold: true });
  assert.equal(numberStyle('crit').bold, true);
  assert.equal(numberStyleChanged('crit'), true);
  assert.equal(dressed('crit')['font-weight'], '700 !important');
});
