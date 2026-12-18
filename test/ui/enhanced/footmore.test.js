// @ts-check
// The More plaque in the front door's foot: what folds into its list and in what order, how the list opens and closes
// (More, a row, a press outside, the menu's Escape, a new foot), the menu's wiring, and the sheets that show More on a
// phone alone.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  FOLDED_CLASS,
  FOOT_ROW_CLASSES,
  closeFootMore,
  foldFootPlaques,
  footMoreOpen,
} from '../../../src/ui/enhanced/footMore.js';
import { FRAME_ROLES, OUTSET } from '../../../src/ui/enhanced/enhancedFrame.js';
import { SMALL_WINDOWS } from '../../../src/ui/grimoireDress.js';
import { introPage } from '../../introDom.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const readRepo = (/** @type {string} */ repoPath) => readFileSync(join(ROOT, repoPath), 'utf8');
const BUILD_WORDS = 'build d9187c304908';

/**
 * The front door's foot as appendPxFoot builds it: Tutorials and Patch Notes over the build line at the left, Settings,
 * Overhauls and Replacements over Screenshots and About at the right. Each plaque's press is recorded.
 * @param {any} doc
 * @param {string[]} [plaqueNames] the plaques to build, all of them unless named
 */
function frontDoorFoot(doc, plaqueNames) {
  const pressed = /** @type {string[]} */ ([]);
  const box = (/** @type {string} */ className) => {
    const element = doc.createElement('div');
    element.className = className;
    return element;
  };
  const plaque = (/** @type {string} */ className, /** @type {string} */ words) => {
    const button = doc.createElement('button');
    button.className = `px-about ${className}`.trim();
    button.textContent = words;
    button.onclick = () => pressed.push(words);
    return button;
  };
  const wanted = (/** @type {string} */ words) => !plaqueNames || plaqueNames.includes(words);
  const foot = box('px-foot');
  const left = box('px-footleft'),
    reads = box('px-footreads'),
    right = box('px-footright'),
    pages = box('px-footpages');
  const build = doc.createElement('span');
  build.className = 'px-build';
  build.textContent = BUILD_WORDS;
  const plaques = [
    [reads, 'px-tuts door-tutorials', 'Tutorials'],
    [reads, 'px-patchnotes door-patch', 'Patch Notes'],
    [right, 'px-homelink door-settings', 'Settings'],
    [right, 'px-homelink door-overhauls', 'Overhauls'],
    [right, 'px-homelink door-replacements', 'Replacements'],
    [pages, 'px-shots', 'Screenshots'],
    [pages, '', 'About'],
  ];
  for (const [holder, className, words] of plaques) if (wanted(words)) holder.append(plaque(className, words));
  left.append(reads, build);
  right.append(pages);
  foot.append(left, right);
  doc.body.append(foot);
  return { foot, pressed };
}

/** The list More opens, and its rows' words. @param {any} foot */
const moreList = (foot) => {
  const list = foot.querySelector('.px-footmorelist');
  return { list, rows: list.children.filter((/** @type {any} */ row) => row.className === 'px-footmorerow') };
};

/** A press anywhere on the page, as the browser hands it to the document's capture listeners. */
const pressAt = (/** @type {any} */ doc, /** @type {any} */ target) => {
  for (const listener of [...(doc.listeners.pointerdown ?? [])]) listener({ type: 'pointerdown', target });
};

test("a phone's foot folds every plaque but Patch Notes and Settings into More's list, in the foot's order, with the build line under them", () => {
  const { doc } = introPage();
  const { foot } = frontDoorFoot(doc);
  const more = /** @type {any} */ (foldFootPlaques(foot, /** @type {any} */ (doc)));
  assert.ok(more, 'More stands in the foot');
  assert.deepEqual(FOOT_ROW_CLASSES, ['px-patchnotes', 'door-settings']);
  assert.equal(more.textContent, 'More');
  assert.equal(more.className, 'px-about px-footmore', "More wears the plaques' frame");
  const folded = foot.querySelectorAll(`.${FOLDED_CLASS}`).map((/** @type {any} */ plaque) => plaque.textContent);
  assert.deepEqual(folded, ['Tutorials', 'Overhauls', 'Replacements', 'Screenshots', 'About']);
  const { list, rows } = moreList(foot);
  assert.deepEqual(
    rows.map((/** @type {any} */ row) => row.textContent),
    folded,
    'one row a folded plaque, in its words',
  );
  assert.equal(list.children.at(-1).className, 'px-footmorebuild');
  assert.equal(list.children.at(-1).textContent, BUILD_WORDS, 'the build line under the rows');
  assert.equal(list.hidden, true, 'the list starts shut');
  assert.equal(more.getAttribute('aria-controls'), list.id);
  assert.equal(more.getAttribute('aria-expanded'), 'false');
  assert.deepEqual(foot.children.slice(-2), [more, list], 'More ends the row, its list after it');
});

test('More opens its list and a second press shuts it; a row presses its plaque and shuts the list', () => {
  const { doc } = introPage();
  const { foot, pressed } = frontDoorFoot(doc);
  const more = /** @type {any} */ (foldFootPlaques(foot, /** @type {any} */ (doc)));
  const { list, rows } = moreList(foot);
  more.click();
  assert.equal(list.hidden, false);
  assert.equal(more.getAttribute('aria-expanded'), 'true');
  assert.equal(footMoreOpen(), true, "the menu's Escape knows the list is open");
  more.click();
  assert.equal(list.hidden, true);
  assert.equal(more.getAttribute('aria-expanded'), 'false');
  assert.equal(footMoreOpen(), false);
  more.click();
  rows[1].click();
  assert.deepEqual(pressed, ['Overhauls'], "the row opens its page as the plaque's own press does");
  assert.equal(list.hidden, true);
  assert.equal(footMoreOpen(), false);
});

test('a press outside the list shuts it; a press on the list or on More does not', () => {
  const { doc } = introPage();
  const { foot } = frontDoorFoot(doc);
  const more = /** @type {any} */ (foldFootPlaques(foot, /** @type {any} */ (doc)));
  const { list, rows } = moreList(foot);
  more.click();
  pressAt(doc, rows[0]);
  pressAt(doc, more);
  assert.equal(list.hidden, false, 'its own rows and More leave it open');
  pressAt(doc, doc.body);
  assert.equal(list.hidden, true);
  assert.equal(footMoreOpen(), false);
  assert.equal(doc.listeners.pointerdown.length, 0, 'the page stops watching for presses');
});

test("the menu's Escape shuts the list and gives the keyboard back to More", () => {
  const { doc } = introPage();
  const { foot } = frontDoorFoot(doc);
  const more = /** @type {any} */ (foldFootPlaques(foot, /** @type {any} */ (doc)));
  const { list } = moreList(foot);
  more.click();
  closeFootMore();
  assert.equal(list.hidden, true);
  assert.equal(doc.activeElement, more);
  assert.equal(footMoreOpen(), false);
  assert.equal(doc.listeners.pointerdown.length, 0);
  closeFootMore();
  assert.equal(footMoreOpen(), false, 'a second Escape finds nothing to shut');
});

test('a new foot shuts a list still open from the last one', () => {
  const { doc } = introPage();
  const before = frontDoorFoot(doc);
  const oldMore = /** @type {any} */ (foldFootPlaques(before.foot, /** @type {any} */ (doc)));
  oldMore.click();
  const after = frontDoorFoot(doc);
  foldFootPlaques(after.foot, /** @type {any} */ (doc));
  assert.equal(moreList(before.foot).list.hidden, true);
  assert.equal(footMoreOpen(), false);
  assert.equal(doc.listeners.pointerdown.length, 0);
  assert.equal(doc.activeElement, null, 'the keyboard stays where it was');
});

test('a foot whose plaques all stay in the row has no More', () => {
  const { doc } = introPage();
  const { foot } = frontDoorFoot(doc, ['Patch Notes', 'Settings']);
  assert.equal(foldFootPlaques(foot, /** @type {any} */ (doc)), null);
  assert.equal(foot.querySelector('.px-footmore'), null);
  assert.deepEqual(foot.querySelectorAll(`.${FOLDED_CLASS}`), []);
});

test("the menu folds the front door's foot, never the pause window's, and Escape shuts the list before the door walks back", () => {
  const menu = readRepo('src/ui/enhanced/enhancedMenu.js');
  assert.match(menu, /\n {2}if \(mode !== 'pause'\) foldFootPlaques\(foot\);\n {2}home\.append\(foot\);\n/);
  const backChain = menu.match(/\n {2}const back = accountOpen \? [\s\S]*?\n\s*: null;\n/)?.[0] ?? '';
  const moreAt = backChain.indexOf(': footMoreOpen() ? () => closeFootMore()');
  assert.ok(moreAt > 0, "Escape's back chain asks the More list");
  for (const walkBack of [": section !== 'home'", ": mode === 'pause' ? () => onAction('resume')", ": homeLevel !== 'top'"]) {
    assert.ok(backChain.indexOf(walkBack) > moreAt, `the list shuts before ${walkBack} walks back`);
  }
});

test("a phone's foot is one row - the folded plaques and the build line hidden, More shown, the frames inside the foot - and wider screens hide More and its list", () => {
  const calm = readRepo('src/ui/uiCalmStyle.js');
  const style = readRepo('src/ui/enhanced/enhancedStyle.js');
  const compactRules = calm.match(/@media \(max-width: 480px\), \(max-height: 560px\) \{\n([\s\S]*?)\n\}/)?.[1] ?? '';
  const footRule = compactRules.match(/\.px-home:not\(\.px-over\) \.px-foot \{([^}]*)\}/)?.[1] ?? '';
  assert.ok(Number(footRule.match(/padding-top: (\d+)px;/)?.[1]) >= OUTSET, "the row's frames stand inside the foot");
  assert.match(
    compactRules,
    new RegExp(
      `\\.px-home:not\\(\\.px-over\\) \\.px-foot \\.${FOLDED_CLASS}, \\.px-home:not\\(\\.px-over\\) \\.px-foot \\.px-build \\{ display: none; \\}`,
    ),
    'the folded plaques and the build line leave the row',
  );
  assert.match(compactRules, /\.px-home:not\(\.px-over\) \.px-foot \.px-footmore \{ display: block; \}/);
  assert.match(
    compactRules,
    /\.px-footmorelist:not\(\[hidden\]\) \{ display: flex; flex-direction: column; position: absolute;\n\s+right: 16px; bottom: calc\(100% \+ 2px\);/,
    'the open list stands over the foot',
  );
  assert.match(style, /\n\.px-footmore, \.px-footmorelist \{ display: none; \}\n/, 'outside a phone, More and its list are hidden');
  assert.match(style, /\n\.px-footmorelist \{ color: #d8cfae; \}\n/, "the list in the plaques' ink");
  assert.ok(FRAME_ROLES.window.includes('.px-footmorelist'), "the list wears the plaques' frame");
  assert.ok(SMALL_WINDOWS.includes('.px-footmorelist'), "and the Grimoire's thin wooden frame");
});

test('the open list stands over the top corners, so on a phone on its side Sign In covers none of its rows', () => {
  const calm = readRepo('src/ui/uiCalmStyle.js');
  const style = readRepo('src/ui/enhanced/enhancedStyle.js');
  const listLayer = Number(calm.match(/\.px-footmorelist:not\(\[hidden\]\) \{[^}]*z-index: (\d+);/)?.[1]);
  assert.ok(Number.isFinite(listLayer), 'the open list names its layer');
  for (const cornerSelector of ['.px-profile', '.px-support', '.px-langoffer']) {
    const cornerRule = style.match(new RegExp(`\\n\\${cornerSelector} \\{([^}]*)\\}`))?.[1] ?? '';
    const cornerLayer = Number(cornerRule.match(/z-index: (\d+);/)?.[1]);
    assert.ok(Number.isFinite(cornerLayer), `${cornerSelector} names its layer`);
    assert.ok(listLayer > cornerLayer, `the list (${listLayer}) stands over ${cornerSelector} (${cornerLayer})`);
  }
});
