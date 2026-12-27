// @ts-check
// The Combat numbers settings (src/ui/combatNumbers/numberSettings.js): the row on the Interface tab, the panel under it
// and the fight it previews.
import '../../modsOff.js';
import { Node_, byClass } from '../../chargenDom.mjs';
import { afterEach, mock, test } from 'node:test';
import assert from 'node:assert/strict';
import { NUMBER_KINDS, NUMBER_KIND_IDS } from '../../../src/ui/combatNumbers/numberKinds.js';
import { SAMPLE_FIGHT, sampleNumber } from '../../../src/ui/combatNumbers/numberSamples.js';
import {
  COMBAT_NUMBERS_OPTION,
  PREVIEW_MS,
  _resetCombatNumbersPanelForTests,
  combatNumbersPanel,
  combatNumbersRow,
  isCombatNumbersOpen,
} from '../../../src/ui/combatNumbers/numberSettings.js';
import {
  NUMBER_FONTS,
  NUMBER_SIZE_MAX,
  numberStyle,
  numberStyleChanged,
  resetNumberStyle,
  setNumberStyle,
} from '../../../src/ui/combatNumbers/numberStyles.js';
import { itemChanged, portPool, restoreTabDefaults } from '../../../src/ui/enhanced/enhancedMenu.js';
import { CATEGORIES, whereIs } from '../../../src/ui/settings/settingsMap.js';

const page = /** @type {any} */ (globalThis).document;
const ITEM = `port:${COMBAT_NUMBERS_OPTION}`;
const COLOR_ROW = 'Color';

afterEach(() => {
  page.body.replaceChildren();
  resetNumberStyle();
  _resetCombatNumbersPanelForTests();
});

/** The panel, on the page or off it. `repaints()` is how often it had the settings screen drawn again. */
function openPanel({ onPage = false } = {}) {
  let count = 0;
  const repaints = () => count;
  /** @type {any} */
  const panel = combatNumbersPanel(() => count++);
  if (onPage) page.body.append(panel);
  /** A control of the line a name heads: its buttons, its list or its color. */
  const line = (/** @type {string} */ name) =>
    byClass(panel, 'row').find((/** @type {any} */ each) => byClass(each, 'row-name')[0].textContent === name);
  const press = (/** @type {string} */ name, place = 0) => line(name).querySelectorAll('button')[place].click();
  const pick = (/** @type {string} */ kindName) =>
    byClass(panel, 'numset-kind')
      .find((/** @type {any} */ button) => byClass(button, 'numset-kind-name')[0].textContent === kindName)
      .click();
  const reset = (/** @type {string} */ words) =>
    panel.querySelectorAll('button').find((/** @type {any} */ button) => button.textContent === words);
  const fontButton = (/** @type {string} */ name) =>
    byClass(panel, 'numset-font').find((/** @type {any} */ button) => button.textContent === name);
  return { panel, line, press, pick, reset, repaints, fontButton };
}

/** The font a node was told to wear. @param {any} node */
const fontOf = (node) => node.style['font-family'];

test('the row is on the Interface tab, opens and shuts its panel, and draws the screen again each time', () => {
  assert.equal(whereIs(ITEM)?.tab?.id ?? whereIs(ITEM)?.id, 'interface');
  let repaints = 0;
  const row = combatNumbersRow(() => repaints++);
  assert.equal(isCombatNumbersOpen(), false);
  row.querySelectorAll('button')[1].click();
  assert.deepEqual([isCombatNumbersOpen(), repaints], [true, 1]);
  row.querySelectorAll('button')[0].click();
  assert.deepEqual([isCombatNumbersOpen(), repaints], [false, 2], 'its name does the same');
});

test('every kind has a button that shows how it looks, and the first kind is picked', () => {
  const { panel } = openPanel();
  const buttons = byClass(panel, 'numset-kind');
  const names = buttons.map((/** @type {any} */ button) => byClass(button, 'numset-kind-name')[0].textContent);
  assert.deepEqual(names, ['All numbers', ...NUMBER_KIND_IDS.map((kindId) => NUMBER_KINDS[kindId].name())]);
  assert.equal(new Set(names).size, names.length, 'no two alike');
  assert.deepEqual(
    buttons
      .filter((/** @type {any} */ button) => button.attrs['aria-pressed'] === 'true')
      .map((/** @type {any} */ button) => button.textContent),
    ['48Damage'],
  );
});

test('each control changes the picked kind alone: show, font, size, bold, italic and color', () => {
  const { line, press, pick, fontButton } = openPanel();
  pick('Critical strike');
  press('Show');
  press('Bold');
  press('Italic');
  press('Size', 1);
  fontButton('Serif').click();
  assert.equal(fontButton('Serif').attrs['aria-pressed'], 'true');
  assert.equal(fontButton('Same as other text').attrs['aria-pressed'], 'false');
  const swatch = line(COLOR_ROW).querySelector('input');
  assert.equal(swatch.value, '#f1c04f', 'it opens on the color the kind has');
  swatch.value = '#123456';
  swatch.oninput();
  assert.equal(
    line(COLOR_ROW).querySelector('input'),
    swatch,
    'the picker is not rebuilt under the pointer that drags it',
  );
  assert.deepEqual(numberStyle('crit'), {
    shown: false,
    font: 'serif',
    fontName: '',
    size: 1.1,
    bold: false,
    italic: true,
    color: '#123456',
  });
  assert.deepEqual(
    NUMBER_KIND_IDS.filter((kindId) => numberStyleChanged(kindId)),
    ['crit'],
  );
});

test('every font is on the page, its name written in itself', () => {
  setNumberStyle(['hit'], { fontName: 'Papyrus' });
  const { panel, fontButton } = openPanel();
  const buttons = byClass(panel, 'numset-font');
  assert.deepEqual(
    buttons.map((/** @type {any} */ button) => button.textContent),
    Object.values(NUMBER_FONTS).map((name) => name()),
  );
  assert.equal(fontOf(fontButton('Same as other text')), undefined, "it is in the page's own");
  assert.equal(new Set(buttons.map(fontOf)).size, buttons.length, 'no two alike');
  assert.match(fontOf(fontButton('Serif')), /serif$/);
  assert.match(fontOf(fontButton('My font')), /^'Papyrus'/);
});

test('All numbers changes every kind at once, says Mixed where they differ, and offers no one color for them all', () => {
  setNumberStyle(['hit'], { size: 2, shown: false, font: 'mono' });
  const { line, press, pick } = openPanel();
  pick('All numbers');
  assert.equal(line(COLOR_ROW), undefined);
  assert.equal(byClass(line('Size'), 'val')[0].textContent, 'Mixed');
  assert.equal(line('Show').querySelectorAll('button')[0].textContent, 'Mixed');
  assert.equal(byClass(line('Font'), 'row-note')[0].textContent, 'Mixed');
  assert.ok(
    byClass(line('Font'), 'numset-font').every((/** @type {any} */ button) => button.attrs['aria-pressed'] === 'false'),
  );
  press('Size', 1);
  assert.deepEqual(
    [...new Set(NUMBER_KIND_IDS.map((kindId) => numberStyle(kindId).size))],
    [1],
    'sizes that differ meet at their own first',
  );
  press('Size', 1);
  press('Show');
  assert.ok(NUMBER_KIND_IDS.every((kindId) => numberStyle(kindId).size === 1.1 && numberStyle(kindId).shown));
});

test('the screen, which counts and marks what is changed, is drawn again by the first change and by no later one', () => {
  const first = openPanel();
  const swatch = first.line(COLOR_ROW).querySelector('input');
  swatch.value = '#123456';
  swatch.oninput();
  assert.equal(first.repaints(), 0, 'never while a color is being picked');
  swatch.onchange();
  assert.equal(first.repaints(), 1);
  const next = openPanel();
  next.press('Italic');
  assert.equal(next.repaints(), 0, 'the panel alone');
});

test('a size stops at its ends', () => {
  setNumberStyle(['hit'], { size: NUMBER_SIZE_MAX });
  const { line } = openPanel();
  const [less, more] = line('Size').querySelectorAll('button');
  assert.deepEqual([less.disabled, more.disabled], [false, true]);
});

test('My font asks for its name, and wears it', () => {
  const { panel, fontButton } = openPanel();
  assert.equal(byClass(panel, 'look-fontname').length, 0);
  assert.equal(fontOf(fontButton('My font')), undefined, 'no name yet, no font to show');
  fontButton('My font').click();
  const [field] = byClass(panel, 'look-fontname');
  field.value = ' Comic  Sans MS';
  field.onchange();
  assert.equal(numberStyle('hit').fontName, 'Comic Sans MS');
  assert.equal(byClass(panel, 'look-fontname')[0].value, 'Comic Sans MS');
  assert.match(fontOf(fontButton('My font')), /^'Comic Sans MS'/);
});

test('a reset for the picked kind and one for all, each to be pressed only when there is something to put back', () => {
  setNumberStyle(['crit', 'miss'], { italic: true });
  const { pick, reset, repaints } = openPanel();
  assert.deepEqual(
    [reset('Reset this one').disabled, reset('Reset all').disabled],
    [true, false],
    'Damage is as it ships',
  );
  pick('Critical strike');
  reset('Reset this one').click();
  assert.deepEqual([numberStyleChanged('crit'), numberStyleChanged('miss'), repaints()], [false, true, 0]);
  reset('Reset all').click();
  assert.equal(numberStyleChanged(), false);
  assert.equal(reset('Reset all').disabled, true);
  assert.equal(repaints(), 1, 'the screen counts one change less');
});

test('the preview: a fight that shows every kind in turn, in the look as it is now, and stops when the screen is left', async () => {
  mock.timers.enable({ apis: ['setInterval'] });
  try {
    assert.deepEqual([...new Set(SAMPLE_FIGHT.flat())].sort(), [...NUMBER_KIND_IDS].sort());
    for (const kindId of NUMBER_KIND_IDS)
      assert.equal(sampleNumber(kindId).kind, kindId, 'the game itself raises it so');
    const { panel, pick, press } = openPanel({ onPage: true });
    const [stage] = byClass(panel, 'numset-stage');
    const upTo = () => stage.children.length;
    const kindsUp = () =>
      new Set(byClass(stage, 'hitnum').map((/** @type {any} */ node) => node.className.replace('hitnum hitnum-', '')));
    await Promise.resolve();
    assert.equal(upTo(), SAMPLE_FIGHT[0].length, 'numbers are up as soon as it opens');
    pick('Backstab');
    press('Show');
    stage.replaceChildren();
    for (let moment = 0; moment < SAMPLE_FIGHT.length; moment++) mock.timers.tick(PREVIEW_MS);
    assert.deepEqual(
      [...kindsUp()].sort(),
      NUMBER_KIND_IDS.filter((kindId) => kindId !== 'backstab').sort(),
      'the one turned off is missing',
    );
    stage.replaceChildren();
    page.body.replaceChildren();
    mock.timers.tick(10 * PREVIEW_MS);
    assert.equal(upTo(), 0);
  } finally {
    mock.timers.reset();
  }
});

test('the picked kind is in every moment of the preview', async () => {
  mock.timers.enable({ apis: ['setInterval'] });
  try {
    const { panel, pick } = openPanel({ onPage: true });
    const [stage] = byClass(panel, 'numset-stage');
    await Promise.resolve();
    pick('Perfect dodge');
    for (let moment = 0; moment < SAMPLE_FIGHT.length; moment++) {
      stage.replaceChildren();
      mock.timers.tick(PREVIEW_MS);
      assert.equal(byClass(stage, 'hitnum-perfect').length, 1);
    }
  } finally {
    mock.timers.reset();
  }
});

test("the settings screen: the row is on the enhanced skin's map, reads as changed, and the tab's restore puts it back", () => {
  assert.ok(portPool().get(COMBAT_NUMBERS_OPTION) instanceof Node_);
  assert.equal(itemChanged(ITEM, portPool()), false);
  setNumberStyle(['hit'], { italic: true });
  assert.equal(itemChanged(ITEM, portPool()), true);
  assert.equal(itemChanged(ITEM, new Map()), false, 'the classic skin has no such row to count');
  restoreTabDefaults(/** @type {any} */ (CATEGORIES.find((tab) => tab.id === 'interface')));
  assert.equal(numberStyleChanged(), false);
});
