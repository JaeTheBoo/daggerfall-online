// @ts-check
// The Combat numbers settings: a row that opens a panel with a live preview, every kind of number as it looks now, and
// the picked kind's font, size, weight, slant, color and outline.
import { t } from '../../systems/textManager.js';
import { colorChooser } from '../colorChooser.js';
import { element } from '../domElement.js';
import { repaintKeepingScroll } from '../domRepaint.js';
import { dropDown } from '../dropDown.js';
import { enhancedHudScale } from '../enhanced/enhancedHud.js';
import { fontNameRow } from '../fontNameRow.js';
import { createNumberField, numberClasses } from './numberField.js';
import { NAMED_FONT_ID, NUMBER_FONTS, wearNumberFont } from './numberFonts.js';
import { NUMBER_KINDS, NUMBER_KIND_IDS } from './numberKinds.js';
import { SAMPLE_FIGHT, sampleNumber } from './numberSamples.js';
import {
  NUMBER_OUTLINE_MAX,
  NUMBER_SIZE_MAX,
  NUMBER_SIZE_MIN,
  NUMBER_SIZE_STEP,
  dressNumber,
  numberStyle,
  numberStyleChanged,
  resetNumberStyle,
  setNumberStyle,
} from './numberStyles.js';

/** @typedef {import('./numberStyles.js').NumberStyle} NumberStyle */

/** The row's id among the port's own rows on the settings map. */
export const COMBAT_NUMBERS_OPTION = 'combatNumbers';
/** The choice that changes every kind at once. */
const EVERY_KIND = 'all';
/** How long the preview waits between one moment of its fight and the next, in milliseconds: the last moment's numbers
 *  are fading by then, and the stage is never empty. */
export const PREVIEW_MS = 800;

/** Whether the panel is open, and which kind it is changing. Both outlive a repaint of the settings screen. */
let isOpen = false;
let pickedKind = 'hit';
/** The colors whose choosers stand open. @type {Set<'color' | 'outlineColor'>} */
const openColors = new Set();

/** Whether the panel stands under its row. */
export const isCombatNumbersOpen = () => isOpen;

/** The kinds a change now touches. */
const kindsPicked = () => (pickedKind === EVERY_KIND ? NUMBER_KIND_IDS : [pickedKind]);

/** What the picked kinds have in common for one part of their look, or null where they differ.
 *  @template {keyof NumberStyle} Part @param {Part} part @returns {NumberStyle[Part] | null} */
function sharedChoice(part) {
  const answers = new Set(kindsPicked().map((kindId) => numberStyle(kindId)[part]));
  return answers.size === 1 ? [...answers][0] : null;
}

const mixedWord = () => t('menu.numbers.mixed', 'Mixed');
const switchWord = (/** @type {boolean | null} */ isOn) =>
  isOn === null ? mixedWord() : isOn ? t('menu.toggle.on', 'On') : t('menu.toggle.off', 'Off');

/** One line of the panel: a name, and its control at the right. @param {string} name @param {...Node} controls */
function controlRow(name, ...controls) {
  const row = element('div', 'row');
  const main = element('div', 'row-main');
  main.append(element('div', 'row-name', name));
  const controlBox = element('div', 'ctl');
  controlBox.append(...controls);
  row.append(main, controlBox);
  return row;
}

/**
 * An on and off switch over one part of the picked kinds' look.
 * @param {string} name @param {'shown' | 'bold' | 'italic'} part @param {(changes: Partial<NumberStyle>) => void} change
 */
function switchRow(name, part, change) {
  const isOn = sharedChoice(part);
  const button = element('button', isOn ? 'act rowact primary' : 'act rowact', switchWord(isOn));
  button.type = 'button';
  button.setAttribute('aria-pressed', isOn === null ? 'mixed' : String(isOn));
  button.setAttribute('aria-label', name);
  button.onclick = () => change({ [part]: !isOn });
  return controlRow(name, button);
}

/** The fonts, each written in itself; then the row that names the player's own, while it is picked.
 *  @param {(changes: Partial<NumberStyle>) => void} change */
function fontRows(change) {
  const name = t('menu.numbers.font', 'Font');
  const picked = sharedChoice('font');
  const fontName = sharedChoice('fontName') ?? '';
  const fonts = dropDown({
    name,
    choices: Object.entries(NUMBER_FONTS).map(([id, font]) => ({ id, words: font.name() })),
    picked,
    unpicked: mixedWord(),
    dress: (node, id) => wearNumberFont(node, id, fontName),
    pick: (font) => change({ font }),
    focusKey: 'numset-font',
  });
  const row = controlRow(name, fonts);
  if (picked !== NAMED_FONT_ID) return [row];
  return [row, fontNameRow({ name: fontName, keep: (newName) => change({ fontName: newName }) })];
}

/**
 * Less and more of one amount of the picked kinds' look.
 * @param {object} amount
 * @param {string} amount.name @param {number | null} amount.now the amount, or null where the kinds differ
 * @param {number} amount.meet what kinds that differ go to first @param {number} amount.step
 * @param {number} amount.min @param {number} amount.max @param {(now: number) => string} amount.words
 * @param {(next: number) => void} amount.set
 */
function amountRow({ name, now, meet, step, min, max, words, set }) {
  const stepButton = (/** @type {number} */ by, /** @type {string} */ sign, /** @type {string} */ label) => {
    const button = element('button', 'step', sign);
    button.type = 'button';
    button.setAttribute('aria-label', label);
    const next = now === null ? meet : Math.round((now + by) * 100) / 100;
    button.disabled = next < min || next > max;
    button.onclick = () => set(next);
    return button;
  };
  return controlRow(
    name,
    stepButton(-step, '\u2039', t('menu.settings.less', 'less {name}', { name })),
    element('span', 'val', now === null ? mixedWord() : words(now)),
    stepButton(step, '\u203a', t('menu.settings.more', 'more {name}', { name })),
  );
}

/** @param {(changes: Partial<NumberStyle>) => void} change */
const sizeRow = (change) =>
  amountRow({
    name: t('menu.numbers.size', 'Size'),
    now: sharedChoice('size'),
    meet: 1,
    step: NUMBER_SIZE_STEP,
    min: NUMBER_SIZE_MIN,
    max: NUMBER_SIZE_MAX,
    words: (size) => `${Math.round(size * 100)}%`,
    set: (size) => change({ size }),
  });

/** How thick the outline is, and with one, its color. @param {(changes: Partial<NumberStyle>) => void} change
 *  @param {() => void} done told when a color is settled on */
function outlineRows(change, done) {
  const outline = sharedChoice('outline');
  const thickness = amountRow({
    name: t('menu.numbers.outline', 'Outline'),
    now: outline,
    meet: 1,
    step: 1,
    min: 0,
    max: NUMBER_OUTLINE_MAX,
    words: (pixels) => (pixels ? t('menu.numbers.pixels', '{n} px', { n: pixels }) : switchWord(false)),
    set: (pixels) => change({ outline: pixels }),
  });
  if (outline === 0) return [thickness];
  return [thickness, colorRow(t('menu.numbers.outlineColor', 'Outline color'), 'outlineColor', change, done)];
}

/**
 * A color of the picked kinds' look.
 * @param {string} name @param {'color' | 'outlineColor'} part @param {(changes: Partial<NumberStyle>) => void} change
 * @param {() => void} done told when a color is settled on
 */
function colorRow(name, part, change, done) {
  const { button, panel } = colorChooser({
    name,
    color: sharedChoice(part),
    mixed: mixedWord(),
    isOpen: openColors.has(part),
    keepOpen: (isOpenNow) => (isOpenNow ? openColors.add(part) : openColors.delete(part)),
    change: (color) => change({ [part]: color }),
    done,
    focusKey: `numset-${part}`,
  });
  const row = controlRow(name, button);
  row.append(panel);
  return row;
}

/** Every kind as it looks now, a press each, after the one that changes them all. @param {() => void} repaint */
function kindButtons(repaint) {
  const box = element('div', 'numset-kinds');
  const kindButton = (
    /** @type {string} */ kindId,
    /** @type {string} */ name,
    /** @type {HTMLElement | null} */ sample,
  ) => {
    const button = element('button', 'numset-kind');
    button.type = 'button';
    button.setAttribute('aria-pressed', String(kindId === pickedKind));
    if (sample) button.append(sample);
    button.append(element('span', 'numset-kind-name', name));
    button.onclick = () => {
      pickedKind = kindId;
      repaint();
    };
    box.append(button);
    return button;
  };
  kindButton(EVERY_KIND, t('menu.numbers.all', 'All numbers'), null);
  for (const kindId of NUMBER_KIND_IDS) {
    const sample = element('span', numberClasses(kindId), sampleNumber(kindId).text);
    dressNumber(sample, kindId);
    const button = kindButton(kindId, NUMBER_KINDS[kindId].name(), sample);
    button.classList.toggle('off', !numberStyle(kindId).shown);
  }
  return box;
}

/** A fight in a crowd, over and over, on a field of its own: what the world would show with the look as it is now. It
 *  starts once the settings screen has put it on the page, and stops by itself when the screen takes it off. */
function previewStage() {
  const stage = element('div', 'numset-stage');
  stage.setAttribute('aria-hidden', 'true');
  stage.style.setProperty('--hud-scale', String(enhancedHudScale()));
  const field = createNumberField(stage);
  let moment = 0;
  /** @type {ReturnType<typeof setInterval> | undefined} */
  let timer;
  const raiseMoment = () => {
    if (!stage.isConnected) return clearInterval(timer);
    const kindIds = SAMPLE_FIGHT[moment++ % SAMPLE_FIGHT.length];
    for (const kindId of kindIds) field.show(sampleNumber(kindId));
    // the kind being changed is always up to be looked at
    if (pickedKind !== EVERY_KIND && !kindIds.includes(pickedKind)) field.show(sampleNumber(pickedKind));
  };
  queueMicrotask(() => {
    if (!stage.isConnected) return;
    timer = setInterval(raiseMoment, PREVIEW_MS);
    raiseMoment();
  });
  return stage;
}

/** The Combat numbers row. @param {() => void} repaintScreen draws the settings screen again */
export function combatNumbersRow(repaintScreen) {
  const row = element('div', 'row');
  row.dataset.opt = COMBAT_NUMBERS_OPTION;
  const main = element('button', 'row-main');
  main.type = 'button';
  main.append(
    element('div', 'row-name', t('menu.numbers.name', 'Combat numbers')),
    element(
      'div',
      'row-note',
      t('menu.numbers.note', 'Which damage numbers and words show, and their font, size and color.'),
    ),
  );
  const flip = () => {
    isOpen = !isOpen;
    repaintScreen();
  };
  main.onclick = flip;
  const button = element(
    'button',
    'act rowact',
    isOpen ? t('menu.numbers.close', 'Close') : t('menu.numbers.open', 'Customize'),
  );
  button.type = 'button';
  button.setAttribute('aria-expanded', String(isOpen));
  button.onclick = flip;
  const controlBox = element('div', 'ctl');
  controlBox.append(button, element('span', 'tier live'));
  row.append(main, controlBox);
  return row;
}

/**
 * The panel under the row. A change repaints the panel alone, so the preview's fight goes on in the new look.
 * @param {() => void} repaintScreen draws the settings screen again: it counts and marks what is changed, so it is asked
 *   when the numbers go from how they ship to changed, or back
 */
export function combatNumbersPanel(repaintScreen) {
  const wasChanged = numberStyleChanged();
  const tellScreen = () => {
    if (numberStyleChanged() !== wasChanged) repaintScreen();
  };
  const panel = element('section', 'numset');
  panel.setAttribute('aria-label', t('menu.numbers.name', 'Combat numbers'));
  const kinds = element('div');
  const look = element('div');
  const resets = element('div', 'acts');
  panel.append(previewStage(), kinds, look, resets);

  /** @param {Partial<NumberStyle>} changes */
  const change = (changes) => {
    setNumberStyle(kindsPicked(), changes);
    paintKinds();
    // a color is dragged: its chooser must not be rebuilt under the pointer
    if (changes.color || changes.outlineColor) return;
    paintLook();
    tellScreen();
  };
  const resetButton = (/** @type {string} */ words, /** @type {readonly string[]} */ kindIds) => {
    const button = element('button', 'act', words);
    button.type = 'button';
    button.disabled = !kindIds.some((kindId) => numberStyleChanged(kindId));
    button.onclick = () => {
      resetNumberStyle(kindIds);
      paint();
      tellScreen();
    };
    return button;
  };
  function paintKinds() {
    kinds.replaceChildren(kindButtons(paint));
    resets.replaceChildren(
      ...(pickedKind === EVERY_KIND ? [] : [resetButton(t('menu.numbers.reset', 'Reset this one'), [pickedKind])]),
      resetButton(t('menu.numbers.resetAll', 'Reset all'), NUMBER_KIND_IDS),
    );
  }
  function paintLook() {
    const rows = [
      switchRow(t('menu.numbers.show', 'Show'), 'shown', change),
      ...fontRows(change),
      sizeRow(change),
      switchRow(t('menu.numbers.bold', 'Bold'), 'bold', change),
      switchRow(t('menu.numbers.italic', 'Italic'), 'italic', change),
      // every kind at once has no color of the letters: one for all is what tells them apart gone
      ...(pickedKind === EVERY_KIND ? [] : [colorRow(t('menu.numbers.color', 'Color'), 'color', change, tellScreen)]),
      ...outlineRows(change, tellScreen),
    ];
    repaintKeepingScroll(look, () => look.replaceChildren(...rows), { focus: true });
  }
  function paint() {
    paintKinds();
    paintLook();
  }
  paint();
  return panel;
}

/** For tests: the panel shut, on the first kind. */
export function _resetCombatNumbersPanelForTests() {
  isOpen = false;
  pickedKind = 'hit';
  openColors.clear();
}
