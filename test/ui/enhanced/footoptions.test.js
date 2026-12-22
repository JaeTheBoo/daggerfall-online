// @ts-check
// The Options plaque in the two-question door's foot: the plaques it holds and their order, how its list rises and
// sinks (Options, a plaque in it, a press outside, the menu's Escape, a new foot), one foot list open at a time, the
// menu's wiring through the real door, and the sheets that raise the list out of Options and lower it back.

import '../../modsOff.js';
import { keydown } from '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RISE_ORDER_PROPERTY, optionsPlaque } from '../../../src/ui/enhanced/footOptions.js';
import { FOOT_LIST_CLASS, closeFootList, footListOpen, wireFootList } from '../../../src/ui/enhanced/footList.js';
import { foldFootPlaques } from '../../../src/ui/enhanced/footMore.js';
import { mountEnhancedMenu } from '../../../src/ui/enhanced/enhancedMenu.js';
import { OUTSET } from '../../../src/ui/enhanced/enhancedFrame.js';
import { introPage } from '../../introDom.mjs';
import { BUILD_WORDS, OPTIONS_PLAQUES, frontDoorFoot } from '../../frontDoorFoot.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const readRepo = (/** @type {string} */ repoPath) => readFileSync(join(ROOT, repoPath), 'utf8');
const quiet = (/** @type {() => any} */ run) => {
  const warn = console.warn;
  console.warn = () => {};
  try {
    return run();
  } finally {
    console.warn = warn;
  }
};

/** The two-question door's foot, its Options plaque and its list. @param {any} doc */
function optionsFoot(doc) {
  const { foot, pressed } = frontDoorFoot(doc);
  return { foot, pressed, options: foot.querySelector('.px-options'), list: foot.querySelector('.px-optionslist') };
}

/** The plaques in a list, without its build line. @param {any} list */
const plaquesIn = (list) => list.children.filter((/** @type {any} */ child) => child.classList.contains('px-about'));

/** A press anywhere on the page, as the browser hands it to the document's capture listeners. */
const pressAt = (/** @type {any} */ doc, /** @type {any} */ target) => {
  for (const listener of [...(doc.listeners.pointerdown ?? [])]) listener({ type: 'pointerdown', target });
};

test('Options holds the settings pages, Screenshots and About in a list over it, in the foot\'s order, the build line last; the list starts shut and Options names it', () => {
  const { doc } = introPage();
  const { foot, options, list } = optionsFoot(doc);
  const box = foot.querySelector('.px-optionsbox');
  assert.deepEqual(box.children, [options, list], 'Options, then its list, in one box');
  assert.equal(options.className, 'px-about px-options door-options', "Options wears the plaques' frame");
  assert.equal(options.textContent, 'Options');
  assert.ok(list.classList.contains(FOOT_LIST_CLASS), 'a foot list');
  assert.equal(list.getAttribute('role'), 'group');
  assert.equal(list.getAttribute('aria-label'), 'Options');
  assert.equal(options.getAttribute('aria-controls'), list.id);
  assert.equal(options.getAttribute('aria-expanded'), 'false');
  assert.equal(list.hidden, true, 'the list starts shut');
  const plaques = plaquesIn(list);
  assert.deepEqual(
    plaques.map((/** @type {any} */ plaque) => plaque.textContent),
    OPTIONS_PLAQUES.map(([, words]) => words),
    'each plaque as it was, top to bottom',
  );
  assert.deepEqual(
    plaques.map((/** @type {any} */ plaque) => plaque.style[RISE_ORDER_PROPERTY]),
    ['5', '4', '3', '2', '1', '0'],
    'the plaque nearest Options rises first',
  );
  assert.equal(list.children.at(-1).className, 'px-optionsbuild');
  assert.equal(list.children.at(-1).textContent, BUILD_WORDS, "the build line under the plaques, for a phone's foot");
});

test('a list given no build line holds the plaques alone', () => {
  const { doc } = introPage();
  const plaque = doc.createElement('button');
  plaque.className = 'px-about px-shots';
  const box = optionsPlaque([plaque], { doc: /** @type {any} */ (doc) });
  assert.equal(box.querySelector('.px-optionsbuild'), null);
  assert.deepEqual(box.querySelector('.px-optionslist').children, [plaque]);
});

test('Options raises its list and a second press lowers it; a plaque pressed in it lowers the list and opens its page', () => {
  const { doc } = introPage();
  const { options, list, pressed } = optionsFoot(doc);
  options.click();
  assert.equal(list.hidden, false);
  assert.equal(options.getAttribute('aria-expanded'), 'true');
  assert.equal(footListOpen(), true, "the menu's Escape knows the list is open");
  options.click();
  assert.equal(list.hidden, true);
  assert.equal(options.getAttribute('aria-expanded'), 'false');
  assert.equal(footListOpen(), false);
  options.click();
  plaquesIn(list)[1].click();
  assert.deepEqual(pressed, ['Overhauls'], "the plaque's own press");
  assert.equal(list.hidden, true);
  assert.equal(footListOpen(), false);
  assert.equal(doc.listeners.pointerdown.length, 0, 'the page stops watching for presses');
});

test('a press outside the list lowers it; a press on a plaque in it or on Options does not', () => {
  const { doc } = introPage();
  const { options, list } = optionsFoot(doc);
  options.click();
  pressAt(doc, plaquesIn(list)[0]);
  pressAt(doc, options);
  assert.equal(list.hidden, false, 'its own plaques and Options leave it up');
  pressAt(doc, doc.body);
  assert.equal(list.hidden, true);
  assert.equal(footListOpen(), false);
  assert.equal(doc.listeners.pointerdown.length, 0);
});

test("the menu's Escape lowers the list and gives the keyboard back to Options", () => {
  const { doc } = introPage();
  const { options, list } = optionsFoot(doc);
  options.click();
  closeFootList();
  assert.equal(list.hidden, true);
  assert.equal(doc.activeElement, options);
  assert.equal(footListOpen(), false);
});

test('one foot list is open at a time: a new foot lowers the last one, and a list opened shuts the other', () => {
  const { doc } = introPage();
  const classic = frontDoorFoot(doc, { door: 'classic' });
  const more = /** @type {any} */ (foldFootPlaques(classic.foot, /** @type {any} */ (doc)));
  more.click();
  const { list } = optionsFoot(doc);
  assert.equal(classic.foot.querySelector('.px-footmorelist').hidden, true, "the last foot's list shut by the new foot");
  assert.equal(footListOpen(), false);
  assert.equal(doc.activeElement, null, 'the keyboard stays where it was');
  const firstPlaque = doc.createElement('button');
  const firstList = doc.createElement('div');
  firstList.id = 'first-list';
  wireFootList(firstPlaque, firstList, /** @type {any} */ (doc));
  const secondPlaque = doc.createElement('button');
  const secondList = doc.createElement('div');
  secondList.id = 'second-list';
  wireFootList(secondPlaque, secondList, /** @type {any} */ (doc));
  firstPlaque.click();
  secondPlaque.click();
  assert.equal(firstList.hidden, true, 'the first list shut');
  assert.equal(firstPlaque.getAttribute('aria-expanded'), 'false');
  assert.equal(secondList.hidden, false);
  assert.equal(doc.listeners.pointerdown.length, 1, "one watch for presses, the open list's");
  closeFootList(false);
  assert.equal(secondList.hidden, true);
  assert.equal(doc.listeners.pointerdown.length, 0);
  assert.equal(list.hidden, true, "the new foot's Options list never opened");
});

test("the front door's foot: Options in the right corner holds the six plaques; one opens its page, and Escape lowers the list first", () => {
  const host = globalThis.document.createElement('div');
  globalThis.document.body.append(host);
  const menu = quiet(() => mountEnhancedMenu(host, { mode: 'boot', hooks: {}, onAction() {} }));
  try {
    const foot = () => host.querySelector('.px-foot');
    if (host.querySelector('.px-acctstage')) quiet(() => keydown('Escape'));   // the first visit's account window
    const right = foot().querySelector('.px-footright');
    const options = right.querySelector('.px-options');
    assert.ok(options, 'Options in the right box');
    const list = right.querySelector('.px-optionslist');
    const held = plaquesIn(list).map((/** @type {any} */ plaque) => plaque.className);
    assert.deepEqual(held, [
      'px-about px-homelink door-settings',
      'px-about px-homelink door-overhauls',
      'px-about px-homelink door-replacements',
      'px-about px-homelink door-music',
      'px-about px-shots',
      'px-about',
    ]);
    assert.equal(right.querySelectorAll('.px-footpages').length, 0, 'no row of pages beside it');
    options.click();
    assert.equal(list.hidden, false);
    quiet(() => keydown('Escape'));
    assert.equal(list.hidden, true, 'Escape lowers the list');
    assert.ok(host.querySelector('.px-home'), 'and leaves the door where it was');
    assert.equal(globalThis.document.activeElement, options, 'the keyboard on Options');
    options.click();
    quiet(() => list.querySelector('.door-overhauls').click());
    assert.equal(footListOpen(), false, 'the list lowered');
    assert.equal(host.querySelector('.px-home'), null, 'the Overhauls page open');
  } finally {
    menu.unmount();
    host.remove();
  }
});

test("the menu gives Options the two-question door's settings pages, Screenshots and About; the classic door keeps its row", () => {
  const menu = readRepo('src/ui/enhanced/enhancedMenu.js');
  assert.match(
    menu,
    /\n {4}if \(twoQuestionDoor\(\)\) \{\n {6}const links = HOME_LINKS\.map\(\(label\) => \{[\s\S]*?\n {6}right\.append\(optionsPlaque\(\[\.\.\.links, shots, about\], \{ buildWords: build\.textContent\.trim\(\) \}\)\);\n {4}\} else \{/,
  );
});

test('the list rises out of Options from each plaque\'s own place and sinks back into it, at once under reduced motion; the frames stand apart as the foot\'s do', () => {
  const style = readRepo('src/ui/enhanced/enhancedStyle.js');
  const calm = readRepo('src/ui/uiCalmStyle.js');
  const rule = (/** @type {string} */ selector) =>
    style.match(new RegExp(`\\n${selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\{([^}]*)\\}`))?.[1] ?? '';
  assert.match(rule('.px-optionslist:not([hidden])'), /display: flex;/, 'the hidden attribute shuts it');
  assert.match(rule('.px-optionslist'), /transition: display \d+ms allow-discrete;/, 'drawn while it sinks');
  const fromOptions = 'transform: translateY(calc((var(--px-rise, 0) + 1) * (100% + var(--px-options-gap))));';
  assert.ok(rule('.px-optionslist[hidden] > .px-about').includes(fromOptions), 'shut, each plaque sinks to Options');
  assert.match(style, new RegExp(`@starting-style \\{\\n {2}\\.px-optionslist:not\\(\\[hidden\\]\\) > \\.px-about \\{ opacity: 0;\\n\\s+${fromOptions.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`), 'opened, each rises from Options');
  assert.match(rule('.px-optionslist > .px-about'), /transition-delay: calc\(var\(--px-rise, 0\) \* \d+ms\);/, 'the nearest first');
  assert.match(style, /@media \(prefers-reduced-motion: reduce\) \{ \.px-optionslist, \.px-optionslist > \.px-about \{ transition: none; \} \}/);
  const listLayer = Number(rule('.px-optionslist').match(/z-index: (\d+);/)?.[1]);
  const optionsLayer = Number(rule('.px-options').match(/z-index: (\d+);/)?.[1]);
  assert.ok(optionsLayer > listLayer, 'Options over its list, so the plaques come out from under it');
  const roomBetweenFrames = (/** @type {string} */ sheetRule) => Number(sheetRule.match(/--px-options-gap: (\d+)px;/)?.[1]) - 2 * OUTSET;
  assert.ok(roomBetweenFrames(rule('.px-optionsbox')) >= 14, '14px between two frames, as in the right box');
  const compactBox = calm.match(/\.px-home:not\(\.px-over\) \.px-foot \.px-optionsbox \{([^}]*)\}/)?.[1] ?? '';
  assert.ok(roomBetweenFrames(compactBox) >= 8, "8px on a phone, as in the phone's row");
  assert.match(calm, /\.px-home:not\(\.px-over\) \.px-foot \.px-optionsbuild \{ display: block;/, 'the build line in the list on a phone');
  assert.match(style, /\n\.px-optionsbuild \{ display: none; \}\n/, 'and on the left of a wider foot only');
});
