// @ts-check
// The Combat numbers settings (src/ui/combatNumbers/numberSettings.js): the row on the Interface tab, the panel under it
// and the fight it previews.
import '../../modsOff.js';
import { Node_, byClass, keydown } from '../../chargenDom.mjs';
import { afterEach, mock, test } from 'node:test';
import assert from 'node:assert/strict';
import { NUMBER_FONTS } from '../../../src/ui/combatNumbers/numberFonts.js';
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
  NUMBER_OUTLINE_MAX,
  NUMBER_SIZE_MAX,
  numberStyle,
  numberStyleChanged,
  resetNumberStyle,
  setNumberStyle,
} from '../../../src/ui/combatNumbers/numberStyles.js';
import { itemChanged, mountEnhancedMenu, portPool, restoreTabDefaults } from '../../../src/ui/enhanced/enhancedMenu.js';
import { isDropDownOpen } from '../../../src/ui/dropDown.js';
import { CATEGORIES, whereIs } from '../../../src/ui/settings/settingsMap.js';

const page = /** @type {any} */ (globalThis).document;
const ITEM = `port:${COMBAT_NUMBERS_OPTION}`;
const COLOR_ROW = 'Color';
const OUTLINE_COLOR_ROW = 'Outline color';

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
  /** The font list, opened: a change of the look draws it anew, shut. @returns {any[]} */
  const fontChoices = () => {
    if (!byClass(panel, 'drop-option').length) byClass(panel, 'drop-button')[0].click();
    return byClass(panel, 'drop-option');
  };
  const fontChoice = (/** @type {string} */ name) => fontChoices().find((choice) => choice.textContent === name);
  /** Type a color's hex code, as the player does before they leave the field. */
  const typeColor = (/** @type {string} */ row, /** @type {string} */ code) => {
    const [field] = byClass(line(row), 'color-hex');
    field.value = code;
    field.oninput();
    return field;
  };
  return { panel, line, press, pick, reset, repaints, fontChoice, fontChoices, typeColor };
}

/** The font a node was told to wear. @param {any} node */
const fontOf = (node) => node.style['font-family'];

test('the row is on the Interface tab in a section of its own, which gives it a quick button at the top', () => {
  const tab = /** @type {any} */ (CATEGORIES.find((category) => category.id === 'interface'));
  assert.equal(whereIs(ITEM)?.tab?.id ?? whereIs(ITEM)?.id, tab.id);
  const own = tab.sections.filter((/** @type {any} */ section) => section.items.includes(ITEM));
  assert.deepEqual(
    own.map((/** @type {any} */ section) => section.items),
    [[ITEM]],
  );
  assert.equal(own[0].title, 'Combat numbers');
});

test('the row opens and shuts its panel, and draws the screen again each time', () => {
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

test('each control changes the picked kind alone: show, font, size, bold, italic, color and outline', () => {
  const { panel, line, press, pick, fontChoice, typeColor } = openPanel();
  pick('Critical strike');
  press('Show');
  press('Bold');
  press('Italic');
  press('Size', 1);
  fontChoice('Serif').click();
  assert.equal(byClass(panel, 'drop-words')[0].textContent, 'Serif');
  assert.deepEqual(
    ['Serif', 'Same as other text'].map((name) => fontChoice(name).attrs['aria-selected']),
    ['true', 'false'],
  );
  press('Outline', 1);
  press('Outline', 1);
  typeColor(OUTLINE_COLOR_ROW, '#ffffff');
  assert.equal(byClass(line(COLOR_ROW), 'color-hex')[0].value, '#F1C04F', 'it opens on the color the kind has');
  const field = typeColor(COLOR_ROW, '#123456');
  assert.equal(
    byClass(line(COLOR_ROW), 'color-hex')[0],
    field,
    'the chooser is not rebuilt under the pointer that drags it',
  );
  assert.deepEqual(numberStyle('crit'), {
    shown: false,
    font: 'serif',
    fontName: '',
    size: 1.1,
    bold: false,
    italic: true,
    color: '#123456',
    outline: 2,
    outlineColor: '#ffffff',
  });
  assert.deepEqual(
    NUMBER_KIND_IDS.filter((kindId) => numberStyleChanged(kindId)),
    ['crit'],
  );
});

test('every font is in the list, its name written in itself', () => {
  setNumberStyle(['hit'], { fontName: 'Papyrus' });
  const { fontChoice, fontChoices } = openPanel();
  const names = fontChoices().map((choice) => choice.textContent);
  assert.deepEqual(
    names,
    Object.values(NUMBER_FONTS).map((font) => font.name()),
  );
  assert.equal(new Set(names).size, names.length, 'no two called alike');
  assert.equal(fontOf(fontChoice('Same as other text')), undefined, "it is in the page's own");
  assert.equal(new Set(fontChoices().map(fontOf)).size, names.length, 'no two look alike');
  assert.match(fontOf(fontChoice('Serif')), /serif$/);
  assert.match(fontOf(fontChoice('My font')), /^'Papyrus'/);
});

test('an outline has a color to choose only when there is one, and stops at its thickest', () => {
  const { line, press } = openPanel();
  const [less, more] = [0, 1];
  assert.equal(line(OUTLINE_COLOR_ROW), undefined);
  assert.equal(line('Outline').querySelectorAll('button')[less].disabled, true, 'nothing under none');
  for (let i = 0; i < NUMBER_OUTLINE_MAX; i++) press('Outline', more);
  assert.equal(numberStyle('hit').outline, NUMBER_OUTLINE_MAX);
  assert.equal(line('Outline').querySelectorAll('button')[more].disabled, true);
  assert.ok(line(OUTLINE_COLOR_ROW));
});

test('a chooser the player opened stays open when the look is drawn again, and when they pick another kind', () => {
  const { line, press, pick } = openPanel();
  const isChooserOpen = () => !byClass(line(COLOR_ROW), 'color-panel')[0].hidden;
  assert.equal(isChooserOpen(), false);
  byClass(line(COLOR_ROW), 'color-button')[0].click();
  press('Bold');
  assert.equal(isChooserOpen(), true);
  pick('Healing');
  assert.equal(isChooserOpen(), true);
});

test('All numbers changes every kind at once, says Mixed where they differ, and offers no one color for them all', () => {
  setNumberStyle(['hit'], { size: 2, shown: false, font: 'mono' });
  const { panel, line, press, pick, fontChoices } = openPanel();
  pick('All numbers');
  assert.equal(line(COLOR_ROW), undefined);
  assert.equal(byClass(line('Size'), 'val')[0].textContent, 'Mixed');
  assert.equal(line('Show').querySelectorAll('button')[0].textContent, 'Mixed');
  assert.equal(byClass(panel, 'drop-words')[0].textContent, 'Mixed');
  assert.ok(fontChoices().every((choice) => choice.attrs['aria-selected'] === 'false'));
  press('Size', 1);
  assert.deepEqual(
    [...new Set(NUMBER_KIND_IDS.map((kindId) => numberStyle(kindId).size))],
    [1],
    'sizes that differ meet at their own first',
  );
  press('Size', 1);
  press('Show');
  assert.ok(NUMBER_KIND_IDS.every((kindId) => numberStyle(kindId).size === 1.1 && numberStyle(kindId).shown));
  press('Outline', 1);
  assert.ok(NUMBER_KIND_IDS.every((kindId) => numberStyle(kindId).outline === 1));
  assert.ok(line(OUTLINE_COLOR_ROW), 'one outline for all is no loss: the letters still differ');
});

test('the screen, which counts and marks what is changed, is drawn again by the first change and by no later one', () => {
  const first = openPanel();
  const field = first.typeColor(COLOR_ROW, '#123456');
  assert.equal(first.repaints(), 0, 'never while a color is being picked');
  field.onchange();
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
  const { panel, fontChoice } = openPanel();
  assert.equal(byClass(panel, 'look-fontname').length, 0);
  assert.equal(fontOf(fontChoice('My font')), undefined, 'no name yet, no font to show');
  fontChoice('My font').click();
  const [field] = byClass(panel, 'look-fontname');
  field.value = ' Comic  Sans MS';
  field.onchange();
  assert.equal(numberStyle('hit').fontName, 'Comic Sans MS');
  assert.equal(byClass(panel, 'look-fontname')[0].value, 'Comic Sans MS');
  assert.match(fontOf(fontChoice('My font')), /^'Comic Sans MS'/);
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

test('Escape shuts the open font list and leaves the settings screen up', async () => {
  mock.timers.enable({ apis: ['setInterval'] });
  const host = page.createElement('div');
  page.body.append(host);
  const menu = mountEnhancedMenu(host, { mode: 'boot', at: 'settings', hooks: {} });
  const button = (/** @type {string} */ words) =>
    host.querySelectorAll('button').find((/** @type {any} */ each) => each.textContent.startsWith(words));
  try {
    button('Interface').click();
    button('Customize').click();
    await Promise.resolve(); // the preview starts, on the test's clock
    byClass(host, 'drop-button')[0].click();
    assert.equal(isDropDownOpen(), true);
    keydown('Escape');
    assert.deepEqual([isDropDownOpen(), byClass(host, 'numset').length], [false, 1]);
    keydown('Escape');
    assert.equal(byClass(host, 'numset').length, 0, 'the next one leaves the screen');
  } finally {
    menu.unmount();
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
